---
name: visual-review
description: Inspect PSAvatar generated sheets, key frames, audio alignment and replay reproducibility before publishing.
---

Use `bash scripts/stills.sh` to regenerate tracked sheets and `bash scripts/check-gallery.sh` for stream durations. For a candidate clip, run `ffmpeg -y -i target/take.mp4 -vf 'fps=1,scale=240:135,tile=4x3' -frames:v 1 target/review.png`. Compare gallery/guest.png to the model's `/view 1` pose. Verify actor landmarks at another resolution with `target/tools/bin/pscat --dpi 144 --png target/large.png demos/guest.ps`.

When pupils fill with ink, inspect newpath after clipping. If blinks stick, inspect normalized progress before easing. A contact sheet can miss a single bad frame. Scrub the transitions and listen to all three readings.

Check consistent palette, no clipped brows, near/far eye balance, readable emotion without captions, clean lip closure, no visible cuts and a return to idle. Report missing device checks separately.

Render examples/airmail.ps, examples/direction.ps and examples/wash.ps into target/ at 72 and 144 dpi. Inspect the brooch and letter, then check both views and the single raised brow. Run `bash scripts/check-packages.sh` before accepting a package preview.
