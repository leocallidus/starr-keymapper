//! Shared by the service launcher, Settings and AppImage. Inspect files offline
//! before starting a presenter. Running a second presenter can take over sockets.
use starr_core::supports_input_abi;
use std::{fs, path::Path, process::Command};

const PRESENTER: &str = "usr/bin/droidloom-wayland";
const COMPOSER: &str =
    "usr/lib/droidloom/runtime/bin/android.hardware.graphics.composer3-service.droidloom";
const INPUT_FLINGER: &str = "usr/lib/droidloom/runtime/lib64/libinputflinger.so";

// Query both packages in a single transaction with the same package manager.
// Include the package release (and distro suffix), not just the upstream version.
fn installed_pair(root: &Path) -> Result<String, String> {
    let queries: &[(&str, &[&str])] = &[
        ("pacman", &["-Q"]),
        (
            "dpkg-query",
            &["-W", "-f=${Package} ${db:Status-Status} ${Version}\\n"],
        ),
        ("rpm", &["-q", "--qf", "%{NAME} %{VERSION}-%{RELEASE}\\n"]),
    ];
    for &(manager, flags) in queries {
        let Ok(result) = Command::new(root.join("usr/bin").join(manager))
            .args(flags)
            .args(["droidloom-runtime", "droidloom-image"])
            .output()
        else {
            continue;
        };
        if !result.status.success() {
            continue;
        }
        let output = String::from_utf8(result.stdout).map_err(|_| "invalid package metadata")?;
        return parse_pair(&output, manager == "dpkg-query");
    }
    Err("droidloom-runtime and droidloom-image must both be installed".into())
}

fn parse_pair(output: &str, debian: bool) -> Result<String, String> {
    let mut runtime = None;
    let mut image = None;
    for line in output.lines() {
        let mut fields = line.split_ascii_whitespace();
        let package = match fields.next() {
            Some("droidloom-runtime") if runtime.is_none() => &mut runtime,
            Some("droidloom-image") if image.is_none() => &mut image,
            _ => return Err("ambiguous package metadata".into()),
        };
        if debian && fields.next() != Some("installed") {
            return Err("incomplete Debian installation".into());
        }
        *package = fields.next();
        if package.is_none() || fields.next().is_some() {
            return Err("invalid package metadata".into());
        }
    }
    let (Some(runtime), Some(image)) = (runtime, image) else {
        return Err("missing DroidLoom package".into());
    };
    if runtime != image {
        return Err(format!("runtime {runtime} does not match image {image}"));
    }
    if !supported_version(runtime) {
        return Err(format!(
            "expected DroidLoom 0.1.0-63 or later, found {runtime}"
        ));
    }
    Ok(runtime.into())
}

// 0.1.0-63 is the first supported pair. Only that upstream version needs a
// release floor. For example, 0.2.0-1 starts its own release counter at 1.
fn supported_version(version: &str) -> bool {
    let version = version.split_once(':').map_or(version, |(_, v)| v);
    let (upstream, release) = version.split_once('-').unwrap_or((version, ""));
    let mut parts = upstream.split('.').map(|s| s.parse::<u32>().ok());
    let (Some(Some(major)), Some(Some(minor)), Some(Some(patch)), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    match (major, minor, patch).cmp(&(0, 1, 0)) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Equal => release
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|n| n.parse::<u32>().ok())
            .is_some_and(|n| n >= 63),
    }
}

// DroidLoom embeds DROIDLOOM_<name>_ABI=<decimal>; in ELF files for its own
// bundle verifier. Some markers use zero padding. Repeated copies must agree.
fn read_abi(path: &Path, bytes: &[u8], name: &str) -> Result<u16, String> {
    let marker = format!("DROIDLOOM_{name}_ABI=");
    let mut found = None;
    for start in memchr::memmem::find_iter(bytes, marker.as_bytes()) {
        let tail = &bytes[start + marker.len()..];
        let value = tail
            .iter()
            .take(6)
            .position(|&b| b == b';')
            .and_then(|end| std::str::from_utf8(&tail[..end]).ok())
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| format!("{}: malformed {name} ABI", path.display()))?;
        if found
            .replace(value)
            .is_some_and(|previous| previous != value)
        {
            return Err(format!(
                "{}: conflicting {name} ABI markers",
                path.display()
            ));
        }
    }
    found.ok_or_else(|| format!("{}: missing {name} ABI", path.display()))
}

fn check_elf(path: &Path, required: &[(&str, u16)]) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() < 64
        || !bytes.starts_with(b"\x7fELF\x02\x01")
        || bytes[18..20] != 62u16.to_le_bytes()
    {
        return Err(format!("{}: expected x86_64 ELF", path.display()));
    }
    for &(name, expected) in required {
        let value = read_abi(path, &bytes, name)?;
        if value != expected {
            return Err(format!(
                "{}: expected {name} ABI {expected}, found {value}",
                path.display()
            ));
        }
    }
    Ok(bytes)
}

fn check(root: &Path) -> Result<(String, u16), String> {
    let version = installed_pair(root)?;
    check_elf(
        &root.join(PRESENTER),
        &[
            ("DIRECT_INPUT", 1),
            ("HOST_CHANNELS", 1),
            ("CLIPBOARD", 1),
            ("NOTIFICATIONS", 3),
        ],
    )?;
    let composer = root.join(COMPOSER);
    let bytes = check_elf(
        &composer,
        &[
            ("DIRECT_INPUT", 1),
            ("NATIVE_INPUT", 2),
            ("TASK_BACKEND", 5),
        ],
    )?;
    let abi = read_abi(&composer, &bytes, "INPUT")?;
    if !supports_input_abi(abi) {
        return Err(format!(
            "{}: unsupported INPUT ABI {abi}",
            composer.display()
        ));
    }
    check_elf(
        &root.join(INPUT_FLINGER),
        &[
            ("INPUT", abi),
            ("NATIVE_INPUT", 2),
            ("TASK_BACKEND", 5),
            ("WINDOW_POLICY", 1),
        ],
    )?;
    Ok((version, abi))
}

fn main() {
    match check(Path::new("/")) {
        Ok((version, abi)) => {
            if std::env::args_os()
                .nth(1)
                .is_some_and(|arg| arg == "--with-abi")
            {
                println!("{version} {abi}");
            } else {
                println!("{version}");
            }
        }
        Err(reason) => {
            eprintln!("Starr · {reason}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn version_floor_is_numeric_and_not_a_whitelist() {
        for version in [
            "0.1.0-63",
            "0.1.0-64",
            "0.1.0-65",
            "0.1.0-66",
            "0.1.0-100",
            "0.1.0-67.fc44",
            "1:0.1.0-63+deb13u1",
            "0.1.1-1",
            "1.0.0-1",
        ] {
            assert!(supported_version(version), "{version}");
        }
        for version in [
            "",
            "0.0.9-123",
            "0.1.0",
            "0.1.0-9",
            "0.1.0-62.1",
            "0.1.0-abc",
            "x.y.z-66",
        ] {
            assert!(!supported_version(version), "{version}");
        }
    }

    #[test]
    fn only_a_complete_matching_pair_can_start() {
        assert!(
            parse_pair(
                "droidloom-runtime 0.1.0-66\ndroidloom-image 0.1.0-65",
                false
            )
            .is_err()
        );
        assert!(parse_pair("droidloom-runtime 0.1.0-66", false).is_err());
        assert!(
            parse_pair(
                "droidloom-runtime installed 0.1.0-66\ndroidloom-image config-files 0.1.0-66",
                true
            )
            .is_err()
        );
        assert!(
            parse_pair(
                "droidloom-image 0.1.0-66\ndroidloom-runtime 0.1.0-66\ndroidloom-image 0.1.0-66",
                false
            )
            .is_err()
        );
    }

    fn component(root: &Path, file: &str, markers: &[u8]) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut bytes = vec![0; 64];
        bytes[..6].copy_from_slice(b"\x7fELF\x02\x01");
        bytes[18] = 62;
        bytes.extend_from_slice(markers);
        fs::write(path, bytes).unwrap();
    }

    fn fixture(root: &Path, manager: &str, version: &str, composer: u16, flinger: u16) {
        component(root, PRESENTER, b"DROIDLOOM_DIRECT_INPUT_ABI=1;DROIDLOOM_HOST_CHANNELS_ABI=1;DROIDLOOM_CLIPBOARD_ABI=1;DROIDLOOM_NOTIFICATIONS_ABI=3;");
        component(root, COMPOSER, format!("DROIDLOOM_INPUT_ABI={composer:05};DROIDLOOM_DIRECT_INPUT_ABI=1;DROIDLOOM_NATIVE_INPUT_ABI=2;DROIDLOOM_TASK_BACKEND_ABI=5;").as_bytes());
        component(root, INPUT_FLINGER, format!("DROIDLOOM_INPUT_ABI={flinger};DROIDLOOM_NATIVE_INPUT_ABI=2;DROIDLOOM_TASK_BACKEND_ABI=5;DROIDLOOM_WINDOW_POLICY_ABI=1;").as_bytes());
        let path = root.join("usr/bin").join(manager);
        let state = if manager == "dpkg-query" {
            "installed "
        } else {
            ""
        };
        fs::write(&path, format!("#!/bin/sh\necho 'droidloom-image {state}{version}'\necho 'droidloom-runtime {state}{version}'\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn same_contract_works_across_package_managers_and_future_releases() {
        for (manager, version, abi) in [
            ("pacman", "0.1.0-63", 9),
            ("pacman", "0.1.0-69", 10),
            ("dpkg-query", "0.1.0-102+deb13u1", 10),
            ("rpm", "0.2.0-1.fc44", 9),
        ] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), manager, version, abi, abi);
            assert_eq!(check(root.path()).unwrap(), (version.to_owned(), abi));
        }
    }

    #[test]
    fn matching_packages_cannot_hide_mixed_or_unknown_input_protocols() {
        for (composer, flinger) in [(9, 10), (10, 9), (8, 8), (11, 11)] {
            let root = tempfile::tempdir().unwrap();
            fixture(root.path(), "pacman", "0.1.0-69", composer, flinger);
            let error = check(root.path()).unwrap_err();
            assert!(error.contains("INPUT ABI"), "{error}");
        }
    }

    #[test]
    fn missing_corrupt_and_wrong_architecture_fail_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fixture(root, "pacman", "0.1.0-66", 9, 9);
        for name in [PRESENTER, COMPOSER, INPUT_FLINGER] {
            let path = root.join(name);
            let mut original = fs::read(&path).unwrap();
            fs::remove_file(&path).unwrap();
            assert!(check(root).is_err());
            fs::write(&path, &original[..63]).unwrap();
            assert!(check(root).is_err());
            original[18] = 183;
            fs::write(&path, &original).unwrap();
            assert!(check(root).is_err());
            original[18] = 62;
            fs::write(&path, original).unwrap();
        }
    }

    #[test]
    fn a_conflicting_marker_cannot_hide_behind_a_matching_one() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(INPUT_FLINGER);
        let expected = &[("INPUT", 9)];
        for bad in [
            "",
            "DROIDLOOM_INPUT_ABI=10;",
            "DROIDLOOM_INPUT_ABI=9",
            "DROIDLOOM_INPUT_ABI=9;DROIDLOOM_INPUT_ABI=10;",
            "DROIDLOOM_INPUT_ABI=oops;",
        ] {
            component(tmp.path(), INPUT_FLINGER, bad.as_bytes());
            assert!(check_elf(&path, expected).is_err(), "{bad}");
        }
        component(
            tmp.path(),
            INPUT_FLINGER,
            b"DROIDLOOM_INPUT_ABI=00009;DROIDLOOM_INPUT_ABI=9;",
        );
        check_elf(&path, expected).unwrap();
    }
}
