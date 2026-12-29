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

- [x] Link installed apps to local data by bundle ID and show uncertain matches separately.
- [x] Explain developer and AI storage by tool, project output, and model directory.
- [x] Compare complete inventories and keep protected and unreadable paths visible.
- [ ] Investigate additional evidence for shared components and apps installed outside standard folders.

All diagnostics are read-only. Path matches cannot establish recent use or safe removal.

## 3. Track long-term changes and optionally compare devices

- [x] Track daily, weekly, monthly and within-day scan changes.
- [x] Distinguish missing periods from observations under different conditions.
- [x] Adjust spike thresholds and investigate growing paths.
- [ ] Evaluate opt-in scheduling and cross-device summary comparisons.

All current analysis runs locally on demand.

## 4. Review proposed actions

- [x] Separate review candidates, items on hold and protected data with reasons.
- [x] Deduplicate selections and show the estimated range and logical size.

This phase is read-only. Any future file changes require separate safety testing and explicit approval.

## 5. Explore other platforms

Evaluate a headless Linux collector that reuses the common measurement model. Isolate macOS-specific behavior, account for platform differences, and verify compatibility before announcing support. The current target is macOS.
