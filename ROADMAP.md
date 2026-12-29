# Roadmap

**English** · [한국어](ROADMAP.ko.md) · [README](README.md)

## 1. Measure and revisit storage on one Mac — in progress

- [x] Use the same Rust scanner from the CLI and the macOS launcher.
- [x] Support quick scans, custom scopes, and exclusions, and distinguish read errors.
- [x] Save local snapshots, reopen them after a restart, explore paths, and compare consecutive records.
- [x] Show progress and allow cancellation in the app.
- [x] Load details for large directory trees on demand and reveal items in Finder.
- [ ] Expand tests for paths that change during traversal and for real mount boundaries.

This phase is complete when users can start and stop scans, reopen consistent results, and identify which paths could not be measured.

## 2. Explain what takes up space

Distinguish installed apps and their associated data, developer tools, build caches, and local models. Show the evidence and uncertainty for each candidate. An app's installation status and a folder name alone cannot establish that data is safe to remove.

## 3. Track long-term changes and optionally compare devices

Show daily, weekly, and monthly trends and the largest increases. Distinguish missing observations from changes in scan scope. Scheduling and summary sharing will require explicit opt-in. Default summaries will exclude file paths and raw data.

## 4. Review proposed actions

Show protected data, estimated benefits, and risks before users decide what to do. Any feature that changes files will require separate safety testing and an explicit approval process.

## 5. Explore other platforms

Evaluate a headless Linux collector that reuses the common measurement model. Isolate macOS-specific behavior, account for platform differences, and verify compatibility before announcing support. The current target is macOS.
