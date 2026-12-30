# Security and privacy

**English** · [한국어](SECURITY.ko.md) · [README](README.md)

The scanner reads file metadata with the current user's permissions. It does not read user document contents or modify scan targets. App inventory reads bundle metadata as described below. It writes snapshots and reports to a dedicated local folder. The app does not elevate privileges, transmit data over the network, delete files automatically, or register scheduled jobs.

## Local records

Snapshots contain home-relative paths, a randomly generated device ID, a timestamp, and volume information. HTML reports can include earlier records. Records do not expire automatically. Keep the storage folder private and avoid placing files from other sources in it. Use examples reproduced in a temporary directory when filing public issues.

## Scan boundaries

The scanner skips symbolic links, paths on a different device number, and items macOS marks as unavailable locally. Run `storage-cli doctor` to inspect the default exclusions. Detection cannot cover every file provider or custom sync folder. Specify extra exclusions where needed.

Checking a path and opening it are separate operations. The scanner rechecks directory device and inode numbers, but an untrusted process could still swap paths during a scan. Avoid scanning directories where this could happen. Access denials leave sizes unknown. Terminal and the desktop app may have different macOS permissions.

## Finder and detailed history

Treat `details.msw` as private. It contains paths omitted from HTML, device numbers, and inode numbers. Each scan retains its own copy. Before asking Finder to select an entry, the native app checks the home-relative path components, rejects symlinks, other devices and dataless entries, and verifies the final object type and inode. Changes between validation and selection remain possible. Finder may display a preview. Browser reports have no command bridge to the app.

## Diagnostic data

Only diagnostic scopes collect app metadata or query Docker. The app inventory reads bundle identifiers and versions from regular `Contents/Info.plist` files through the system plist utility. It does not launch inspected apps. Snapshots and `inventory.ids` may identify installed software, paths, and activity. Keep them private. The project scan reads only the two selected build directories. Model contents, conversations, and credentials are never used to infer ownership.

Developer and combined scans may invoke an existing Docker Desktop CLI. They inspect the current endpoint, require the expected local Unix socket, pin the host, and request aggregate sizes with `docker system df`. Remote endpoints and connection overrides are skipped. The app does not start Docker or prune resources. Excluding `.docker` skips the daemon query. The separate Docker image measurement still uses filesystem metadata.

Some Library locations require macOS consent. Access denials and timeouts remain visible. Apple-managed top-level entries beginning with `com.apple.` in the selected Library areas are skipped. A skip or failed read is never a deletion signal.

## Protect trend history

`trends.html` can contain records and diagnostic data from scopes outside the current view. Keep the file private. Opening trends refreshes only the derived report. It leaves snapshots, scan targets and scheduling settings untouched.

## Read-only cleanup review

Keep `review.html` private. It may contain paths and app metadata from multiple snapshots. Review refreshes only the report and leaves source snapshots untouched. Checkboxes change estimates only. The review cannot delete files, move items to Trash, invoke package managers or schedule cleanup. Historical records cannot establish current use or recoverability.

## JetBrains evidence and AI review

When a diagnostic reaches the JetBrains support directory, it checks app bundle metadata and invokes the read-only macOS commands `mdfind`, `ps -axo comm=` and `launchctl list`. Each command has a four-second timeout. Process arguments are not requested. Raw output from these three commands is discarded. The scanner leaves services unchanged and does not inspect the contents of settings, plugins or logs.

The manual AI prompt uses fixed categories and evidence labels, an age band and rounded-up allocation. By default it excludes paths, version folder names, bundle IDs and raw process names. Keep the underlying reports private.

## Manual package sharing

Preview and ZIP creation run locally. A download writes a new unencrypted copy. Even rounded sizes and history can identify usage patterns. Optional relative paths can reveal app IDs, versions or project names in `residue-candidates.json`. The prompt and dashboard omit paths. Review the agent’s actual permissions and data handling separately. Instructions cannot enforce a sandbox.
