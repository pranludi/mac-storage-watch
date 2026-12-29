#if INTEGRATION
  import Cocoa

  // In-process integration test. Only the test bundle links this file.
  enum Integration {
    static var firstRun = true
    static var progressCount = 0
    static func check(_ ok: Bool, _ name: String) {
      print(ok ? "PASS" : "FAIL", name)
      fflush(stdout)
      if !ok { exit(1) }
    }
    static func begin(_ watch: Watch, _ root: URL) {
      DispatchQueue.main.asyncAfter(deadline: .now() + 30) { check(false, "timeout") }
      let folder = root.appendingPathComponent("Example/a/큰 폴더")
      try! FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
      for i in 0..<5201 {
        let path = folder.appendingPathComponent(String(format: "sample-%04d.txt", i))
        try! Data("fixture".utf8).write(to: path)
      }
      watch.scope.selectItem(at: 1)
      watch.scopeChanged()
      watch.custom.stringValue = "Example"
      watch.window.contentView?.layoutSubtreeIfNeeded()
      check(
        watch.window.isVisible && watch.start.frame.width > 0 && watch.cancel.frame.width > 0
          && watch.table.visibleRect.height > 100, "AppKit layout")
      watch.scan()
    }
    static func progress(_ watch: Watch, _ count: Int) {
      progressCount += 1
      if firstRun && count >= 1024 {
        watch.window.contentView?.layoutSubtreeIfNeeded()
        print(
          "progress", watch.cancel.isEnabled, watch.status.stringValue, watch.status.frame,
          watch.status.isHiddenOrHasHiddenAncestor)
        check(
          watch.cancel.isEnabled && watch.status.stringValue.contains("개 확인")
            && !watch.status.isHiddenOrHasHiddenAncestor
            && watch.status.frame.width >= watch.status.intrinsicContentSize.width,
          "progress and cancel available")
        watch.stop()
      }
    }
    static func finished(_ watch: Watch, _ home: URL, _ store: URL, _ code: Int32) {
      let files = try! FileManager.default.contentsOfDirectory(atPath: store.path)
      if firstRun {
        check(code != 0 && watch.status.stringValue.contains("취소됨"), "cancel handled")
        check(files == ["scan.lock"], "no new record or staged detail file")
        firstRun = false
        progressCount = 0
        watch.scan()
        return
      }
      check(code == 0 && progressCount >= 2 && !watch.cancel.isEnabled, "new scan after cancel")
      watch.reload()
      for _ in 0..<3 {
        watch.table.selectRowIndexes(IndexSet(integer: 0), byExtendingSelection: false)
        check(watch.enter.isEnabled, "child directory available")
        watch.down()
      }
      check(watch.table.numberOfRows == 100 && watch.next.isEnabled, "first page")
      watch.pageField.stringValue = "53"
      watch.goToPage()
      check(!watch.next.isEnabled && watch.table.numberOfRows == 1, "last page 53")
      watch.previous()
      check(watch.table.numberOfRows == 100, "previous page")
      watch.forward()
      watch.pageField.stringValue = "54"
      watch.goToPage()
      check(watch.table.numberOfRows == 1 && !watch.next.isEnabled, "invalid page rejected")
      watch.table.selectRowIndexes(IndexSet(integer: 0), byExtendingSelection: false)
      let entry = watch.selected!
      check(
        entry.path.hasSuffix("sample-5200.txt") && entry.logical == 7 && watch.finder.isEnabled,
        "detail beyond HTML limit")
      let path = home.appendingPathComponent(entry.path)
      check(entry.checkedURL(home: home)?.path == path.path, "validated local Finder URL")
      let moved = path.appendingPathExtension("original")
      try! FileManager.default.moveItem(at: path, to: moved)
      try! FileManager.default.createSymbolicLink(at: path, withDestinationURL: moved)
      check(entry.checkedURL(home: home) == nil, "symlink replacement rejected")
      try! FileManager.default.removeItem(at: path)
      try! FileManager.default.moveItem(at: moved, to: path)
      watch.reveal()
      watch.back()
      check(watch.table.numberOfRows == 1, "parent navigation")
      print("PASS Finder request submitted")
      fflush(stdout)
      NSApp.terminate(nil)
    }
  }
#endif
