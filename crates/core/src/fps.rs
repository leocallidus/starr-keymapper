use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const SECOND_NS: u64 = 1_000_000_000;
const FRAME_LIMIT: usize = 1024;

/// A count of distinct presentations in the last second of the compositor's
/// monotonic clock. Repeated feedback for a display cycle counts once.
#[derive(Default)]
pub struct FrameRate {
    frames: VecDeque<u64>,
    last: Option<u64>,
}

impl FrameRate {
    pub fn record(&mut self, presented_ns: u64) {
        if self.last.is_some_and(|last| presented_ns <= last) {
            return;
        }
        self.last = Some(presented_ns);
        self.sample(presented_ns);
        if self.frames.len() == FRAME_LIMIT {
            self.frames.pop_front();
        }
        self.frames.push_back(presented_ns);
    }

    pub fn sample(&mut self, now_ns: u64) -> usize {
        while self
            .frames
            .front()
            .is_some_and(|&presented| now_ns.saturating_sub(presented) >= SECOND_NS)
        {
            self.frames.pop_front();
        }
        self.frames.len()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    #[default]
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub fn offset(self, window: [u32; 2], badge: bool, size: [u32; 2]) -> [i32; 2] {
        let [w, h] = window;
        let [width, height] = size;
        let left = 12.min(w.saturating_sub(width));
        let top = if badge { 54 } else { 12 }.min(h.saturating_sub(height));
        let right = w.saturating_sub(width + 12);
        let bottom = h.saturating_sub(height + 12);
        match self {
            Self::TopLeft => [left, top],
            Self::TopRight => [right, 12.min(h.saturating_sub(height))],
            Self::BottomLeft => [left, bottom],
            Self::BottomRight => [right, bottom],
        }
        .map(|n| n as i32)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Font {
    #[default]
    Sans,
    Bold,
    Mono,
    Serif,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub corner: Corner,
    pub color: [u8; 3],
    pub transparent: bool,
    pub font: Font,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            corner: Corner::default(),
            color: [0; 3],
            transparent: false,
            font: Font::default(),
        }
    }
}

impl Settings {
    pub fn dark_text(self) -> bool {
        let [r, g, b] = self.color.map(|channel| {
            let srgb = f64::from(channel) / 255.0;
            if srgb <= 0.04045 {
                srgb / 12.92
            } else {
                ((srgb + 0.055) / 1.055).powf(2.4)
            }
        });
        // At this luminance pure black and pure white have equal contrast.
        r * 0.2126 + g * 0.7152 + b * 0.0722 > 0.179
    }
}

pub fn parse_color(value: &str) -> Option<[u8; 3]> {
    let value = value.strip_prefix('#').unwrap_or(value);
    if value.len() != 6 || !value.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(value, 16).ok()?.to_be_bytes();
    Some([rgb[1], rgb[2], rgb[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_exclude_duplicate_and_old_presentations_and_reach_zero() {
        let mut rate = FrameRate::default();
        for i in 0..60 {
            let time = (i + 1) * (SECOND_NS / 60);
            rate.record(time);
            rate.record(time);
            rate.record(time - 1);
        }
        assert_eq!(rate.sample(SECOND_NS), 60);
        assert_eq!(rate.sample(SECOND_NS + SECOND_NS / 2), 30);
        assert_eq!(rate.sample(2 * SECOND_NS), 0);
        rate.record(SECOND_NS);
        assert_eq!(rate.sample(2 * SECOND_NS), 0);
    }

    #[test]
    fn default_style_corners_and_colors() {
        let defaults: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(defaults, Settings::default());
        assert!(defaults.enabled && !defaults.transparent);
        let size = [96, 28];
        let window = [1280, 720];
        assert_eq!(defaults.corner.offset(window, true, size), [12, 680]);
        assert_eq!(Corner::BottomRight.offset(window, false, size), [1172, 680]);
        assert_eq!(Corner::TopRight.offset(window, true, size), [1172, 12]);
        assert_eq!(Corner::TopLeft.offset(window, true, size), [12, 54]);
        assert_eq!(Corner::TopLeft.offset(window, false, size), [12, 12]);
        assert_eq!(parse_color("#1a8C4e"), Some([26, 140, 78]));
        assert_eq!(parse_color("FFaa00"), Some([255, 170, 0]));
        assert_eq!(parse_color("#AА0000"), None);
        assert_eq!(parse_color("#ABC"), None);
        assert!(!defaults.dark_text());
        assert!(
            Settings {
                color: [128; 3],
                ..defaults
            }
            .dark_text()
        );
    }
}
