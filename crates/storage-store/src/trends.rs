//! Standalone local history. Schema 1 writes the summary before the first newline.
use super::{history, uuid};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
};

fn record(path: &Path, budget: &mut u64) -> io::Result<String> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("invalid snapshot"));
    }
    let mut raw = String::new();
    if meta.len() <= *budget {
        fs::File::open(path)?
            .take(*budget + 1)
            .read_to_string(&mut raw)?;
        *budget = budget.saturating_sub(raw.len() as u64);
    } else {
        let mut input = BufReader::new(fs::File::open(path)?).take(128 * 1024);
        input.read_line(&mut raw)?;
        if !raw.ends_with("\"rows\":[\n") {
            return Err(io::Error::other("invalid summary"));
        }
        raw.push_str("],\"summaryOnly\":true}");
    }
    if raw.contains('<') {
        return Err(io::Error::other("unsafe snapshot"));
    }
    Ok(raw)
}

pub fn trends(dir: &Path) -> io::Result<PathBuf> {
    render(
        dir,
        "trends.html",
        include_str!("../../../desktop/trends.html"),
        include_str!("../../../desktop/trends.js"),
        include_str!("../../../desktop/timeline.js"),
    )
}

pub fn review(dir: &Path) -> io::Result<PathBuf> {
    render(
        dir,
        "review.html",
        include_str!("../../../desktop/review.html"),
        concat!(
            include_str!("../../../desktop/review.js"),
            "\n",
            include_str!("../../../desktop/package.js"),
            "\n",
            include_str!("../../../desktop/zip.js"),
        ),
        include_str!("../../../desktop/plan.js"),
    )
}

fn render(dir: &Path, name: &str, template: &str, model: &str, view: &str) -> io::Result<PathBuf> {
    let list = history(dir)?;
    if list.is_empty() {
        return Err(io::Error::other("저장된 기록이 없습니다"));
    }
    let temp = dir.join(format!(".{}.tmp", uuid()?));
    let mut out = io::BufWriter::new(fs::File::create_new(&temp)?);
    writeln!(out, "{template}")?;
    let mut budget = 48 * 1024 * 1024;
    for folder in list {
        let raw = record(&folder.join("snapshot.json"), &mut budget).unwrap_or_default();
        writeln!(out, r#"<script type="application/json">{raw}</script>"#)?;
    }
    writeln!(out, "<script>\n{model}\n{view}\n</script>")?;
    out.flush()?;
    let dest = dir.join(name);
    fs::rename(temp, &dest)?;
    Ok(dest)
}

#[test]
fn keep_totals_after_detail_budget() {
    let dir = std::env::temp_dir().join(uuid().unwrap());
    fs::create_dir(&dir).unwrap();
    let path = super::save(&dir, "example", &Default::default())
        .unwrap()
        .join("snapshot.json");
    let summary = record(&path, &mut 0).unwrap();
    assert!(summary.contains("\"total\":") && summary.contains("\"summaryOnly\":true"));
    assert!(trends(&dir).unwrap().is_file());
    let before = fs::read(&path).unwrap();
    assert!(review(&dir).unwrap().is_file());
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::write(&path, "</script>").unwrap();
    assert!(record(&path, &mut 100).is_err());
    fs::remove_dir_all(dir).unwrap();
}
