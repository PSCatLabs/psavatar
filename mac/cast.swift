// The cast sidebar: search, collections, portraits, favorites and a personality card.
// Everything shown here comes from the approved catalog compiled into the Rust library.
import AppKit

struct Personality: Decodable {
  let bio, speechStyle: String
  let traits: [String: Double]
  let lines: [String: [String]]
}

struct CharacterInfo: Decodable {
  let id, name, role, description: String
  let tags, styles: [String]
  let collection, era: String?
  let personality: Personality?

  var group: String { collection ?? "Studio originals" }

  static func load() -> [CharacterInfo] {
    let raw = avatar_catalog()!
    defer { avatar_free(raw) }
    let data = Data(String(cString: raw).utf8)
    return (try? JSONDecoder().decode([CharacterInfo].self, from: data)) ?? []
  }

  /// Every word of the query has to appear somewhere on the card.
  func matches(_ query: String) -> Bool {
    let text = ([id, name, role, description, group, era ?? "", personality?.bio ?? ""] + tags + styles)
      .joined(separator: "\n")
    return query.split(separator: " ").allSatisfy { text.localizedCaseInsensitiveContains($0) }
  }

  func portrait() -> NSImage? {
    var length = 0
    guard let bytes = avatar_preview(id, &length) else { return nil }
    return NSImage(data: Data(bytes: bytes, count: length))
  }
}

let accent = NSColor(srgbRed: 0.44, green: 0.91, blue: 0.81, alpha: 1)

class PortraitItem: NSCollectionViewItem {
  static let id = NSUserInterfaceItemIdentifier("portrait")
  let picture = NSImageView()
  let caption = NSTextField(labelWithString: "")
  let star = NSTextField(labelWithString: "★")

  override func loadView() {
    view = NSView(frame: NSRect(x: 0, y: 0, width: 84, height: 104))
    picture.frame = NSRect(x: 0, y: 20, width: 84, height: 84)
    picture.imageScaling = .scaleProportionallyUpOrDown
    picture.wantsLayer = true
    picture.layer?.cornerRadius = 10
    picture.layer?.masksToBounds = true
    picture.layer?.borderColor = accent.cgColor
    caption.frame = NSRect(x: -3, y: 0, width: 90, height: 16)
    caption.alignment = .center
    caption.lineBreakMode = .byTruncatingTail
    star.frame = NSRect(x: 63, y: 82, width: 18, height: 18)
    star.font = .systemFont(ofSize: 13)
    star.textColor = .systemYellow
    let shadow = NSShadow()
    shadow.shadowColor = .black
    shadow.shadowBlurRadius = 3
    star.shadow = shadow
    for part in [picture, caption, star] { view.addSubview(part) }
  }

  override var isSelected: Bool { didSet { mark() } }

  func mark() {
    picture.layer?.borderWidth = isSelected ? 3 : 0
    caption.textColor = isSelected ? accent : .secondaryLabelColor
    caption.font = .systemFont(ofSize: 11, weight: isSelected ? .semibold : .regular)
  }

  func show(_ info: CharacterInfo, _ image: NSImage?, favorite: Bool) {
    picture.image = image
    caption.stringValue = info.name
    star.isHidden = !favorite
    view.toolTip = info.name + " · " + info.role + "\n" + info.description
    view.setAccessibilityElement(true)
    view.setAccessibilityRole(.button)
    view.setAccessibilityLabel(info.name + ", " + info.role + (favorite ? ", favorite" : ""))
    mark()
  }
}

class GroupHeader: NSView, NSCollectionViewElement {
  static let id = NSUserInterfaceItemIdentifier("group")
  let label = NSTextField(labelWithString: "")

  override init(frame: NSRect) {
    super.init(frame: frame)
    label.font = .systemFont(ofSize: 11, weight: .bold)
    label.textColor = .tertiaryLabelColor
    label.frame = NSRect(x: 14, y: 2, width: 260, height: 16)
    addSubview(label)
  }
  required init?(coder: NSCoder) { fatalError("Built in code") }
}

/// Five bars for the traits in the character's profile.
class TraitView: NSView {
  static let names = ["warmth", "mischief", "patience", "talkativeness", "competitiveness"]
  static let labels = ["Warm", "Mischievous", "Patient", "Talkative", "Competitive"]
  var traits = [String: Double]() { didSet { needsDisplay = true } }

  override func draw(_ dirty: NSRect) {
    guard !traits.isEmpty else { return }
    for (i, name) in Self.names.enumerated() {
      let y = bounds.height - CGFloat(i + 1) * 14
      Self.labels[i].draw(
        at: NSPoint(x: 0, y: y),
        withAttributes: [
          .font: NSFont.systemFont(ofSize: 10), .foregroundColor: NSColor.secondaryLabelColor,
        ])
      let track = NSRect(x: 72, y: y + 4, width: bounds.width - 72, height: 5)
      NSColor(white: 1, alpha: 0.1).setFill()
      NSBezierPath(roundedRect: track, xRadius: 2.5, yRadius: 2.5).fill()
      var bar = track
      bar.size.width = max(5, track.width * CGFloat(traits[name] ?? 0))
      accent.setFill()
      NSBezierPath(roundedRect: bar, xRadius: 2.5, yRadius: 2.5).fill()
    }
  }
}

class CastBrowser: NSView, NSSearchFieldDelegate, NSCollectionViewDataSource,
  NSCollectionViewDelegateFlowLayout
{
  static let width: CGFloat = 300
  static let everyone = "Everyone"
  static let starred = "Favorites"
  let cast: [CharacterInfo]
  let portraits: [String: NSImage]
  let onSelect: (CharacterInfo) -> Void
  let onGreet: () -> Void
  let search = NSSearchField()
  let filter = NSPopUpButton()
  let grid = NSCollectionView()
  let empty = NSTextField(wrappingLabelWithString: "")
  let title = NSTextField(labelWithString: "")
  let subtitle = NSTextField(labelWithString: "")
  let bio = NSTextField(wrappingLabelWithString: "")
  let traits = TraitView()
  let greet = NSButton(title: "Say hello", target: nil, action: nil)
  let star = NSButton(title: "☆", target: nil, action: nil)
  let surprise = NSButton(title: "Surprise me", target: nil, action: nil)
  var sections = [(name: String, members: [CharacterInfo])]()
  var current = ""
  // Automated runs must not disturb the visitor's saved choices.
  let store: UserDefaults?
  var favorites: Set<String>

  init(cast: [CharacterInfo], store: UserDefaults?, onSelect: @escaping (CharacterInfo) -> Void,
    onGreet: @escaping () -> Void)
  {
    self.cast = cast
    self.store = store
    self.onSelect = onSelect
    self.onGreet = onGreet
    portraits = Dictionary(
      uniqueKeysWithValues: cast.compactMap { c in c.portrait().map { (c.id, $0) } })
    favorites = Set(store?.stringArray(forKey: "favorites") ?? [])
    super.init(frame: NSRect(x: 0, y: 0, width: Self.width, height: 724))
    build()
    reload()
  }
  required init?(coder: NSCoder) { fatalError("Built in code") }

  private func build() {
    wantsLayer = true
    layer?.backgroundColor = NSColor(srgbRed: 0.045, green: 0.055, blue: 0.09, alpha: 1).cgColor
    func place(_ view: NSView, _ x: Int, _ y: Int, _ width: Int, _ height: Int) {
      view.frame = NSRect(x: x, y: y, width: width, height: height)
      addSubview(view)
    }
    let brand = NSTextField(labelWithString: "PSAvatar")
    brand.font = .systemFont(ofSize: 21, weight: .bold)
    place(brand, 14, 684, 150, 28)
    surprise.bezelStyle = .rounded
    surprise.controlSize = .small
    surprise.target = self
    surprise.action = #selector(shuffle)
    place(surprise, 186, 686, 102, 24)
    search.placeholderString = "Name, era, mood or style"
    search.delegate = self
    place(search, 14, 650, 272, 27)
    filter.target = self
    filter.action = #selector(refilter)
    filter.setAccessibilityLabel("Collection")
    var groups = [String]()
    for info in cast where !groups.contains(info.group) { groups.append(info.group) }
    filter.addItems(withTitles: [Self.everyone, Self.starred])
    filter.menu?.addItem(.separator())
    filter.addItems(withTitles: groups)
    place(filter, 11, 618, 278, 26)

    let layout = NSCollectionViewFlowLayout()
    layout.itemSize = NSSize(width: 84, height: 104)
    layout.minimumInteritemSpacing = 8
    layout.minimumLineSpacing = 8
    layout.sectionInset = NSEdgeInsets(top: 2, left: 12, bottom: 10, right: 12)
    layout.headerReferenceSize = NSSize(width: Self.width, height: 22)
    grid.collectionViewLayout = layout
    grid.isSelectable = true
    grid.allowsEmptySelection = true
    grid.backgroundColors = [.clear]
    grid.dataSource = self
    grid.delegate = self
    grid.register(PortraitItem.self, forItemWithIdentifier: PortraitItem.id)
    grid.register(
      GroupHeader.self, forSupplementaryViewOfKind: NSCollectionView.elementKindSectionHeader,
      withIdentifier: GroupHeader.id)
    let scroll = NSScrollView()
    scroll.drawsBackground = false
    scroll.hasVerticalScroller = true
    scroll.scrollerStyle = .overlay
    scroll.documentView = grid
    place(scroll, 0, 268, 300, 344)
    empty.alignment = .center
    empty.textColor = .secondaryLabelColor
    place(empty, 30, 430, 240, 60)

    let rule = NSBox()
    rule.boxType = .separator
    place(rule, 14, 262, 272, 1)
    title.font = .systemFont(ofSize: 17, weight: .bold)
    title.lineBreakMode = .byTruncatingTail
    place(title, 14, 230, 236, 24)
    star.isBordered = false
    star.font = .systemFont(ofSize: 20)
    star.target = self
    star.action = #selector(toggleFavorite)
    place(star, 256, 228, 30, 28)
    subtitle.font = .systemFont(ofSize: 11, weight: .medium)
    subtitle.textColor = accent
    subtitle.lineBreakMode = .byTruncatingTail
    place(subtitle, 14, 213, 272, 16)
    bio.font = .systemFont(ofSize: 11)
    bio.textColor = .labelColor
    bio.lineBreakMode = .byWordWrapping
    bio.maximumNumberOfLines = 6
    bio.cell?.truncatesLastVisibleLine = true
    place(bio, 14, 124, 272, 86)
    place(traits, 14, 48, 272, 72)
    greet.bezelStyle = .rounded
    greet.controlSize = .large
    greet.target = self
    greet.action = #selector(hello)
    place(greet, 8, 9, 284, 32)
  }

  // MARK: Choosing

  var visible: [CharacterInfo] { sections.flatMap { $0.members } }

  func reload() {
    let query = search.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
    let wanted = filter.titleOfSelectedItem ?? Self.everyone
    let shown = cast.filter { info in
      (wanted == Self.everyone || info.group == wanted
        || (wanted == Self.starred && favorites.contains(info.id)))
        && info.matches(query)
    }
    sections = []
    for info in shown {
      if let i = sections.firstIndex(where: { $0.name == info.group }) {
        sections[i].members.append(info)
      } else {
        sections.append((info.group, [info]))
      }
    }
    empty.stringValue =
      wanted == Self.starred && favorites.isEmpty
      ? "Star a character to keep them here." : "No one matches. Try an era, an animal or a mood."
    empty.isHidden = !shown.isEmpty
    grid.reloadData()
    highlight(scroll: true)
  }

  private func path(_ id: String) -> IndexPath? {
    for (s, section) in sections.enumerated() {
      if let i = section.members.firstIndex(where: { $0.id == id }) {
        return IndexPath(item: i, section: s)
      }
    }
    return nil
  }

  private func highlight(scroll: Bool) {
    let target = Set([path(current)].compactMap { $0 })
    if grid.selectionIndexPaths != target {
      grid.deselectAll(nil)
      grid.selectionIndexPaths = target
    }
    if scroll && !target.isEmpty {
      grid.layoutSubtreeIfNeeded()
      // Leave room for the collection heading above a first row.
      if let frame = target.first.flatMap({ grid.layoutAttributesForItem(at: $0)?.frame }) {
        grid.scrollToVisible(frame.insetBy(dx: 0, dy: -30))
      }
    }
  }

  /// The single way to change character, from a click, the keyboard, a menu or a test.
  func choose(_ id: String) {
    guard let info = cast.first(where: { $0.id == id }) else { return }
    let changed = id != current
    current = id
    highlight(scroll: true)
    title.stringValue = info.name
    subtitle.stringValue = [info.role, info.era].compactMap { $0 }.joined(separator: "  ·  ")
    subtitle.toolTip = subtitle.stringValue
    bio.stringValue = info.personality?.bio ?? info.description
    bio.toolTip = [bio.stringValue, info.personality?.speechStyle].compactMap { $0 }
      .joined(separator: "\n\n")
    traits.traits = info.personality?.traits ?? [:]
    traits.setAccessibilityLabel(
      TraitView.names.map { "\($0) \(Int(100 * (traits.traits[$0] ?? 0)))%" }.joined(separator: ", "))
    showStar()
    store?.set(id, forKey: "actor")
    if changed { onSelect(info) }
  }

  @objc func next() { step(1) }
  @objc func previous() { step(-1) }
  private func step(_ by: Int) {
    let list = visible
    guard !list.isEmpty else { return }
    guard let i = list.firstIndex(where: { $0.id == current }) else {
      choose(list[0].id)
      return
    }
    choose(list[(i + by + list.count) % list.count].id)
  }
  @objc func shuffle() {
    if let pick = visible.filter({ $0.id != current }).randomElement() { choose(pick.id) }
  }
  @objc func hello() { onGreet() }
  @objc func focusSearch() { window?.makeFirstResponder(search) }
  @objc func refilter() { reload() }
  func controlTextDidChange(_ notification: Notification) { reload() }
  /// Return picks the first match, so a visitor can type a name and keep going.
  func control(_ control: NSControl, textView: NSTextView, doCommandBy command: Selector) -> Bool {
    guard command == #selector(NSResponder.insertNewline(_:)), let first = visible.first else {
      return false
    }
    if path(current) == nil { choose(first.id) }
    window?.makeFirstResponder(grid)
    return true
  }

  @objc func toggleFavorite() {
    if favorites.remove(current) == nil { favorites.insert(current) }
    store?.set(favorites.sorted(), forKey: "favorites")
    showStar()
    reload()
  }
  private func showStar() {
    let on = favorites.contains(current)
    star.title = on ? "★" : "☆"
    star.contentTintColor = on ? .systemYellow : .secondaryLabelColor
    star.toolTip = on ? "Remove from favorites" : "Add to favorites"
    star.setAccessibilityLabel(star.toolTip)
  }

  // MARK: Grid

  func numberOfSections(in _: NSCollectionView) -> Int { sections.count }
  func collectionView(_: NSCollectionView, numberOfItemsInSection section: Int) -> Int {
    sections[section].members.count
  }
  func collectionView(_ view: NSCollectionView, itemForRepresentedObjectAt path: IndexPath)
    -> NSCollectionViewItem
  {
    let item = view.makeItem(withIdentifier: PortraitItem.id, for: path) as! PortraitItem
    let info = sections[path.section].members[path.item]
    item.show(info, portraits[info.id], favorite: favorites.contains(info.id))
    return item
  }
  func collectionView(
    _ view: NSCollectionView, viewForSupplementaryElementOfKind kind: String, at path: IndexPath
  ) -> NSView {
    let header =
      view.makeSupplementaryView(ofKind: kind, withIdentifier: GroupHeader.id, for: path)
      as! GroupHeader
    header.label.stringValue = sections[path.section].name.uppercased()
    return header
  }
  func collectionView(_: NSCollectionView, didSelectItemsAt paths: Set<IndexPath>) {
    if let path = paths.first { choose(sections[path.section].members[path.item].id) }
  }
  // Clicking empty space keeps the current character marked.
  func collectionView(_: NSCollectionView, didDeselectItemsAt _: Set<IndexPath>) {
    DispatchQueue.main.async {
      if self.grid.selectionIndexPaths.isEmpty { self.highlight(scroll: false) }
    }
  }
}
