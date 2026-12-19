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

The exporter prints every copied resource. It strips the optional live profile reference. Pip loads core, expressions, features/face, bounce, print, silk and his own model. There are no book files, voices or other models in the export. Run `bash scripts/check-packages.sh` to reproduce all five previews and the transparent Pip golden in independent roots. The [book check](../scripts/check-book.sh) adds ArtColony's own page resources to this export in a temporary folder.

## Find an actor

```sh
cargo run --locked --release -- catalog
target/release/psavatar catalog --live print
target/release/psavatar catalog tongue
target/release/psavatar catalog --gallery
```

Queries match ID, name, role, tag, style or control, case-insensitively. Multiple terms must all match. Preview names are relative to cast/ID. The native search filters live entries by ID, name, role, tag or style. Selecting a result clears memory and stops pending work. Only the IDs in [gallery.json](../cast/gallery.json) supply the public cards and default exports. Pip's two extra readings are curated separately. The guide emits selected display fields and scripted assets only.

## Approve a package

1. Copy the structure of [Pebble](../cast/pebble) under a new stable ID. Use lowercase ASCII letters, digits and underscores, starting with a letter, up to 40 characters. Write the [model](character-authoring.md) and any new [style](style-authoring.md) in PostScript.
2. Set schema, asset and core to 1. Fill out avatar.json with the display fields, origin, tags, preferred style, compatible styles, views, bounds, resting anchors and supported numeric controls. Version 1 uses a common portrait rig plus optional tongue. Use the literal module order core, expressions, features/face, then styles in descriptor order. Write load.ps with the same fixed imports and the model last. No generated loader is needed for direct pages.
3. Render preview.png at 192 square with view 1, smile .52, asym .32 and gx −.5 in the default style. Inspect it before accepting the reference. Tests check the advertised controls, styles, placements, load order and preview pixels.
4. Motion is optional. Its amplitude, speed, resting smile and lid offset, and blink period in seconds apply independently of a voice. Omit profile for illustration and silent replay only. For native use, add `"profile": "profile.json"` and follow [Pip's profile](../cast/companion/profile.json). Choose slt, rms, awb or kal16 and a delivery of happy, dry, skeptical or deadpan. The script contains one literal `{word}` slot. Keep endpoint settings and credentials out of packages.
5. Review the sources, add the ID to [approved.json](../cast/approved.json), test, and rebuild with `bash scripts/build.sh`. Keep new entries out of gallery.json until their synthetic media have been reviewed.

`bash scripts/check-catalog.sh` reverses the catalog and gives Pebble a fifth voice in a temporary checkout. Add `--native` on a Mac with Flite installed by setup to exercise the muted picker and Stop. No source edits are needed for that change.

## Trust and replay

The build reads metadata without executing artwork. It rejects duplicate IDs, mismatched versions, unsafe paths, indirect files, missing modules, mismatched loaders, invalid control ranges and unsupported profiles. Approval covers the PostScript source as well as metadata. Review source changes like code. Direct page imports assume trusted input.

The native binary contains separate module references. Stage assembles one model and its declared dependencies into one in-memory psanim scene. The model supplies the actor name. Runtime input reaches the renderer only through numeric signals. The movie has empty read roots and the untrusted operation budget. The original four v1 identities retain asset 1. Only revision 1 is available, and replay fails on any missing revision. Treat art, dependent styles and motion as part of that revision. A future incompatible revision needs an explicit resolver and preserved old sources.
