//! Limit the effect of a blocked macOS directory-open request. Reuse one
//! worker for normal requests, retire it on timeout and cap stalled workers.
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};
type Reply = mpsc::Sender<io::Result<fs::ReadDir>>;
#[derive(Default)]
pub(super) struct Reader {
    requests: Option<mpsc::Sender<(PathBuf, Reply)>>,
    stalled: usize,
}
impl Reader {
    pub fn open(&mut self, path: &Path, active: impl Fn() -> bool) -> io::Result<fs::ReadDir> {
        if self.stalled >= 4 {
            return Err(io::Error::other("폴더 열기 대기 한도 초과 · 진단 중단"));
        }
        let worker = self.requests.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<(PathBuf, Reply)>();
            thread::spawn(move || {
                for (path, reply) in rx {
                    let _ = reply.send(fs::read_dir(path));
                }
            });
            tx
        });
        let (tx, rx) = mpsc::channel();
        worker
            .send((path.to_owned(), tx))
            .map_err(|_| io::Error::other("directory reader stopped"))?;
        for _ in 0..30 {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(_) if !active() => {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "스캔 취소됨"));
                }
                Err(_) => (),
            }
        }
        self.stalled += 1;
        self.requests = None;
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "폴더 조회 시간 초과",
        ))
    }
    pub fn exhausted(&self) -> bool {
        self.stalled >= 4
    }
}
