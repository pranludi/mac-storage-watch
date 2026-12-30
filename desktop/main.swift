import Cocoa

#if INTEGRATION
  private let home = URL(fileURLWithPath: ProcessInfo.processInfo.environment["MSW_TEST_ROOT"]!)
#else
  private let home = FileManager.default.homeDirectoryForCurrentUser
#endif
private let store = home.appendingPathComponent("Library/Application Support/MacStorageWatch-Rust")
private let cli = Bundle.main.resourceURL!.appendingPathComponent("storage-cli")
private let title = "Mac Storage Watch"

final class Watch: NSObject, NSApplicationDelegate, NSTableViewDataSource, NSTableViewDelegate {
  let window = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 1000, height: 680),
    styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
  let table = NSTableView()
  let scope = NSPopUpButton()
  let custom = NSTextField(string: "")
  let exclusions = NSTextField(string: "")
  let status = NSTextField(labelWithString: "스캔할 범위를 선택하세요. 진단은 앱 메타데이터와 저장 공간을 확인합니다.")
  let location = NSTextField(labelWithString: "스캔 루트")
  let pagination = NSTextField(labelWithString: "")
  let spinner = NSProgressIndicator()
  let pageField = NSTextField(string: "")
  lazy var jump = button("쪽 이동", #selector(goToPage))
  lazy var start = button("스캔 시작", #selector(scan))
  lazy var cancel = button("취소", #selector(stop))
  lazy var latest = button("최근 기록", #selector(reload))
  lazy var reviewButton = button("정리 후보 검토 · AI", #selector(review))
  lazy var timeline = button("변화 추적", #selector(trends))
  lazy var browser = button("보고서 열기", #selector(report))
  lazy var finder = button("Finder에서 보기", #selector(reveal))
  lazy var enter = button("폴더 열기", #selector(down))
  lazy var up = button("상위 폴더", #selector(back))
  lazy var prev = button("이전", #selector(previous))
  lazy var next = button("다음", #selector(forward))

  private var process: Process?
  private var input: Pipe?
  private var cancelling = false
  private var result: URL?
  private var record: URL?
  private var details: Details?
  private var rows = [Entry]()
  private var pages = [UInt64]()
  private var trail = [(offset: UInt64, page: Int, path: String)]()
  private var autoReport = false

  func button(_ label: String, _ action: Selector) -> NSButton {
    NSButton(title: label, target: self, action: action)
  }
  func applicationDidFinishLaunching(_ notification: Notification) {
    window.title = title
    window.isReleasedWhenClosed = false
    window.minSize = NSSize(width: 960, height: 500)
    let main = NSMenu()
    let appMenu = main.addItem(withTitle: title, action: nil, keyEquivalent: "")
    appMenu.submenu = NSMenu()
    appMenu.submenu?.addItem(
      withTitle: "종료", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
    let edit = main.addItem(withTitle: "편집", action: nil, keyEquivalent: "")
    edit.submenu = NSMenu(title: "편집")
    for (name, action, key) in [
      ("복사", "copy:", "c"), ("붙여넣기", "paste:", "v"), ("전체 선택", "selectAll:", "a"),
      ("잘라내기", "cut:", "x"),
    ] {
      edit.submenu?.addItem(withTitle: name, action: Selector(action), keyEquivalent: key)
    }
    NSApp.mainMenu = main
    scope.addItems(withTitles: [
      "빠른 스캔", "폴더 지정", "홈 전체 심층 스캔", "통합 진단", "앱 잔여물", "개발·AI", "프로젝트 빌드", "앱 컨테이너", "JetBrains 정밀 진단",
    ])
    scope.target = self
    scope.action = #selector(scopeChanged)
    custom.placeholderString = "홈 상대 경로"
    exclusions.placeholderString = "제외할 홈 상대 경로"
    exclusions.toolTip = "여러 경로는 줄바꿈으로 구분해 붙여넣으세요."
    custom.setAccessibilityLabel("홈 상대 경로")
    exclusions.setAccessibilityLabel("제외 경로")
    custom.widthAnchor.constraint(equalToConstant: 200).isActive = true
    exclusions.widthAnchor.constraint(equalToConstant: 210).isActive = true
    spinner.style = .spinning
    spinner.controlSize = .small
    spinner.isDisplayedWhenStopped = false
    status.font = .monospacedDigitSystemFont(ofSize: 13, weight: .medium)
    location.font = .boldSystemFont(ofSize: 14)
    for label in [status, location] {
      label.lineBreakMode = .byTruncatingMiddle
      label.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
    }
    let scroll = NSScrollView()
    scroll.hasVerticalScroller = true
    scroll.hasHorizontalScroller = true
    scroll.borderType = .bezelBorder
    table.usesAlternatingRowBackgroundColors = true
    table.rowHeight = 26
    table.style = .inset
    table.columnAutoresizingStyle = .firstColumnOnlyAutoresizingStyle
    for (i, name) in ["이름 · 더블클릭으로 하위 폴더 탐색", "할당량", "논리 크기", "상태"].enumerated() {
      let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(String(i)))
      column.title = name
      column.minWidth = i == 0 ? 260 : 110
      column.width = [510, 115, 115, 160][i]
      table.addTableColumn(column)
    }
    table.delegate = self
    table.dataSource = self
    table.target = self
    table.doubleAction = #selector(down)
    scroll.documentView = table
    let stack = NSStackView()
    stack.orientation = .vertical
    stack.alignment = .leading
    stack.spacing = 12
    stack.translatesAutoresizingMaskIntoConstraints = false
    let content = window.contentView!
    content.addSubview(stack)
    func line(_ views: [NSView]) {
      let row = NSStackView(views: views)
      row.spacing = 8
      stack.addArrangedSubview(row)
      row.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
    }
    line([scope, custom, exclusions, start, cancel, NSView(), latest, browser])
    line([spinner, status, NSView(), timeline, reviewButton])
    line([up, location, NSView(), enter, finder])
    pageField.placeholderString = "쪽 번호"
    pageField.setAccessibilityLabel("쪽 번호")
    pageField.widthAnchor.constraint(equalToConstant: 75).isActive = true
    pageField.target = self
    pageField.action = #selector(goToPage)
    line([prev, pagination, pageField, jump, next, NSView()])
    stack.addArrangedSubview(scroll)
    scroll.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
    NSLayoutConstraint.activate([
      stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 18),
      stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -18),
      stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 18),
      stack.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -14),
    ])
    window.center()
    window.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
    refresh()
    #if INTEGRATION
      DispatchQueue.main.async { Integration.begin(self, home) }
    #else
      if ProcessInfo.processInfo.environment["MSW_MANUAL_ACTION"] == "review" {
        review()
      } else if ProcessInfo.processInfo.environment["MSW_MANUAL_ACTION"] == "trends" {
        trends()
      } else if let action = ProcessInfo.processInfo.environment["MSW_MANUAL_ACTION"],
        let choice = ["quick": 0, "diagnose": 3, "apps": 4, "dev-ai": 5, "jetbrains": 8][action]
      {
        scope.selectItem(at: choice)
        autoReport = true
        scan()
      }
    #endif
  }
  func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
  func applicationWillTerminate(_ notification: Notification) { stop() }
  @objc func scopeChanged() { refresh() }
  func refresh() {
    let idle = process == nil
    for c in [start, latest, scope, exclusions, timeline, reviewButton] as [NSControl] { c.isEnabled = idle }
    custom.isEnabled = idle && [1, 6].contains(scope.indexOfSelectedItem)
    cancel.isEnabled = input != nil && !cancelling
    browser.isEnabled = idle && record != nil
    up.isEnabled = idle && trail.count > 1
    pageField.isEnabled = idle && pages.count > 1
    jump.isEnabled = pageField.isEnabled
    prev.isEnabled = idle && (trail.last?.page ?? 0) > 0
    next.isEnabled = idle && (trail.last?.page ?? 0) + 1 < pages.count
    enter.isEnabled = idle && (selected?.child ?? 0) > 0
    finder.isEnabled = idle && selected?.allocated != nil
  }
  var selected: Entry? { rows.indices.contains(table.selectedRow) ? rows[table.selectedRow] : nil }
  @objc func scan() {
    guard process == nil else { return }
    var root = "quick"
    let choice = scope.indexOfSelectedItem
    if choice == 1 || choice == 6 {
      root = custom.stringValue
      guard !["", "home", "quick", "diagnose", "apps", "dev-ai", "containers", "jetbrains"].contains(root),
        !root.hasPrefix("project:")
      else {
        status.stringValue = "홈 기준 상대 경로를 입력하세요."
        return
      }
      if choice == 6 { root = "project:" + root }
    } else if choice >= 3 {
      root = [3: "diagnose", 4: "apps", 5: "dev-ai", 7: "containers", 8: "jetbrains"][choice] ?? "quick"
    } else if choice == 2 {
      let alert = NSAlert()
      alert.messageText = "홈 전체를 스캔하시겠습니까?"
      alert.informativeText = "시간이 오래 걸리거나 접근 권한을 요청할 수 있습니다."
      alert.addButton(withTitle: "취소")
      alert.addButton(withTitle: "스캔 시작")
      guard alert.runModal() == .alertSecondButtonReturn else { return }
      root = "home"
    }
    autoReport = autoReport || choice >= 3
    let job = Process()
    let output = Pipe()
    let control = Pipe()
    job.executableURL = cli
    #if INTEGRATION
      job.environment = ["HOME": home.path]
    #endif
    job.arguments =
      ["desktop", root]
      + exclusions.stringValue.split(whereSeparator: { $0.isNewline }).map(String.init)
    job.standardInput = control
    job.standardOutput = output
    job.standardError = output
    do { try job.run() } catch {
      status.stringValue = error.localizedDescription
      return
    }
    process = job
    input = control
    cancelling = false
    result = nil
    status.stringValue = "스캔 시작 중…"
    spinner.startAnimation(nil)
    refresh()
    DispatchQueue.global(qos: .userInitiated).async {
      var pending = Data()
      while true {
        let bytes = output.fileHandleForReading.availableData
        if bytes.isEmpty { break }
        pending.append(bytes)
        while let split = pending.firstIndex(of: 10) {
          let line = String(decoding: pending[..<split], as: UTF8.self)
          pending.removeSubrange(...split)
          DispatchQueue.main.async { self.receive(line) }
        }
      }
      job.waitUntilExit()
      DispatchQueue.main.async { self.finished(job.terminationStatus) }
    }
  }
  @objc func stop() {
    guard let pipe = input else { return }
    cancelling = true
    input = nil
    try? pipe.fileHandleForWriting.close()
    status.stringValue = "취소 요청 중…"
    refresh()
  }
  func receive(_ line: String) {
    guard !cancelling else { return }
    let parts = line.split(separator: " ")
    if parts.count == 3, ["progress", "ready"].contains(parts[0]), let n = Int(parts[1]),
      let ms = Double(parts[2])
    {
      status.stringValue =
        (n == 0 ? "진단 준비 중" : n.formatted() + "개 확인") + "  ·  " + String(format: "%.1f초", ms / 1000)
      #if INTEGRATION
        if parts[0] == "progress" { Integration.progress(self, n) }
      #endif
      if parts[0] == "ready" {
        status.stringValue += "  ·  저장 중…"
        try? input?.fileHandleForWriting.write(contentsOf: Data("commit\n".utf8))
        try? input?.fileHandleForWriting.close()
        input = nil
        refresh()
      }
    } else if parts.first == "saved", parts.count == 4, validID(String(parts[1])) {
      result = store.appendingPathComponent(String(parts[1]))
      status.stringValue = status.stringValue.replacingOccurrences(
        of: "저장 중…", with: "저장 완료  ·  오류 " + parts[3])
    } else {
      status.stringValue = line
    }
  }
  func finished(_ code: Int32) {
    process = nil
    input = nil
    spinner.stopAnimation(nil)
    if cancelling {
      status.stringValue = "스캔 취소됨 · 새 기록을 저장하지 않았습니다."
    } else if let url = result {
      load(url)
      if code == 0 && autoReport { report() }
    } else if !status.stringValue.contains("Error") {
      status.stringValue = "스캔 실패 · " + status.stringValue
    }
    autoReport = false
    refresh()
    #if INTEGRATION
      DispatchQueue.main.async { Integration.finished(self, home, store, code) }
    #endif
  }
  func validID(_ id: String) -> Bool {
    let pair = id.split(separator: "-", maxSplits: 1)
    return pair.count == 2 && UInt64(pair[0]) != nil && UUID(uuidString: String(pair[1])) != nil
  }
  @objc func reload() {
    let ids = (try? FileManager.default.contentsOfDirectory(atPath: store.path)) ?? []
    guard let id = ids.filter(validID).max() else {
      status.stringValue = "저장된 기록이 없습니다."
      return
    }
    status.stringValue = "최근 기록 · " + id
    load(store.appendingPathComponent(id))
  }
  func load(_ url: URL) {
    record = url
    details = try? Details(url: url.appendingPathComponent("details.msw"))
    rows = []
    pages = []
    trail = []
    table.deselectAll(nil)
    table.reloadData()
    if let details {
      trail = [(details.root, 0, "스캔 루트")]
      showPage()
    } else {
      location.stringValue = "상세 기록 없음 · 보고서 열기를 사용하세요."
      pagination.stringValue = ""
      refresh()
    }
  }
  @objc func trends() { historyReport("trends", "변화 추적") }
  @objc func review() { historyReport("review", "정리 후보 검토") }
  private func historyReport(_ command: String, _ label: String) {
    guard process == nil else { return }
    let job = Process()
    job.executableURL = cli
    job.arguments = [command, "--no-open"]
    job.environment = ["HOME": home.path]
    job.terminationHandler = { completed in
      DispatchQueue.main.async {
        self.process = nil
        self.spinner.stopAnimation(nil)
        self.refresh()
        let url = store.appendingPathComponent(command + ".html")
        guard completed.terminationStatus == 0,
          url.resolvingSymlinksInPath().path == url.path,
          NSWorkspace.shared.open(url)
        else {
          self.status.stringValue = label + " 실패 · 저장된 기록과 접근 권한을 확인하세요."
          return
        }
        self.status.stringValue = label + " · 로컬 기록을 브라우저에서 열었습니다."
      }
    }
    do { try job.run() } catch {
      status.stringValue = error.localizedDescription
      return
    }
    process = job
    status.stringValue = "저장된 스캔 기록 분석 중…"
    spinner.startAnimation(nil)
    refresh()
  }
  @objc func report() {
    guard let url = record?.appendingPathComponent("report.html"),
      (try? url.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey]).isRegularFile)
        == true,
      url.resolvingSymlinksInPath().path == url.path
    else {
      status.stringValue = "보고서를 열 수 없습니다."
      return
    }
    NSWorkspace.shared.open(url)
  }
  func showPage() {
    guard let details, let current = trail.last else { return }
    table.deselectAll(nil)
    pageField.stringValue = ""
    rows = []
    do {
      let index: DirectoryIndex = try details.read(current.offset)
      guard index.pages.indices.contains(current.page) else { throw DetailError.invalid }
      pages = index.pages
      rows = try details.read(pages[current.page])
      location.stringValue = current.path
      location.toolTip = current.path
      pagination.stringValue =
        "총 " + index.count.formatted() + "개  ·  " + String(current.page + 1) + " / "
        + String(pages.count) + "쪽"
    } catch {
      pages = []
      pagination.stringValue = "상세 기록을 읽을 수 없습니다."
    }
    table.reloadData()
    if !rows.isEmpty { table.scrollRowToVisible(0) }
    refresh()
  }
  @objc func down() {
    guard process == nil, let entry = selected, entry.child > 0 else { return }
    trail.append((entry.child, 0, entry.path))
    showPage()
  }
  @objc func back() {
    if trail.count > 1 {
      trail.removeLast()
      showPage()
    }
  }
  @objc func goToPage() {
    guard process == nil, !trail.isEmpty, let number = Int(pageField.stringValue), number > 0,
      number <= pages.count
    else {
      status.stringValue = "1부터 " + String(pages.count) + " 사이의 쪽 번호를 입력하세요."
      return
    }
    trail[trail.count - 1].page = number - 1
    showPage()
  }
  @objc func previous() {
    trail[trail.count - 1].page -= 1
    showPage()
  }
  @objc func forward() {
    trail[trail.count - 1].page += 1
    showPage()
  }
  @objc func reveal() {
    guard let url = selected?.checkedURL(home: home) else {
      status.stringValue = "경로가 변경되었거나 접근할 수 없습니다. 다시 스캔하세요."
      return
    }
    NSWorkspace.shared.activateFileViewerSelecting([url])
  }
  func numberOfRows(in tableView: NSTableView) -> Int { rows.count }
  func tableViewSelectionDidChange(_ notification: Notification) { refresh() }
  func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
    let r = rows[row]
    let label = NSTextField(labelWithString: "")
    label.lineBreakMode = .byTruncatingMiddle
    label.toolTip = r.path
    switch column?.identifier.rawValue {
    case "0":
      let name = trail.count == 1 ? r.path : (r.path as NSString).lastPathComponent
      label.stringValue = (r.child > 0 ? "›  " : "") + name
      if r.child > 0 { label.textColor = .linkColor }
    case "1", "2":
      let size = column?.identifier.rawValue == "1" ? r.allocated : r.logical
      label.stringValue =
        size.map {
          ByteCountFormatter.string(fromByteCount: Int64(clamping: $0), countStyle: .binary)
        } ?? "미측정"
      label.toolTip = size.map { $0.formatted() + " B" }
    default:
      label.stringValue =
        r.reason ?? (r.errors > 0 ? "오류 " + String(r.errors) : (r.directory ? "폴더" : "파일"))
    }
    return label
  }
}
let app = NSApplication.shared
let watch = Watch()
app.setActivationPolicy(.regular)
app.delegate = watch
app.run()
