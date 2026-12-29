//! Optional aggregate read on a running, local Docker Desktop socket.
//! Never use PATH discovery, inherited remote endpoints, or an auto-start command.
use std::{
    env, fs,
    io::{self, Read},
    os::unix::fs::FileTypeExt,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
const CLI: &str = "/Applications/Docker.app/Contents/Resources/bin/docker";

fn query(
    home: &Path,
    args: &[&str],
    active: &mut impl FnMut() -> bool,
) -> io::Result<Option<String>> {
    let Ok(mut job) = Command::new(CLI)
        .env_clear()
        .env("HOME", home)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Ok(None);
    };
    let start = Instant::now();
    loop {
        match job.try_wait()? {
            Some(status) if status.success() => {
                let mut text = String::new();
                job.stdout
                    .take()
                    .unwrap()
                    .take(4096)
                    .read_to_string(&mut text)?;
                return Ok(Some(text.trim().into()));
            }
            Some(_) => return Ok(None),
            None => (),
        }
        let cancelled = !active();
        if cancelled || start.elapsed() > Duration::from_secs(5) {
            let _ = job.kill();
            let _ = job.wait();
            if cancelled {
                return Err(io::Error::other("스캔 취소됨"));
            }
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(75));
    }
}
fn local(endpoint: &str, socket: &Path) -> bool {
    endpoint == "unix:///var/run/docker.sock" || endpoint == format!("unix://{}", socket.display())
}
pub(super) fn summary(home: &Path, mut active: impl FnMut() -> bool) -> io::Result<String> {
    if !Path::new(CLI).is_file() {
        return Ok("Docker Desktop CLI 미확인".into());
    }
    if [
        "DOCKER_HOST",
        "DOCKER_CONTEXT",
        "DOCKER_CONFIG",
        "DOCKER_TLS_VERIFY",
    ]
    .iter()
    .any(|k| env::var_os(k).is_some())
    {
        return Ok("Docker 환경 재정의 · 연결 생략".into());
    }
    let socket = home.join(".docker/run/docker.sock");
    if !socket
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_socket())
        || socket.canonicalize().ok().as_ref() != Some(&socket)
    {
        return Ok("로컬 Docker 소켓 미확인 · 연결 생략".into());
    }
    let Some(endpoint) = query(
        home,
        &[
            "context",
            "inspect",
            "--format",
            "{{.Endpoints.docker.Host}}",
        ],
        &mut active,
    )?
    else {
        return Ok("Docker 컨텍스트 미확인".into());
    };
    if !local(&endpoint, &socket)
        || (endpoint == "unix:///var/run/docker.sock"
            && fs::canonicalize("/var/run/docker.sock").ok().as_ref() != Some(&socket))
    {
        return Ok("로컬 전용 조건 불충족 · 연결 생략".into());
    }
    let host = format!("unix://{}", socket.display());
    let result = query(
        home,
        &[
            "--host",
            &host,
            "system",
            "df",
            "--format",
            "{{.Type}} · {{.Size}}",
        ],
        &mut active,
    )?;
    Ok(result
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "데몬 미응답 또는 조회 실패".into()))
}
#[test]
fn refuse_nonlocal() {
    let p = Path::new("/example/.docker/run/docker.sock");
    assert!(!local("ssh://example", p));
    assert!(!local("unix:///tmp/unknown.sock", p));
    assert!(!local("tcp://localhost", p));
    assert!(local("unix:///example/.docker/run/docker.sock", p))
}
