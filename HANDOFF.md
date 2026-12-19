# PSAvatar handoff · December 18, 2026

**The native demo works. The POC release is still open.** [INIT.md](INIT.md) requires M0–M4. The demonstrations exist through M4, with device and human review outstanding. M5–M7 are future work. The biggest engineering gap for a growing cast is that one illustrated character cannot currently be selected, distributed and used as a self-contained dependency.

**Recommended next session** — Start [#5](https://github.com/PSCatLabs/psavatar/issues/5) in this repository with Pip. Prove that one actor works alone in a book and in the renderer before migrating the rest. Preserve this handoff and the current gallery as the comparison point. A fresh session gives that cross-cutting change its own review and rollback point. There is no technical need to start a new repository. Device checks can proceed independently.

Audited [holiday baseline 1fa3c01](https://github.com/PSCatLabs/psavatar/tree/1fa3c01) plus the [book compatibility example](examples/book-page.ps) added during handoff. See the [live guide](https://pscatlabs.github.io/psavatar/), [implementation ledger](docs/milestones.md) and [POC tracker](https://github.com/PSCatLabs/psavatar/issues/1).

## What passed and what remains

| INIT gate | Evidence | Remaining work |
|---|---|---|
| M0 · Spike | [Upstream refs, reproduction and migration example](docs/upstream-audit.md). Reproduced 297 Muse frames, changed signals at fixed time and exercised the native playback clock. | Spike complete on pinned releases. Recheck the actual OOP and NeWS APIs before an upgrade. |
| M1 · Illustration | [Paired views](gallery/pairs.png), [expressions](gallery/sheet.png), [style comparison](gallery/styles.png), [transparent art](gallery/portrait.png), [guest actor](demos/guest.ps), [holiday panels](gallery/holiday.png). | Required examples exist. Finish [visual sign-off](https://github.com/PSCatLabs/psavatar/issues/3) across views, scales and subtle poses. The broader authoring contract in §5 is partial. |
| M2 · Acting | Four [12-second silent takes](https://pscatlabs.github.io/psavatar/#gallery), seeded idle, gestures, listening and thinking. Pip performs one line three ways. | Review timing at normal speed. All four silent takes use the same cue sequence with different rigs and motion parameters. More individual staging would improve the cast. |
| M3 · Speech | Six voiced exports including [Krampus](gallery/krampus-deadpan.mp4). Local Flite segments, timed mouth shapes, RMS fallback and [replay assets](gallery/krampus-deadpan). | Listen to all voices, compare Pip’s three readings and check perceived consonant closure and sync under [#3](https://github.com/PSCatLabs/psavatar/issues/3). Stream length alone cannot establish this. |
| M4 · Native | [AppKit](gallery/krampus-window.png), four characters, local Whisper → Qwen → Flite, scripted mode, configurable chat, typed input and Stop. Ten completed synthetic turns and one interrupted turn with muted playback. | [#2](https://github.com/PSCatLabs/psavatar/issues/2) covers microphone grant/deny, silence, missing output, live turns, audible response latency and a 15-minute real-time run. |
| M5 · Later | Individual performances and explicit Stop exist. | Ensemble dialogue, hands-free turn-taking, echo management and barge-in remain open. |
| M6 · Later | [Agora design note](docs/agora-integration.md) only. | Verify Stage’s actual display and input contract, then demonstrate one surface driven by the same selected asset and clock. |
| M7 · Stretch | Pages plays exported files and selects pre-rendered poses. | Isolate file and process dependencies. Replay a pinned clip under WASM with a browser clock and compare reference frames. |

## What a book illustrator can use today

[lib/actors.ps](lib/actors.ps) is a real PSCat library. It supports head-and-shoulders portraits, inset reactions, comic panels and transparent overlays. This call draws Pip looking down to the left in a turned view. The enclosing page supplies the background and props.

```postscript
<< /PageSize [612 612] >> setpagedevice
(lib/actors.ps) run
Avatar begin
118 118 376 376 /companion /print
  << /transparent true /view 1 /gx -.86 /gy -.9 /smile .65 >> draw
end showpage
```

Use `--transparent` as well for an alpha PNG. [Controls and ranges](docs/character-authoring.md) and [style authoring](docs/style-authoring.md) describe the contract. [Pebble](demos/guest.ps) proves a fifth illustration and its own style can be written entirely in PostScript. Pebble has no live profile or replay ID.

**Tested against [ArtColony/childrens_book](https://github.com/ArtColony/childrens_book/tree/2b02b5d796d0f02d35d8d5154fb4cef7e25f0e6d).** The optional [book check](scripts/check-book.sh) uses that checkout’s binder, `cb_book.ps`, paper and Moss. It draws Moss before and after a clipped Pip cameo. Both the book’s PSCat 0.7.0-rc.4 and PSAvatar’s 0.8.0 passed strict lint and produced a one-page PDF and PNG. The previews were inspected. Their pixels differ across pins. Keep separate version baselines. This verifies one composition, with no edits to ArtColony.

```sh
# From PSAvatar with a trusted sibling checkout and the book's pscat on PATH
bash scripts/check-book.sh ../childrens_book
# Or opt into the PSAvatar renderer for this invocation
CB_ALLOW_PSCAT=1 PATH="$PWD/target/tools/bin:$PATH" bash scripts/check-book.sh ../childrens_book
# Both write target/book-page.png and target/book-page.pdf
```

Moss is positioned by a ground point and shell radius. Pip fills a clipped rectangle using a 320-unit design height and neck pivot at (0, −72). A page author must choose scale, eyelines, cutouts and prop placement manually. The current ink treatment does not inherit the book’s watercolor brushes. A walking character carrying a lantern would need body, hand and prop anchors. Full-body IK was explicitly deferred in §5.

## Where the vocabulary runs out

- **Drawing.** The shared procedures cover paired eyes, a reusable eye, lips, symmetry, hatching, color and a viewport. Character-specific geometry and costumes are mostly inside head and torso procedures. The styles `bounce`, `silk`, `print` and `midnight` can change geometry or paint. There is no supported-style query, named attachment map, measured bounding box or per-actor rig description. Unknown styles silently use the preferred style.
- **Static direction.** Fourteen common numeric controls include view, plus a transparency flag. Krampus adds a static tongue. Direct PSCat draws trust the supplied dictionary. In a 400-pixel Pip test, `<< /expression /happy >>` rendered byte-for-byte like `<< >>`. Setting smile, jaw, lids and brows changed the image. [The sheet](demos/sheet.ps) and [guide builder](scripts/site.sh) hand-code different recipes. There is no common named still-pose library.
- **Timed direction.** [The evaluator](src/lib.rs) has eight non-neutral expression targets, six intents, seven gestures and seven viseme labels. Its expression targets drive five face channels. Idle motion, mood, gaze and speech are layered separately. Nonhuman rigs can reinterpret them. There is no independent cheek control or general per-rig binding table. The [v1 stream](docs/performance-schema.md) supports incremental validation through `Clip::push`. The app constructs the whole utterance before playback.
- **Personality.** [Motion](src/lib.rs), [voice, delivery, persona and scripted replies](src/voice.rs), [selector text](mac/main.swift) and gallery choices are distributed across source files. The same actor order is assumed on both sides of the native bridge. A new live actor requires code changes. A reordered list could assign the wrong identity if the mappings diverge.

## Proposed package and catalog design

These are follow-up tasks. The directory layout in INIT §9 was illustrative. A single crate and dictionaries are reasonable for this baseline. **Selective loading, discoverability and reuse are the missing capabilities.** [Stage::new](src/render.rs) currently embeds the entire `lib/actors.ps` with `include_str!`. There are no tracked packages in `cast/`. Splitting that file and concatenating the whole cast at build time would preserve the problem.

### 1. Extract Pip first · [#5](https://github.com/PSCatLabs/psavatar/issues/5)

Prove a small dependency layout before finalizing a schema.

```text
lib/core.ps                  namespace, registration, viewport, defaults
lib/features/face.ps         reusable feature procedures and landmarks
lib/styles/                  individually loadable drawing treatments
cast/companion/avatar.json   identity, version, capabilities, dependencies
cast/companion/model.ps      silhouette, outfit, colors and rig overrides
cast/companion/profile.json  optional motion, voice and dialogue defaults
cast/companion/preview.png   generated reference for browsing
lib/actors.ps                compatibility loader for existing trusted pages
```

Let a page load the shared modules and one model via fixed, trusted PostScript imports. Keep voice and chat metadata optional. Generate a portable folder with only the selected model and its declared dependencies. Test it in isolation with direct PSCat, including the book cameo. Keep old `Avatar begin … draw end` callers working and update tests that currently substitute the whole library as a string.

For the native renderer, resolve approved modules for one actor before constructing a movie. Test how pinned psanim accepts trusted in-memory modules while keeping file reads disabled. A single scene source may be necessary for this API. The package must remain independently usable and contain no unrelated actor programs. Compare pinned pixels and repeated seeks, check stack isolation and load two packages in either order. Then migrate Vesper, Orbit and Krampus.

### 2. Make the catalog authoritative · [#6](https://github.com/PSCatLabs/psavatar/issues/6)

- Define a versioned manifest per package with a stable ID, asset revision, display name, tags, preview, provenance, core compatibility, dependency IDs, default and compatible styles, views, control ranges, bounds and anchors. Separate appearance, movement, dialogue persona and voice so a costume or voice change preserves identity.
- Build a searchable index from reviewed manifests without executing PostScript. Catalog entries can be illustration-only. Filter by features, style or live readiness. Let the app query Rust for entries and resolve selection by stable ID. Use a searchable picker as the cast grows. Keep the public site curated.
- Fail clearly on duplicate IDs, incompatible revisions, missing dependencies, path escapes and invalid profiles. Keep model endpoints and credentials in session configuration. Never evaluate catalog text, event names, paths or dialogue as drawing code. Preserve empty read roots, operation limits, generation checks, Stop and memory reset on selection.
- Keep v1 IDs `companion`, `concierge`, `machine` and `krampus` with `asset: 1`. Resolve the precise revision for a replay, including its styles and motion defaults. A missing revision should produce a useful error. Never silently substitute the newest art. Test reordered catalogs and an independently packaged fifth actor without edits to Rust, Swift, JavaScript or shared drawing code.

### 3. Make direction reusable · [#7](https://github.com/PSCatLabs/psavatar/issues/7)

Use one reviewed set of pose targets for static PostScript and Rust. A book author should be able to choose *skeptical at 40%*, aim the gaze at a prop and override one brow. Define the precedence of defaults, named pose, intensity and explicit controls. Separate resting personality and idle motion when comparing to the film pose. Add style capability checks and named eye, neck and prop anchors.

Prove the contract on Pip and Orbit before adding more vocabulary. Render a three-panel story, retain identity across views, and match a held frame in a replay. Add a seeded paintkit treatment only after composition and control parity work. Keep page layout, typography and story props in the book project.

## Verification baseline

Run from the repository root. [Setup, launch and replay](README.md) and [model configuration](docs/local-voice-setup.md) include the complete prerequisites. The default launcher is `bash scripts/start.sh`. After native source edits run `bash scripts/build.sh` first.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
bash scripts/check-gallery.sh
cargo run --locked --release -- bench
```

Handoff rerun passed formatting, strict Clippy, 11 Rust tests and ten media checks. The short benchmark sampled 360 silent poses per actor at 1280×720 on the development Mac. Times cover pose evaluation and rendering. They exclude audio, window presentation and encoding.

| Actor | Median ms | p95 ms | Frames over 33.33 ms |
|---|---:|---:|---:|
| Pip | 3.499 | 4.014 | 0 |
| Vesper | 3.394 | 3.797 | 0 |
| Orbit | 3.004 | 3.443 | 0 |
| Krampus | 8.319 | 10.007 | 1 |

Earlier native runs measured 649 ms median to first player-clock advance on the original cast and 10.41 ms p95 frame submission on the holiday run. The original 27,000-frame soak compressed 15 minutes of logical time into 92.83 seconds. Measure actual last-syllable-to-audible-reply latency over ten turns, cold start separately, real-time drift, CPU, memory, dropped frames and interruption before signing off. Include Krampus in sustained tests. Add automated endpoint failure and native cancellation coverage alongside the existing parser, mock, visual and timing tests.

**Preserve the baseline.** PSCat 0.8.0, psanim 0.3.0, Flite 2.2, whisper.cpp 1.7.6 with tiny.en or optional base.en, llama.cpp b6000 and Qwen2.5-0.5B-Instruct Q4_K_M are recorded in the [inventory](docs/attribution.md). Keep `Cargo.lock`, [agent workflows](skills), explicit capture and the default local route. Regenerate and inspect affected art before changing goldens. Keep real speech, private prompts, logs, model weights and keys out of commits. Project licensing, redistribution and installer signing are unresolved.

### Prompt for the next session

> Read AGENTS.md, INIT.md, HANDOFF.md and docs/milestones.md. Start #5 with a working Pip package in this repo. Render it from an isolated folder with no other actors, preserve the ArtColony example, and exercise the same asset through Stage and v1 replay. Keep the current gallery unchanged unless a visual change is explicitly reviewed. Run the repository checks and report the dependencies actually loaded. Use the evidence to refine #6 and #7 before migrating the rest of the cast.
