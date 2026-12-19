---
name: avatar-packaging
description: Create, review, validate or export a PSAvatar character package, including the fixed PSCat loader, versioned descriptor, preview and optional live voice profile.
---

From the PSAvatar root read docs/catalog.md. For an approved ID use `python3 scripts/package.py companion target/pip`. To create an editable draft use `python3 scripts/package.py --starter wren target/wren` with a fresh ID and destination. The draft is a working copy of Pebble to redraw. It has no voice profile.

Edit cast/wren/model.ps and avatar.json in the draft. For example, changing `/sep 35` requires changing the resting eye anchors. Use the draft's API.md. Add new styles to lib/styles, compatible, styles, dependencies and load.ps in the same order. Check that preferred is included. Never substitute external strings or paths into PostScript.

```sh
renderer="$PWD/target/tools/bin/pscat"
(cd target/wren && "$renderer" --read-root . --lint-strict --png proof.png example.ps)
```

Inspect the result alongside front and turned thumbnails. Check landmark positions, shoulder join, gaze and edge clipping. Only after inspection copy proof.png to cast/wren/preview.png in the draft. When asked to integrate, review source and provenance, copy only that character folder and any new declared modules to the checkout and register the ID in cast/approved.json. Check for collisions first. Keep the gallery curated separately. Preserve shipped revisions for replay.

Run `cargo test --locked --release --test catalog` and `bash scripts/check-packages.sh`. An import mismatch usually means the loader order differs from dependencies or omits the final model. A preview mismatch warrants a visual diff with the pinned PSCat. Leave live setup out unless requested.
