# Character interface

Load (lib/actors.ps) run at the repository root. Only Avatar is added to the enclosing dictionary. A complete example follows.

```postscript
<< /PageSize [600 300] >> setpagedevice
(lib/actors.ps) run
Avatar begin
0 0 300 300 /concierge /auto << /asym .7 >> draw
300 0 300 300 /concierge /auto << /view 1 /gx -.4 /smile .4 >> draw
end showpage
```

The stack is x y width height actor style controls. Use positive dimensions. Local space is centered, y up, with a 320-unit high crop and a neck pivot at (0,−72). The shoulders fill the lower edge. Extend downward from that pivot in a future full-body framing. A face fits the square crop. The backdrop supports up to 2.5 times the height. Use /transparent true and the CLI --transparent flag for a cutout.

Inspect `Avatar /actors get /companion get` for geometry and preferred style and `Avatar /defaults get` for common channels. The actor supplies bg, halo, trim, eyeY, sep, mouthY, torso, head and eye. pair places the eyes and calls eye with per-side raise, side and openEye. Draw the muzzle after the masks, then pair, nose and lips. The turned rig changes eye separation and width, muzzle offset and occlusion. Each actor owns its own ears, head shape, face plate or jewelry.

| Inputs | Range | Meaning |
|---|---|---|
| view | 0, 1 | Front, right three-quarter |
| tilt, turn | −1…1 | Neck roll up to 11 degrees and small yaw offset |
| gx, gy | −1…1 | Look right and up for positive values |
| brow, asym, lid | −1…1 | Brow height, right-minus-left bias, eye aperture |
| jaw, roundness, blink | 0…1 | Opening, narrowing and lid closure |
| smile, breath, lift | −1…1 | Corners, respiration and shoulder offset |
| tongue | 0…1 | Krampus only, a static tongue extension with an open jaw |

Static numeric defaults are zero. The evaluator adds personality. The head maps these differentially. Orbit uses a level display and has no physical cheeks. See [Pebble](../demos/guest.ps) for a new actor without app edits. See [Krampus](../demos/holiday.ps) for a custom stage, independent clipped lids and horns attached to the head. His `/stage` overrides the default backdrop. Adding a live actor also requires registering its ID and pose profile in src/lib.rs, voice and persona in src/voice.rs and selector in mac/main.swift. Keep names in trusted dictionaries. Run the isolation and golden tests after edits.
