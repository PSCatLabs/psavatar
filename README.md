# PSAvatar

A PostScript cast for illustration, animation and conversation on Apple Silicon. Pip carries letters, Vesper runs the night desk and Orbit listens from space. Each portrait is a program. The same face appears on a book page, in a recorded performance and in the native Mac window.

![Three actors from the front and at three quarters](gallery/pairs.png)

## Talk to the cast

Use a current Rust toolchain, macOS Command Line Tools (Swift, Git and Make) and CMake. Install FFmpeg with ffprobe for movie export. From a checkout on Apple Silicon, run

```sh
bash scripts/start.sh
```

The first run builds the app, local recognizer, voices and still renderer, verifies the model downloads and starts a local chat server. Allow space for Rust builds and around 580 MB of model and server downloads. Subsequent launches reuse target/. Quit PSAvatar to stop the server. After source edits, run `bash scripts/build.sh` first. This is a locally signed development app. Keep it in this checkout.

Choose a character, click **Talk**, allow microphone access and click **Finish** to submit. Capture stops at 30 seconds. Type and press Return to skip capture. **Stop** or Escape cancels the current turn. Changing actors clears the four-turn memory. English only. Local voices are synthetic and the tiny chat model can give poor answers.

For a deterministic text and microphone demo without the chat model, run `bash scripts/setup.sh` once, then `open target/PSAvatar.app`. See [voice setup, endpoint configuration and privacy](docs/local-voice-setup.md).

## Watch and replay

Each link opens an exported MP4. The adjacent folder with the same stem contains the versioned timeline and any audio. Download the raw file if GitHub does not preview it.

| Actor | 12-second silent performance | Spoken performance |
|---|---|---|
| Pip, companion | [Listen and react](gallery/companion-silent.mp4) | [Enthusiastic](gallery/companion-happy.mp4) · [Skeptical](gallery/companion-skeptical.mp4) · [Dry](gallery/companion-dry.mp4) |
| Vesper, concierge | [Listen and react](gallery/concierge-silent.mp4) | [Night desk](gallery/concierge-dry.mp4) |
| Orbit, machine | [Listen and react](gallery/machine-silent.mp4) | [Incoming signal](gallery/machine-skeptical.mp4) |

All five recordings use “Well, that changes everything. Shall we try it again?” They use Flite synthesis timings. The artwork comes from PSCat 0.8.0 through psanim 0.3.0. Rust and FFmpeg suffice for replay.

```sh
cargo run --locked --release -- replay gallery/companion-happy target/replay.mp4
cargo test --locked --release
```

## Illustrate

![A firefly surprises Pip](gallery/story.png)

From the repository root, use the PSCat CLI alone. After setup its path is target/tools/bin/pscat.

```sh
target/tools/bin/pscat --dpi 144 --png target/panels.png demos/story.ps
target/tools/bin/pscat --transparent --png target/portrait.png demos/portrait.ps
```

Browse the [expressions](gallery/sheet.png), [style study](gallery/styles.png), [transparent portrait](gallery/portrait.png), [guest](gallery/guest.png) and [runnable examples](demos). Regenerate tracked outputs with `bash scripts/stills.sh`, `cargo run --locked --release -- silent` and `cargo run --locked --release -- talk`. Check streams with `bash scripts/check-gallery.sh`.

## Project notes

[Milestones and measured limits](docs/milestones.md) · [Architecture](docs/architecture.md) · [Audit](docs/upstream-audit.md) · [Character](docs/character-authoring.md) · [Style](docs/style-authoring.md) · [Acting](docs/acting-and-performance.md) · [Stream](docs/performance-schema.md) · [Agora](docs/agora-integration.md) · [Attribution](docs/attribution.md) · [Agent skills](skills)

The native test uses generated speech and muted playback. Human microphone, listening and long-session acceptance remains open in [#2](https://github.com/PSCatLabs/psavatar/issues/2) and [#3](https://github.com/PSCatLabs/psavatar/issues/3).
