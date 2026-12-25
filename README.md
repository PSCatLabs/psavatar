# PSAvatar

A PostScript cast for illustration, animation and conversation on Apple Silicon. Pip carries letters, Vesper runs the night desk, Orbit listens from space and Krampus audits the naughty list. Each portrait is a program. The same face appears on a book page, in a recorded performance and in the native Mac window.

![The whole cast](gallery/cast.png)

[Twenty-seven original characters](docs/cast.md), each in its own drawing tradition, from 1920s cut paper and rubber hose to clear-line comics, space opera, gouache pastoral, clay and 16-bit pixels. Twenty-five talk, with personalities modeled on [GamingDen](https://github.com/ArtColony/GamingDen)'s personas.

**[Visit the illustrated guide](https://pscatlabs.github.io/psavatar/)** · [Compare the new cast before and after](https://pscatlabs.github.io/psavatar/review/) · [Watch the cast](https://pscatlabs.github.io/psavatar/#gallery) · [Direct a pose](https://pscatlabs.github.io/psavatar/#characters) · [Draw a storyboard](https://pscatlabs.github.io/psavatar/#storyboards) · [Configure models](https://pscatlabs.github.io/psavatar/#setup)

![Krampus spots a familiar name](gallery/holiday.png)

## Make one talking movie

From the checkout with Rust, Git, Make, a C compiler and FFmpeg installed, give a character your own short English script. This path uses local synthesis without the microphone, app or conversation models.

```sh
bash scripts/setup.sh --movie
target/release/psavatar movie companion target/postcard.mp4 --turned --delivery skeptical --save-clip < examples/postcard.txt
```

Play `target/postcard.mp4` by itself. Omit `--save-clip` to skip the editable replay folder. Use fresh output names. See [Lumen’s movie](examples/lantern.mp4), the [movie guide](docs/talking-movie.md) and [agent skill](skills/talking-avatar-movie/SKILL.md).

## Talk to the cast

Use a current Rust toolchain, macOS Command Line Tools (Swift, Git and Make) and CMake. Install FFmpeg with ffprobe for movie export. From a checkout on Apple Silicon, run

```sh
bash scripts/start.sh
```

The first run builds the app, local recognizer, voices and still renderer, verifies the model downloads and starts a local chat server. Allow space for Rust builds and around 580 MB of model and server downloads. Subsequent launches reuse target/. Quit PSAvatar to stop the server. After source edits, run `bash scripts/build.sh` first. This is a locally signed development app. Keep it in this checkout.

Browse the portraits in the sidebar by collection, or search by name, era, animal, mood or style. **Say hello** plays a character's own introduction. **Surprise me** picks someone from the characters shown. Star favorites to keep them in one list. The Cast menu has shortcuts for search (⌘F), next and previous (⌘] and ⌘[) and the rest. Then click **Talk**, allow microphone access and click **Finish** to submit. Capture stops at 30 seconds. Type and press Return to skip capture. **Stop** or Escape cancels the current turn. Changing actors clears the four-turn memory. English only. Local voices are synthetic and the tiny chat model can give poor answers.

For a deterministic text and microphone demo without the chat model, run `bash scripts/setup.sh` once, then `open target/PSAvatar.app`. See [voice setup, endpoint configuration and privacy](docs/local-voice-setup.md).

## Watch and replay

Each link opens an exported MP4. The adjacent folder with the same stem contains the versioned timeline and any audio. Download the raw file if GitHub does not preview it.

| Actor | 12-second silent performance | Spoken performance |
|---|---|---|
| Krampus, holiday auditor | [Listen and react](gallery/krampus-silent.mp4) | [Deadpan](gallery/krampus-deadpan.mp4) |
| Pip, companion | [Listen and react](gallery/companion-silent.mp4) | [Enthusiastic](gallery/companion-happy.mp4) · [Skeptical](gallery/companion-skeptical.mp4) · [Dry](gallery/companion-dry.mp4) |
| Vesper, concierge | [Listen and react](gallery/concierge-silent.mp4) | [Night desk](gallery/concierge-dry.mp4) |
| Orbit, machine | [Listen and react](gallery/machine-silent.mp4) | [Incoming signal](gallery/machine-skeptical.mp4) |

Krampus delivers “I checked the list twice. You’re on it three times. That’s impressive.” The other five recordings use “Well, that changes everything. Shall we try it again?” They use Flite synthesis timings. The artwork comes from PSCat 0.8.0 through psanim 0.3.0. Rust and FFmpeg suffice for replay.

```sh
cargo run --locked --release -- replay gallery/companion-happy target/replay.mp4
cargo test --locked --release
```

## Illustrate

[Illustration manual and visual cast](docs/illustration-library.md) · [PostScript API](docs/illustration-api.md) · [Package a character](docs/catalog.md) · [Agent workflows](skills/README.md)

![A firefly surprises Pip](gallery/story.png)

From the repository root, use the PSCat CLI alone. After setup its path is target/tools/bin/pscat.

```sh
target/tools/bin/pscat --dpi 144 --png target/panels.png demos/holiday.ps
target/tools/bin/pscat --dpi 144 --png target/firefly.png demos/story.ps
target/tools/bin/pscat --transparent --png target/portrait.png demos/portrait.ps
```

Browse the [expressions](gallery/sheet.png), [style study](gallery/styles.png), [transparent portrait](gallery/portrait.png), [guest](gallery/guest.png) and [runnable examples](demos). Regenerate tracked outputs with `bash scripts/stills.sh`, `cargo run --locked --release -- silent` and `cargo run --locked --release -- talk`. Check streams with `bash scripts/check-gallery.sh`.

### Use one actor

Load only Pip with `(cast/companion/load.ps) run`. The [drawing API](docs/character-authoring.md) supports named expressions, individual brow overrides and anchors in page coordinates.

```postscript
<< /PageSize [400 400] >> setpagedevice
(cast/companion/load.ps) run Avatar begin
0 0 400 400 /companion /print
  << /view 1 /expression /skeptical /intensity .4 /leftBrow .6 /gx -.7 >> draw
end showpage
```

[Special delivery](examples/airmail.ps) follows Pip and a winged envelope. Compare its second panel with frame 42 of the [silent performance](examples/letter-silent). The movie adds idle and personality. The [direction tests](tests/direction.rs) compare the underlying pose pixel for pixel. The other pages show [Pip and Orbit at two intensities](examples/direction.ps) and [seeded watercolor](examples/wash.ps).

```sh
target/tools/bin/pscat --dpi 144 --png target/airmail.png examples/airmail.ps
target/tools/bin/pscat --png target/direction.png examples/direction.ps
target/tools/bin/pscat --png target/wash.png examples/wash.ps
cargo run --locked --release -- replay examples/letter-silent target/letter.mp4
cargo run --locked --release -- catalog --live print
python3 scripts/package.py companion target/pip
bash scripts/check-packages.sh
```

The [package guide](docs/catalog.md) covers standalone export, catalog search, the optional voice profile personalities and the alternate-catalog rebuild. The live actors and illustration-only Pebble and Lumen use the same package format. The legacy `lib/actors.ps` entry point still loads the original cast.

### Try an ArtColony book page

[An optional example](examples/book-page.ps) draws Pip between two appearances of Moss using ArtColony’s paper, palette and page binder. With a trusted [childrens_book checkout](https://github.com/ArtColony/childrens_book/tree/2b02b5d796d0f02d35d8d5154fb4cef7e25f0e6d) next door and its pinned PSCat on your PATH, run

```sh
bash scripts/check-book.sh ../childrens_book
```

Review `target/book-page.png`, `target/book-page.pdf` and the three-page [Lumen story](examples/river-lights) in `target/river-lights.pdf`. The script uses Python 3 to export Pip and Lumen separately, stages the build under target/ and leaves the book checkout untouched. To test our PSCat 0.8.0 instead, run `CB_ALLOW_PSCAT=1 PATH="$PWD/target/tools/bin:$PATH" bash scripts/check-book.sh ../childrens_book`. The standard static demos have no ArtColony dependency.

## Build the HTML guide

After setup, with Python 3 installed, run `bash scripts/site.sh` to render the masthead and 24 poses with PSCat. For a standalone PSCat installation, set `PSCAT` to its executable. Preview with `python3 -m http.server 8000 --bind 127.0.0.1 --directory target/pages` and visit [localhost](http://127.0.0.1:8000/).

The source is in [site/](site). After reviewing the public examples, maintainers can run `bash scripts/publish-site.sh` to rebuild and push just the static output to the root of the `gh-pages` branch. Only publish scripted fixtures. The site uses local fonts and exported media. It never starts the microphone or a model server.

## Project notes

The [original handoff](HANDOFF.md) records the pre-package baseline. See the [implementation ledger](docs/milestones.md) for the latest checks.

[Milestones and measured limits](docs/milestones.md) · [Architecture](docs/architecture.md) · [Audit](docs/upstream-audit.md) · [Character](docs/character-authoring.md) · [Style](docs/style-authoring.md) · [Acting](docs/acting-and-performance.md) · [Stream](docs/performance-schema.md) · [Agora](docs/agora-integration.md) · [Attribution](docs/attribution.md) · [Agent skills](skills/README.md)

The native test uses generated speech and muted playback. Human microphone, listening and long-session acceptance remains open in [#2](https://github.com/PSCatLabs/psavatar/issues/2) and [#3](https://github.com/PSCatLabs/psavatar/issues/3).
