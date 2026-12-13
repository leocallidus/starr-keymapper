//! Map a point on the projected playfield to a virtual joystick displacement.
use crate::geometry::{Canvas, Point};

// Measurements at 2560×1440 in Training Grounds. The horizontal guide runs
// through the foot ring. A 1:1 drag projects to a line with slope 1.083 at
// the centre. Vertical guides converge as the player moves to either side.
pub const DEFAULT_ORIGIN: Point = [0.5, 752.0 / 1440.0];
pub const PERSPECTIVE: f64 = 0.19;
const VERTICAL_GAIN: f64 = 1.083;

/// A fullscreen pointer can stop on the last row without ever leaving the
/// surface. Include a small margin for fractional scaling and samples that
/// jump past the bottom of a cropped canvas. Side exits remain reversible.
pub fn cancel_edge(canvas: Canvas, [x, y]: Point) -> bool {
    let [left, top] = canvas.origin;
    let [width, height] = canvas.size;
    let margin = (canvas.short() * 0.01).clamp(4., 20.).min(height * 0.05);
    (left..left + width).contains(&x) && y.is_finite() && y >= top + height - margin
}

/// Linear controls in other applications have no visible player ring.
pub fn neutral(canvas: Canvas, origin: Point, cursor: Point) -> bool {
    let dx = (cursor[0] - origin[0]) / 0.015;
    let dy = (cursor[1] - origin[1]) / 0.008;
    dx.hypot(dy) <= canvas.short()
}

pub(crate) fn over_player(canvas: Canvas, origin: Point, cursor: Point) -> bool {
    crate::ring::distance_in_radii(canvas, origin, cursor) <= 1.
}

/// A held button needs a clear exit after cancellation. Leave about 23 px
/// vertically at 1440p for overshoot without penalizing a fresh close aim.
pub(crate) fn can_resume(canvas: Canvas, origin: Point, cursor: Point) -> bool {
    crate::ring::distance_in_radii(canvas, origin, cursor) > 1.35
}

pub fn linear(
    canvas: Canvas,
    origin: Point,
    cursor: Point,
    radius: f64,
    sensitivity: f64,
) -> Option<Point> {
    if neutral(canvas, origin, cursor) {
        return None;
    }
    let dx = cursor[0] - origin[0];
    let dy = cursor[1] - origin[1];
    let scale = (canvas.short() * radius / dx.hypot(dy)).min(sensitivity);
    Some([dx * scale, dy * scale])
}

pub fn displacement(
    canvas: Canvas,
    origin: Point,
    cursor: Point,
    radius: f64,
    sensitivity: f64,
) -> Option<Point> {
    project(
        canvas,
        origin,
        cursor,
        radius,
        sensitivity,
        canvas.short() * (21.0 / 1440.0),
        6.85,
    )
}

// Laptop training-ground calibration. At 1080p a 61, 108 or 163 pixel
// drag moves the throw by 130, 309 or 527 px, with a 28 px inner stop.
// Sensitivity 2.0 places the cursor at the centre of the landing marker.
pub(crate) fn full_hd(
    canvas: Canvas,
    origin: Point,
    cursor: Point,
    radius: f64,
    sensitivity: f64,
) -> Option<Point> {
    project(
        canvas,
        origin,
        cursor,
        radius,
        sensitivity,
        28.0,
        2.0 * 3.91,
    )
}

fn project(
    canvas: Canvas,
    origin: Point,
    cursor: Point,
    radius: f64,
    sensitivity: f64,
    inner: f64,
    pixels_per_step: f64,
) -> Option<Point> {
    let short = canvas.short();
    let dx = cursor[0] - origin[0];
    let dy = cursor[1] - origin[1];
    if over_player(canvas, origin, cursor) {
        return None;
    }

    // Invert the local projection before normalizing the projected vector.
    let [cx, cy] = canvas.position(DEFAULT_ORIGIN);
    let depth = PERSPECTIVE / short;
    let y = dy / (VERTICAL_GAIN * (1.0 + depth * (origin[1] - cy)));
    let x = dx - VERTICAL_GAIN * depth * (origin[0] - cx) * y;
    // The projected scale also changes with the target's vertical position.
    let length = x.hypot(y);
    let reach = length / (1.0 + depth * (cursor[1] - cy));
    let travel = inner + reach * sensitivity / pixels_per_step;
    let limit = short * radius;
    let r = travel.max(short * 0.021).min(limit);
    Some(pixel_drag([x / length, y / length], r, limit))
}

// A gadget may be closer to an edge than its full travel. Limit the
// displacement along the ray, never the two axes independently. This keeps
// the angle and leaves the other directions available at their full range.
pub(crate) fn stick_endpoint(canvas: Canvas, center: Point, delta: Point) -> Point {
    let mut scale: f64 = 1.;
    for axis in 0..2 {
        let start = canvas.origin[axis];
        let end = start + canvas.size[axis];
        let p = center[axis] + delta[axis];
        if p < start {
            scale = scale.min((start - center[axis]) / delta[axis]);
        } else if p >= end {
            // The right and bottom bounds are exclusive in Android.
            scale = scale.min((end - 1. - center[axis]).max(0.) / delta[axis]);
        }
    }
    std::array::from_fn(|i| center[i] + delta[i] * scale)
}

// The game takes the difference of two integer touch positions. Preserve
// the fractional part of DOWN, then pick the nearest whole-pixel drag,
// favouring small angular error without exceeding the calibrated radius.
fn pixel_drag([ux, uy]: Point, r: f64, limit: f64) -> Point {
    let (x, y) = (ux * r, uy * r);
    let mut best = [x, y];
    let mut score = f64::INFINITY;
    for i in -1..=1 {
        for j in -1..=1 {
            let a = x.round() + f64::from(i);
            let b = y.round() + f64::from(j);
            if a * a + b * b > limit * limit || (a == 0.0 && b == 0.0) {
                continue;
            }
            let error = (a - x).powi(2) + (b - y).powi(2) + 2.0 * (a * uy - b * ux).powi(2);
            if error < score {
                score = error;
                best = [a, b];
            }
        }
    }
    best
}

/// Only continuous pointer motion can be replaced. Discrete transitions
/// (press, release, cancellation, route loss) bypass this queue entirely.
#[derive(Default)]
pub struct Motion {
    pending: Option<Point>,
    due: u64,
    last: Option<(Point, u64)>,
    crossing: bool,
}

impl Motion {
    pub fn push(&mut self, p: Point, now: u64, crossing: bool) -> bool {
        let replaced = self.pending.replace(p).is_some();
        if crossing {
            // Give fast sweeps a chance to cross the centre in one gesture.
            // Further neutral samples must not postpone cancellation.
            if !self.crossing {
                self.due = now.saturating_add(9_000_000);
            }
        } else {
            self.due = self.last.map_or(now, |(old, sent)| {
                let vertical = (p[1] - old[1]).abs() > (p[0] - old[0]).abs();
                sent.saturating_add(if vertical { 1_000_000 } else { 2_500_000 })
            });
        }
        self.crossing = crossing;
        replaced
    }
    pub fn deadline(&self) -> Option<u64> {
        self.pending.map(|_| self.due)
    }
    pub fn take_due(&mut self, now: u64) -> Option<Point> {
        if now < self.due {
            return None;
        }
        let p = self.pending.take()?;
        self.last = Some((p, now));
        self.crossing = false;
        Some(p)
    }
}

#[cfg(test)]
mod fhd_tests {
    use super::*;
    #[test]
    fn full_hd_throws_cover_short_distances_and_full_reach() {
        let c = Canvas {
            origin: [0., 0.],
            size: [1920., 1080.],
        };
        let origin = [960., 564.];
        assert_eq!(full_hd(c, origin, origin, 0.18, 2.), None);
        for (cursor, expected) in [
            ([1090., 564.], [61., 0.]),
            ([1269., 564.], [107., 0.]),
            ([1487., 564.], [163., 0.]),
            ([960., 716.], [0., 63.]),
            ([960., 926.], [0., 108.]),
        ] {
            assert_eq!(full_hd(c, origin, cursor, 0.18, 2.), Some(expected));
        }
        assert_eq!(full_hd(c, origin, [1660., 564.], 0.1, 2.), Some([108., 0.]));
    }
}
