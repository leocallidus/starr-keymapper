//! Track the local player's foot ring in a perspective-corrected plane.
//! Only the geometry of the green marker above it is used as a fallback.
use std::time::{Duration, Instant};

use crate::{
    aim::{DEFAULT_ORIGIN, PERSPECTIVE},
    geometry::{Canvas, Point},
};

type ReadRow<'a> = dyn FnMut(usize, usize, &mut [u32]) + 'a;

// The tracker fits a circle in the ground plane. Use that same circle for
// hit testing, including when the player is away from the screen centre.
const RADIUS: f64 = 81.;
const STRETCH: f64 = 1.24;

pub(crate) fn distance_in_radii(canvas: Canvas, player: Point, cursor: Point) -> f64 {
    let [cx, cy] = canvas.position(DEFAULT_ORIGIN);
    let plane = |[x, y]: Point| {
        let depth = canvas.short() + PERSPECTIVE * (y - cy);
        [(x - cx) / depth, (y - cy) * STRETCH / depth]
    };
    distance(plane(player), plane(cursor)) * (1440. / RADIUS)
}

// A green area effect can join the two sides of the ring into a single
// wide run. Isolate the opaque rim before relaxing the colour bounds.
fn opaque_ring(pixel: u32) -> bool {
    let [r, g, b, _] = pixel.to_le_bytes();
    r.abs_diff(72) <= 6 && g.abs_diff(224) <= 6 && b.abs_diff(52) <= 6
}

fn ring_color(pixel: u32) -> bool {
    let [r, g, b, _] = pixel.to_le_bytes();
    // In grass the same ring is translucent. Its RGB channels vary together.
    (180..=229).contains(&g)
        && (125..=158).contains(&g.saturating_sub(r))
        && (i16::from(b) * 4 - i16::from(g)).abs() <= 26
}

// Overlapping bushes and darker ground can dim the translucent ring beyond
// the calibrated training-ground range. Keep the same saturated-green hue
// but allow the whole blend to move in brightness.
fn ring_color_soft(pixel: u32) -> bool {
    let [r, g, b, _] = pixel.to_le_bytes();
    let (r, g, b) = (i16::from(r), i16::from(g), i16::from(b));
    // Exclude the much purer green of the name above the health bar.
    g >= 110 && (g * 14..=g * 45).contains(&(r * 100)) && (g * 6..=g * 34).contains(&(b * 100))
}

fn marker_color(pixel: u32) -> bool {
    let [r, g, b, _] = pixel.to_le_bytes();
    // The entire layer can be dimmed, including the green name.
    r <= 24 && g >= 205 && b.abs_diff(g / 5) <= 16
}

fn scan_ring(
    canvas: Canvas,
    previous: Option<Point>,
    read: &mut ReadRow<'_>,
    scratch: &mut Vec<u32>,
) -> Option<Point> {
    scan_ring_mode(canvas, previous, read, scratch).map(|(point, _)| point)
}

fn scan_ring_mode(
    canvas: Canvas,
    previous: Option<Point>,
    read: &mut ReadRow<'_>,
    scratch: &mut Vec<u32>,
) -> Option<(Point, bool)> {
    if previous.is_some()
        && let Some(point) = scan_ring_with(canvas, previous, read, scratch, opaque_ring)
    {
        return Some((point, false));
    }
    scan_ring_with(canvas, previous, read, scratch, ring_color)
        .map(|point| (point, false))
        .or_else(|| {
            scan_ring_with(canvas, previous, read, scratch, ring_color_soft)
                .map(|point| (point, true))
        })
}

fn scan_ring_with(
    canvas: Canvas,
    previous: Option<Point>,
    read: &mut ReadRow<'_>,
    scratch: &mut Vec<u32>,
    color: fn(u32) -> bool,
) -> Option<Point> {
    let [cx, cy] = canvas.position(DEFAULT_ORIGIN);
    let scale = canvas.short() / 1440.0;
    let prior = previous.map(|[px, py]| {
        let depth = scale + PERSPECTIVE * (py - cy) / 1440.;
        [(px - cx) / depth, (py - cy) * STRETCH / depth]
    });
    let (left, top, right, bottom, step) = if let Some([px, py]) = previous {
        (
            px - 128. * scale,
            py - 98. * scale,
            px + 128. * scale,
            py + 98. * scale,
            9.,
        )
    } else {
        let [l, t] = canvas.position([0.06, 0.015]);
        let [r, b] = canvas.position([0.94, 0.90]);
        (l, t, r, b, 17.)
    };
    let left = left.max(canvas.origin[0]).ceil() as usize;
    let right = right.min(canvas.origin[0] + canvas.size[0]) as usize;
    let top = top.max(canvas.origin[1]).ceil() as usize;
    let bottom = bottom.min(canvas.origin[1] + canvas.size[1]) as usize;
    let width = right.checked_sub(left)?;
    let stride = (step * scale).round().max(1.) as usize;
    let mut samples = Vec::with_capacity(56);
    // During acquisition, inspect rows nearest the usual marker height
    // first. Collect ring evidence in the same pass, avoiding a second
    // full-width read of the Android surface on a miss.
    let first_row = if previous.is_some() {
        top
    } else {
        ((cy - 234. * scale).round() as usize).max(top).min(bottom)
    };
    let mut probes = 0;
    for offset in (0..bottom.saturating_sub(top)).step_by(stride) {
        let lower = first_row + offset;
        let upper = first_row.checked_sub(offset + stride);
        for row in std::iter::once(lower).chain(upper) {
            if row < top || row >= bottom {
                continue;
            }
            scratch.resize(width, 0);
            read(row, left, scratch);
            let mut marker_count = 0;
            let mut marker_sum = 0;
            let y = (row as f64 + 0.5 - cy) / scale;
            let depth = 1. + PERSPECTIVE * y / 1440.;
            let mut start = None;
            for (i, &pixel) in scratch.iter().enumerate() {
                if previous.is_none() && marker_color(pixel) {
                    marker_count += 1;
                    marker_sum += i;
                }
                if color(pixel) {
                    start.get_or_insert(i);
                } else if let Some(first) = start.take() {
                    let width = (i - first) as f64 / scale;
                    if (2.5..=28.).contains(&width) && samples.len() <= 80 {
                        let x = (left as f64 + (first + i) as f64 / 2. - cx) / scale;
                        samples.push([x / depth, y * STRETCH / depth]);
                        if samples.len() > 80 && previous.is_some() {
                            return None;
                        }
                    }
                }
            }
            // The marker is a search hint, never a substitute for the first fit.
            if previous.is_none() && probes < 3 && marker_count >= (6. * scale).max(3.) as usize {
                probes += 1;
                let at = [
                    (left + marker_sum / marker_count) as f64,
                    row as f64 + 234. * scale,
                ];
                if let Some(pos) = scan_ring(canvas, Some(at), read, scratch) {
                    return Some(pos);
                }
            }
        }
    }
    if samples.len() > 80 {
        return None;
    }
    let [x, y] = fit(&samples, prior)?;
    let depth = 1. / (1. - PERSPECTIVE * y / (1440. * STRETCH));
    let point = [cx + scale * x * depth, cy + scale * y * depth / STRETCH];
    canvas.normalize(point)?;
    if previous.is_none() {
        // A sparse full-frame search also sees unrelated green objects.
        // Confirm the same circle with the denser local sampling grid.
        let local = scan_ring(canvas, Some(point), read, scratch)?;
        return (distance(point, local) <= 6. * scale).then_some(local);
    }
    Some(point)
}

pub fn locate(
    canvas: Canvas,
    previous: Option<Point>,
    mut read: impl FnMut(usize, usize, &mut [u32]),
    scratch: &mut Vec<u32>,
) -> Option<Point> {
    scan_ring(canvas, previous, &mut read, scratch)
}

// Text and a health bar can supply many votes along two narrow strips.
// Count distinct scan lines and measure the actual spread of the inliers,
// never including the hypothetical centre in their bounds.
fn covers_ring<'a>(points: impl Iterator<Item = &'a Point>, allow_side: bool) -> bool {
    let mut rows = 0;
    let mut last_row = None;
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut top, mut bottom) = (f64::INFINITY, f64::NEG_INFINITY);
    for &[x, y] in points {
        // Runs from each scan line are adjacent in the sample list.
        if last_row != Some(y) {
            rows += 1;
            last_row = Some(y);
        }
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    let width = right - left;
    let height = bottom - top;
    (rows >= 5 && width >= 120. && height >= 65.)
        || (allow_side && rows >= 9 && width >= 30. && height >= 125.)
}

// A chord provides two candidates for the centre of a ring of known radius.
// Vote using all the other scan lines, then refine the winner by least squares.
// No match on a single line, solid green patch or the green health bar alone.
fn fit(points: &[Point], prior: Option<Point>) -> Option<Point> {
    // Clutter generates many accidental chords. Locally require a
    // substantial share of the samples, or a well-supported arc.
    let minimum = if prior.is_some() {
        (points.len() * 2).div_ceil(5).clamp(7, 16)
    } else {
        points.len().div_ceil(6).clamp(5, 9)
    };
    if points.len() < minimum {
        return None;
    }
    let mut best_score = f64::NEG_INFINITY;
    let mut centre = None;
    for (i, &[x, y]) in points.iter().enumerate() {
        for &[x2, y2] in &points[..i] {
            let (dx, dy) = (x2 - x, y2 - y);
            let d2 = dx * dx + dy * dy;
            if !(65. * 65. ..=164. * 164.).contains(&d2) {
                continue;
            }
            let h = (RADIUS * RADIUS / d2 - 0.25).max(0.).sqrt();
            for sign in [-h, h] {
                let a = x + dx / 2. - sign * dy;
                let b = y + dy / 2. + sign * dx;
                let inliers = points.iter().filter(|[u, v]| {
                    let r2 = (u - a).powi(2) + (v - b).powi(2);
                    ((RADIUS - 5.).powi(2)..=(RADIUS + 5.).powi(2)).contains(&r2)
                });
                let votes = inliers.clone().count();
                if votes < minimum {
                    continue;
                }
                // Prefer the nearby fit when two circles have similar support.
                let offset = prior.map_or(0., |p| distance(p, [a, b]));
                let score = votes as f64 - 0.05 * offset;
                // A single visible side is enough to continue a nearby
                // track only when nearly all samples follow that arc.
                let allow_side = prior.is_some() && offset <= 24. && votes * 4 >= points.len() * 3;
                if score > best_score && covers_ring(inliers, allow_side) {
                    best_score = score;
                    centre = Some([a, b]);
                }
            }
        }
    }
    let [a, b] = centre?;
    let (mut xx, mut xy, mut yy, mut xs, mut ys) = (0., 0., 0., 0., 0.);
    for &[x, y] in points {
        let (u, v) = (x - a, y - b);
        let r = u.hypot(v);
        if (r - RADIUS).abs() > 5. {
            continue;
        }
        xx += u * u;
        xy += u * v;
        yy += v * v;
        xs += u * r * (r - RADIUS);
        ys += v * r * (r - RADIUS);
    }
    let det = xx * yy - xy * xy;
    if det < 0.04 * (xx + yy).powi(2) {
        return None;
    }
    Some([a + (yy * xs - xy * ys) / det, b + (xx * ys - xy * xs) / det])
}

#[derive(Clone, Copy)]
struct Marker {
    middle: Point,
    size: Point,
    left: f64,
    right: f64,
}

// During a hit effect the foot ring may vanish while the bright green
// marker above the health bar stays visible. Measure its bounds only.
fn marker(
    canvas: Canvas,
    player: Point,
    read: &mut ReadRow<'_>,
    scratch: &mut Vec<u32>,
) -> Option<Marker> {
    let k = canvas.short() / 1440.;
    let [x, y] = player;
    let left = (x - 210. * k).max(canvas.origin[0]).ceil() as usize;
    let right = (x + 210. * k).min(canvas.origin[0] + canvas.size[0]) as usize;
    let top = (y - 302. * k).max(canvas.origin[1]).ceil() as usize;
    let bottom = (y - 155. * k).min(canvas.origin[1] + canvas.size[1]) as usize;
    scratch.resize(right.checked_sub(left)?, 0);
    let (mut x0, mut x1, mut y0, mut y1) = (right, left, bottom, top);
    let mut count = 0;
    for row in (top..bottom).step_by((k * 3.).round().max(1.) as usize) {
        read(row, left, scratch);
        for (i, &p) in scratch.iter().enumerate() {
            if marker_color(p) {
                count += 1;
                x0 = x0.min(left + i);
                x1 = x1.max(left + i);
                y0 = y0.min(row);
                y1 = y1.max(row);
            }
        }
    }
    if count < 12 {
        return None;
    }
    let size = [(x1 - x0 + 1) as f64 / k, (y1 - y0 + 1) as f64 / k];
    if !(10. ..=370.).contains(&size[0]) || !(8. ..=44.).contains(&size[1]) {
        return None;
    }
    Some(Marker {
        middle: [(x0 + x1 + 1) as f64 / 2., (y0 + y1 + 1) as f64 / 2.],
        size,
        left: x0 as f64,
        right: (x1 + 1) as f64,
    })
}

#[derive(Clone, Copy)]
struct Offset {
    delta: Point,
    size: Point,
}

impl Offset {
    fn learn(canvas: Canvas, point: Point, mark: Marker) -> Option<Self> {
        let cy = canvas.position(DEFAULT_ORIGIN)[1];
        let k = canvas.short() / 1440.;
        let depth = 1. + PERSPECTIVE * (point[1] - cy) / canvas.short();
        let delta = [
            point[0] - mark.middle[0],
            (point[1] - mark.middle[1]) / depth,
        ];
        if delta[0].abs() > 11. * k || !(180. ..=278.).contains(&(delta[1] / k)) {
            return None;
        }
        Some(Self {
            delta,
            size: mark.size,
        })
    }
    fn project(self, canvas: Canvas, mark: Marker, reference: Point) -> Option<Point> {
        if (self.size[1] - mark.size[1]).abs() > 6. || mark.size[0] > self.size[0] + 6. {
            return None;
        }
        let cy = canvas.position(DEFAULT_ORIGIN)[1];
        let y = cy
            + (mark.middle[1] - cy + self.delta[1])
                / (1. - self.delta[1] * PERSPECTIVE / canvas.short());
        let x = if (self.size[0] - mark.size[0]).abs() <= 6. {
            mark.middle[0] + self.delta[0]
        } else if mark.size[0] >= self.size[0] * 0.4 {
            // Part of the name can be covered by the bush or an effect.
            // One intact edge still determines the original centre; choose
            // the reconstruction closest to the visible ring, or the last
            // tracked position when the ring itself is missing.
            let half = self.size[0] * (canvas.short() / 1440.) / 2.;
            let candidates = [
                mark.middle[0] + self.delta[0],
                mark.left + half + self.delta[0],
                mark.right - half + self.delta[0],
            ];
            *candidates
                .iter()
                .min_by(|a, b| {
                    (*a - reference[0])
                        .abs()
                        .total_cmp(&(*b - reference[0]).abs())
                })
                .unwrap()
        } else {
            return None;
        };
        let p = [x, y];
        canvas.normalize(p)?;
        Some(p)
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// A track belongs to one game surface and one canvas. Only a fitted ring
/// can start it. A calibrated marker can bridge occlusion on that surface.
#[derive(Default)]
pub struct Track {
    last: Option<(Point, Instant)>,
    pending: Option<Point>,
    marker: Option<Offset>,
    calibrated: Option<Instant>,
    wide: Option<Instant>,
    scratch: Vec<u32>,
}

impl Track {
    fn marker_point(
        &mut self,
        canvas: Canvas,
        previous: Point,
        nearby_ring: Option<Point>,
        read: &mut ReadRow<'_>,
    ) -> Option<Point> {
        let offset = self.marker?;
        let k = canvas.short() / 1440.;
        marker(canvas, previous, read, &mut self.scratch)
            .and_then(|mark| offset.project(canvas, mark, nearby_ring.unwrap_or(previous)))
            .filter(|&next| distance(previous, next) <= 36. * k)
    }

    fn recent(&self, now: Instant) -> Option<(Point, Instant)> {
        self.last
            .filter(|(_, t)| now.duration_since(*t) < Duration::from_millis(450))
    }

    pub fn position(&self, now: Instant) -> Option<Point> {
        self.recent(now).map(|(p, _)| p)
    }

    pub fn observe(
        &mut self,
        canvas: Canvas,
        now: Instant,
        mut read: impl FnMut(usize, usize, &mut [u32]),
    ) -> bool {
        let recent = self.recent(now);
        let last = recent.map(|(p, _)| p);
        if last.is_none() {
            self.marker = None;
            self.pending = None;
            self.calibrated = None;
        }
        let center = canvas.position(DEFAULT_ORIGIN);
        let k = canvas.short() / 1440.;
        // Allow measurement noise plus ordinary travel since the last
        // observation, capped so a long gap cannot authorize a teleport.
        let step = recent.map_or(0., |(_, at)| {
            (5. + 550. * now.duration_since(at).as_secs_f64()).min(32.) * k
        });
        let detected = scan_ring_mode(
            canvas,
            Some(last.unwrap_or(center)),
            &mut read,
            &mut self.scratch,
        );
        let mut found = detected.map(|(point, _)| point);
        // Check a dim or unusually displaced rim against the name. A
        // clipped or bobbing name must not steer a well-tracked ring.
        let check_after = if matches!(detected, Some((_, true))) {
            6.
        } else {
            12.
        };
        let mut from_marker = false;
        let mut corroborated = false;
        if let Some(old) = last
            && found.is_none_or(|p| distance(old, p) > step.min(check_after * k))
            && let Some(predicted) = self.marker_point(
                canvas,
                old,
                found.filter(|&p| distance(p, old) <= step),
                &mut read,
            )
        {
            if found.is_some_and(|p| distance(p, predicted) <= 6. * k) {
                corroborated = true;
            } else {
                found = Some(predicted);
                from_marker = true;
            }
        }
        if found.is_none()
            && let Some(candidate) = self.pending
        {
            found = scan_ring(canvas, Some(candidate), &mut read, &mut self.scratch);
        }
        if found.is_none()
            && self
                .wide
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(45))
        {
            self.wide = Some(now);
            found = scan_ring(canvas, None, &mut read, &mut self.scratch);
        }
        let Some(mut point) = found else {
            self.pending = None;
            return false;
        };

        // A 20 px change over several frames can be normal motion, but
        // the same step in 8 ms needs a second observation. Never delay
        // ordinary motion or smooth the pointer itself.
        if let Some(old) = last
            && !corroborated
            && distance(old, point) > step
            && self.pending.is_none_or(|p| distance(p, point) > 18. * k)
        {
            self.pending = Some(point);
            return false;
        }
        self.pending = None;
        // A successful local track arms immediate full-frame reacquisition
        // on the first miss, including the first frame after a respawn.
        self.wide = None;
        if !from_marker
            && self
                .calibrated
                .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(500))
        {
            // Do not learn a clipped name as the new full width. Otherwise
            // the next unobstructed marker will fail the size check.
            if let Some(offset) = marker(canvas, point, &mut read, &mut self.scratch)
                .and_then(|m| Offset::learn(canvas, point, m))
                && self.marker.is_none_or(|old| offset.size[0] >= old.size[0])
            {
                self.marker = Some(offset);
            }
            if self.marker.is_some() {
                self.calibrated = Some(now);
            }
        }
        for axis in 0..2 {
            if (point[axis] - center[axis]).abs() < canvas.short() * 0.0015 {
                point[axis] = center[axis];
            } else if let Some(old) = last
                && (point[axis] - old[axis]).abs() < 1.15 * k
            {
                point[axis] = old[axis];
            }
        }
        self.last = Some((point.map(f64::round), now));
        true
    }
}
