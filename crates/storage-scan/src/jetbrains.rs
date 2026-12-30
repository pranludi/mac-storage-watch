//! Match versioned IDE data to local evidence. Never execute inspected apps.
use crate::{excluded, inventory};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use storage_core::{Diagnosis, Finding, Row};

pub const ROOT: &str = "Library/Application Support/JetBrains";
const PRODUCTS: &[(&str, &str)] = &[
    ("IntelliJIdea", "intellij"),
    ("IdeaIC", "intellij"),
    ("DataGrip", "datagrip"),
    ("WebStorm", "webstorm"),
    ("Rider", "rider"),
    ("PyCharmCE", "pycharm"),
    ("PyCharm", "pycharm"),
    ("CLion", "clion"),
    ("GoLand", "goland"),
    ("PhpStorm", "phpstorm"),
    ("RubyMine", "rubymine"),
    ("Writerside", "writerside"),
    ("DataSpell", "dataspell"),
    ("RustRover", "rustrover"),
];
fn release(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let year = parts.next()?;
    let minor = parts.next()?;
    (year.len() == 4
        && year.starts_with("20")
        && !minor.is_empty()
        && minor.len() <= 2
        && year
            .bytes()
            .chain(minor.bytes())
            .all(|c| c.is_ascii_digit()))
    .then(|| format!("{year}.{minor}"))
}
fn product(folder: &str) -> Option<(&'static str, String)> {
    PRODUCTS.iter().find_map(|&(prefix, id)| {
        let tail = folder.strip_prefix(prefix)?;
        let version = release(tail)?;
        (tail == version).then_some((id, version))
    })
}
fn family(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    if name.contains("intellij") {
        return Some("intellij");
    }
    PRODUCTS
        .iter()
        .find_map(|&(_, id)| name.contains(id).then_some(id))
}
fn tool(
    path: &str,
    args: &[&str],
    tick: &mut impl FnMut() -> io::Result<()>,
) -> io::Result<Option<String>> {
    let Ok(mut child) = Command::new(path)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
    else {
        return Ok(None);
    };
    let pipe = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut out = Vec::new();
        pipe.take(2_000_001).read_to_end(&mut out).ok()?;
        (out.len() <= 2_000_000).then(|| String::from_utf8_lossy(&out).into_owned())
    });
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(if status.success() {
                reader.join().ok().flatten()
            } else {
                None
            });
        }
        let active = tick();
        if active.is_err() || start.elapsed() > Duration::from_secs(4) {
            let _ = child.kill();
            let _ = child.wait();
            active?;
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(50));
    }
}

#[derive(Default)]
pub struct Evidence {
    installed: Vec<(&'static str, Option<String>)>,
    inventory_errors: u64,
    spotlight: Option<Vec<String>>,
    running: Option<Vec<String>>,
    service: Option<bool>,
}
impl Evidence {
    pub fn collect(
        home: &Path,
        rules: &[PathBuf],
        d: &Diagnosis,
        mut tick: impl FnMut() -> io::Result<()>,
    ) -> io::Result<Self> {
        let mut temporary = Diagnosis::default();
        let inventory = if d.inventory {
            d
        } else {
            inventory::collect(home, rules, &mut temporary, &mut tick)?;
            &temporary
        };
        let mut e = Self {
            inventory_errors: inventory.inventory_errors,
            ..Default::default()
        };
        for a in &inventory.apps {
            if let Some(id) = family(&a.id).or_else(|| family(&a.name)) {
                e.installed.push((id, release(&a.version)));
            }
        }
        const QUERY: &str = r#"kMDItemContentType == "com.apple.application-bundle" && kMDItemCFBundleIdentifier == "com.jetbrains.*"cd"#;
        e.spotlight = tool("/usr/bin/mdfind", &["-0", QUERY], &mut tick)?.map(|text| {
            text.split('\0')
                .filter(|p| !p.is_empty())
                .filter_map(|p| {
                    let path = Path::new(p);
                    if path.strip_prefix(home).is_ok_and(|p| excluded(p, rules)) {
                        e.inventory_errors += 1;
                        return None;
                    }
                    let name = path.file_stem()?.to_str()?;
                    // The shared helper can outlive every IDE installation.
                    if name.eq_ignore_ascii_case("jetbrainsd") {
                        return None;
                    }
                    let relative = path
                        .strip_prefix(home)
                        .ok()
                        .map(|p| format!("~/{}", p.display()));
                    let known = inventory
                        .apps
                        .iter()
                        .any(|a| a.path == p || Some(&a.path) == relative.as_ref());
                    if !known {
                        e.inventory_errors += 1;
                    }
                    Some(family(name).unwrap_or("unknown").to_owned())
                })
                .collect()
        });
        e.running = tool("/bin/ps", &["-axo", "comm="], &mut tick)?.map(|text| {
            text.lines()
                .filter_map(|p| {
                    let bin = p.rsplit('/').next()?.trim().to_ascii_lowercase();
                    if bin == "idea" {
                        Some("intellij".into())
                    } else if bin.contains("jetbrains") {
                        Some("shared".into())
                    } else {
                        family(&bin).map(str::to_owned)
                    }
                })
                .collect()
        });
        e.service = tool("/bin/launchctl", &["list"], &mut tick)?
            .map(|t| t.to_ascii_lowercase().contains("jetbrains"));
        Ok(e)
    }
    fn matches(&self, id: &str, v: &str) -> (&'static str, String) {
        let mut same = false;
        let mut other = false;
        let mut ambiguous = false;
        for (app, version) in &self.installed {
            if *app == id {
                match version.as_deref() {
                    Some(s) if s == v => same = true,
                    Some(_) => other = true,
                    None => ambiguous = true,
                }
            }
        }
        let indexed = self
            .spotlight
            .as_ref()
            .map(|apps| apps.iter().any(|a| a == id));
        let active = self
            .running
            .as_ref()
            .map(|apps| apps.iter().any(|a| a == id || a == "shared"));
        let unknown = self
            .spotlight
            .as_ref()
            .is_some_and(|apps| apps.iter().any(|a| a == "unknown"));
        let install = if same {
            "동일 버전"
        } else if ambiguous {
            "버전 불명"
        } else if other {
            "다른 버전"
        } else {
            "미발견"
        };
        let state = |b| match b {
            Some(true) => "감지",
            Some(false) => "미발견",
            None => "미확인",
        };
        let note = format!(
            "표준 앱 {install} (목록 오류·제외 {}) · Spotlight {}{} · 프로세스 {} · 서비스 {}",
            self.inventory_errors,
            state(indexed),
            if unknown {
                " / 미분류 앱 있음"
            } else {
                ""
            },
            state(active),
            state(self.service)
        );
        let code = if same || active == Some(true) || self.service == Some(true) {
            "active"
        } else if self.inventory_errors > 0
            && !other
            && !ambiguous
            && !unknown
            && indexed == Some(false)
            && active == Some(false)
            && self.service == Some(false)
        {
            "partial_inventory"
        } else if ambiguous
            || unknown
            || self.inventory_errors > 0
            || indexed.is_none()
            || active.is_none()
            || self.service.is_none()
            || (indexed == Some(true) && !other)
        {
            "uncertain"
        } else if other {
            "different"
        } else {
            "absent"
        };
        (code, note)
    }
}

pub fn classify(e: &Evidence, f: &mut Finding, r: &Row) {
    let Some(rest) = r.path.strip_prefix(ROOT).and_then(|s| s.strip_prefix('/')) else {
        return;
    };
    let mut pieces = rest.split('/');
    let folder = pieces.next().unwrap_or_default();
    let child = pieces.next();
    let Some((id, version)) = product(folder) else {
        f.category = match folder {
            "Daemon" | "Toolbox" => "JetBrains · 서비스 및 도구",
            _ => "JetBrains · 공유 데이터",
        };
        f.status = "보호";
        f.evidence = "공유 구성요소 또는 미분류 경로".into();
        f.protection = "자동 실행 및 공유 설정 가능";
        return;
    };
    let (code, note) = e.matches(id, &version);
    f.modified = r.latest_file;
    let age = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|now| {
            now.as_secs()
                .checked_sub(u64::try_from(r.latest_file?).ok()?)
        })
        .map(|n| n / 86400);
    let band = match age {
        Some(365..) => "365일 이상",
        Some(180..) => "180일 이상",
        Some(90..) => "90일 이상",
        Some(30..) => "30일 이상",
        Some(_) => "30일 미만",
        None => "미확인",
    };
    f.evidence = format!("{folder} · {note} · 파일 미변경 {band}");
    f.nested = true;
    f.status = "보호";
    f.category = match child {
        None => "JetBrains · IDE 버전",
        Some("plugins") => "JetBrains · 플러그인",
        Some("jdbc-drivers") => "JetBrains · JDBC 드라이버",
        Some("workspace" | "tasks") => "JetBrains · 작업 기록",
        _ => "JetBrains · 설정",
    };
    f.protection = "설정·작업 정보 또는 상위 합계";
    f.advice = "개인 설정과 작업 기록 보존";
    if child != Some("plugins") {
        return;
    }
    f.protection = "직접 설치한 플러그인과 복구 불가능한 버전이 있을 수 있음";
    f.advice = "설치 위치, 동기화, 재설치 가능 여부 확인";
    f.key = code.into();
    if code == "active" {
        f.confidence = "높음";
        return;
    }
    if !matches!(code, "different" | "absent")
        || f.errors != 0
        || f.skipped != 0
        || !age.is_some_and(|n| n >= 90)
    {
        f.status = "판정 보류";
        return;
    }
    f.status = "잔여물 검토";
    f.confidence = "중간";
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clean() -> Evidence {
        Evidence {
            spotlight: Some(vec![]),
            running: Some(vec![]),
            service: Some(false),
            ..Default::default()
        }
    }
    #[test]
    fn product_and_release_channels() {
        assert_eq!(
            product("IntelliJIdea2025.1"),
            Some(("intellij", "2025.1".into()))
        );
        assert_eq!(product("PyCharmCE2024.3").unwrap().0, "pycharm");
        assert!(product("IntelliJIdea2025.1-backup").is_none());
        assert!(product("Daemon").is_none());
        assert_eq!(family("com.jetbrains.intellij.ce"), Some("intellij"));
        assert_eq!(release("2025.10.4").unwrap(), "2025.10");
    }
    #[test]
    fn evidence_fails_closed() {
        let mut e = clean();
        let check = |e: &Evidence| e.matches("rider", "2025.1").0;
        assert_eq!(check(&e), "absent");
        e.inventory_errors = 1;
        assert_eq!(check(&e), "partial_inventory");
        e.inventory_errors = 0;
        e.installed.push(("rider", Some("2025.10".into())));
        assert_eq!(check(&e), "different");
        e.installed.push(("rider", Some("2025.1".into())));
        assert_eq!(check(&e), "active");
        e.installed.clear();
        e.running = Some(vec!["rider".into()]);
        assert_eq!(check(&e), "active");
        e.running = None;
        assert_eq!(check(&e), "uncertain");
        e = clean();
        e.service = Some(true);
        assert_eq!(check(&e), "active");
        e = clean();
        e.spotlight = Some(vec!["rider".into()]);
        assert_eq!(check(&e), "uncertain");
    }
    #[test]
    fn only_old_fully_measured_plugin_folders_qualify() {
        let classify_path = |name: &str, age: u64, skipped| {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let mut r = Row {
                path: format!("{ROOT}/Rider2024.3/{name}"),
                directory: true,
                size: Some(Default::default()),
                latest_file: Some((now - age * 86400) as i64),
                skipped,
                ..Default::default()
            };
            let mut d = Diagnosis::default();
            crate::diagnose::record(&mut d, &mut r, 3, Some(&clean()));
            d.findings.pop().unwrap()
        };
        assert_eq!(classify_path("plugins", 89, 0).status, "판정 보류");
        assert_eq!(classify_path("plugins", 90, 0).status, "잔여물 검토");
        assert_eq!(classify_path("plugins", 365, 1).status, "판정 보류");
        for folder in [
            "tasks",
            "settingsSync",
            "options",
            "workspace",
            "jdbc-drivers",
        ] {
            assert_eq!(classify_path(folder, 366, 0).status, "보호");
        }
    }
}
