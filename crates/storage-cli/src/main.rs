use std::{env, fs, io, process::Command};
use storage_platform::{EXCLUDED, QUICK, home, lock};
use storage_store::{details::Writer, directory, history, report, save_with_details};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let home = home()?;
    let dir = directory(&home);
    let action = args.next().unwrap_or_default();
    match action.as_str() {
        "scan" | "watch" | "desktop" => {
            let scope = args.next().unwrap_or_else(|| "quick".into());
            let _lock = lock(&dir)?;
            let desktop = action == "desktop";
            let control = desktop.then(|| {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let mut input = String::new();
                    let _ = io::stdin().read_line(&mut input);
                    let _ = tx.send(input.trim() == "commit");
                });
                rx
            });
            let mut pages = Writer::new(&dir)?;
            let last = std::cell::Cell::new(0);
            let scan = storage_scan::run_detailed(
                &home,
                &scope,
                &args.collect::<Vec<_>>(),
                &|n, ms| {
                    if let Some(rx) = &control {
                        if !matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)) {
                            return false;
                        }
                        if n == 1 || n == 1024 || ms >= last.get() + 100 {
                            println!("progress {n} {ms}");
                            last.set(ms);
                        }
                    } else if n.is_multiple_of(25000) {
                        eprintln!("{n}개 확인 · {ms} ms · Ctrl+C 취소")
                    }
                    true
                },
                &mut |depth, r| pages.push(depth, r),
            );
            let s = scan?;
            if let Some(rx) = control {
                println!("ready {} {}", s.visited, s.elapsed_ms);
                if rx.recv() != Ok(true) {
                    return Err(io::Error::other("스캔 취소됨"));
                }
            }
            let dest = save_with_details(&dir, &scope, &s, Some(pages))?;
            if desktop {
                println!(
                    "saved {} {} {}",
                    dest.file_name().unwrap().to_string_lossy(),
                    s.visited,
                    s.summary.errors
                );
                report(&dir, 0)?;
                return Ok(());
            }
            println!("{}", fs::read_to_string(dest.join("summary.txt"))?);
            if let Some(d) = &s.diagnosis {
                println!(
                    "앱 {}개 · 목록 오류 {}개 · 진단 {}건",
                    d.apps.len(),
                    d.inventory_errors,
                    d.findings.len()
                );
                let mut findings = d.findings.iter().collect::<Vec<_>>();
                findings.sort_by_key(|f| std::cmp::Reverse(f.size.map(|n| n.allocated)));
                for f in findings.iter().take(15) {
                    println!(
                        "{} · {} · {:?} B · {:?} · {:?}",
                        f.category,
                        f.status,
                        f.size.map(|n| n.allocated),
                        f.path,
                        f.evidence
                    )
                }
            }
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
        "trends" | "review" => {
            let file = if action == "review" {
                storage_store::trends::review(&dir)?
            } else {
                storage_store::trends::trends(&dir)?
            };
            println!("{}", file.display());
            if args.next().as_deref() != Some("--no-open") {
                open(&file)?;
            }
        }
        "status" => {
            use std::io::Write;
            let mut out = io::stdout().lock();
            for (i, p) in history(&dir)?.iter().enumerate() {
                if let Err(error) =
                    writeln!(out, "[{i}] {}", fs::read_to_string(p.join("summary.txt"))?)
                {
                    if error.kind() == io::ErrorKind::BrokenPipe {
                        break;
                    }
                    return Err(error);
                }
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
            "storage-cli scan [quick|home|diagnose|apps|containers|dev-ai|jetbrains|project:PATH|RELATIVE_PATH] [EXCLUDE ...]\n  watch   같은 스캔 후 로컬 보고서 열기\n  review [--no-open]  정리 후보 검토 및 예상 확보량\n  trends [--no-open]  저장 공간 변화 추적\n  status  최근 기록 목록\n  report [INDEX]  기존 기록 열기 (기본 0)\n  doctor  범위와 볼륨 확인\nCtrl+C 취소 · 자동 실행 및 공유 없음"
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
