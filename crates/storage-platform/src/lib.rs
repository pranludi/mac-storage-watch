use std::{fs::Metadata, io, path::Path, process::Command};
#[cfg(target_os = "macos")]
pub fn dataless(m: &Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    m.st_flags() & 0x40000000 != 0
}
#[cfg(not(target_os = "macos"))]
pub fn dataless(_: &Metadata) -> bool {
    false
}

pub const EXCLUDED: &[&str] = &[
    "Library/CloudStorage",
    "Library/Mobile Documents",
    "Library/Application Support/MacStorageWatch",
    "Library/Application Support/MacStorageWatch-Rust",
    ".Trash",
    ".ssh",
    ".aws",
];
pub const QUICK: &[&str] = &[
    ".cargo/registry",
    ".cargo/git",
    ".rustup/toolchains",
    ".npm",
    "Library/Developer/Xcode/DerivedData",
];

pub fn volume(home: &Path) -> io::Result<(u64, u64)> {
    let out = Command::new("/bin/df")
        .arg("-kP")
        .arg(home)
        .env("LC_ALL", "C")
        .output()?;
    let txt = String::from_utf8_lossy(&out.stdout);
    let fields: Vec<_> = txt
        .lines()
        .nth(1)
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    let bytes = |i| {
        fields
            .get(i)
            .and_then(|v: &&str| v.parse::<u64>().ok())
            .and_then(|v| v.checked_mul(1024))
            .ok_or_else(|| io::Error::other("volume unavailable"))
    };
    Ok((bytes(1)?, bytes(3)?))
}

#[test]
fn volume_is_sane() {
    let (total, free) = volume(Path::new("/")).unwrap();
    assert!(total > 0 && total >= free);
}

pub fn home() -> io::Result<std::path::PathBuf> {
    let p = std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME"))?;
    let path = std::path::PathBuf::from(p);
    if !path.is_absolute() || !path.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("invalid home"));
    }
    Ok(path)
}

pub fn lock(dir: &Path) -> io::Result<std::fs::File> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    if !dir.exists() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    if !dir.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("invalid data directory"));
    }
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(dir.join("scan.lock"))?;
    f.try_lock()
        .map_err(|_| io::Error::other("다른 스캔이 실행 중입니다"))?;
    Ok(f)
}

#[test]
fn exclusive_until_dropped() {
    let d = std::env::temp_dir().join(format!("msw-lock-{}", std::process::id()));
    std::fs::create_dir(&d).unwrap();
    let guard = lock(&d).unwrap();
    assert!(lock(&d).is_err());
    drop(guard);
    assert!(lock(&d).is_ok());
    std::fs::remove_dir_all(d).unwrap();
}
