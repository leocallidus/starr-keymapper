use serde::{Deserialize, Serialize};

pub type Point = [f64; 2];

/// Convert through the actual viewport dimensions, including buffer rounding
/// at a fractional Wayland scale. Both dimensions describe the same surface.
pub fn rescale_point(point: Point, from: [u32; 2], to: [u32; 2]) -> Point {
    std::array::from_fn(|axis| point[axis] * f64::from(to[axis]) / f64::from(from[axis].max(1)))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canvas {
    pub origin: Point,
    pub size: Point,
}

impl Canvas {
    pub fn valid(self) -> bool {
        self.origin.iter().all(|n| n.is_finite() && *n >= 0.0)
            && self.size.iter().all(|n| n.is_finite() && *n > 0.0)
    }

    pub fn normalize(self, p: Point) -> Option<Point> {
        let q = [
            (p[0] - self.origin[0]) / self.size[0],
            (p[1] - self.origin[1]) / self.size[1],
        ];
        in_unit(q).then_some(q)
    }

    pub fn position(self, p: Point) -> Point {
        [
            self.origin[0] + p[0] * self.size[0],
            self.origin[1] + p[1] * self.size[1],
        ]
    }

    pub fn short(self) -> f64 {
        self.size[0].min(self.size[1])
    }
}

pub fn in_unit(p: Point) -> bool {
    p.into_iter().all(|n| (0.0..1.0).contains(&n))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub display: [u32; 2],
    pub crop: Canvas,
}

impl Reference {
    pub fn canvas(self, display: [u32; 2]) -> Option<Canvas> {
        if !self.valid() || display[0] <= display[1] || display[1] == 0 {
            return None;
        }
        let [w, h] = display.map(f64::from);
        let old_aspect = f64::from(self.display[0]) / f64::from(self.display[1]);
        if (w / h / old_aspect - 1.0).abs() > 0.05 + 1e-12 {
            return None;
        }
        // An explicitly measured inner crop has no guaranteed resize semantics.
        if self.crop != FULL && display != self.display {
            return None;
        }
        Some(Canvas {
            origin: [w * self.crop.origin[0], h * self.crop.origin[1]],
            size: [w * self.crop.size[0], h * self.crop.size[1]],
        })
    }

    /// Other Android apps can rotate, resize and use portrait viewports.
    /// A manually measured crop still belongs to exactly one display size.
    pub fn app_canvas(self, display: [u32; 2]) -> Option<Canvas> {
        if display.contains(&0)
            || self.display.contains(&0)
            || !self.crop.valid()
            || self.crop != FULL && self.display != display
            || (0..2).any(|axis| self.crop.origin[axis] + self.crop.size[axis] > 1.)
        {
            return None;
        }
        Some(Canvas {
            origin: std::array::from_fn(|i| self.crop.origin[i] * f64::from(display[i])),
            size: std::array::from_fn(|i| self.crop.size[i] * f64::from(display[i])),
        })
    }

    pub fn valid(self) -> bool {
        self.display[0] > self.display[1]
            && self.display[1] > 0
            && self.crop.valid()
            && (0..2).all(|axis| self.crop.origin[axis] + self.crop.size[axis] <= 1.0)
            && self.crop.size[0] * f64::from(self.display[0])
                > self.crop.size[1] * f64::from(self.display[1])
    }
}

pub const FULL: Canvas = Canvas {
    origin: [0.0; 2],
    size: [1.0; 2],
};

pub fn gtk_to_evdev(code: u32) -> Option<u16> {
    u16::try_from(code.checked_sub(8)?).ok()
}

pub fn evdev_to_xkb(code: u16) -> u32 {
    u32::from(code) + 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_sizes_use_the_actual_buffer_ratio_in_both_directions() {
        let logical = [1275, 719];
        let display = [1594, 899];
        let point = [637.5, 359.5];
        let pixels = rescale_point(point, logical, display);
        assert_eq!(pixels, [797.0, 449.5]);
        assert_eq!(rescale_point(pixels, display, logical), point);
        assert_eq!(
            rescale_point(logical.map(f64::from), logical, display),
            display.map(f64::from)
        );
    }
}
