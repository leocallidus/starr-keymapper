//! Starr uses a shared preference, independent of the current keyboard layout.
//! The rendering and input paths never read files or consult the environment.
use serde::{Deserialize, Serialize};
use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Preference {
    #[default]
    Auto,
    En,
    Ru,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Russian,
}

static OVERRIDE: AtomicU8 = AtomicU8::new(0);
static SYSTEM: OnceLock<Language> = OnceLock::new();

pub fn detect(mut lookup: impl FnMut(&str) -> Option<String>) -> Language {
    for key in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let Some(value) = lookup(key) else { continue };
        for tag in value.split(':') {
            let code = tag.trim().split(['-', '_', '.', '@']).next().unwrap_or("");
            if code.eq_ignore_ascii_case("ru") {
                return Language::Russian;
            }
            if code.eq_ignore_ascii_case("en") {
                return Language::English;
            }
            // LANGUAGE is a preference list. A neutral UTF-8 environment
            // often comes from the launcher, with the desktop locale in LANG.
            if key != "LANGUAGE" && !code.is_empty() && !tag.eq_ignore_ascii_case("C.UTF-8") {
                return Language::English;
            }
        }
    }
    Language::English
}

impl Preference {
    pub fn load() -> Self {
        crate::control::profile_path()
            .ok()
            .and_then(|path| std::fs::read(path.with_file_name("language.json")).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(self) -> Result<(), String> {
        let path = crate::control::profile_path()
            .map_err(|e| e.to_string())?
            .with_file_name("language.json");
        let bytes = serde_json::to_vec(&self).map_err(|e| e.to_string())?;
        crate::profiles::write_atomic(&path, &bytes)
    }

    pub fn apply(self) {
        OVERRIDE.store(
            match self {
                Self::Auto => 0,
                Self::Ru => 1,
                Self::En => 2,
            },
            Ordering::Relaxed,
        );
    }
}

pub fn current() -> Language {
    match OVERRIDE.load(Ordering::Relaxed) {
        1 => Language::Russian,
        2 => Language::English,
        _ => *SYSTEM.get_or_init(|| detect(|key| std::env::var(key).ok())),
    }
}

pub fn code() -> &'static str {
    match current() {
        Language::English => "en",
        Language::Russian => "ru",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    pub ru: &'static str,
    pub en: &'static str,
}

impl Text {
    pub const fn new(ru: &'static str, en: &'static str) -> Self {
        Self { ru, en }
    }
    pub fn get(self) -> &'static str {
        match current() {
            Language::English => self.en,
            Language::Russian => self.ru,
        }
    }
}

// Both format strings are checked by the compiler, including captured names.
#[macro_export]
macro_rules! localized {
    ($ru:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $crate::i18n::current() {
            $crate::i18n::Language::Russian => format!($ru $(, $arg)*),
            $crate::i18n::Language::English => format!($en $(, $arg)*),
        }
    };
}
