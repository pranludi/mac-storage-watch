# Phase 1–4 architecture

**English** · [한국어](ARCHITECTURE.ko.md) · [README](README.md)

The Cargo workspace depends only on its own crates. It uses the Rust standard library and tools included with macOS. Optional Docker summaries require an existing Docker Desktop CLI.

- `storage-core` defines allocated space, logical size, path errors, and comparison rules.
- `storage-platform` handles the home directory, exclusions, file flags, volume statistics from `df -kP`, and file locking.
- `storage-scan` walks sorted paths sequentially. It computes totals across the entire subtree. The HTML summary prioritizes the first two levels, directories, large files, and errors after 5,000 rows. After 30,000 rows it retains only roots and required ancestors. It measures allocated bytes with `st_blocks × 512` and logical bytes with `st_size`. It counts hard links to the same inode on the same device once.
- `storage-store` uses `uuidgen` for device and scan IDs. It completes a temporary directory under an owner-only folder before renaming it. Interrupted scans leave hidden directories that history ignores and the app retains.
- `storage-cli` runs manual scans and retrieves history. `desktop` contains a Swift AppKit window and local HTML report. The report makes no external requests.
- `storage-transport` defines an interface for future summary transfers. There is no active connection. Linux support will require isolating and testing platform paths, UUID generation, volume measurements, and file flags.

## Local JSON format

Schema 1 of `snapshot.json` is for local use. The `at` field holds Unix time in milliseconds. The `volume` array holds total and available bytes on the home volume.

The `total` array and each entry in `rows` use the same field order. The fields are home-relative path, allocated bytes, logical bytes, file count, error count, skipped count, directory flag, and optional reason. Unknown measurements use `null`. Parent totals already include their children.

The report shows a change only when consecutive scans have matching scopes, methods, devices, and skipped counts, and both have measured totals and no errors. Equal skipped counts do not guarantee that the same entries were skipped.

The `omitted` field counts entries whose detail rows were left out. A report includes the selected record and up to 11 older records. It always includes the selected record and stops before another record would push the combined JSON above 24 MiB. This limit leaves the original history intact.

## Desktop scan and detail pages

The app runs the bundled Rust CLI as a child process. Rust reports visited entries and elapsed milliseconds through a pipe. Cancelling closes the control pipe. The scanner checks for cancellation during traversal and again before publishing. Only a positive response from the app starts the save. A normal cancellation discards the private staging file.

Both CLI and app scans stream entries into `details.msw`. The MSW1 header points to a root index. Each folder index contains the count and offsets of length-prefixed JSON pages of up to 100 rows. The app reads the selected index and page without decoding the whole tree or rescanning. Directory sorting still uses memory proportional to the entries being sorted. The file grows with the number and length of paths.

## Phase 2 diagnostic pipeline

The scanner merges overlapping roots before walking them. It collects findings independently of the capped explorer rows. The optional `diagnosis` object contains apps, inventory error counts, findings, missing IDs, and an optional Docker summary. Each finding includes evidence, confidence, protection guidance, and the entry modification time in Unix seconds when available. A nested row contributes to its parent. Docker daemon sizes use separate accounting.

Inventory covers `/Applications`, `/System/Applications`, and `~/Applications` through two levels of subfolders. A unique bundle ID can link a Library entry to an app after removing a known file suffix. Shared groups, launch agents, duplicate IDs, and possible helpers stay protected. Unmatched ID-like names are low-confidence leads. The report compares the latest matching `inventory.ids` only when both lists are nonempty and complete for the same method, scope, and exclusions. Moving an app can also make an ID disappear.

Developer categories use conventional paths. A version directory or model folder does not establish which runtime is active. The scanner does not hash models, inspect sessions, or infer recoverable space.

## Storage trends

The app launches the Rust CLI in a separate process. It reads snapshots newest first and atomically replaces `trends.html` in the private store. The ordinary report's 12-record cap does not apply. Full snapshots share a 48 MiB budget. For records larger than the remaining budget the reader keeps totals from the first line of schema 1 and omits path analysis.

The browser separates records by device, scope and method. Local calendar dates map to day numbers to avoid daylight saving offsets. Comparisons require measured values, zero errors and equal skip counts on both sides. Equal counts can still hide different exclusions. Common paths meeting these requirements in adjacent records remain visible even when overall totals cannot be compared.

The browser supplements summary rows with diagnostic findings and ranks up to eight growing paths. Overlapping ancestors and descendants compete by increase, with the more specific path winning ties. Child growth is shown as context. Missing paths never imply zero bytes.

## Cleanup review and estimates

The `review` command reuses the trend reader and its 48 MiB detail budget. It generates a separate `review.html`. Summary-only records yield no candidates. Each snapshot supplies diagnostic findings and designated paths. During a partial scan, a path can still qualify if both sizes are known and its own error and skip counts are zero.

Designated paths include the Cargo registry, Gradle caches, Homebrew cache, Xcode DerivedData, JetBrains caches and npm's `_cacache`. Project scans consider only the specified project's `target` and `node_modules`. App caches require a matching bundle ID and an inventory without errors. Ambiguous paths, nested findings and uncertain ownership stay out of estimates.

Selections live in browser memory. The calculation processes shorter paths first and counts a selected ancestor and its descendants only once. Hard-link attribution depends on which path the scanner counted first. Risk labels prompt review of recovery costs.

## JetBrains inspection

The `jetbrains` scope measures `Library/Application Support/JetBrains` under the home directory. Known product folders are matched by year and release number against standard bundle IDs, names and versions. Patch numbers are ignored. Spotlight supplies additional installation evidence. The shared jetbrainsd helper does not represent an IDE. Executable names and user services are point-in-time evidence. Custom install locations, redirected settings and incomplete indexing can affect classification.

For recognized version folders and classified children, `modified` is the latest regular-file modification observed in the subtree. Age bands start at 30, 90, 180 and 365 days. Missing or future times put plugins on hold. The 90-day review threshold cannot establish inactivity. A different installed version may still warrant review. Parent totals, settings, JDBC drivers, task history and shared tools remain protected. Plugin estimates never include a second copy of their parent totals.

## Offline analysis export

`desktop/package.js` projects selected entries into fixed fields and builds a script-free dashboard. History uses relative days. `plan.js` invalidates the preview on changes and passes the confirmed strings to `zip.js` for a local ZIP download using stored UTF-8 entries, CRC-32 and fixed filenames. No AI client is embedded.
