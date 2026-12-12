use serde_json::Value;
use starr_core::GAME_PACKAGE;
use starr_core::msg;
use std::{
    io::{self, Read},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    Missing,
    Stopped,
    Catalog,
    Absent,
    Available,
    Error,
    Incompatible,
}

impl Presence {
    pub fn text(self) -> &'static str {
        match self {
            Self::Missing => msg::NOT_INSTALLED.get(),
            Self::Stopped => msg::STOPPED.get(),
            Self::Catalog => msg::CATALOG_PENDING.get(),
            Self::Absent => msg::GAME_MISSING.get(),
            Self::Available => msg::GAME_AVAILABLE.get(),
            Self::Error => msg::CONNECTION_FAILED.get(),
            Self::Incompatible => msg::BAD_RUNTIME.get(),
        }
    }
}

enum CliError {
    Missing,
    Io,
    Timeout,
    Format,
    Rejected,
}

fn cli(args: &[&str], timeout: Duration) -> Result<Value, CliError> {
    let mut child = Command::new("droidloomctl")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                CliError::Missing
            } else {
                CliError::Io
            }
        })?;
    let stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout
            .take(1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes)
    });
    let started = Instant::now();
    let exit = loop {
        if let Some(exit) = child.try_wait().map_err(|_| CliError::Io)? {
            break exit;
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CliError::Timeout);
        }
        thread::sleep(Duration::from_millis(25));
    };
    let bytes = reader
        .join()
        .map_err(|_| CliError::Io)?
        .map_err(|_| CliError::Io)?;
    if bytes.len() > 1024 * 1024 {
        return Err(CliError::Format);
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| {
        if exit.success() {
            CliError::Format
        } else {
            CliError::Rejected
        }
    })?;
    if !exit.success() && value["ok"].as_bool() != Some(false) {
        return Err(CliError::Rejected);
    }
    if value["ok"].as_bool().is_none() || value["state"].as_str().is_none() {
        return Err(CliError::Format);
    }
    Ok(value)
}

#[derive(Clone, Debug)]
pub struct Application {
    pub name: String,
    pub package: String,
}

fn applications(catalog: &Value) -> Vec<Application> {
    let mut apps = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for row in catalog["applications"].as_array().into_iter().flatten() {
        let Some(package) = row["package"]
            .as_str()
            .filter(|id| starr_core::apps::valid_package(id))
        else {
            continue;
        };
        if !seen.insert(package) {
            continue;
        }
        let name = row["name"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
            .unwrap_or(package);
        apps.push(Application {
            name: name.into(),
            package: package.into(),
        });
    }
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps
}

pub fn detect() -> (Presence, Vec<Application>) {
    let timeout = Duration::from_secs(8);
    let status = match cli(&["--json", "status"], timeout) {
        Ok(status) => status,
        Err(CliError::Missing) => return (Presence::Missing, vec![]),
        Err(CliError::Format) => return (Presence::Incompatible, vec![]),
        Err(_) => return (Presence::Error, vec![]),
    };
    match status["state"].as_str() {
        Some("stopped" | "inactive" | "configured") => return (Presence::Stopped, vec![]),
        Some("starting" | "booting") => return (Presence::Catalog, vec![]),
        Some("running") if status["ok"] == true => {}
        _ => return (Presence::Error, vec![]),
    }
    let catalog = match cli(&["applications", "--json"], timeout) {
        Ok(catalog) if catalog["ok"] == true && catalog["state"] == "running" => catalog,
        Err(CliError::Format) => return (Presence::Incompatible, vec![]),
        _ => return (Presence::Catalog, vec![]),
    };
    let apps = applications(&catalog);
    let presence = if apps.iter().any(|a| a.package == GAME_PACKAGE) {
        Presence::Available
    } else if apps.is_empty() {
        Presence::Catalog
    } else {
        Presence::Absent
    };
    (presence, apps)
}

pub fn uses_stock_presenter() -> bool {
    let checker = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent()?
                .parent()
                .map(|usr| usr.join("lib/starr-keymapper/check-droidloom"))
        })
        .filter(|path| path.is_file())
        .unwrap_or_else(|| "/usr/lib/starr-keymapper/check-droidloom".into());
    Command::new(checker)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.code() == Some(1))
}

pub fn open_app(package: &str) -> Result<(), &'static str> {
    match cli(&["launch", package, "--json"], Duration::from_secs(145)) {
        Ok(value) if value["ok"] == true => Ok(()),
        _ if package != GAME_PACKAGE => Err(msg::APP_LAUNCH_ERROR.get()),
        Err(CliError::Timeout) => Err(msg::LAUNCH_TIMEOUT.get()),
        Err(CliError::Missing) => Err(msg::NOT_INSTALLED.get()),
        Err(CliError::Format) => Err(msg::BAD_RUNTIME.get()),
        _ => Err(msg::LAUNCH_FAILED.get()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_row_per_valid_package_including_multiple_launchers() {
        let rows = applications(&serde_json::json!({"applications":[
            {"package":"org.example.demo","name":"Демо"},
            {"package":"org.example.demo","name":"Other window"},
            {"package":"com.android.settings", "name":"Settings"},
            {"package":"../x"}, {"name":"Missing"}, {"package":"app.plain"}
        ]}));
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().any(|a| a.name == "Демо"));
        assert!(rows.iter().any(|a| a.name == "app.plain"));
    }
}
