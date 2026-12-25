# Implementation ledger

[Tracking issue](https://github.com/PSCatLabs/psavatar/issues/1). Apple Silicon Mac mini with 16 GiB RAM, macOS 27.2.1. This is a development POC. Device and human acceptance are open.

## A larger cast · December 24, 2026

* Eighteen new characters in six collections, each group drawn by a separate agent from one brief and reviewed on 20-pose sheets. Seventeen new style modules. Pekoe, Professor Quill and Sophia came from GamingDen with unchanged artwork. The shared core, face, expressions and existing styles are untouched. See [the cast](cast.md).
* Optional `collection`, `era`, `pitch` and `personality` fields. Version 1 packages without them still load. [Fields and limits](catalog.md#give-a-character-a-personality).
* The Mac popup is now a sidebar with portraits, collections, search, favorites, trait bars and a spoken introduction. The muted run finds and draws all 25 live characters through the sidebar, interrupts one take, completes two typed turns and one introduction.
* Formatting, strict Clippy, 24 release tests, 27 isolated package previews, the reversed catalog, ten gallery streams and the movie check passed. `bench ID...` sampled 360 frames each at 1280×720. The slowest medians were Dollop 16.0 ms, Tansy 14.9 ms and Sludge 14.8 ms against a 33.3 ms frame.
* Nobody has listened to the new voices. Four Flite voices are shared by 25 characters and separated by pitch, delivery and wording. The public guide still shows only the four reviewed actors.

## Illustration and movie handoff · December 19, 2026

* [Portable illustration library #8](https://github.com/PSCatLabs/psavatar/issues/8). Start with the [manual](illustration-library.md) and [stack reference](illustration-api.md). All six exported examples and the editable starter reproduce their previews under isolated read roots. The standalone API examples rendered with strict lint. JSON Schema 2020-12 checks covered the descriptors and profiles, including invalid controls and duplicate script slots.
* [Author workflows #9](https://github.com/PSCatLabs/psavatar/issues/9). All eight [skills](../skills/README.md) passed quick_validate. A separate agent used the starter in a temporary checkout to create Lumen and felt. The [three-page book](../examples/river-lights) and Pip cameo passed ArtColony's binder on PSCat 0.7.0-rc.4 and 0.8.0. Page two matches the isolated directed portrait at 2 seconds in the [silent take](../examples/lumen-silent). Lumen and Pebble have no native profiles.
* [Standalone movies #10](https://github.com/PSCatLabs/psavatar/issues/10). See the [guide](talking-movie.md) and [Lumen example](../examples/lantern.mp4). Three locally synthesized movies had H.264 video, nonempty AAC audio and duration differences below one frame. Pip's editable clip replayed byte for byte. Frames sampled at 300, 433 and 767 ms showed closure, rounding and opening.
* [Page direction #11](https://github.com/PSCatLabs/psavatar/issues/11). [Follow the light](../examples/firefly.ps) exercises pose blending, prop-directed gaze and attachments. Reviewed at 72 and 144 dpi. Further anatomical controls and material studies remain open.
* Formatting, strict Clippy, 22 release tests, reversed catalog, six package exports and ten gallery checks passed. All original stills and re-encoded movies retained their pinned bytes. The rebuilt Mac app completed a scripted muted run with interruption and 620 presentation ticks (p95 submission 10.94 ms). Human listening, physical capture and sustained device checks remain open under #2 and #3. No publication to Pages.

## Character packages · December 19, 2026

[Individual packages #5](https://github.com/PSCatLabs/psavatar/issues/5) · [Catalog #6](https://github.com/PSCatLabs/psavatar/issues/6) · [Direction #7](https://github.com/PSCatLabs/psavatar/issues/7)

Pip was extracted first. His portrait and silent v1 replay matched the holiday baseline before migrating Vesper, Orbit and Krampus. The [export](catalog.md) now contains core, the expression table, shared face procedures, bounce, print, silk and Pip’s model. All five packages render in isolation. The four original actors retain asset 1. The app uses an approved package index, ID-based search and per-actor motion and live profiles. Pebble is illustration-only in the normal build.

* Formatting, strict Clippy, 19 release tests, ten gallery stream checks, five isolated package previews and the transparent portrait passed. All eight original PNGs and all ten re-encoded MP4s matched their tracked files byte for byte on this Mac. The guide built 24 poses with named expressions. No publication.
* The [ArtColony binder](../scripts/check-book.sh) at 2b02b5d796d0f02d35d8d5154fb4cef7e25f0e6d produced one strictly linted page on PSCat 0.7.0-rc.4 and 0.8.0 using the exported Pip package. Both previews were inspected. No edits to the book checkout.
* [Special delivery](../examples/airmail.ps), [the expression comparison](../examples/direction.ps) and [the optional paintkit treatment](../examples/wash.ps) were rendered at 72 and 144 dpi. The page's letter was moved clear of the ear. The isolated directed pose at 1.4 s matched the middle panel’s direction before background and props. Forty Pip and Orbit comparisons matched exactly, covering nine named targets and the unknown fallback at two intensities.
* Muted scripted Mac runs completed four normal voices and five in a reversed test catalog. Both stopped the first take and checked history reset. The normal run presented 621 ticks with p95 submission 10.72 ms. The final reversed run presented 726 with p95 10.73 ms. No physical microphone, listening or sustained real-time acceptance. The remaining device and listening gates below still apply.

`cargo run --locked --release -- bench` sampled 360 frames per actor at 1280×720. Each actor stayed within 33.33 ms for this short run.

| Actor | Median ms | p95 ms |
|---|---:|---:|
| Pip | 3.722 | 4.275 |
| Vesper | 3.523 | 3.744 |
| Orbit | 3.151 | 3.667 |
| Krampus | 8.621 | 10.383 |

## Original gates

See the [handoff and INIT audit](../HANDOFF.md) for the four-character benchmark, ArtColony compatibility check and proposed package work. The table below records the initial three-character baseline.

| Gate | Built and exercised | Remaining review |
|---|---|---|
| M0 | [Upstream audit](upstream-audit.md), 297-frame Muse render, fixed-time signal mutation and native playback clock. | Recheck NeWS when it ships. |
| M1 | Six PSCat gallery stills including three paired views, five expression poses per actor, transparent portrait, three panels, cross-style and a guest. | Human art direction and additional low-intensity expressions. |
| M2 | Three 12 s silent takes with seeded blinks and gaze. Fixed unclamped easing after reviewing sampled frames. | Human review of nuance and recovery at normal speed. |
| M3 | Five short spoken exports. All WAVs, manifests and event streams committed. Same line with three readings for Pip. | [#3](https://github.com/PSCatLabs/psavatar/issues/3) covers audible quality and perceptual sync. |
| M4 | [Actual AppKit content](../gallery/window.png), generation cancellation, scripted typed turns, ten completed muted local model turns and one interruption. | [#2](https://github.com/PSCatLabs/psavatar/issues/2) covers the physical microphone and speakers. |
| M5–M7 | Planned only. | Ensemble work, hands-free, Stage and WASM. |

## Holiday edition · [#4](https://github.com/PSCatLabs/psavatar/issues/4)

Krampus adds a fourth native actor, [portrait](../gallery/krampus.png), [storyboard](../gallery/holiday.png), [silent reaction](../gallery/krampus-silent.mp4), [spoken take](../gallery/krampus-deadpan.mp4) and [scripted app capture](../gallery/krampus-window.png). The [HTML guide](https://pscatlabs.github.io/psavatar/) includes 24 downloadable poses and all ten movies.

The muted scripted test completed four turns and interrupted Krampus. The separate four-character test with Whisper base.en, the checkout's running Qwen server and cast voices completed ten synthetic turns and interrupted one. It measured 2,747 UI ticks with p95 submission time 10.41 ms. Neither test covers microphone input, listening quality or perceived lip sync. The original three-actor baseline follows.

## Measured results

`cargo run --locked --release --example soak` rendered 27,000 1280×720 frames in 92.83 s, representing 900 s of logical time. The standalone process used 90.15 s user CPU and 1.97 s system CPU, max RSS 26,574,848 bytes. No encoding, window or audio device here. Two draws exceeded 33.33 ms during this run. This is an accelerated session, so power use, scheduling, and real-time audio drift need a separate live run.

| Voice take | Frames | Median render | p95 render | Over budget |
|---|---:|---:|---:|---:|
| Pip | 9,000 | 3.563 ms | 4.228 ms | 2 |
| Vesper | 9,000 | 3.405 ms | 3.944 ms | 0 |
| Orbit | 9,000 | 3.017 ms | 3.655 ms | 0 |

`bash scripts/start.sh --test` launched the window and real local models with synthetic input WAVs. The first playback was interrupted after 0.5 s of samples. The following ten completed. The last run measured 2,668 UI ticks and p95 7.31 ms from tick entry to assigning the image. This includes render, copy and CoreGraphics setup, excluding compositor and physical display latency. Playback was muted. The median submission-to-first-positive-player-sample observation was **649 ms** for the ten completed turns. Model setup and server startup were excluded. Whisper reloads every turn. The first separate CLI model check took 0.27 s and about 236 MB max RSS. A previous complete native run took 112.33 s wall time, 32.52 s user CPU and 5.18 s system CPU including child work as reported by time, excluding the separately launched server.

| Trial | STT ms | Chat ms | TTS ms | First clock advance ms |
|---|---:|---:|---:|---:|
| Interrupted |295|270|57|826|
|1|185|298|68|649|
|2|239|421|140|880|
|3|287|424|114|932|
|4|287|189|62|649|
|5|209|324|102|747|
|6|281|219|67|665|
|7|191|179|49|500|
|8|208|158|41|465|
|9|189|121|20|410|
|10|196|131|30|424|

`bash scripts/check-gallery.sh` verified three silent movies and five voiced movies. Maximum stream duration delta was 31.667 ms. This measures container duration only. The simulated clock test covers 16, 44.1 and 48 kHz over 15 minutes with p95 scheduling quantization below one frame. Neither result measures speaker-to-display skew.

## Review and release checklist

* Run cargo fmt --check, cargo clippy --locked --release --all-targets -- -D warnings and cargo test --locked --release. Exact PNG comparison applies to the pinned environment. If a different system produces a change, inspect a pixel diff before accepting new goldens.
* Review stills and sampled clip frames. The initial pass found retained paths in Vesper's eyes, clipped machine brows and a turned muzzle gap. Redraws were inspected after repairs. The skill exercise used Pebble and stamp at 72 and 144 dpi, and changed the second silent cue to an eye roll. All four SKILL.md files passed quick_validate.
* On the device, verify microphone allow and deny, silence, unplugged output, interrupted requests, Stop, selector changes and ten live turns. Time the last spoken syllable through first **audible** output and check cue alignment. Run 15 minutes with real playback, track process memory, and watch for drift. Listen to each reading and approve voice quality. Record only non-sensitive metrics.
* Review the [inventory](attribution.md), user consent, temporary-file cleanup and privacy boundaries. Do not ship an installer until signing, redistribution terms and the project license are resolved.
