# Mac Storage Watch

**English** · [한국어](README.ko.md)

Mac Storage Watch shows where disk space goes on your Mac and what has grown since the previous scan. Run the macOS app or the Rust CLI, then explore the results in the native window or a local browser report.

**The current release supports manual scans and local history.** It reads file metadata and leaves scanned files untouched. Results stay on your Mac. You can build and run it without a server, an account, third-party Rust crates, or npm packages.

## Download and first launch

**[Download Mac Storage Watch v0.6.0](https://github.com/pranludi/mac-storage-watch/releases/download/v0.6.0/Mac-Storage-Watch-v0.6.0-arm64.zip)** · Apple silicon (M series) · macOS 13 or later

1. Download the ZIP. No developer tools are required.
2. Extract the ZIP, drag **Mac Storage Watch.app** to **Applications**, then double-click it.
3. Once the app opens, choose **빠른 스캔** (Quick scan) → **스캔 시작** (Start scan) → **보고서 열기** (Open report).

<details>
<summary><strong>If macOS blocks the first launch · View four screenshots</strong></summary>

Version 0.6.0 is ad hoc signed and has no Apple notarization. Proceed only if you trust the source and have verified the official download. Stop if macOS reports malware or a damaged file. The screenshots show macOS in Korean.

**1. Click Done (완료)** on the initial warning.

![Initial warning that Apple cannot verify the app, with Done at the bottom](docs/first-launch/blocked.png)

If you have the original ZIP, run this command in Terminal and compare the result with the [published SHA-256 checksum](https://github.com/pranludi/mac-storage-watch/releases/download/v0.6.0/SHA256SUMS.txt). Stop if they differ.

```sh
shasum -a 256 ~/Downloads/Mac-Storage-Watch-v0.6.0-arm64.zip
```

**2. Open System Settings → Privacy & Security → Security.** Click **Open Anyway (그래도 열기)** next to Mac Storage Watch. Leave the general app policy unchanged.

![Security settings with Open Anyway beside the blocked Mac Storage Watch app](docs/first-launch/privacy-security.png)

**3. Check the app name** in the confirmation dialog and click **Open Anyway (그래도 열기)**.

![Confirmation dialog with Open Anyway in the middle](docs/first-launch/confirm.png)

**4. If macOS requests authentication**, use Touch ID or click **Use Password… (암호 사용…)** and authenticate as an administrator in the system dialog.

![macOS prompt offering Touch ID or an administrator password](docs/first-launch/authenticate.png)

Wording and prompt order can vary by macOS version. See [Apple’s guide to opening apps](https://support.apple.com/en-us/102445).

</details>

## Why this project exists

Free space alone tells you little about which build cache or developer tool has grown. The project started with three tasks. Measure one folder, distinguish allocated space from logical size, and compare two scans of the same scope.

After building the tool, choose one of these commands and run it before and after a build. Replace the example path with a path relative to your home directory.

```sh
target/release/storage-cli watch Projects/example/target
target/release/storage-cli watch Projects/example/node_modules
```

The report compares consecutive records. Scan the same folder twice in a row to see how its size changed.

## Build from source

Development and testing currently use macOS on Apple silicon. Install stable Rust and the macOS Command Line Tools before building. The app targets macOS 13 or later and uses the Swift compiler, AppKit, and local signing tools.

```sh
git clone https://github.com/pranludi/mac-storage-watch.git
cd mac-storage-watch
./desktop/build.sh
open "target/release/Mac Storage Watch.app"
```

The app and reports currently use Korean labels.

1. Choose **빠른 스캔** (Quick scan), **폴더 지정** (home-relative folder), or **홈 전체 심층 스캔** (entire home, with confirmation). Enter optional home-relative exclusions and click **스캔 시작** (Start scan).
2. Watch the actual entry count and elapsed time. The total is unknown during traversal. Click **취소** (Cancel) before saving begins to stop without adding a record. A pending filesystem operation can delay cancellation.
3. Double-click a folder marked **›** or choose **폴더 열기**. Each page shows up to 100 entries. Use **이전** and **다음**, or enter a page number and click **쪽 이동**. **상위 폴더** returns to the previous directory and page.
4. Select a measured entry and click **Finder에서 보기** to reveal it in Finder. If the path has changed, rescan. The app never launches the selected file.
5. **최근 기록** reloads the latest local scan. **보고서 열기** opens the browser summary for search, sorting, size filters, and history. Older scans without a detail file retain their HTML report. Use the CLI to open earlier reports.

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

## Phase 2 · Read-only diagnostics

Select a scope and press **스캔 시작**. The app opens the local report when a diagnostic scan finishes. Use the status buttons and search field to narrow the results. The native window retains folder browsing and Finder reveal.

| App menu | CLI scope | Coverage |
| --- | --- | --- |
| 통합 진단 | `diagnose` | App data and developer/AI paths in a single traversal of each root |
| 앱 잔여물 | `apps` | Application inventory and eight user Library locations |
| 앱 컨테이너 | `containers` | Containers and Group Containers, separately selected because macOS may request access |
| 개발·AI | `dev-ai` | Toolchains, caches, virtual disks, IDE data, local models, sessions, worktrees, and backups |
| 프로젝트 빌드 | `project:PATH` | Only `target` and `node_modules` in one home-relative project |

```sh
open -n --env MSW_MANUAL_ACTION=diagnose "target/release/Mac Storage Watch.app"
target/release/storage-cli watch apps
target/release/storage-cli watch dev-ai
target/release/storage-cli watch project:Projects/example
```

**미확인 후보** means the name resembles a bundle ID but no app match was found. A helper, command-line tool, or app installed elsewhere may still use the data. **설치 목록에서 사라짐** means an ID disappeared between comparable inventories. Neither label establishes that deletion is safe. Review evidence, confidence, protection reasons, and modification time before deciding what to investigate. There is no cleanup action.

The report distinguishes allocated and logical bytes, including sparse Docker images. The optional local Docker summary is separate from filesystem totals. Nested rows such as IDE versions are already included in parent totals. Diagnostic scopes skip absent optional roots. A missing size stays unknown. See [diagnostic rules](ARCHITECTURE.md) and [privacy boundaries](SECURITY.md).

## Phase 3 · Storage trends

Click **변화 추적** (Storage trends) in the app to open a local report from saved history. This does not trigger a scan. You can also use the command line.

```sh
open -n --env MSW_MANUAL_ACTION=trends "target/release/Mac Storage Watch.app"
target/release/storage-cli trends
target/release/storage-cli trends --no-open
```

1. Choose a scope. Each device, scope, method and exclusion set has its own series.
2. Select **일별** (day), **주별** (week), **월별** (month) or **스캔별** (scan). Each calendar period uses its last observation in the browser's local time. Weeks start on Monday. A single day of history opens in scan mode.
3. Choose allocated or logical bytes and set the spike threshold. The default is an increase of at least 1,024 MiB over the preceding period. A missing period or a period measured only under other conditions breaks the comparison.
4. Select a row to inspect growing paths and their children. Partial measurements suppress overall spike detection. Growth in a common path is a lead for investigation.

Scans remain manual. Repeat the same scope on different days to build history. Use `--no-open` to generate the report without launching a browser.

## Phase 4 · Read-only cleanup review

Click **정리 후보 검토** (Cleanup review) and choose a saved snapshot. Use a combined diagnostic for multiple tools or a project scan for one project's build outputs. Opening the review does not rescan the disk.

```sh
open -n --env MSW_MANUAL_ACTION=review "target/release/Mac Storage Watch.app"
target/release/storage-cli review
target/release/storage-cli review --no-open
```

- Read the rebuild, download and offline-use risks in **후보** (Candidates). Check items manually. Clear search in **선택** (Selected) to see every selection.
- **보류** (On hold) needs better measurements or ownership evidence. **보호** (Protected) includes models, sessions, virtual disks and backups. Both groups stay out of estimates.
- **예상 확보 용량** shows a planning range from zero to the selected allocated bytes after removing overlaps. Logical size is separate. Shared blocks, snapshots and cache regeneration affect actual savings.
- **선택 초기화** (Reset) or switching records clears the selection. There is no command to delete data or run cleanup.

### File review and AI assistance

On v0.4.0, open **정리 후보 검토** (Cleanup review) and append only the tool type, approximate allocation and risk to the following prompt. Keep raw reports and paths private.

```text
Review only the supplied summary. Do not execute commands, access or modify files, or transmit data.
Classify each item as reviewable, needs verification, or keep. Give reasons and risks in a table.
Ask about active jobs, offline use and download availability. Suggest tool-managed options.
Defer uncertain items and omit deletion commands. Allocated size may differ from actual savings.
Example | Build cache | 500 MiB | Medium
```

**New in v0.5.0** · Run a new combined or developer/AI scan and open **정리 후보 검토**.

1. Expand **패키지 파일 검토** to inspect up to 20 of the largest Gradle dependency JARs and 20 Cargo crates.io archives by allocation. Only single-link regular files in caches with no errors or skips qualify. Their sizes already count toward parent totals.
2. Select candidates, then use **AI 에이전트 검토 요청 → 요청문 전체 선택 → ⌘C** to copy a Korean prompt. It omits paths and filenames. Check whether tool names or sizes are sensitive before sharing. The app makes no AI service calls.

Size and modification time cannot prove a file is unused. Check the owning tool's cache policy before considering any changes to individual dependencies.

## v0.6.0 · JetBrains inspection

1. Select **JetBrains 정밀 진단** and **스캔 시작** for a fresh scan. Combined, app and developer/AI scans also inspect the same location when reached. Older records lack the new evidence.
2. Open **정리 후보 검토 → 플러그인** to see sizes by IDE version, installation and activity evidence, and latest file modification times. The **JetBrains** tab also covers settings, task history, drivers and shared components.
3. Previous, page and next controls appear above diagnostic and review lists. Each page expands to fit its rows without an inner scrollbar. Choose **페이지당 → 전체** to show all filtered rows. Long lists use normal page scrolling.
4. **AI 검토만** adds a held item's evidence to the prompt without increasing estimated savings. Review the tool family, allocation, age band and installation evidence before copying.

Matching installations or activity trigger protection. Incomplete inventories or failed checks put items on hold. Only fully measured plugins unchanged for at least 90 days with no matching version or activity after cross-checks can enter review. Custom plugins and settings can be difficult to restore. There is no deletion action.

```sh
open -n --env MSW_MANUAL_ACTION=jetbrains "target/release/Mac Storage Watch.app"
target/release/storage-cli watch jetbrains
target/release/storage-cli review
```

## v0.7.0 · AI Analysis Package (source build)

Open **정리 후보 검토 · AI**, select candidates or **AI 검토만** entries, then go to **AI 분석 패키지**. Generating a Korean request and package requires no AI account or API key. Held entries stay out of the estimate.

| Mode | How to start |
| --- | --- |
| 일반 AI · Summary only | Use **요청문 전체 선택 → ⌘C** and paste into a fresh ChatGPT, Claude or Gemini conversation. The request contains context for review without file access. |
| 로컬 Agent · Local | For Codex or Claude Code with read access on this Mac, extract the ZIP and specify `analysis-request.md` and only the JSON needed. The request asks for a metadata check of supplied paths. |
| 심층 조사 · In-depth | For uncertain installations or project dependencies, review the proposed investigation and approve its scope first. |

1. Optionally include tool families, scan totals, IDE product and version, app count or up to 12 records including the current one with the same device, scope and method.
2. Choose **분석 자료 미리보기** and expand each file to inspect its contents. The eight defaults are a README, agent instructions, request, static dashboard and JSON for environment, summary, candidates and limitations. App count and history each add one JSON file.
3. Confirm the sharing scope and choose **패키지 저장 (.zip)**. Changes to selections or settings require another review. If ZIP attachments are unavailable, paste just the request.

**ZIP files are unencrypted.** Paths are off by default. Only local and in-depth modes allow home-relative paths. Project build paths require separate consent in in-depth mode. Keep `-PRIVATE.zip` archives on this Mac. A local agent may use a remote model. Never share original reports.

## Reading the results

- **Unmeasured (미측정)** means the size is unknown. Denied access or a missing required path makes the scan partial.
- **Allocated space (할당량)** is an estimate based on filesystem blocks. APFS clones, shared blocks, and snapshots can affect how much space you could reclaim.
- **Omitted rows (목록 생략)** in the HTML summary still contribute their measured sizes. Browse the latest scan in the native app for the full list.
- **Privacy** matters because JSON, HTML, and detail files in `~/Library/Application Support/MacStorageWatch-Rust/` may contain sensitive paths. Keep original reports and screenshots out of public issues.

## Long-term goal

Help people trace when and why storage use grows, compare changes across devices while sharing minimal information, and make informed decisions about managing their files. Automatic cleanup and remote command execution are outside the current feature set.

[Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Security and privacy](SECURITY.md) · [Verification](docs/verification.md)

## Contributing

Open a pull request from a feature branch into `main`. Use synthetic data for examples and test results.
