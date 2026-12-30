use std::{
    fs,
    os::unix::fs::{MetadataExt, symlink},
    path::PathBuf,
};
use storage_scan::run;

fn fixture() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "msw-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::create_dir(&p).unwrap();
    p
}
#[test]
fn sparse_unicode_links_and_exclusions() {
    let d = fixture();
    let f = d.join("한 글");
    fs::File::create(&f).unwrap().set_len(1 << 30).unwrap();
    fs::hard_link(&f, d.join("link")).unwrap();
    symlink(&d, d.join("loop")).unwrap();
    fs::create_dir(d.join("skip")).unwrap();
    fs::write(d.join("skip/data"), b"hidden").unwrap();
    let s = run(&d, "home", &["skip".into()], &|_, _| true).unwrap();
    let n = s.summary.size.unwrap();
    assert_eq!(n.files, 1);
    assert_eq!(
        n.allocated,
        (d.metadata().unwrap().blocks() + f.metadata().unwrap().blocks()) * 512
    );
    assert!(n.logical >= 1 << 30);
    assert_eq!(s.summary.skipped, 3);
    assert!(
        run(&d, "loop/skip", &[], &|_, _| true)
            .unwrap()
            .summary
            .size
            .is_none()
    );
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn invalid_missing_cancel() {
    let d = fixture();
    for p in ["../escape", "/", ""] {
        assert!(run(&d, p, &[], &|_, _| true).is_err());
    }
    let s = run(&d, "missing", &[], &|_, _| true).unwrap();
    assert_eq!(s.summary.errors, 1);
    assert!(s.summary.size.is_none());
    assert!(run(&d, "home", &[], &|_, _| false).is_err());
    fs::remove_dir(d).unwrap();
}

#[test]
fn permission_error_is_unknown() {
    use std::os::unix::fs::PermissionsExt;
    let d = fixture();
    let p = d.join("denied");
    fs::create_dir(&p).unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o000)).unwrap();
    let result = run(&d, "denied", &[], &|_, _| true).unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(d).unwrap();
    assert_eq!(result.summary.errors, 1);
    assert!(result.summary.size.is_none());
}

#[test]
fn nested_rows_exclusion_and_missing_reason() {
    let d = fixture();
    fs::create_dir_all(d.join("a/b/c/d")).unwrap();
    fs::write(d.join("a/b/c/d/demo"), b"demo").unwrap();
    let scan = run(&d, "home", &[], &|_, _| true).unwrap();
    assert!(scan.rows.iter().any(|r| r.path == "a/b/c/d/demo"));
    let hidden = run(&d, "a/b", &["A".into()], &|_, _| true).unwrap();
    assert!(hidden.summary.size.is_none());
    let missing = run(&d, "n/a", &[], &|_, _| true).unwrap();
    assert_eq!(missing.rows[0].reason, Some("경로 없음"));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn selected_project_and_model_exclusions() {
    let d = fixture();
    fs::create_dir_all(d.join("project 1/target")).unwrap();
    fs::write(d.join("project 1/target/item"), b"test").unwrap();
    fs::write(d.join("project 1/other"), b"unknown").unwrap();
    let s = run(&d, "project:project 1", &[], &|_, _| true).unwrap();
    assert_eq!(s.summary.size.unwrap().files, 1);
    let items = s.diagnosis.unwrap().findings;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].status, "개발·AI");
    assert!(items[1].size.is_none());
    fs::create_dir_all(d.join(".lmstudio/models")).unwrap();
    fs::write(d.join(".lmstudio/models/model"), b"test").unwrap();
    let s = run(&d, "dev-ai", &[".lmstudio".into()], &|_, _| true).unwrap();
    let findings = s.diagnosis.unwrap().findings;
    assert!(findings.iter().all(|f| f.size.is_none()));
    assert!(findings.iter().any(|f| f.evidence == "제외 경로"));
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn cache_archives_are_bounded_and_single_link() {
    let d = fixture();
    let root = d.join(".cargo/registry/cache/index.crates.io-example");
    fs::create_dir_all(&root).unwrap();
    for i in 0..25 {
        fs::write(root.join(format!("{i}.crate")), vec![1; 16384]).unwrap();
    }
    fs::write(root.join("private.txt"), vec![2; 65536]).unwrap();
    fs::write(root.join("linked.crate"), vec![3; 65536]).unwrap();
    fs::hard_link(root.join("linked.crate"), d.join("link")).unwrap();
    let scan = run(&d, "dev-ai", &[".docker".into()], &|_, _| true).unwrap();
    let files = &scan.diagnosis.unwrap().archives[".cargo/registry"];
    assert_eq!(files.len(), 20);
    assert!(
        files
            .iter()
            .all(|(_, p)| p.ends_with(".crate") && !p.ends_with("linked.crate"))
    );
    fs::remove_dir_all(d).unwrap();
}
