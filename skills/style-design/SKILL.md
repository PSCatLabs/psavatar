---
name: style-design
description: Extend PSAvatar's PostScript style dictionaries with new contours, materials, and feature geometry.
---

Read lib/core.ps, lib/styles/stamp.ps and examples/wash.ps. Inside Avatar begin install `styles /stamp << /paint /etch load /elastic .09 /eyeRatio .8 /hatch true >> put`. After loading Pip, opt in with `actors /companion get /compatible get /stamp true put`. Check `/companion /stamp resolveStyle`. Invoke draw with /stamp as the second name. The paint procedure consumes a path, so use gsave and grestore around fill to retain it for an outline. A style may override eye for a custom geometry. Keep rig channels intact.

Run `target/tools/bin/pscat --png target/style.png demos/styles.ps` and render demos/guest.ps the same way. If hatch marks vanish, check whether head calls engrave. If the stroke loses its last edge, closepath before filling and stroking.

Compare eye shape, contour weight, jaw stretch and identity across styles. Inspect the silhouette and ink density both small and at 144 dpi.
