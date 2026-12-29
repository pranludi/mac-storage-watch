# Phase 1 architecture

**English** · [한국어](ARCHITECTURE.ko.md) · [README](README.md)

The Cargo workspace depends only on its own crates. It uses the Rust standard library and tools included with macOS.

- `storage-core` defines allocated space, logical size, path errors, and comparison rules.
- `storage-platform` handles the home directory, exclusions, file flags, volume statistics from `df -kP`, and file locking.
- `storage-scan` walks sorted paths with a single worker. It computes totals across the entire subtree. It keeps the first two levels below each root. For deeper entries, after 5,000 rows it prioritizes directories, large files, and errors. After 30,000 rows it retains only required rows and ancestors. It measures allocated bytes with `st_blocks × 512` and logical bytes with `st_size`. It counts hard links to the same inode on the same device once.
- `storage-store` uses `uuidgen` for device and scan IDs. It completes a temporary directory under an owner-only folder before renaming it. Interrupted scans leave hidden directories that history ignores and the app retains.
- `storage-cli` runs manual scans and retrieves history. `desktop` contains the AppleScript launcher and local HTML report. The report makes no external requests.
- `storage-transport` defines an interface for future summary transfers. There is no active connection. Linux support will require isolating and testing platform paths, UUID generation, volume measurements, and file flags.

## Local JSON format

Schema 1 of `snapshot.json` is for local use. The `at` field holds Unix time in milliseconds. The `volume` array holds total and available bytes on the home volume.

The `total` array and each entry in `rows` use the same field order. The fields are home-relative path, allocated bytes, logical bytes, file count, error count, skipped count, directory flag, and optional reason. Unknown measurements use `null`. Parent totals already include their children.

The report shows a change only when consecutive scans have matching scopes, methods, devices, and skipped counts, and both have measured totals and no errors. Equal skipped counts do not guarantee that the same entries were skipped.

The `omitted` field counts entries whose detail rows were left out. A report includes the selected record and up to 11 older records. It always includes the selected record and stops before another record would push the combined JSON above 24 MiB. This limit leaves the original history intact.
