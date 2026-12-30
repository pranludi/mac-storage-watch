use super::{jetbrains, relative};
use std::{
    io,
    path::{Path, PathBuf},
};
use storage_core::{Diagnosis, Finding, Row};

const LIBRARY: &[&str] = &[
    "Library/Application Support",
    "Library/Caches",
    "Library/Preferences",
    "Library/Logs",
    "Library/WebKit",
    "Library/HTTPStorages",
    "Library/Saved Application State",
    "Library/LaunchAgents",
];
const CONTAINERS: &[&str] = &["Library/Containers", "Library/Group Containers"];
// Keep roots disjoint. The combined scan reuses rows already inside Library.
const DEV: &[(&str, &str)] = &[
    (".cargo/registry", "Cargo · 레지스트리"),
    (".cargo/git", "Cargo · Git"),
    (".rustup/toolchains", "Rust · 툴체인"),
    (".npm", "npm · 캐시"),
    (".gradle/caches", "Gradle · 캐시"),
    (".gradle/wrapper", "Gradle · 배포본"),
    (".m2/repository", "Maven · 저장소"),
    (".sdkman/candidates", "SDKMAN · SDK"),
    ("Library/Caches/Homebrew", "Homebrew · 캐시"),
    ("Library/Developer/Xcode/DerivedData", "Xcode · 빌드"),
    ("Library/Developer/CoreSimulator", "Xcode · 시뮬레이터"),
    ("Library/Caches/ms-playwright", "Playwright · 브라우저"),
    (
        "Library/Application Support/JetBrains",
        "JetBrains · IDE 데이터",
    ),
    ("Library/Caches/JetBrains", "JetBrains · 캐시"),
    (".minikube", "minikube · 환경"),
    (".lima", "Lima · VM"),
    (
        "Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw",
        "Docker · 디스크 이미지",
    ),
    (".lmstudio/models", "LM Studio · 모델"),
    (".ollama/models", "Ollama · 모델"),
    (".cache/huggingface", "Hugging Face · 모델 캐시"),
    (".omlx/models", "oMLX · 모델"),
    (".local/state", "로컬 도구 · 상태 데이터"),
    (".codex/sessions", "Codex · 세션"),
    (".codex/worktrees", "Codex · 작업 트리"),
    (".claude/projects", "Claude Code · 프로젝트 기록"),
    (".hermes/sessions", "Hermes · 세션"),
    (
        "Library/Application Support/Claude/vm_bundles",
        "Claude · VM",
    ),
    ("Library/Application Support/MobileSync/Backup", "기기 백업"),
];
pub fn roots(scope: &str) -> io::Result<Option<Vec<PathBuf>>> {
    let mut roots = Vec::new();
    match scope {
        "apps" | "diagnose" => roots.extend(LIBRARY.iter().map(PathBuf::from)),
        "containers" => roots.extend(CONTAINERS.iter().map(PathBuf::from)),
        "jetbrains" => roots.push(jetbrains::ROOT.into()),
        "dev-ai" => (),
        _ if scope.starts_with("project:") => {
            let project = relative(&scope[8..])?;
            roots.extend(["target", "node_modules"].map(|name| project.join(name)));
        }
        _ => return Ok(None),
    }
    if matches!(scope, "dev-ai" | "diagnose") {
        for (path, _) in DEV {
            if !roots.iter().any(|p| Path::new(path).starts_with(p)) {
                roots.push((*path).into())
            }
        }
    }
    Ok(Some(roots))
}

pub fn system_data(p: &Path) -> bool {
    p.components().count() == 3
        && p.starts_with("Library")
        && p.file_name().is_some_and(|v| {
            v.to_string_lossy()
                .to_ascii_lowercase()
                .starts_with("com.apple.")
        })
}
fn bundle_key(name: &str) -> &str {
    [".plist", ".savedState", ".binarycookies"]
        .iter()
        .find_map(|s| name.strip_suffix(s))
        .unwrap_or(name)
}
fn new_finding(r: &Row, category: &'static str, modified: Option<i64>) -> Finding {
    Finding {
        path: r.path.clone(),
        category,
        status: "보호",
        evidence: String::new(),
        confidence: "불명",
        protection: "소유자 미확정",
        advice: "보존 후 소유 앱 확인",
        modified,
        size: r.size,
        errors: r.errors,
        skipped: r.skipped,
        nested: false,
        key: String::new(),
    }
}
fn ownership(d: &Diagnosis, f: &mut Finding) {
    let path = Path::new(&f.path);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let key = bundle_key(&name);
    f.key = key.to_string();
    if f.size.is_none() || f.errors > 0 {
        f.status = "미측정·부분";
        f.evidence = "접근 제한 또는 측정 누락".into();
        return;
    }
    if path.starts_with("Library/Group Containers")
        || path.starts_with("Library/LaunchAgents")
        || key.starts_with("com.apple.")
        || key.starts_with("group.")
    {
        f.evidence = "공유 그룹·시스템 또는 자동 실행 항목".into();
        f.protection = "여러 앱 또는 운영체제에서 사용 가능";
        return;
    }
    let exact: Vec<_> = d
        .apps
        .iter()
        .filter(|a| !a.id.is_empty() && a.id.eq_ignore_ascii_case(key))
        .collect();
    if exact.len() == 1 {
        f.status = "설치 앱 일치";
        f.confidence = "높음";
        f.evidence = format!("{} · 번들 ID 일치 ({})", exact[0].name, exact[0].id);
        f.protection = "설치된 앱의 데이터";
        f.advice = "앱 설정에서 확인";
        return;
    }
    if exact.len() > 1 {
        f.evidence = format!("같은 번들 ID를 가진 앱 {}개", exact.len());
        f.protection = "복수 설치";
        return;
    }
    if let Some(a) = d.apps.iter().find(|a| {
        a.name.eq_ignore_ascii_case(key)
            || (!a.id.is_empty()
                && key
                    .strip_prefix(&a.id)
                    .is_some_and(|rest| rest.starts_with('.')))
    }) {
        f.confidence = "낮음";
        f.evidence = format!("{} · 이름 일치 또는 하위 ID", a.name);
        f.protection = "도우미·확장 프로그램 가능";
        return;
    }
    if d.inventory_errors != 0 {
        f.evidence = "설치 목록 일부 미확인 · 일치하는 앱 없음".into();
    } else {
        f.evidence = "표준 앱 폴더에서 일치하는 ID 없음".into()
    }
    if key.split('.').count() >= 3
        && key.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        f.status = "미확인 후보";
        f.confidence = "낮음";
        f.protection = "CLI·공유 구성요소·다른 설치 위치 가능";
    }
}

pub fn record(d: &mut Diagnosis, r: &mut Row, depth: usize, ide: Option<&jetbrains::Evidence>) {
    let modified = r.modified;
    let p = Path::new(&r.path);
    let parent = p.parent().unwrap_or(Path::new(""));
    let library = LIBRARY
        .iter()
        .chain(CONTAINERS)
        .any(|s| parent == Path::new(s));
    let dev = DEV
        .iter()
        .find(|(path, _)| p == Path::new(path))
        .map(|(_, cat)| *cat);
    let project = match p.file_name().and_then(|s| s.to_str()) {
        Some("target") if depth == 0 => Some("프로젝트 · target"),
        Some("node_modules") if depth == 0 => Some("프로젝트 · node_modules"),
        _ => None,
    };
    let subgroup = if r.directory {
        match parent.to_str().unwrap_or_default() {
            _ if ide.is_some()
                && parent.parent() == Some(Path::new(jetbrains::ROOT))
                && matches!(
                    p.file_name().and_then(|n| n.to_str()),
                    Some(
                        "plugins"
                            | "jdbc-drivers"
                            | "options"
                            | "settingsSync"
                            | "tasks"
                            | "workspace"
                            | "keymaps"
                            | "codestyles"
                            | "templates"
                            | "scratches"
                    )
                ) =>
            {
                Some("JetBrains · 하위 데이터")
            }
            "Library/Application Support/JetBrains" | "Library/Caches/JetBrains" => {
                Some("JetBrains · 버전별 데이터")
            }
            ".lmstudio/models" | ".omlx/models" => Some("모델 · 하위 폴더"),
            ".rustup/toolchains" => Some("Rust · 툴체인 버전"),
            ".sdkman/candidates" => Some("SDKMAN · 도구별 데이터"),
            _ => None,
        }
    } else {
        None
    };
    let mut f = if let Some(label) = dev.or(project).or(subgroup) {
        let mut f = new_finding(r, label, modified);
        f.evidence = format!("표준 경로 규칙 · {label}");
        f.confidence = "낮음";
        f.nested = depth > 1 || subgroup.is_some();
        (f.protection, f.advice) = if label.contains("모델") {
            (
                "모델 원본·공유 가중치 가능",
                "모델 관리 화면에서 버전과 사용 여부 확인",
            )
        } else if label.contains("캐시") || label.contains("빌드") || project.is_some() {
            (
                "활성 빌드 또는 오프라인 의존성",
                "사용 도구의 캐시·빌드 설정 검토",
            )
        } else if label.contains("Docker") || label.contains("VM") || label.contains("백업") {
            ("가상 디스크·볼륨·백업", "소유 앱의 저장 공간 설정 확인")
        } else {
            (
                "개발 환경·세션·사용자 데이터",
                "사용 중인 버전과 보존 필요성 확인",
            )
        };
        if f.size.is_some() && f.errors == 0 {
            f.status = "개발·AI"
        } else {
            f.status = "미측정·부분"
        }
        f
    } else if library && d.inventory {
        let label = match parent.to_str().unwrap_or_default() {
            "Library/Caches" => "앱 캐시",
            "Library/Logs" => "앱 로그",
            "Library/Preferences" => "환경설정",
            "Library/Containers" => "앱 컨테이너",
            "Library/Group Containers" => "공유 컨테이너",
            "Library/LaunchAgents" => "로그인 작업",
            "Library/Application Support" => "앱 지원 데이터",
            "Library/WebKit" => "웹 데이터",
            "Library/HTTPStorages" => "HTTP 저장소",
            _ => "저장된 상태",
        };
        let mut f = new_finding(r, label, modified);
        ownership(d, &mut f);
        f
    } else {
        return;
    };
    if let Some(e) = ide {
        jetbrains::classify(e, &mut f, r);
    }
    if let Some(reason) = r.reason {
        if matches!(
            reason,
            "시스템 관리 경로 보호" | "제외 경로" | "상위 경로 제외" | "링크 또는 특수 파일"
        ) {
            f.status = "보호";
            f.protection = "측정 대상에서 제외";
            f.advice = "보호 유지";
        }
        f.evidence = reason.to_string()
    } else {
        r.reason = Some(if f.status == "개발·AI" {
            f.category
        } else {
            f.status
        })
    }
    d.findings.push(f);
}

pub fn archive(d: &mut Diagnosis, path: &str, allocated: u64) {
    let root = if path.starts_with(".cargo/registry/cache/index.crates.io-")
        && path.ends_with(".crate")
    {
        ".cargo/registry"
    } else if path.starts_with(".gradle/caches/modules-2/files-2.1/") && path.ends_with(".jar") {
        ".gradle/caches"
    } else {
        return;
    };
    if allocated == 0 || path.contains('\u{fffd}') || path.chars().any(char::is_control) {
        return;
    }
    let top = d.archives.entry(root).or_default();
    let index = top.partition_point(|(size, _)| *size >= allocated);
    if index < 20 {
        top.insert(index, (allocated, path.to_owned()));
        top.truncate(20);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storage_core::{Application, Size};
    fn app() -> Application {
        Application {
            name: "Example".into(),
            id: "org.example.app".into(),
            version: "1".into(),
            path: "/Applications/Example.app".into(),
        }
    }
    fn classify(d: &Diagnosis, path: &str) -> Finding {
        let r = Row {
            path: path.into(),
            size: Some(Size::default()),
            ..Default::default()
        };
        let mut f = new_finding(&r, "test", None);
        ownership(d, &mut f);
        f
    }
    #[test]
    fn distinguish_shared_helpers_and_missing() {
        let mut d = Diagnosis {
            inventory: true,
            apps: vec![app()],
            ..Default::default()
        };
        let p = "Library/Preferences/org.example.app.plist";
        assert_eq!(classify(&d, p).status, "설치 앱 일치");
        for path in [
            "Library/Caches/org.example.app.helper",
            "Library/Group Containers/org.example.app",
            "Library/LaunchAgents/org.example.app.plist",
            "Library/Caches/Example",
        ] {
            assert_eq!(classify(&d, path).status, "보호");
        }
        d.apps.push(app());
        assert_eq!(classify(&d, p).status, "보호");
        d.apps.clear();
        d.inventory_errors = 1;
        let f = classify(&d, p);
        assert_eq!(f.status, "미확인 후보");
        assert!(f.evidence.contains("일부 미확인"));
        assert_eq!(f.confidence, "낮음");
    }
    #[test]
    fn roots_are_disjoint() {
        for scope in ["apps", "dev-ai", "diagnose", "containers", "project:test"] {
            let paths = roots(scope).unwrap().unwrap();
            for p in &paths {
                assert_eq!(paths.iter().filter(|q| p.starts_with(q)).count(), 1)
            }
        }
        assert!(roots("project:../test").is_err());
        assert!(system_data(Path::new("Library/Caches/com.apple.hidden")));
    }
}
