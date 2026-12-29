# Mac Storage Watch

**English** · [한국어](README.ko.md)

Mac Storage Watch shows where disk space goes on your Mac and what has grown since the previous scan. Run the macOS app or the Rust CLI, then explore the results in a local browser report.

**The current release supports manual scans and local history.** It reads file metadata and leaves scanned files untouched. Results stay on your Mac. You can build and run it without a server, an account, third-party Rust crates, or npm packages.

## Why this project exists

Free space alone tells you little about which build cache or developer tool has grown. The project started with three tasks. Measure one folder, distinguish allocated space from logical size, and compare two scans of the same scope.

After building the tool, choose one of these commands and run it before and after a build. Replace the example path with a path relative to your home directory.

```sh
target/release/storage-cli watch Projects/example/target
target/release/storage-cli watch Projects/example/node_modules
```

The report compares consecutive records. Scan the same folder twice in a row to see how its size changed.

## Getting started

Development and testing currently use macOS on Apple silicon. Install stable Rust and the macOS Command Line Tools before building. The app uses the AppleScript compiler and signing tools included with macOS.

```sh
git clone https://github.com/pranludi/mac-storage-watch.git
cd mac-storage-watch
./desktop/build.sh
open "target/release/Mac Storage Watch.app"
```

The app and reports currently use Korean labels.

1. Choose **빠른 스캔** (Quick scan) or **홈 아래 폴더 지정** (Specify a folder under your home directory). A full home scan requires an extra confirmation.
2. In the report that opens in your default browser, review allocated space, logical size, file count, and errors.
3. Select a path to explore its subfolders. You can search, filter by minimum size, sort, and switch between allocated and logical size.
4. Choose **최근 보고서 열기** (Open latest report) or pass a record number to the CLI to revisit a scan.

The build uses an ad hoc signature for local use. There is no notarized installer. To launch a quick scan directly, run the following command. The environment variable applies only to this launch.

```sh
open -n --env MSW_MANUAL_ACTION=quick "target/release/Mac Storage Watch.app"
```

## CLI

```sh
cargo build --release --offline --locked -p storage-cli
target/release/storage-cli doctor
target/release/storage-cli scan quick
target/release/storage-cli watch .cargo/registry
target/release/storage-cli scan Projects/example Projects/example/target
target/release/storage-cli status
target/release/storage-cli report 0
```

| Command | What it does |
| --- | --- |
| `doctor` | Show the default scope, exclusions, home volume, and storage location. |
| `scan [scope] [exclude ...]` | Measure files without modifying them and save a snapshot and HTML report. |
| `watch [scope] [exclude ...]` | Scan once and open the result in your browser. |
| `status` | List local record numbers, newest first. |
| `report [index]` | Open a saved record. The default is the latest record, numbered 0. |

Use `quick` for Cargo caches, Rust toolchains, the npm cache, and Xcode DerivedData. Use `home` to scan your entire home directory. For a custom scope, specify a home-relative path. Press Ctrl+C to cancel a CLI scan.

## Reading the results

- **Unmeasured (미측정)** means the size is unknown. A missing path or denied access makes the scan partial.
- **Allocated space (할당량)** is an estimate based on filesystem blocks. APFS clones, shared blocks, and snapshots can affect how much space you could reclaim.
- **Omitted rows (목록 생략)** still count toward the total. Scan a specific folder again to inspect it in more detail.
- **Privacy** matters because JSON and HTML files in `~/Library/Application Support/MacStorageWatch-Rust/` may contain sensitive paths. Keep original reports and screenshots out of public issues.

## Long-term goal

Help people trace when and why storage use grows, compare changes across devices while sharing minimal information, and make informed decisions about managing their files. Automatic cleanup and remote command execution are outside the current feature set.

[Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Security and privacy](SECURITY.md) · [Verification](docs/verification.md)
