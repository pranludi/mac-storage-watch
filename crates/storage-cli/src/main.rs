use std::{env, fs, io, process::Command};
use storage_platform::{EXCLUDED, QUICK, home, lock};
use storage_store::{directory, history, report, save};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let home = home()?;
    let dir = directory(&home);
    let action = args.next().unwrap_or_default();
    match action.as_str() {
        "scan" | "watch" => {
            let scope = args.next().unwrap_or_else(|| "quick".into());
            let _lock = lock(&dir)?;
            let s = storage_scan::run(&home, &scope, &args.collect::<Vec<_>>(), &|n, ms| {
                if n.is_multiple_of(25000) {
                    eprintln!("{n}개 확인 · {ms} ms · Ctrl+C 취소")
                }
                true
            })?;
            let dest = save(&dir, &scope, &s)?;
            println!("{}", fs::read_to_string(dest.join("summary.txt"))?);
            for r in s.rows.iter().filter(|r| {
                r.path == scope
                    || r.path == "."
                    || scope == "quick" && QUICK.contains(&r.path.as_str())
            }) {
                println!("{r:?}")
            }
            let file = report(&dir, 0)?;
            println!("{}", file.display());
            if action == "watch" {
                open(&file)?
            }
        }
        "status" => {
            for (i, p) in history(&dir)?.iter().enumerate() {
                println!("[{i}] {}", fs::read_to_string(p.join("summary.txt"))?)
            }
        }
        "report" => {
            let index = args.next().unwrap_or_default();
            let index = if index.is_empty() {
                0
            } else {
                index.parse().map_err(io::Error::other)?
            };
            let file = report(&dir, index)?;
            println!("{}", file.display());
            open(&file)?
        }
        "doctor" => println!(
            "{} {}\nvolume(total,free)={:?}\nquick={QUICK:?}\nexcluded={EXCLUDED:?}\ndata={}",
            env::consts::OS,
            env::consts::ARCH,
            storage_platform::volume(&home)?,
            dir.display()
        ),
        _ => println!(
            "storage-cli scan [quick|home|RELATIVE_PATH] [EXCLUDE ...]\n  watch   같은 스캔 후 로컬 보고서 열기\n  status  최근 기록 목록\n  report [INDEX]  기존 기록 열기 (기본 0)\n  doctor  범위와 볼륨 확인\nCtrl+C 취소 · 자동 실행 및 공유 없음"
        ),
    }
    Ok(())
}
fn open(file: &std::path::Path) -> io::Result<()> {
    if Command::new("/usr/bin/open").arg(file).status()?.success() {
        Ok(())
    } else {
        Err(io::Error::other("보고서 열기 실패"))
    }
}
