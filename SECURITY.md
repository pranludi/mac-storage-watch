# Security and privacy

**English** · [한국어](SECURITY.ko.md) · [README](README.md)

The scanner reads file metadata with the current user's permissions. It leaves file contents unread and unchanged. It writes snapshots and reports to a dedicated local folder. The app does not elevate privileges, transmit data over the network, delete files automatically, or register scheduled jobs.

## Local records

Snapshots contain home-relative paths, a randomly generated device ID, a timestamp, and volume information. HTML reports can include earlier records. Records do not expire automatically. Keep the storage folder private and avoid placing files from other sources in it. Use examples reproduced in a temporary directory when filing public issues.

## Scan boundaries

The scanner skips symbolic links, paths on a different device number, and items macOS marks as unavailable locally. Run `storage-cli doctor` to inspect the default exclusions. Detection cannot cover every file provider or custom sync folder. Specify extra exclusions where needed.

Checking a path and opening it are separate operations. The scanner rechecks directory device and inode numbers, but an untrusted process could still swap paths during a scan. Avoid scanning directories where this could happen. Access denials leave sizes unknown. Terminal and the desktop app may have different macOS permissions.

## Finder and detailed history

Treat `details.msw` as private. It contains paths omitted from HTML, device numbers, and inode numbers. Each scan retains its own copy. Before asking Finder to select an entry, the native app checks the home-relative path components, rejects symlinks, other devices and dataless entries, and verifies the final object type and inode. Changes between validation and selection remain possible. Finder may display a preview. Browser reports have no command bridge to the app.
