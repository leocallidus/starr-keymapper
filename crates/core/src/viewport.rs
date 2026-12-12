//! Editor preview coordinates. Profile geometry and Android input always use
//! the original task canvas.
use crate::geometry::{Canvas, Point};

const STEPS: [u16; 7] = [100, 125, 150, 200, 250, 300, 400];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Zoom {
    step: usize,
    /// Top-left position of the sampled rectangle in fractions of the task.
    origin: Point,
}

impl Zoom {
    pub fn percent(self) -> u16 {
        STEPS[self.step]
    }

    pub fn factor(self) -> f64 {
        f64::from(self.percent()) / 100.0
    }

    pub fn magnified(self) -> bool {
        self.step != 0
    }

    pub fn crop(self) -> Canvas {
        Canvas {
            origin: self.origin,
            size: [self.factor().recip(); 2],
        }
    }

    pub fn change(self, steps: i32, anchor: Point, logical: [u32; 2]) -> Self {
        let step = self
            .step
            .saturating_add_signed(steps as isize)
            .min(STEPS.len() - 1);
        let mut next = Self { step, ..self };
        for axis in 0..2 {
            let at = (anchor[axis] / f64::from(logical[axis].max(1))).clamp(0.0, 1.0);
            next.origin[axis] += at * (self.factor().recip() - next.factor().recip());
        }
        next.clamped()
    }

    pub fn pan(mut self, delta: Point, logical: [u32; 2]) -> Self {
        for axis in 0..2 {
            self.origin[axis] -= delta[axis] / (f64::from(logical[axis].max(1)) * self.factor());
        }
        self.clamped()
    }

    fn clamped(mut self) -> Self {
        let edge = 1.0 - self.factor().recip();
        self.origin = self.origin.map(|n| n.clamp(0.0, edge));
        self
    }

    pub fn task_point(self, preview: Point, logical: [u32; 2]) -> Point {
        std::array::from_fn(|axis| {
            self.origin[axis] * f64::from(logical[axis]) + preview[axis] / self.factor()
        })
    }

    pub fn preview_point(self, task: Point, logical: [u32; 2]) -> Point {
        std::array::from_fn(|axis| {
            (task[axis] - self.origin[axis] * f64::from(logical[axis])) * self.factor()
        })
    }

    pub fn preview_canvas(self, canvas: Canvas, logical: [u32; 2]) -> Canvas {
        Canvas {
            origin: self.preview_point(canvas.origin, logical),
            size: canvas.size.map(|edge| edge * self.factor()),
        }
    }

    /// The layer's destination in preview pixels and the part of its original
    /// source to show, expressed as fractions local to that layer.
    pub fn clip_layer(
        self,
        destination: [i32; 4],
        logical: [u32; 2],
    ) -> Option<([i32; 4], Canvas)> {
        let [x, y, w, h] = destination.map(f64::from);
        let from = self.preview_point([x, y], logical);
        let to = self.preview_point([x + w, y + h], logical);
        let start =
            std::array::from_fn::<_, 2, _>(|axis| from[axis].clamp(0.0, f64::from(logical[axis])));
        let end =
            std::array::from_fn::<_, 2, _>(|axis| to[axis].clamp(0.0, f64::from(logical[axis])));
        let size = std::array::from_fn::<_, 2, _>(|axis| {
            end[axis].round() as i32 - start[axis].round() as i32
        });
        if w <= 0.0 || h <= 0.0 || size.contains(&0) || size.iter().any(|side| *side < 0) {
            return None;
        }
        let source = Canvas {
            origin: std::array::from_fn(|axis| {
                (start[axis] - from[axis]) / (to[axis] - from[axis])
            }),
            size: std::array::from_fn(|axis| (end[axis] - start[axis]) / (to[axis] - from[axis])),
        };
        Some((
            [
                start[0].round() as i32,
                start[1].round() as i32,
                size[0],
                size[1],
            ],
            source,
        ))
    }
}
