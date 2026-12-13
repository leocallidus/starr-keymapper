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

/// None follows the output, including fractional rates and monitor changes.
pub const LIMITS: &[u16] = &[
    24, 30, 45, 50, 60, 72, 75, 90, 100, 120, 144, 165, 180, 200, 240, 360,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "u16")]
pub struct Limit(u16);

impl TryFrom<u16> for Limit {
    type Error = &'static str;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        LIMITS
            .contains(&value)
            .then_some(Self(value))
            .ok_or("Unsupported FPS limit")
    }
}

impl Limit {
    pub fn millihz(self) -> u32 {
        u32::from(self.0) * 1000
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    #[default]
    Both,
    App,
    Display,
    Number,
}

impl Format {
    pub fn label(self, submitted: Option<usize>, presented: usize) -> String {
        match (self, submitted) {
            (Self::Both, Some(app)) => format!("{app} / {presented}"),
            (Self::Both, None) => format!("FPS: {presented}"),
            (Self::App, Some(app)) => format!("{app} FPS"),
            (Self::Display, _) => format!("{presented} FPS"),
            (Self::Number, Some(app)) => app.to_string(),
            (Self::App, None) => "— FPS".into(),
            (Self::Number, None) => "—".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub limit: Option<Limit>,
    pub format: Format,
    pub corner: Corner,
    pub color: [u8; 3],
    pub transparent: bool,
    pub font: Font,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            limit: None,
            format: Format::default(),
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
    fn old_files_follow_the_display_and_new_settings_round_trip() {
        let old: Settings = serde_json::from_str(r#"{"enabled":false,"font":"mono"}"#).unwrap();
        assert_eq!(old.limit, None);
        assert_eq!(old.format, Format::Both);
        for &fps in LIMITS {
            let config = Settings {
                limit: Some(Limit::try_from(fps).unwrap()),
                format: Format::App,
                ..old
            };
            let json = serde_json::to_value(config).unwrap();
            assert_eq!(json["limit"], fps);
            let restored: Settings = serde_json::from_value(json).unwrap();
            assert_eq!(restored, config);
            assert_eq!(restored.limit.unwrap().millihz(), u32::from(fps) * 1000);
        }
        for json in [
            r#"{"limit":0}"#,
            r#"{"limit":999}"#,
            r#"{"format":"other"}"#,
        ] {
            assert!(serde_json::from_str::<Settings>(json).is_err());
        }
    }

    #[test]
    fn counter_uses_measurements_and_distinguishes_unavailable_samples() {
        assert_eq!(Format::Both.label(Some(118), 60), "118 / 60");
        assert_eq!(Format::App.label(Some(118), 60), "118 FPS");
        assert_eq!(Format::Number.label(Some(118), 60), "118");
        assert_eq!(Format::Display.label(Some(118), 60), "60 FPS");
        assert_eq!(Format::Both.label(None, 60), "FPS: 60");
        assert_eq!(Format::App.label(None, 60), "— FPS");
        assert_eq!(Format::App.label(Some(0), 60), "0 FPS");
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
