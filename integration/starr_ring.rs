//! Read a few scan lines from the current game's direct Android layer.
//! Never wait for a producer fence or read a buffer returned to the producer.
use super::{Buffer, Source, Stream, descriptor_size};
use starr_core::{geometry::Point, mapper::Target, ring};
use std::{
    os::fd::{AsRawFd, OwnedFd},
    time::{Duration, Instant},
};

const ABGR8888: u32 = u32::from_le_bytes(*b"AB24");
const XBGR8888: u32 = u32::from_le_bytes(*b"XB24");
const DMA_BUF_IOCTL_SYNC: libc::Ioctl = libc::_IOW::<u64>(b'b' as u32, 0);
const READ: u64 = 1;
const END: u64 = 4;

pub(super) fn supported(b: &Buffer) -> bool {
    b.modifier == 0
        && matches!(b.fourcc, ABGR8888 | XBGR8888)
        && b.planes.len() == 1
        && (480..=8192).contains(&b.width)
        && (270..=4320).contains(&b.height)
        && b.width > b.height
}

pub(super) struct Mapping {
    base: *mut libc::c_void,
    size: usize,
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: this object uniquely owns the successful mmap.
        unsafe {
            libc::munmap(self.base, self.size);
        }
    }
}

impl Mapping {
    fn new(fd: &OwnedFd, b: &Buffer) -> Option<Self> {
        let p = b.planes.first()?;
        if p.stride < b.width * 4 {
            return None;
        }
        let size = u64::from(p.offset)
            + u64::from(p.stride) * u64::from(b.height - 1)
            + u64::from(b.width) * 4;
        if size > descriptor_size(fd)? || size > 256 * 1024 * 1024 {
            return None;
        }
        let size = usize::try_from(size).ok()?;
        // SAFETY: read-only mapping of a checked range of the imported plane.
        let base = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size,
                libc::PROT_READ,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        (base != libc::MAP_FAILED).then(|| Self { base, size })
    }
}

struct ReadAccess<'a>(&'a OwnedFd);
fn sync(fd: &OwnedFd, flags: u64) -> bool {
    loop {
        // SAFETY: linux/dma-buf.h defines dma_buf_sync as one u64.
        if unsafe { libc::ioctl(fd.as_raw_fd(), DMA_BUF_IOCTL_SYNC, &flags) } == 0 {
            return true;
        }
        if !matches!(
            std::io::Error::last_os_error().raw_os_error(),
            Some(libc::EINTR | libc::EAGAIN)
        ) {
            return false;
        }
    }
}

impl Drop for ReadAccess<'_> {
    fn drop(&mut self) {
        sync(self.0, READ | END);
    }
}

#[derive(Default)]
pub(crate) struct Tracker {
    target: Option<Target>,
    last_read: Option<Instant>,
    sampled: Option<Instant>,
    track: ring::Track,
    pub(crate) samples: u64,
    pub(crate) matches: u64,
    pub(crate) micros: u64,
}

impl Tracker {
    fn scan(&mut self, source: &mut Source, target: Target, now: Instant) -> Option<bool> {
        let fd = source.planes.first()?;
        // Avoid waiting on implicit writes in DMA_BUF_IOCTL_SYNC.
        let mut poll = libc::pollfd {
            fd: fd.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one live pollfd and a nonblocking timeout.
        if unsafe { libc::poll(&mut poll, 1, 0) } != 1 || poll.revents != libc::POLLIN {
            return None;
        }
        let b = &source.metadata;
        let p = &b.planes[0];
        let mapping = source
            .starr_mapping
            .get_or_insert_with(|| Mapping::new(fd, b))
            .as_ref()?;
        if !sync(fd, READ) {
            return None;
        }
        let _access = ReadAccess(fd);
        let found = self.track.observe(target.canvas, now, |y, x, row| {
            let offset = p.offset as usize + y * p.stride as usize + x * 4;
            if offset + row.len() * 4 > mapping.size {
                row.fill(0);
                return;
            }
            // SAFETY: only completed producer writes are sampled, under
            // DMA_BUF_SYNC_READ. No reference into shared storage escapes.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    mapping.base.cast::<u8>().add(offset),
                    row.as_mut_ptr().cast::<u8>(),
                    row.len() * 4,
                );
            }
        });
        Some(found)
    }

    pub(crate) fn update(
        &mut self,
        stream: Option<&mut Stream>,
        target: Target,
        size: (u32, u32),
        urgent: bool,
    ) -> Option<Point> {
        if self.target != Some(target) {
            *self = Self {
                target: Some(target),
                ..Self::default()
            };
        }
        let now = Instant::now();
        let previous = self.track.position(now);
        // Keep the last complete game frame ready even between gestures.
        // On an input edge inspect the newest available buffer immediately.
        let gap = Duration::from_millis(if previous.is_some() { 4 } else { 48 });
        if !urgent && self.sampled.is_some_and(|t| now.duration_since(t) < gap) {
            return previous;
        }
        let Some(stream) = stream.filter(|s| s.active) else {
            return previous;
        };
        // A more recent frame may already be queued for composition while
        // its acquire fence is pending. Prefer the newest completed read.
        for read in stream.reads.iter().rev() {
            if read.fence_sent || self.last_read.is_some_and(|t| t >= read.since) {
                continue;
            }
            let Some(source) = stream.buffers.get_mut(&read.buffer) else {
                continue;
            };
            let b = &source.metadata;
            if source.starr_frame != Some(read.ticket)
                || source.ticket != Some(read.ticket)
                || (b.width, b.height) != size
                || !supported(b)
            {
                continue;
            }
            // Acquire is release - 1. Until the release fence is sent, the
            // producer cannot reuse this buffer, even on explicit sync.
            let timeline = &source.lanes[read.lane].sync.timeline;
            if !matches!(timeline.signalled_point(), Ok(n) if n >= read.point - 1) {
                continue;
            }
            let Some(found) = self.scan(source, target, now) else {
                continue;
            };
            self.last_read = Some(read.since);
            self.sampled = Some(now);
            self.samples += 1;
            self.micros += now.elapsed().as_micros() as u64;
            if found {
                self.matches += 1;
            }
            // Never replace a miss with coordinates from an older frame.
            return self.track.position(now);
        }
        previous
    }
}
