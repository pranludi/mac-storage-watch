//! Keep diagnosis evidence separate from the capped list of explorer rows.
use super::{history, js};
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::Path,
};
use storage_core::Diagnosis;

fn previous(dir: &Path, method: &str) -> io::Result<Option<HashSet<String>>> {
    for p in history(dir)? {
        let f = p.join("inventory.ids");
        if !f
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() < 4 * 1024 * 1024)
        {
            continue;
        }
        let text = fs::read_to_string(f)?;
        let mut lines = text.lines();
        if lines.next() != Some(method) {
            continue;
        }
        if lines.next() != Some("complete") {
            return Ok(None);
        }
        return Ok(Some(lines.map(str::to_owned).collect()));
    }
    Ok(None)
}

pub(super) fn write(
    data: &mut impl Write,
    dir: &Path,
    tmp: &Path,
    method: &str,
    d: &Diagnosis,
) -> io::Result<()> {
    let mut removed = Vec::new();
    if d.inventory {
        let mut ids: Vec<_> = d
            .apps
            .iter()
            .filter(|a| !a.id.is_empty())
            .map(|a| a.id.to_ascii_lowercase())
            .collect();
        ids.sort();
        ids.dedup();
        let complete = d.inventory_errors == 0 && !ids.is_empty();
        let method = js(method);
        if complete && let Some(old) = previous(dir, &method)? {
            removed = old
                .into_iter()
                .filter(|id| ids.binary_search(id).is_err())
                .collect();
            removed.sort()
        }
        let state = if complete { "complete" } else { "partial" };
        fs::write(
            tmp.join("inventory.ids"),
            format!("{method}\n{state}\n{}", ids.join("\n")),
        )?;
    }
    write!(
        data,
        r#","diagnosis":{{"docker":{},"inventory":{},"inventoryErrors":{},"missingSincePrevious":[{}],"apps":["#,
        d.docker.as_deref().map(js).unwrap_or_else(|| "null".into()),
        d.inventory,
        d.inventory_errors,
        removed
            .iter()
            .map(|id| js(id))
            .collect::<Vec<_>>()
            .join(",")
    )?;
    for (i, a) in d.apps.iter().enumerate() {
        if i > 0 {
            write!(data, ",")?
        }
        write!(
            data,
            r#"{{"name":{},"id":{},"version":{},"path":{}}}"#,
            js(&a.name),
            js(&a.id),
            js(&a.version),
            js(&a.path)
        )?;
    }
    write!(data, r#"],"findings":["#)?;
    for (i, f) in d.findings.iter().enumerate() {
        if i > 0 {
            write!(data, ",")?
        }
        let observed =
            f.status == "미확인 후보" && removed.binary_search(&f.key.to_ascii_lowercase()).is_ok();
        let (status, evidence, confidence) = if observed {
            (
                "설치 목록에서 사라짐",
                "직전 동일 범위에 있던 번들 ID가 현재 목록에 없음 · 이동 가능",
                "중간",
            )
        } else {
            (f.status, f.evidence.as_str(), f.confidence)
        };
        let allocated = f.size.map_or("null".into(), |s| s.allocated.to_string());
        let logical = f.size.map_or("null".into(), |s| s.logical.to_string());
        let modified = f.modified.map_or("null".into(), |m| m.to_string());
        write!(
            data,
            r#"{{"path":{},"category":{},"status":{},"evidence":{},"confidence":{},"protection":{},"advice":{},"key":{},"modified":{modified},"allocated":{allocated},"logical":{logical},"errors":{},"skipped":{},"nested":{}}}"#,
            js(&f.path),
            js(f.category),
            js(status),
            js(evidence),
            js(confidence),
            js(f.protection),
            js(f.advice),
            js(&f.key),
            f.errors,
            f.skipped,
            f.nested
        )?;
    }
    write!(data, "],\"archives\":[")?;
    let mut first = true;
    for (root, files) in &d.archives {
        if !d
            .findings
            .iter()
            .any(|f| f.path == *root && f.status == "개발·AI" && f.errors == 0 && f.skipped == 0)
        {
            continue;
        }
        for (allocated, path) in files {
            if !first {
                write!(data, ",")?;
            }
            first = false;
            write!(data, "[{},{},{}]", js(root), js(path), allocated)?;
        }
    }
    write!(data, "]}}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use storage_core::{Application, Scan};
    fn app(id: &str) -> Application {
        Application {
            name: "</script>".into(),
            id: id.into(),
            version: "1".into(),
            path: "test".into(),
        }
    }
    #[test]
    fn compare_only_complete_matching_inventories() {
        let dir = std::env::temp_dir().join(super::super::uuid().unwrap());
        fs::create_dir(&dir).unwrap();
        let mut s = Scan {
            scope: "method".into(),
            diagnosis: Some(Diagnosis {
                inventory: true,
                apps: vec![app("test.app.a"), app("test.app.b")],
                ..Default::default()
            }),
            ..Default::default()
        };
        let record = |scan: &Scan| {
            let p = super::super::save(&dir, "apps", scan).unwrap();
            let raw = fs::read_to_string(p.join("snapshot.json")).unwrap();
            assert!(!raw.contains("</script>"));
            raw
        };
        assert!(record(&s).contains(r#""missingSincePrevious":[]"#));
        s.diagnosis.as_mut().unwrap().apps.pop();
        assert!(record(&s).contains(r#""missingSincePrevious":["test.app.b"]"#));
        s.diagnosis.as_mut().unwrap().inventory_errors = 1;
        s.diagnosis.as_mut().unwrap().apps = vec![app("test.app.c")];
        assert!(record(&s).contains(r#""missingSincePrevious":[]"#));
        s.diagnosis.as_mut().unwrap().inventory_errors = 0;
        s.diagnosis.as_mut().unwrap().apps = vec![app("test.app.d")];
        assert!(record(&s).contains(r#""missingSincePrevious":[]"#));
        s.scope = "another".into();
        s.diagnosis.as_mut().unwrap().apps = vec![app("test.app.e")];
        assert!(record(&s).contains(r#""missingSincePrevious":[]"#));
        fs::remove_dir_all(dir).unwrap();
    }
}
