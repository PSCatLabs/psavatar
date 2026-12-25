import AVFoundation
import AppKit

let root = Bundle.main.bundleURL.deletingLastPathComponent().deletingLastPathComponent()
FileManager.default.changeCurrentDirectoryPath(root.path)
let loopback = CommandLine.arguments.contains("--loopback-test")
let smoke = loopback || CommandLine.arguments.contains("--smoke")
let app = NSApplication.shared
let fm = FileManager.default

class Studio: NSObject, NSApplicationDelegate {
  let window = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 1180, height: 724),
    styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
  let picture = NSImageView()
  let headline = NSTextField(labelWithString: "")
  let cast = CharacterInfo.load()
  var browser: CastBrowser!
  var actor = ""
  let angle = NSButton(checkboxWithTitle: "Three-quarter", target: nil, action: nil)
  let status = NSTextField(labelWithString: "Ready")
  let transcript = NSTextField(wrappingLabelWithString: "")
  let input = NSTextField()
  var quietSince = ProcessInfo.processInfo.systemUptime
  let talk = NSButton(title: "Talk", target: nil, action: nil)
  let send = NSButton(title: "Send", target: nil, action: nil)
  let stop = NSButton(title: "Stop", target: nil, action: nil)
  var turn: UInt64 = 0
  var mode: UInt32 = 0
  var started = ProcessInfo.processInfo.systemUptime
  var history = [[String]]()
  var recorder: AVAudioRecorder?
  var pending: URL?
  var engine: AVAudioEngine?
  var player: AVAudioPlayerNode?
  var audioDir: URL?
  var frames = 0
  var costs = [Double]()
  var testedStop = false
  var requestTime: Double?
  var testIndex = 0
  var visited = 0
  var time: Double { ProcessInfo.processInfo.systemUptime }
  let worker = DispatchQueue(label: "studio.speech", qos: .userInitiated)

  func applicationDidFinishLaunching(_ notification: Notification) {
    window.title = "PSAvatar"
    window.appearance = NSAppearance(named: .darkAqua)
    window.backgroundColor = NSColor(srgbRed: 0.065, green: 0.079, blue: 0.123, alpha: 1)
    let content = window.contentView!
    content.wantsLayer = true
    content.layer?.backgroundColor = window.backgroundColor.cgColor
    func place(_ view: NSView, _ x: Int, _ y: Int, _ width: Int, _ height: Int) {
      view.frame = NSRect(
        x: x + Int(CastBrowser.width), y: y, width: width, height: height)
      content.addSubview(view)
    }
    guard !cast.isEmpty else { fatalError("No approved voices") }
    let store = smoke ? nil : UserDefaults.standard
    browser = CastBrowser(
      cast: cast, store: store, onSelect: { [weak self] in self?.change($0) },
      onGreet: { [weak self] in self?.greet() })
    content.addSubview(browser)
    place(angle, 728, 682, 147, 25)
    picture.imageScaling = .scaleProportionallyUpOrDown
    place(picture, 0, 170, 880, 495)
    headline.font = .systemFont(ofSize: 17, weight: .semibold)
    place(headline, 22, 680, 690, 26)
    status.font = .systemFont(ofSize: 14, weight: .semibold)
    status.textColor = NSColor(srgbRed: 0.44, green: 0.91, blue: 0.81, alpha: 1)
    place(status, 22, 133, 830, 23)
    transcript.font = .systemFont(ofSize: 15)
    transcript.isSelectable = true
    let scroll = NSScrollView()
    scroll.drawsBackground = false
    scroll.hasVerticalScroller = true
    scroll.documentView = transcript
    place(scroll, 22, 65, 838, 62)
    input.placeholderString = "Type a message or click Talk, then Finish"
    input.font = .systemFont(ofSize: 16)
    input.bezelStyle = .roundedBezel
    input.target = self
    input.action = #selector(submit)
    place(input, 20, 19, 531, 31)
    for (i, b) in [send, talk, stop].enumerated() {
      b.target = self
      b.bezelStyle = .rounded
      b.controlSize = .large
      place(b, 554 + i * 102, 15, 100, 38)
    }
    send.action = #selector(submit)
    talk.action = #selector(record)
    talk.bezelColor = .systemTeal
    stop.action = #selector(cancel)
    stop.keyEquivalent = "\u{1b}"
    let menu = NSMenu()
    let main = NSMenu()
    main.addItem(
      withTitle: "Quit PSAvatar", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"
    )
    menu.addItem(withTitle: "PSAvatar", action: nil, keyEquivalent: "").submenu = main
    let edit = NSMenu()
    for (name, key) in [("Copy", "c"), ("Paste", "v"), ("Cut", "x"), ("Select All", "a")] {
      edit.addItem(
        withTitle: name, action: Selector(key == "a" ? "selectAll:" : name.lowercased() + ":"),
        keyEquivalent: key)
    }
    menu.addItem(withTitle: "Edit", action: nil, keyEquivalent: "").submenu = edit
    let castMenu = NSMenu(title: "Cast")
    for (name, action, key) in [
      ("Find a Character", #selector(CastBrowser.focusSearch), "f"),
      ("Next Character", #selector(CastBrowser.next), "]"),
      ("Previous Character", #selector(CastBrowser.previous), "["),
      ("Surprise Me", #selector(CastBrowser.shuffle), "r"),
      ("Say Hello", #selector(CastBrowser.hello), "h"),
      ("Favorite", #selector(CastBrowser.toggleFavorite), "d"),
    ] {
      let item = castMenu.addItem(withTitle: name, action: action, keyEquivalent: key)
      item.target = browser
      if key == "h" { item.keyEquivalentModifierMask = [.command, .shift] }
    }
    menu.addItem(withTitle: "Cast", action: nil, keyEquivalent: "").submenu = castMenu
    app.mainMenu = menu
    let last = store?.string(forKey: "actor")
    browser.choose(
      (cast.first { $0.id == last } ?? cast.first { $0.id == "companion" } ?? cast[0]).id)
    window.center()
    window.makeKeyAndOrderFront(nil)
    app.activate(ignoringOtherApps: true)
    let timer = Timer(timeInterval: 1 / 30.0, repeats: true) { [weak self] _ in self?.tick() }
    RunLoop.main.add(timer, forMode: .common)
    if smoke {
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { self.testTurn() }
      DispatchQueue.main.asyncAfter(deadline: .now() + (loopback ? 300 : 55)) { exit(2) }
    }
  }
  func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
  func applicationWillTerminate(_ notification: Notification) {
    cancel()
    worker.sync {}
  }

  func text(_ value: String) {
    transcript.stringValue = value
    let h = transcript.cell!.cellSize(forBounds: NSRect(x: 0, y: 0, width: 810, height: 10000))
      .height
    transcript.frame = NSRect(x: 0, y: 0, width: 810, height: max(60, h + 4))
    transcript.scrollToVisible(NSRect(x: 0, y: max(0, h - 2), width: 1, height: 1))
  }
  var route: String {
    if let url = ProcessInfo.processInfo.environment["PSAVATAR_URL"] {
      return "Text to " + (URL(string: url)?.host ?? "configured endpoint")
    }
    return "Local  ·  Scripted replies"
  }
  func state(_ next: UInt32, _ label: String, _ path: String = "") {
    mode = next
    started = time
    status.stringValue = label + "     /     " + route
    send.isEnabled = next == 0
    talk.isEnabled = next <= 1
    browser.greet.isEnabled = next == 0
    quietSince = started
    talk.title = next == 1 ? "Finish" : "Talk"
    if !avatar_state(actor, next, path) {
      status.stringValue = "Unable to load performance"
      if smoke { exit(5) }
    }
  }
  /// Runs once per real change of character. Pending work and memory belong to the previous one.
  func change(_ info: CharacterInfo) {
    actor = info.id
    cancel()
    history.removeAll()
    headline.stringValue = info.name + "  ·  " + info.role
    text(info.description)
  }
  func line(_ situation: String) -> String? {
    cast.first { $0.id == actor }?.personality?.lines[situation]?.randomElement()
  }
  func greet() {
    guard mode == 0 else { return }
    cancel()
    do { request("", try directory(), greeting: true) } catch {
      self.error(error.localizedDescription)
    }
  }
  @objc func cancel() {
    turn += 1
    avatar_reset(turn)
    recorder?.stop()
    recorder = nil
    player?.stop()
    engine?.stop()
    player = nil
    engine = nil
    for dir in [pending, audioDir].compactMap({ $0 }) { try? fm.removeItem(at: dir) }
    pending = nil
    audioDir = nil
    state(0, "Ready")
  }
  func error(_ message: String) {
    cancel()
    state(0, "Error")
    text(message)
    if smoke {
      print(message)
      exit(1)
    }
  }
  func directory() throws -> URL {
    let dir = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try fm.createDirectory(
      at: dir, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
    return dir
  }
  @objc func record() {
    if mode == 1 {
      recorder?.stop()
      recorder = nil
      guard let dir = pending else {
        cancel()
        return
      }
      pending = nil
      request("", dir)
      return
    }
    guard mode == 0 else { return }
    cancel()
    let id = turn
    state(2, "Waiting for microphone permission")
    AVCaptureDevice.requestAccess(for: .audio) { allowed in
      DispatchQueue.main.async {
        guard self.turn == id else { return }
        guard allowed else {
          self.error("Microphone unavailable. Check Privacy & Security or type a message.")
          return
        }
        do {
          let dir = try self.directory()
          self.pending = dir
          let rec = try AVAudioRecorder(
            url: dir.appendingPathComponent("input.wav"),
            settings: [
              AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 16000,
              AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16,
              AVLinearPCMIsFloatKey: false, AVLinearPCMIsBigEndianKey: false,
            ])
          guard rec.record(forDuration: 30) else {
            self.error("No microphone input")
            return
          }
          self.recorder = rec
          self.state(1, "Listening  ·  Finish to reply")
        } catch { self.error(error.localizedDescription) }
      }
    }
  }
  @objc func submit() {
    let prompt = input.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
    guard mode == 0 && !prompt.isEmpty else { return }
    guard prompt.utf8.count <= 600 else {
      error("Shorten your message to 600 bytes.")
      return
    }
    cancel()
    input.stringValue = ""
    do { request(prompt, try directory()) } catch { self.error(error.localizedDescription) }
  }
  func request(_ prompt: String, _ dir: URL, greeting: Bool = false) {
    if smoke { requestTime = time }
    state(2, prompt.isEmpty && !greeting ? "Transcribing locally and thinking…" : "Thinking…")
    let id = turn
    let who = actor
    let name = cast.first(where: { $0.id == who })!.name
    if !greeting, let musing = line("thinking") { text(name + "    " + musing) }
    let context = String(data: try! JSONEncoder().encode(history), encoding: .utf8)!
    worker.async {
      let raw = avatar_reply(id, who, dir.path, greeting ? "Hello" : prompt, context, greeting)!
      let response = String(cString: raw)
      avatar_free(raw)
      try? fm.removeItem(at: dir.appendingPathComponent("input.wav"))
      DispatchQueue.main.async {
        guard self.turn == id else {
          try? fm.removeItem(at: dir)
          return
        }
        self.audioDir = dir
        guard let pair = try? JSONDecoder().decode([String].self, from: Data(response.utf8)),
          pair.count == 2
        else {
          self.error(response)
          return
        }
        // An introduction is a performance. It does not put words in the visitor's mouth.
        if greeting {
          self.text(name + "    " + pair[1])
        } else {
          self.history = Array((self.history + [pair]).suffix(4))
          self.text("You    " + pair[0] + "\n" + name + "    " + pair[1])
        }
        do { try self.play(dir, id) } catch { self.error(error.localizedDescription) }
      }
    }
  }
  func play(_ dir: URL, _ id: UInt64) throws {
    let file = try AVAudioFile(forReading: dir.appendingPathComponent("voice.wav"))
    let e = AVAudioEngine()
    let p = AVAudioPlayerNode()
    guard e.outputNode.outputFormat(forBus: 0).channelCount > 0 else {
      error("No audio output")
      return
    }
    e.attach(p)
    #if compiler(>=6.4)
      if #available(macOS 27, *) {
        try e.connectNode(p, to: e.mainMixerNode, format: file.processingFormat)
      } else {
        e.connect(p, to: e.mainMixerNode, format: file.processingFormat)
      }
    #else
      e.connect(p, to: e.mainMixerNode, format: file.processingFormat)
    #endif
    if smoke { p.volume = 0 }
    try e.start()
    engine = e
    player = p
    p.scheduleFile(file, at: nil, completionCallbackType: .dataPlayedBack) { _ in
      DispatchQueue.main.async {
        guard id == self.turn else { return }
        self.cancel()
        if smoke { self.testTurn() }
      }
    }
    state(3, "Speaking", dir.path)
    #if compiler(>=6.4)
      if #available(macOS 27, *) { try p.playAudio() } else { p.play() }
    #else
      p.play()
    #endif
  }
  func tick() {
    let start = time
    if mode == 1 && start - started >= 30 {
      record()
      return
    }
    if mode == 0 && history.isEmpty && !smoke && start - quietSince > 45 {
      quietSince = start
      if let musing = line("idle") {
        text(cast.first { $0.id == actor }!.name + "    " + musing)
      }
    }
    var sample = UInt64((start - started) * 1e6)
    var rate: UInt32 = 1_000_000
    if let p = player {
      sample = 0
      if let last = p.lastRenderTime, let t = p.playerTime(forNodeTime: last), t.sampleRate > 0 {
        rate = UInt32(t.sampleRate)
        sample = UInt64(max(0, t.sampleTime))
      }
      if start - started > 100 || engine?.isRunning != true {
        error("Playback interrupted")
        return
      }
    }
    guard let ptr = avatar_frame(sample, rate, UInt64(start * 1e6), angle.state == .on),
      let provider = CGDataProvider(data: Data(bytes: ptr, count: 1280 * 720 * 4) as CFData),
      let cg = CGImage(
        width: 1280, height: 720, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: 5120,
        space: CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
        provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    else {
      status.stringValue = "Render failed"
      if smoke { exit(6) }
      return
    }
    picture.image = NSImage(cgImage: cg, size: NSSize(width: 1280, height: 720))
    if smoke {
      frames += 1
      costs.append(1000 * (time - start))
      if mode == 3 && sample > 0, let when = requestTime {
        print("Playback clock started ms", Int((time - when) * 1000))
        requestTime = nil
      }
      if mode == 3 && sample > rate / 2 && !testedStop {
        if let view = window.contentView,
          let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds)
        {
          view.cacheDisplay(in: view.bounds, to: rep)
          try? rep.representation(using: .png, properties: [:])?.write(
            to: root.appendingPathComponent("target/smoke.png"))
        }
        testedStop = true
        cancel()
        testTurn()
      }
    }
  }
  func testTurn() {
    if !loopback && visited < cast.count {
      testVisit()
      return
    }
    // One interrupted turn, two typed turns and an introduction, or ten spoken questions.
    let turns = ["krampus", "companion", cast[cast.count / 2].id, cast[cast.count - 1].id]
    if testIndex == (loopback ? 11 : turns.count) {
      guard testedStop && frames > 10 else { exit(4) }
      print(
        "Presented", frames, "ticks, p95 submission ms", costs.sorted()[costs.count * 95 / 100],
        "interrupted", testedStop, "visited", visited)
      app.terminate(nil)
      return
    }
    if loopback {
      browser.choose(cast[max(0, testIndex - 1) % cast.count].id)
      cancel()
      do {
        let dir = try directory()
        try fm.copyItem(
          at: root.appendingPathComponent("target/question-\(testIndex).wav"),
          to: dir.appendingPathComponent("input.wav"))
        testIndex += 1
        request("", dir)
      } catch { self.error(error.localizedDescription) }
      return
    }
    browser.choose(turns[testIndex])
    guard actor == turns[testIndex] && history.isEmpty else { exit(7) }
    testIndex += 1
    if testIndex == turns.count {
      greet()
      return
    }
    input.stringValue = testIndex == 1 ? "Do I get presents?" : "Tell me about the stars."
    submit()
  }
  /// Find every character by name in the sidebar and draw it before any speech.
  func testVisit() {
    let info = cast[visited]
    browser.search.stringValue = info.name
    browser.reload()
    guard browser.visible.contains(where: { $0.id == info.id }),
      browser.portraits[info.id] != nil
    else { exit(8) }
    history = [["old", "memory"]]
    let changed = actor != info.id
    browser.choose(info.id)
    let drawn = frames
    tick()
    guard actor == info.id && (history.isEmpty || !changed) && mode == 0 && frames == drawn + 1 else {
      exit(7)
    }
    history.removeAll()
    visited += 1
    if visited == cast.count {
      browser.search.stringValue = "no such character"
      browser.reload()
      guard browser.visible.isEmpty && !browser.empty.isHidden else { exit(9) }
      browser.search.stringValue = ""
      browser.reload()
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { self.testTurn() }
  }
}
if smoke { DispatchQueue.global().asyncAfter(deadline: .now() + (loopback ? 305 : 65)) { exit(3) } }
let studio = Studio()
app.setActivationPolicy(.regular)
app.delegate = studio
app.run()
