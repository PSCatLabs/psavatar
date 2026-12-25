# Packages and catalog

## Take Pip to another page

From the repository root with Python 3, export into a fresh folder. The exported folder needs only PSCat to render.

```sh
python3 scripts/package.py companion target/pip
renderer="$PWD/target/tools/bin/pscat"
(
  cd target/pip
  echo '<< /PageSize [400 400] >> setpagedevice
  (cast/companion/load.ps) run Avatar begin
  0 0 400 400 /companion /print << /expression /happy /transparent true >> draw
  end showpage' | "$renderer" --read-root . --lint-strict --transparent --png cameo.png -
)
```

The export includes README.md, API.md, avatar.schema.json and a runnable example.ps that reproduces the preview. The exporter prints every resource. It strips the optional live profile reference. Pip loads core, expressions, features/face, bounce, print, silk and his own model. There are no book files, voices or other models in the export. Run `bash scripts/check-packages.sh` to reproduce all approved previews and the transparent Pip golden in independent roots. The [book check](../scripts/check-book.sh) adds ArtColony's own page resources to this export in a temporary folder.

## Find an actor

```sh
cargo run --locked --release -- cast
target/release/psavatar cast 1960s
target/release/psavatar catalog --live print
target/release/psavatar catalog tongue
target/release/psavatar catalog --gallery
```

`cast` prints one line per character. `catalog` prints the full JSON. Queries match ID, name, role, description, collection, era, tag, style or control, case-insensitively. Multiple terms must all match. Preview names are relative to cast/ID. See [everyone at a glance](cast.md).

The Mac sidebar groups live characters by collection and also searches their biographies. Its portraits are the approved previews compiled into the library, so nothing is read from cast/ at run time. Selecting a character clears memory and stops pending work. Only the IDs in [gallery.json](../cast/gallery.json) supply the public cards and default exports. Pip's two extra readings are curated separately. The guide emits selected display fields and scripted assets only.

## Start a character

Run `python3 scripts/package.py --starter wren target/wren` with an unused ID. This creates a working illustration based on Pebble, independent of the native build. In that folder edit cast/wren/model.ps, its avatar.json and any new style. Render `example.ps` as described in its README. Inspect the proof before updating preview.png. Bring just the finished character directory and new style modules into the checkout for review. Keep core and the existing styles shared.

[avatar.schema.json](../schemas/avatar.schema.json) and [profile.schema.json](../schemas/profile.schema.json) describe the two files using JSON Schema 2020-12. Both schemas are standalone. Check the [build validator](../src/package.rs) for cross-field rules, exact UTF-8 byte limits and ID validation. The build also checks dependency order, paths, profile linkage and loader text. Tests verify the declared values against the actual rendered rig. Schema validation alone cannot establish those properties or whether the code is safe.

## Approve a package

1. Use the starter or follow [Pebble](../cast/pebble) with a new stable ID. Use lowercase ASCII letters, digits and underscores, starting with a letter, up to 40 characters. Write the [model](character-authoring.md) and any new [style](style-authoring.md) in PostScript.
2. Set schema, asset and core to 1. Fill out avatar.json with the display fields, origin, tags, preferred style, compatible styles, views, bounds, resting anchors and supported numeric controls. Version 1 uses a common portrait rig plus optional tongue. Use the literal module order core, expressions, features/face, then styles in descriptor order. Write load.ps with the same fixed imports and the model last. No generated loader is needed for direct pages.
   Add `collection`, the sidebar heading, and `era`, a short period label. Both are optional. Name styles, collections and tags after a technique or a period. Draw an original character. Never name or imitate a studio, a series, an existing character or a real person.
3. Run `python3 scripts/review.py ID`. It writes load.ps and the fixed descriptor fields, measures the anchors from the artwork and renders a 20-pose sheet, both views, each style, the 16:9 stage and the frame time into target/review/. Inspect them all, then repeat with `--accept` to store preview.png (192 square with view 1, smile .52, asym .32 and gx −.5 in the default style). Tests check the advertised controls, styles, placements, load order and preview pixels.
4. Motion is optional. Its amplitude, speed, resting smile and lid offset, and blink period in seconds apply independently of a voice. Omit profile for an illustration-only catalog entry. It can perform a silent replay or borrow an explicit voice in an [offline movie](talking-movie.md). For native use, add `"profile": "profile.json"` and follow [Pip's profile](../cast/companion/profile.json). Choose slt, rms, awb or kal16 and a delivery of happy, dry, skeptical or deadpan. The script contains one literal `{word}` slot. Optional `pitch` from 0.75 to 1.35 plays the shared voice slower and deeper or quicker and smaller. Optional `personality` is described below. Keep endpoint settings and credentials out of packages.
5. Review the sources, add the ID to [approved.json](../cast/approved.json), test, and rebuild with `bash scripts/build.sh`. Keep new entries out of gallery.json until their synthetic media have been reviewed.

`bash scripts/check-catalog.sh` reverses the catalog and gives Pebble a fifth voice in a temporary checkout. Add `--native` on a Mac with Flite installed by setup to exercise the muted picker and Stop. No source edits are needed for that change.

## Give a character a personality

`personality` in profile.json follows the persona section of [GamingDen's social contract](https://github.com/ArtColony/GamingDen/blob/main/docs/contracts/social.md), as data.

| Field | Use |
|---|---|
| `bio`, `speechStyle` | At most 512 bytes each. Sent to a configured chat model. The sidebar shows the bio. |
| `traits` | `warmth`, `mischief`, `patience`, `talkativeness`, `competitiveness` from 0 to 1. Drawn as bars in the sidebar. |
| `lines` | One to twelve authored lines each for `greetNew`, `thinking`, `idle`, `farewell` and `fallback`. ASCII, at most 18 words. |
| `maxWords`, `topicsAvoid` | Reply length from 8 to 45 words and subjects to steer around. Sent to the chat model. |

**Say hello** speaks a `greetNew` line without the microphone or a model. In the scripted route, hellos and goodbyes use the matching lines, and later turns alternate `fallback` with the `{word}` script. `thinking` and `idle` lines appear as text only.

GamingDen's `play`, game situations, `performances` and memory policy stay with its own persona packages. Pip, Vesper, Orbit, Pekoe, Professor Quill and Sophia are adapted from there, with the board-game lines rewritten for conversation.

## Trust and replay

The build reads metadata without executing artwork. It rejects duplicate IDs, mismatched versions, unsafe paths, indirect files, missing modules, mismatched loaders, invalid control ranges and unsupported profiles. Approval covers the PostScript source as well as metadata. Review source changes like code. Direct page imports assume trusted input.

The native binary contains separate module references. Stage assembles one model and its declared dependencies into one in-memory psanim scene. The model supplies the actor name. Runtime input reaches the renderer only through numeric signals. The movie has empty read roots and the untrusted operation budget. The original four v1 identities retain asset 1. Only revision 1 is available, and replay fails on any missing revision. Treat art, dependent styles and motion as part of that revision. A future incompatible revision needs an explicit resolver and preserved old sources.
