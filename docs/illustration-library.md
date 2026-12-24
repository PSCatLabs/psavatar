# Illustrate with PSAvatar

A page needs PSCat and one exported folder. No Rust build, native application, model or audio is required. Use the [stack and drawing reference](illustration-api.md) while working.

## Choose a cast member

See [all twenty-seven characters](cast.md). These six show the range of props and compatible styles.

| Preview | ID and model | Preferred style | Other styles | Prop |
|---|---|---|---|---|
| ![Pip](../cast/companion/preview.png) | [companion](../cast/companion/model.ps) · Pip | bounce | print, silk | Clasp |
| ![Vesper](../cast/concierge/preview.png) | [concierge](../cast/concierge/model.ps) · Vesper | silk | print, bounce | Pendant |
| ![Orbit](../cast/machine/preview.png) | [machine](../cast/machine/model.ps) · Orbit | silk | print, bounce | Chest light |
| ![Krampus](../cast/krampus/preview.png) | [krampus](../cast/krampus/model.ps) · Krampus | midnight | print, silk, bounce | Bell |
| ![Lumen](../cast/lumen/preview.png) | [lumen](../cast/lumen/model.ps) · Lumen | felt | print | Star clasp |
| ![Pebble](../cast/pebble/preview.png) | [pebble](../cast/pebble/model.ps) · Pebble | stamp | print | Body |

## Render an independent portrait

Use Python 3 in the checkout to collect the fixed imports. If you received the export, start inside it with the last command. The examples assume PSCat 0.8.0 on PATH. A local install can be built with `cargo install --locked --root target/tools --version 0.8.0 --no-default-features --bin pscat pscat` and `export PATH="$PWD/target/tools/bin:$PATH"`.

```sh
python3 scripts/package.py companion target/courier
cd target/courier
pscat --read-root . --lint-strict --png proof.png example.ps
```

Change the viewport to place the courier, preserving its height across panels. Fix the style, then direct the gaze and expression. An exported example is a 192-unit reference. For a 400-unit page try

```postscript
<< /PageSize [400 400] >> setpagedevice
(cast/companion/load.ps) run
Avatar begin
0 0 400 400 /companion /print
  << /expression /skeptical /intensity .4 /view 1 /leftBrow .65 /gx -.8 >> draw
end showpage
```

## Direct a scene

![Pip follows a firefly](firefly.png)

[Follow the light](../examples/firefly.ps) blends dry and surprised poses, aims the eyes at the firefly and places a flower near Pip’s ear. Read [the three procedures](illustration-api.md#blend-aim-and-attach).

[Lumen and the River Lights](../examples/river-lights) demonstrates an original character, stitched [felt style](../lib/styles/felt.ps) and three separate pages bound by ArtColony. Compare [page two](../examples/river-lights/pages/02.ps) with the [silent performance](../examples/lumen-silent) at two seconds. Render the take with `cargo run --locked --release -- replay examples/lumen-silent target/lumen.mp4`.

![Facial range](../gallery/sheet.png)

Use the [expression table](../lib/expressions.ps) and [pose guide](character-authoring.md) for low-intensity reactions. [Pip and Orbit](../examples/direction.ps) share the targets across two rigs. [Special delivery](../examples/airmail.ps) adds an envelope and draws from the prop anchor. [The book page](../examples/book-page.ps) places a clipped portrait between two book characters. Run `bash scripts/check-book.sh ../childrens_book` from the checkout root with the book's pinned renderer.

![Pip style comparison](../gallery/styles.png)

Compare [programmable styles](style-authoring.md) and the [seeded wash example](../examples/wash.ps). The optional page treatment needs artkit and paintkit. For a new rig start with [a draft package](catalog.md). For a timed line see [talking portraits](talking-movie.md). For agent workflows see [the skills index](../skills/README.md).
