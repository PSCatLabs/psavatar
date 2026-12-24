---
name: character-design
description: Design a PostScript actor for PSAvatar portraits and storyboards, including distinct front and turned landmarks.
---

Study the small radio in cast/pebble/model.ps. Put an actor dictionary in Avatar /actors with preferred, compatible, prop, bg, halo, trim, sep, eyeY, mouthY and three procedures named torso, head and eye. Keep the neck pivot at (0,-72). In head, draw the skull before pair and lips. Reuse /eye /brightEye load or define a new eye in its local coordinates.

After `(cast/pebble/load.ps) run`, inside Avatar begin, try `0 0 400 400 /pebble /stamp << /view 1 /gx -.4 >> draw`. Render from the repo root with `target/tools/bin/pscat --png target/guest.png demos/guest.ps`. For missing names, check dictionary order and the /preferred fallback before editing geometry.

Check the silhouette at thumbnail size, the far eye width, the mouth's offset, and neck attachment at both tilt extremes. Check two adjacent panels for leaked graphics state.

Run `python3 scripts/review.py ID` for a pose sheet, both views, the stage and the frame time. Inspect target/review/ID-*.png, then use `--accept`. Take a technique or period as inspiration and keep the species, silhouette, costume, name and personality original.

Use docs/catalog.md for approval and profile fields. Run `bash scripts/check-packages.sh` from the root to compare isolated previews. Keep each loader in the same order as its descriptor.
