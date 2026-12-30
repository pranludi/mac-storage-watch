mod diagnose;
mod docker;
mod inventory;
mod jetbrains;
mod reader;
use std::{
    collections::HashSet,
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
    time::Instant,
};
use storage_core::{Row, Scan, Size};
use storage_platform::{EXCLUDED, QUICK, dataless, volume};

fn relative(p: &str) -> io::Result<PathBuf> {
    if p.is_empty()
        || Path::new(p)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(io::Error::other("홈 아래 상대 경로만 지정하세요"));
    }
    Ok(Path::new(p).components().collect())
}
fn unknown(path: String, errors: u64, reason: &'static str) -> Row {
    Row {
        path,
        errors,
        reason: Some(reason),
        skipped: u64::from(errors == 0),
        ..Default::default()
    }
}
fn merge(parent: &mut Row, child: &Row) {
    parent.latest_file = parent.latest_file.max(child.latest_file);
    parent.errors += child.errors;
    parent.skipped += child.skipped;
    if let Some(s) = child.size {
        *parent.size.get_or_insert_default() += s;
    }
}
fn failure(path: String, error: io::Error) -> Row {
    let reason = match error.kind() {
        io::ErrorKind::NotFound => "경로 없음",
        io::ErrorKind::PermissionDenied => "접근 거부",
        io::ErrorKind::TimedOut => "폴더 조회 시간 초과",
        _ => "조회 실패",
    };
    unknown(path, 1, reason)
}
fn boundary(device: u64, expected: u64, placeholder: bool, regular: bool) -> Option<&'static str> {
    if device != expected {
        Some("다른 볼륨")
    } else if placeholder {
        Some("클라우드 미다운로드")
    } else if !regular {
        Some("링크 또는 특수 파일")
    } else {
        None
    }
}
fn excluded(path: &Path, rules: &[PathBuf]) -> bool {
    rules.iter().any(|rule| {
        let mut parts = path.iter();
        rule.iter()
            .all(|part| parts.next().is_some_and(|v| v.eq_ignore_ascii_case(part)))
    })
}
type Sink<'a> = dyn FnMut(usize, &Row) -> io::Result<()> + 'a;
struct Walker<'a> {
    ide: Option<jetbrains::Evidence>,
    reader: reader::Reader,
    sink: &'a mut Sink<'a>,
    home: &'a Path,
    dev: u64,
    exclude: Vec<PathBuf>,
    seen: HashSet<(u64, u64)>,
    scan: Scan,
    start: Instant,
    progress: &'a dyn Fn(u64, u64) -> bool,
}
impl Walker<'_> {
    fn visit(&mut self, p: &Path, depth: usize) -> io::Result<Row> {
        self.scan.visited += 1;
        if !(self.progress)(self.scan.visited, self.start.elapsed().as_millis() as u64) {
            return Err(io::Error::other("스캔 취소됨"));
        }
        let name = p.to_string_lossy().into_owned();
        if self.scan.diagnosis.is_some() && diagnose::system_data(p) {
            return Ok(unknown(name, 0, "시스템 관리 경로 보호"));
        }
        if excluded(p, &self.exclude) {
            return Ok(unknown(name, 0, "제외 경로"));
        }
        if depth > 192 || p.to_str().is_none() {
            return Ok(unknown(name, 1, "깊이 또는 인코딩 제한"));
        }
        let full = self.home.join(p);
        let m = match fs::symlink_metadata(&full) {
            Ok(m) => m,
            Err(e) => return Ok(failure(name, e)),
        };
        if let Some(why) = boundary(m.dev(), self.dev, dataless(&m), m.is_dir() || m.is_file()) {
            return Ok(unknown(name, 0, why));
        }
        if m.is_file() && m.nlink() > 1 && !self.seen.insert((m.dev(), m.ino())) {
            return Ok(unknown(name, 0, "하드링크 중복"));
        }
        let mut row = Row {
            path: name,
            directory: m.is_dir(),
            identity: Some((m.dev(), m.ino())),
            latest_file: m.is_file().then(|| m.mtime()),
            modified: Some(m.mtime()),
            size: Some(Size {
                allocated: m.blocks() * 512,
                logical: m.len(),
                files: m.is_file() as u64,
            }),
            ..Default::default()
        };
        if m.is_file()
            && m.nlink() == 1
            && let Some(d) = &mut self.scan.diagnosis
        {
            diagnose::archive(d, &row.path, m.blocks() * 512);
        }
        if m.is_dir() {
            if row.path == jetbrains::ROOT
                && let Some(d) = &self.scan.diagnosis
            {
                self.ide = Some(jetbrains::Evidence::collect(
                    self.home,
                    &self.exclude,
                    d,
                    || {
                        if (self.progress)(
                            self.scan.visited,
                            self.start.elapsed().as_millis() as u64,
                        ) {
                            Ok(())
                        } else {
                            Err(io::Error::other("스캔 취소됨"))
                        }
                    },
                )?);
            }
            let entries = if self.scan.diagnosis.is_some() {
                self.reader.open(&full, || {
                    (self.progress)(self.scan.visited, self.start.elapsed().as_millis() as u64)
                })
            } else {
                fs::read_dir(&full)
            };
            let entries = match entries {
                Err(e) if e.kind() == io::ErrorKind::Interrupted || self.reader.exhausted() => {
                    return Err(e);
                }
                Ok(v) => v,
                Err(e) => return Ok(failure(row.path, e)),
            };
            if !fs::symlink_metadata(&full)
                .is_ok_and(|now| now.is_dir() && now.dev() == m.dev() && now.ino() == m.ino())
            {
                return Ok(unknown(row.path, 1, "탐색 중 경로 변경"));
            }
            let mut paths = Vec::new();
            for (i, entry) in entries.enumerate() {
                if i.is_multiple_of(512)
                    && !(self.progress)(self.scan.visited, self.start.elapsed().as_millis() as u64)
                {
                    return Err(io::Error::other("스캔 취소됨"));
                }
                match entry {
                    Ok(e) => paths.push(p.join(e.file_name())),
                    Err(_) => row.errors += 1,
                }
            }
            paths.sort();
            for child in paths {
                let before = self.scan.rows.len();
                let mut item = self.visit(&child, depth + 1)?;
                if depth < 3
                    && let Some(d) = &mut self.scan.diagnosis
                {
                    diagnose::record(d, &mut item, depth + 1, self.ide.as_ref());
                }
                merge(&mut row, &item);
                (self.sink)(depth + 1, &item)?;
                if self.scan.rows.len() > before
                    || (depth < 2 && self.scan.rows.len() < 30_000)
                    || self.scan.rows.len() < 30_000
                        && (item.directory
                            || item.errors > 0
                            || item.size.is_some_and(|s| s.allocated >= 1 << 20)
                            || self.scan.rows.len() < 5000)
                {
                    self.scan.rows.push(item)
                } else {
                    self.scan.omitted += 1
                }
            }
        }
        Ok(row)
    }
}

pub fn run(
    home: &Path,
    scope: &str,
    exclude: &[String],
    progress: &dyn Fn(u64, u64) -> bool,
) -> io::Result<Scan> {
    run_detailed(home, scope, exclude, progress, &mut |_, _| Ok(()))
}

pub fn run_detailed(
    home: &Path,
    scope: &str,
    exclude: &[String],
    progress: &dyn Fn(u64, u64) -> bool,
    sink: &mut Sink<'_>,
) -> io::Result<Scan> {
    let mut rules: Vec<_> = EXCLUDED.iter().map(PathBuf::from).collect();
    for p in exclude {
        rules.push(relative(p)?);
    }
    rules.sort();
    rules.dedup();
    let mut w = Walker {
        ide: None,
        reader: reader::Reader::default(),
        sink,
        home,
        dev: fs::metadata(home)?.dev(),
        exclude: rules,
        seen: HashSet::new(),
        start: Instant::now(),
        progress,
        scan: Scan::default(),
    };
    w.scan.scope = format!("blocks-v1/{scope}/{:?}", w.exclude);
    w.scan.volume = volume(home).ok();
    let roots = if let Some(roots) = diagnose::roots(scope)? {
        let mut d = storage_core::Diagnosis::default();
        if matches!(scope, "apps" | "diagnose" | "containers") {
            inventory::collect(home, &w.exclude, &mut d, || {
                if progress(0, w.start.elapsed().as_millis() as u64) {
                    Ok(())
                } else {
                    Err(io::Error::other("스캔 취소됨"))
                }
            })?;
        }
        if matches!(scope, "diagnose" | "dev-ai")
            && !excluded(Path::new(".docker/run/docker.sock"), &w.exclude)
            && !excluded(
                Path::new("Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw"),
                &w.exclude,
            )
        {
            d.docker = Some(docker::summary(home, || {
                progress(0, w.start.elapsed().as_millis() as u64)
            })?);
        }
        w.scan.diagnosis = Some(d);
        w.scan.scope = format!("diagnosis-v1/{scope}/{:?}", w.exclude);
        roots
    } else {
        match scope {
            "quick" => QUICK.iter().map(PathBuf::from).collect(),
            "home" => vec![PathBuf::new()],
            path => vec![relative(path)?],
        }
    };
    for root in roots {
        let mut prefix = PathBuf::new();
        let mut blocked = None;
        for part in root.iter().take(root.iter().count().saturating_sub(1)) {
            prefix.push(part);
            if excluded(&prefix, &w.exclude) {
                blocked = Some(unknown(root.display().to_string(), 0, "제외 경로"));
                break;
            }
            match fs::symlink_metadata(home.join(&prefix)) {
                Ok(m) if m.is_dir() && m.dev() == w.dev && !dataless(&m) => (),
                Ok(_) => {
                    blocked = Some(unknown(root.display().to_string(), 0, "상위 경로 제외"));
                    break;
                }
                Err(e) => {
                    blocked = Some(failure(root.display().to_string(), e));
                    break;
                }
            }
        }
        let mut item = if let Some(e) = blocked {
            e
        } else {
            w.visit(&root, 0)?
        };
        if item.path.is_empty() {
            item.path = ".".into();
        }
        if let Some(d) = &mut w.scan.diagnosis {
            if item.reason == Some("경로 없음") {
                item.errors = 0;
                item.skipped = 1;
            }
            diagnose::record(d, &mut item, 0, w.ide.as_ref());
        }
        (w.sink)(0, &item)?;
        merge(&mut w.scan.summary, &item);
        w.scan.rows.push(item);
    }
    w.scan.elapsed_ms = w.start.elapsed().as_millis() as u64;
    Ok(w.scan)
}

#[test]
fn mount_boundary() {
    assert_eq!(boundary(1, 2, false, true), Some("다른 볼륨"));
    assert!(boundary(1, 1, true, true).is_some());
    assert!(boundary(1, 1, false, true).is_none());
}
