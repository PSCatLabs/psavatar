# Drawing a character

Load one package from the root of the checkout or an [export](catalog.md). All coordinates below are in the caller’s user space. The page owns the background, clipping and props.

```postscript
<< /PageSize [400 400] >> setpagedevice
(cast/companion/load.ps) run
Avatar begin
/reaction << /expression /skeptical /intensity .4 /view 1
             /gx -.65 /leftBrow .7 /transparent true >> def
0 0 400 400 /companion /print reaction draw
% Hang a little charm from Pip's brooch.
0 0 400 400 /companion /print reaction anchors /prop get aload pop
gsave translate gold 0 -12 M 0 -25 L 2 S 0 -31 7 gem grestore
end showpage
```

The stack is x y width height actor style controls. Use positive dimensions. The design origin sits at the viewport center, y up. Multiply local distances by height / 320. The shoulders extend to the bottom edge. A square fits the face. Narrower crops can trim ears. The backdrop covers up to 2.5 times the height. Use both `/transparent true` and the CLI flag `--transparent` for an alpha PNG.

Load another package in the same page by running its own load.ps. [The illustrated sheet](../examples/direction.ps) does this with Orbit and Pip. The compatibility loader `(lib/actors.ps) run` imports the four original models. Keep the namespace open only while drawing. Modules register in Avatar, and each draw saves the graphics state and opens local scratch dictionaries.

## Direct a still

Inside Avatar, `/companion describe` returns a dictionary with numeric ranges under `/controls`, supported `/views`, `/preferred`, `/styles`, `/expressions`, anchor names and `/bounds`. Bounds are the conservative square framing box [-160 -160 160 160] in design units. They include margins. To test a feature, try `/machine describe /controls get /tongue known` (false). Check [style resolution](style-authoring.md) before requesting a specific treatment.

`/companion << /expression /happy >> pose` returns the numeric dictionary used by draw. It leaves the input unchanged.

1. Start at zero. Choose neutral, happy, sad, angry, fearful, surprised, disgusted, skeptical or dry. A missing or unknown label uses neutral.
2. Multiply the five [target values](../lib/expressions.ps) by intensity, which defaults to 1 and clamps to [0,1]. The silent pose derives tilt from asymmetry × .23 and sets roundness to .85 when jaw exceeds .7.
3. Apply explicit channels independently, clamped to the ranges below. A jaw override leaves the selected rounding intact. Set both for precise articulation. Unrecognized keys are ignored. Supply numbers for numeric controls and a boolean for transparency.

| Inputs | Range | Meaning |
|---|---|---|
| view | 0, 1 | Front, right three-quarter |
| tilt, turn | −1…1 | Neck roll up to 11 degrees and small yaw offset |
| gx, gy | −1…1 | Look right and up for positive values |
| brow, asym, lid | −1…1 | Brow height, side bias, eye aperture |
| leftBrow, rightBrow | −1…1 | Optional still overrides for the raise on the viewer’s left or right, normally brow ∓ asym |
| jaw, roundness, blink | 0…1 | Opening, narrowing and lid closure |
| smile, breath, lift | −1…1 | Corners, respiration and shoulder offset |
| tongue | 0…1 | Krampus only, static extension with an open jaw |

## Place a prop or aim a look

Replace `draw` with `anchors` to get a dictionary of [x y] pairs. The neck pivot at (0,−72) and prop attachment follow the torso’s breath and lift. The prop is Pip’s clasp, Vesper’s pendant, Orbit’s chest light or Krampus’s bell. The eye centers and their midpoint `/gaze` also follow the head's tilt, jaw stretch, yaw and face placement. They describe eye sockets before pupil motion. Compare a page target with the midpoint to choose gx and gy. Use [lookAt](illustration-api.md#blend-aim-and-attach) for automatic gaze in face coordinates. [Follow the light](../examples/firefly.ps) uses mixPose to blend expressions and attachment to locate a flower on the head.

[Special delivery](../examples/airmail.ps) uses the same outfit for three beats and draws a flying envelope in front. The second panel imports the [held glance](../examples/letter-beat.ps) from frame 42 of the [silent clip](../examples/letter-silent). The direction test checks the portrait pixels before page composition, idle and personality.

## Build another rig

Start with [Pebble](../cast/pebble/model.ps). Define a model dictionary in Avatar /actors with preferred and compatible styles, bg, halo, trim, sep, eyeY, mouthY, prop, torso, head and eye. The default stage calls the palette. [Krampus](../cast/krampus/model.ps) supplies a winter stage instead. Draw the skull before the face. Use `faceFrame` around a shifted or narrowed face so the eye anchors inherit the same transform. The [shared pair](../lib/features/face.ps) computes side, raise and openEye. Pip reuses eyeX for the mask and brightEye for the iris. Orbit interprets the same controls with a segmented display. Finish with the muzzle, lips or other features in occlusion order.

Use [the package guide](catalog.md) to register the work. Check the silhouette, shoulder join, far eye, muzzle and costume at both tilt limits and both views. Keep props, page text and layout outside the model.
