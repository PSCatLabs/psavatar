# Implementation ledger · December 18, 2026

[Tracking issue](https://github.com/PSCatLabs/psavatar/issues/1). Apple Silicon Mac mini with 16 GiB RAM, macOS 27.2.1. This is a development POC. Device and human acceptance are open.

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
