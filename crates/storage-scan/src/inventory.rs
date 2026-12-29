//! Read only standard application bundle metadata. Never execute bundle code.
use super::{dataless, excluded};
use std::{
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
};
use storage_core::{Application, Diagnosis};

fn field(path: &Path, key: &str) -> Option<String> {
    use std::os::unix::fs::OpenOptionsExt;
    // Darwin O_NOFOLLOW_ANY prevents following a replaced path component.
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(0x20000000 | 4)
        .open(path)
        .ok()?;
    let m = file.metadata().ok()?;
    if !m.is_file() || m.len() > 8 * 1024 * 1024 || dataless(&m) {
        return None;
    }
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-o", "-", "-"])
        .stdin(file)
        .output()
        .ok()?;
    let value = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success()
        && !value.is_empty()
        && value.len() < 512
        && !value.contains(['\n', '\r']))
    .then_some(value)
}

fn app(path: &Path, home: &Path) -> Application {
    let plist = path.join("Contents/Info.plist");
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let id = field(&plist, "CFBundleIdentifier")
        .filter(|s| {
            s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        })
        .unwrap_or_default();
    let version = field(&plist, "CFBundleShortVersionString")
        .or_else(|| field(&plist, "CFBundleVersion"))
        .unwrap_or_default();
    let path = path
        .strip_prefix(home)
        .map(|p| format!("~/{}", p.display()))
        .unwrap_or_else(|_| path.display().to_string());
    Application {
        name,
        id,
        version,
        path,
    }
}

pub fn collect(
    home: &Path,
    rules: &[PathBuf],
    diag: &mut Diagnosis,
    mut tick: impl FnMut() -> io::Result<()>,
) -> io::Result<()> {
    diag.inventory = true;
    let mut pending = vec![
        (home.join("Applications"), 0),
        ("/Applications".into(), 0),
        ("/System/Applications".into(), 0),
    ];
    while let Some((dir, depth)) = pending.pop() {
        tick()?;
        if dir.strip_prefix(home).is_ok_and(|p| excluded(p, rules)) {
            diag.inventory_errors += 1;
            continue;
        }
        let meta = match dir.symlink_metadata() {
            Ok(m) if m.is_dir() && !dataless(&m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound && dir == home.join("Applications") => {
                continue;
            }
            _ => {
                diag.inventory_errors += 1;
                continue;
            }
        };
        let Ok(entries) = fs::read_dir(&dir) else {
            diag.inventory_errors += 1;
            continue;
        };
        for entry in entries {
            tick()?;
            let Ok(entry) = entry else {
                diag.inventory_errors += 1;
                continue;
            };
            let path = entry.path();
            if path.strip_prefix(home).is_ok_and(|p| excluded(p, rules)) {
                diag.inventory_errors += 1;
                continue;
            }
            let Ok(m) = path.symlink_metadata() else {
                diag.inventory_errors += 1;
                continue;
            };
            if m.is_symlink() || dataless(&m) || m.dev() != meta.dev() {
                diag.inventory_errors += 1;
                continue;
            }
            if !m.is_dir() {
                continue;
            }
            if path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("app"))
            {
                let item = app(&path, home);
                if item.id.is_empty() {
                    diag.inventory_errors += 1
                }
                diag.apps.push(item);
            } else if depth < 2 {
                pending.push((path, depth + 1))
            } else {
                diag.inventory_errors += 1
            }
        }
    }
    diag.apps.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_bundle_metadata() {
        let a = app(
            Path::new("/System/Applications/Calculator.app"),
            Path::new("/nonexistent"),
        );
        assert_eq!(a.id, "com.apple.calculator");
        assert!(!a.version.is_empty());
    }
}
