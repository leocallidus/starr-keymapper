use crate::msg;
use crate::{
    geometry::{Canvas, Point},
    profile::{Geometry, Profile},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixDatagram, UnixListener, UnixStream},
        },
    },
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::Duration,
};

pub const VERSION: u32 = 1;
pub const LIMIT: usize = 64 * 1024;
const CLIENTS: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub version: u32,
    pub request_id: u64,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Hello,
    GetState,
    Subscribe,
    GetDiagnostics,
    Application {
        session: u64,
        action: crate::apps::Action,
        package: String,
    },
    SetFps {
        session: u64,
        limit: Option<crate::fps::Limit>,
        format: crate::fps::Format,
        enabled: bool,
    },
    RefreshLanguage {
        session: u64,
    },
    #[cfg(feature = "probe")]
    ProbeDisconnect,
    #[cfg(feature = "probe")]
    ProbeClipboard {
        milliseconds: u64,
    },
    SetEnabled {
        session: u64,
        enabled: bool,
    },
    OpenEditor {
        session: u64,
        task: u64,
        profile_id: String,
    },
    ListProfiles {
        cursor: usize,
    },
    SelectProfile {
        session: u64,
        revision: u64,
        profile_id: String,
    },
    BeginTransfer {
        session: u64,
        revision: u64,
        transfer: TransferKind,
    },
    TransferChunk {
        transfer_id: u64,
        index: usize,
        data: Option<String>,
    },
    FinishTransfer {
        transfer_id: u64,
    },
    CancelTransfer {
        transfer_id: u64,
    },
    BeginEdit {
        session: u64,
    },
    CancelEdit {
        token: u64,
    },
    BeginCalibration {
        token: u64,
        full: bool,
    },
    CapturePoint {
        token: u64,
        point: CalibrationPoint,
    },
    BeginPlacement {
        token: u64,
        full: bool,
        geometry: Box<Geometry>,
    },
    SetPlacementParameters {
        token: u64,
        movement_radius: f64,
        attack_radius: f64,
        aim_sensitivity: f64,
    },
    ApplyProfile {
        token: u64,
        revision: u64,
        profile: Box<Profile>,
    },
}

pub const TRANSFER_CHUNK: usize = 32 * 1024;

pub fn encode_chunk(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

pub fn decode_chunk(text: &str, size: usize) -> Result<Vec<u8>, Failure> {
    let bad_chunk = || failure("transfer", msg::BAD_CHUNK.get());
    if size > TRANSFER_CHUNK || text.len() != size.div_ceil(3) * 4 {
        return Err(bad_chunk());
    }
    let bytes = STANDARD.decode(text).map_err(|_| bad_chunk())?;
    if bytes.len() != size {
        return Err(bad_chunk());
    }
    Ok(bytes)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "direction", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransferKind {
    Import {
        size: usize,
        sha256: String,
    },
    Export {
        profile_id: String,
        #[serde(default)]
        draft: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationPoint {
    TopLeft,
    BottomRight,
    Movement,
    Quick,
    Attack,
    Origin,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    pub armed: Option<CalibrationPoint>,
    pub captured: Option<(CalibrationPoint, Point)>,
    pub crop: Option<Canvas>,
    pub display: [u32; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Failure {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reply {
    pub version: u32,
    pub request_id: u64,
    pub result: Result<Value, Failure>,
}

pub fn failure(code: &str, message: impl Into<String>) -> Failure {
    Failure {
        code: code.into(),
        message: message.into(),
    }
}

pub fn socket_path() -> io::Result<PathBuf> {
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| io::Error::other(msg::NO_RUNTIME_DIR.get()))?;
    Ok(PathBuf::from(runtime).join("starr-keymapper/control.sock"))
}

pub fn profile_path() -> io::Result<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|p| Path::new(p).is_absolute())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .ok_or_else(|| io::Error::other(msg::NO_CONFIG_DIR.get()))?;
    Ok(base.join("starr-keymapper/profile.json"))
}

pub fn load_profile(path: &Path) -> Result<Option<Profile>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut bytes = Vec::new();
    file.take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > LIMIT {
        return Err(msg::PROFILE_TOO_LARGE.get().into());
    }
    let profile: Profile = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    profile.validate()?;
    Ok(Some(profile))
}

pub fn save_profile(path: &Path, profile: &Profile) -> Result<(), String> {
    profile.validate()?;
    let directory = path.parent().ok_or(msg::BAD_PROFILE_PATH.get())?;
    fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let mut tempfile = tempfile::NamedTempFile::new_in(directory).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut tempfile, profile).map_err(|e| e.to_string())?;
    tempfile.write_all(b"\n").map_err(|e| e.to_string())?;
    tempfile.as_file().sync_all().map_err(|e| e.to_string())?;
    tempfile.persist(path).map_err(|e| e.error.to_string())?;
    File::open(directory)
        .and_then(|d| d.sync_all())
        .map_err(|e| e.to_string())
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub fn read_line(reader: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    loop {
        let chunk = reader.fill_buf()?;
        if chunk.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Err(invalid(msg::PARTIAL_MESSAGE.get()))
            };
        }
        let end = chunk.iter().position(|b| *b == b'\n');
        let count = end.map_or(chunk.len(), |pos| pos + 1);
        if count + line.len() > LIMIT {
            return Err(invalid(msg::MESSAGE_LIMIT.get()));
        }
        line.extend_from_slice(&chunk[..count]);
        reader.consume(count);
        if end.is_some() {
            return Ok(Some(line));
        }
    }
}

pub fn write_line(writer: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    if bytes.len() >= LIMIT {
        return Err(invalid(msg::MESSAGE_LIMIT.get()));
    }
    bytes.push(b'\n');
    writer.write_all(&bytes)
}

pub struct Client {
    reader: BufReader<UnixStream>,
    next_id: u64,
}

impl Client {
    pub fn connect() -> io::Result<Self> {
        let socket = UnixStream::connect(socket_path()?)?;
        check_uid(&socket)?;
        socket.set_read_timeout(Some(Duration::from_secs(3)))?;
        socket.set_write_timeout(Some(Duration::from_secs(3)))?;
        Ok(Self {
            reader: BufReader::new(socket),
            next_id: 0,
        })
    }

    pub fn request(&mut self, command: Command) -> Result<Value, Failure> {
        self.next_id += 1;
        let request = Request {
            version: VERSION,
            request_id: self.next_id,
            command,
        };
        self.exchange(request)
            .map_err(|e| failure("connection", e.to_string()))?
            .result
    }

    fn exchange(&mut self, request: Request) -> io::Result<Reply> {
        write_line(self.reader.get_mut(), &request)?;
        let line =
            read_line(&mut self.reader)?.ok_or_else(|| invalid(msg::CHANNEL_CLOSED.get()))?;
        let reply: Reply = serde_json::from_slice(&line)?;
        if reply.request_id != request.request_id || reply.version != VERSION {
            return Err(invalid(msg::BAD_REPLY.get()));
        }
        Ok(reply)
    }
}

fn check_uid(socket: &UnixStream) -> io::Result<()> {
    let mut peer = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = std::mem::size_of_val(&peer) as libc::socklen_t;
    // SO_PEERCRED is provided by the kernel for the connected Unix socket.
    let result = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut peer as *mut libc::ucred).cast(),
            &mut length,
        )
    };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    if peer.uid != unsafe { libc::geteuid() } {
        return Err(invalid(msg::PEER_UID.get()));
    }
    Ok(())
}

pub enum Event {
    Command {
        client: u64,
        request: Request,
        reply: SyncSender<Reply>,
    },
    Closed(u64),
}

pub struct Service {
    pub events: Receiver<Event>,
    pub wake: UnixDatagram,
    pub notify: UnixDatagram,
    _lock: File,
}

impl Service {
    pub fn bind() -> io::Result<Self> {
        let path = socket_path()?;
        let directory = path.parent().unwrap();
        match fs::DirBuilder::new().mode(0o700).create(directory) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        let metadata = fs::symlink_metadata(directory)?;
        if !metadata.is_dir()
            || metadata.uid() != unsafe { libc::geteuid() }
            || metadata.mode() & 0o777 != 0o700
        {
            return Err(invalid(msg::SOCKET_DIR.get()));
        }
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(directory.join("control.lock"))?;
        // The lock serializes stale-socket cleanup and remains held for the service lifetime.
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(io::Error::last_os_error());
        }
        match fs::symlink_metadata(&path) {
            Ok(_) if UnixStream::connect(&path).is_ok() => {
                return Err(invalid(msg::SOCKET_BUSY.get()));
            }
            Ok(_) => fs::remove_file(&path)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let listener = UnixListener::bind(&path)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;

        let (wake, notify) = UnixDatagram::pair()?;
        wake.set_nonblocking(true)?;
        notify.set_nonblocking(true)?;
        let server_notify = Arc::new(notify.try_clone()?);
        let (tx, events) = mpsc::sync_channel(CLIENTS * 2);
        let next = AtomicU64::new(1);
        let count = Arc::new(AtomicUsize::new(0));
        thread::Builder::new()
            .name("starr-socket".into())
            .spawn(move || {
                for socket in listener.incoming().flatten() {
                    if check_uid(&socket).is_err() {
                        continue;
                    }
                    if count.fetch_add(1, Ordering::Relaxed) >= CLIENTS {
                        count.fetch_sub(1, Ordering::Relaxed);
                        continue;
                    }
                    let count = count.clone();
                    let tx = tx.clone();
                    let notify = server_notify.clone();
                    let client = next.fetch_add(1, Ordering::Relaxed);
                    thread::spawn(move || {
                        let _ = serve(socket, client, &tx, &notify);
                        if tx.send(Event::Closed(client)).is_ok() {
                            let _ = notify.send(&[1]);
                        }
                        count.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            })?;
        Ok(Self {
            events,
            wake,
            notify,
            _lock: lock,
        })
    }
}

use std::os::unix::fs::DirBuilderExt;

fn dispatch(
    client: u64,
    request: Request,
    tx: &SyncSender<Event>,
    notify: &UnixDatagram,
) -> io::Result<Reply> {
    let (reply, result) = mpsc::sync_channel(1);
    tx.try_send(Event::Command {
        client,
        request,
        reply,
    })
    .map_err(|_| invalid(msg::QUEUE_BUSY.get()))?;
    let _ = notify.send(&[1]);
    result
        .recv_timeout(Duration::from_secs(6))
        .map_err(|_| invalid(msg::TIMEOUT.get()))
}

fn serve(
    socket: UnixStream,
    client: u64,
    tx: &SyncSender<Event>,
    notify: &UnixDatagram,
) -> io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(120)))?;
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(socket);
    while let Some(line) = read_line(&mut reader)? {
        let request: Request = serde_json::from_slice(&line)?;
        if request.version != VERSION {
            return write_line(
                reader.get_mut(),
                &Reply {
                    version: VERSION,
                    request_id: request.request_id,
                    result: Err(failure("version", msg::BAD_CHANNEL.get())),
                },
            );
        }
        if matches!(request.command, Command::Subscribe) {
            // A subscription owns this connection and only sends the latest snapshot on change.
            let mut last = None;
            let mut request = request;
            request.command = Command::GetState;
            loop {
                let reply = dispatch(client, request.clone(), tx, notify)?;
                if reply.result.as_ref().ok() != last.as_ref() || reply.result.is_err() {
                    last = reply.result.as_ref().ok().cloned();
                    write_line(reader.get_mut(), &reply)?;
                }
                let mut descriptor = libc::pollfd {
                    fd: reader.get_ref().as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                };
                if unsafe { libc::poll(&mut descriptor, 1, 500) } != 0 {
                    return Ok(());
                }
            }
        }
        let result = dispatch(client, request, tx, notify)?;
        write_line(reader.get_mut(), &result)?;
    }
    Ok(())
}
