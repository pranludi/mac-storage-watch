# Local verification

**English** · [한국어](verification.ko.md) · [README](../README.md)

Run these commands from the repository root. The report and detail checks use Node.js built-in modules.

```sh
cargo fmt --check
cargo clippy --workspace --offline --all-targets -- -D warnings
cargo test --workspace --offline --locked
node desktop/test.mjs
./desktop/build.sh
codesign --verify --deep --strict "target/release/Mac Storage Watch.app"
```

The Rust tests cover sparse files, hard links, symbolic links, spaces and Unicode in paths, permission errors, missing paths, cancellation, scan locking, history, and string escaping. The mount boundary test uses simulated device numbers.

## Check the desktop app

1. Choose **빠른 스캔** (Quick scan), click **스캔 시작** (Start scan), then **보고서 열기** (Open report) after saving. To exercise the same scan from a command, use the manual launch option in the README.
2. Confirm that the directory containing the report in your browser matches the latest record ID shown by `storage-cli status`.
3. Compare the allocated bytes, logical bytes, file count, and errors in the `total` array of `snapshot.json` with the displayed values. Available volume space reflects the time of the scan.
4. Open at least three directory levels, then use **상위 폴더** (Parent folder) and **전체 보기** (Show all). A missing path should appear as **미측정** (Unmeasured).
5. Scan the same folder twice in succession and check the change. Changing the scope or encountering errors should disable the comparison.
6. Close the app, reopen it, and choose **최근 기록** (Latest scan) to confirm the result persists.

Keep real paths and measurements out of the repository.

## App integration test

```sh
./desktop/integration.sh
```

Run in a logged-in macOS GUI session. A separate test app creates 5,201 fixture files under `target/`. It calls the actual AppKit controller directly with the bundled CLI to check progress, cancellation after at least 1,024 entries, absence of a cancelled record, restart, direct navigation to page 53, previous/next and parent navigation, and rejection of a symlink replacement. Confirm that Finder selects `sample-5200.txt`. The detail verifier reads the entire test index file into memory and checks page sizes and totals.

## Check read-only diagnostics

1. Run **통합 진단**. Compare the installation count with `diagnosis.apps` in the latest snapshot. Check that an incomplete inventory suppresses missing-ID comparisons.
2. Choose **설치 목록** and open an ID match. Verify the count against the exact ID, including when another ID shares its prefix. Inspect **미확인 후보** for evidence and a warning about uncertainty.
3. Filter **개발·AI**, search for a tool, and clear the search. Check paging beyond the default five results. Compare allocated and logical sizes separately. Keep nested entries and Docker daemon totals out of the sum.
4. Run **프로젝트 빌드** on a test project with files in `target`, `node_modules`, and `src`. Only the first two directories should appear. Confirm the original files remain unchanged.

Use synthetic data for published tests. The report tests cover literal markup in app names, filtering, paging, and exact ID links. Rust tests cover ambiguous IDs, helpers, protected locations, scope overlap, and rejection of nonlocal Docker endpoints.

## Verify storage trends

```sh
./desktop/build.sh
node desktop/test-trends.mjs
TZ=America/Los_Angeles node desktop/test-trends.mjs
```

The test builds a real CLI report from 16 synthetic snapshots in a temporary home under `target`. It runs the embedded scripts and covers year boundaries, leap day, daylight saving time, gaps, other scopes, partial scans, overlapping paths, threshold changes and metric selection.

Open **변화 추적** in the app and switch between all four modes. Check that the final observation represents each period. With no comparable pair, spike counts should display **비교 불가** (unavailable). Compare snapshot counts and checksums before and after opening the report.

## Verify cleanup review

```sh
./desktop/build.sh
node desktop/test-review.mjs
```

The test generates a real CLI report from synthetic records. It covers errors and missing measurements, incomplete inventories, path overlap, project scope, search and clearing selections across snapshots.

Open **정리 후보 검토** in the app and select candidates one at a time. Compare the upper estimate with the selected allocated bytes. Verify that items on hold and protected entries cannot be selected. Reset and compare source snapshot checksums before and after review.

## Verify JetBrains inspection

1. Run the dedicated scope and open cleanup review. Compare plugin counts and allocations per status against the snapshot. Protected entries must remain unselectable.
2. Use previous, next and show all above the list. Confirm rows expand without inner scrolling and selections survive filtering and paging.
3. Select a held entry for AI review only. Check that the prompt explains the hold and the estimate stays unchanged. Switch snapshots to clear selections and the prompt.
4. Run Rust tests for same and different versions, activity, missing evidence and the 90-day boundary. Publish only synthetic examples.

## v0.7.0 · Analysis package

After building, run `node desktop/test-review.mjs` and `node desktop/test-package.mjs`. Select a held plugin, enable paths in local mode and preview. Switch to summary mode and verify that paths and approval clear. Preview again, confirm, save and check the ZIP with `unzip -t`. Compare the extracted files to the preview. Use synthetic records for any shared screenshots.
