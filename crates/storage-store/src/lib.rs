//! Versioned, local snapshots. Each directory appears atomically after a complete scan.
pub mod details;
mod diagnosis;
pub mod trends;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
use storage_core::{Row, Scan};
fn uuid() -> io::Result<String> {
    let out = Command::new("/usr/bin/uuidgen").output()?;
    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && valid(&id) {
        Ok(id)
    } else {
        Err(io::Error::other("uuidgen"))
    }
}
fn valid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}
pub fn directory(home: &Path) -> PathBuf {
    home.join("Library/Application Support/MacStorageWatch-Rust")
}
pub fn device(dir: &Path) -> io::Result<String> {
    let p = dir.join("device-id");
    if !p.try_exists()? {
        let id = uuid()?;
        let tmp = dir.join(format!(".{id}"));
        fs::write(&tmp, &id)?;
        fs::rename(tmp, &p)?;
    }
    let id = fs::read_to_string(p)?;
    if !valid(&id) {
        return Err(io::Error::other("invalid device ID"));
    }
    Ok(id)
}
fn js(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '<' | '>' | '&' | '"' | '\\' | '\u{2028}' | '\u{2029}' | '\0'..='\x1f' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
fn row(r: &Row) -> String {
    let size = r.size.map_or("null,null,null".to_string(), |s| {
        format!("{},{},{}", s.allocated, s.logical, s.files)
    });
    format!(
        "[{},{size},{},{},{},{}]",
        js(&r.path),
        r.errors,
        r.skipped,
        r.directory,
        r.reason.map(js).unwrap_or_else(|| "null".into())
    )
}
pub fn save(dir: &Path, scope: &str, s: &Scan) -> io::Result<PathBuf> {
    save_with_details(dir, scope, s, None)
}
pub fn save_with_details(
    dir: &Path,
    scope: &str,
    s: &Scan,
    details: Option<details::Writer>,
) -> io::Result<PathBuf> {
    let id = uuid()?;
    let dev = device(dir)?;
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_millis();
    let name = format!("{at}-{id}");
    let tmp = dir.join(format!(".{name}"));
    fs::create_dir(&tmp)?;
    let mut data = io::BufWriter::new(fs::File::create_new(tmp.join("snapshot.json"))?);
    let vol = s
        .volume
        .map_or("null".to_string(), |(t, f)| format!("[{t},{f}]"));
    writeln!(
        data,
        r#"{{"schema":1,"device":"{dev}","scan":"{id}","at":{at},"os":"{}","arch":"{}","scope":{},"method":{},"volume":{vol},"visited":{},"ms":{},"omitted":{},"total":{},"rows":["#,
        std::env::consts::OS,
        std::env::consts::ARCH,
        js(scope),
        js(&s.scope),
        s.visited,
        s.elapsed_ms,
        s.omitted,
        row(&s.summary)
    )?;
    for (i, r) in s.rows.iter().enumerate() {
        if i > 0 {
            write!(data, ",")?
        }
        writeln!(data, "{}", row(r))?;
    }
    write!(data, "]")?;
    if let Some(d) = &s.diagnosis {
        diagnosis::write(&mut data, dir, &tmp, &s.scope, d)?;
    }
    writeln!(data, "}}")?;
    data.flush()?;
    data.get_ref().sync_all()?;
    let summary = format!(
        "{}  scope={}  allocated={}  logical={}  errors={}  skipped={}  {} ms",
        name,
        js(scope),
        s.summary
            .size
            .map_or("?".to_string(), |n| n.allocated.to_string()),
        s.summary
            .size
            .map_or("?".to_string(), |n| n.logical.to_string()),
        s.summary.errors,
        s.summary.skipped,
        s.elapsed_ms
    );
    fs::write(tmp.join("summary.txt"), summary)?;
    if let Some(writer) = details {
        writer.finish(&tmp)?;
    }
    let dest = dir.join(name);
    fs::rename(tmp, &dest)?;
    Ok(dest)
}
pub fn history(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    if !dir.try_exists()? {
        return Ok(result);
    }
    for e in fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_dir()
            && e.file_name()
                .to_string_lossy()
                .split_once('-')
                .is_some_and(|(t, id)| t.parse::<u64>().is_ok() && valid(id))
        {
            result.push(e.path())
        }
    }
    result.sort_unstable_by(|a, b| b.cmp(a));
    Ok(result)
}

pub fn report(dir: &Path, index: usize) -> io::Result<PathBuf> {
    let list = history(dir)?;
    let path = list
        .get(index)
        .ok_or_else(|| io::Error::other("저장된 기록이 없습니다"))?;
    let tmp = dir.join(format!(".{}.tmp", uuid()?));
    let mut out = io::BufWriter::new(fs::File::create_new(&tmp)?);
    write!(out, "{}\n[", include_str!("../../../desktop/report.html"))?;
    let mut budget = 24 * 1024 * 1024u64;
    for (i, p) in list.iter().skip(index).take(12).enumerate() {
        let size = p.join("snapshot.json").symlink_metadata()?;
        if !size.is_file() {
            return Err(io::Error::other("invalid snapshot"));
        }
        if i > 0 && size.len() > budget {
            break;
        }
        budget = budget.saturating_sub(size.len());
        if i != 0 {
            write!(out, ",")?
        }
        let raw = fs::read_to_string(p.join("snapshot.json"))?;
        if raw.contains('<') {
            return Err(io::Error::other("invalid snapshot"));
        }
        write!(out, "{raw}")?;
    }
    writeln!(
        out,
        "]</script><script>const scans=JSON.parse(document.getElementById(\"data\").textContent);\n{}\n{}\n</script>",
        include_str!("../../../desktop/diagnosis.js"),
        include_str!("../../../desktop/report.js")
    )?;
    out.flush()?;
    let dest = path.join("report.html");
    fs::rename(tmp, &dest)?;
    Ok(dest)
}
#[test]
fn escape() {
    assert_eq!(js("</script>\n\""), r#""\u003c/script\u003e\u000a\u0022""#);
}
#[test]
fn persistent() {
    let d = std::env::temp_dir().join(uuid().unwrap());
    fs::create_dir(&d).unwrap();
    let id = device(&d).unwrap();
    let s = Scan::default();
    save(&d, "home", &s).unwrap();
    save(&d, "home", &s).unwrap();
    assert_eq!(device(&d).unwrap(), id);
    assert_eq!(history(&d).unwrap().len(), 2);
    assert!(report(&d, 0).unwrap().is_file());
    fs::remove_dir_all(&d).unwrap();
}
