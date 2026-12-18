# Style protocol

Within Avatar, register a dictionary under styles. See [the guest file](../demos/guest.ps).

```postscript
styles /stamp << /paint /etch load /elastic .09 /eyeRatio .8 /hatch true >> put
```

The paint procedure consumes the current path with an already selected fill. elastic controls jaw-driven stretch. eyeRatio changes the brightEye geometry. hatch enables engrave at model-selected anchors. The active style is above the model in dictionary lookup, so it can override eye or other feature procedures. Controls and per-draw scratch values have local scope. Use gsave, grestore and newpath around clips. See [Pip in two styles](../gallery/styles.png) for a geometry and contour change on a shared identity.

auto and unrecognized styles use the model's preferred dictionary. A known style needs to implement the four keys. Ink details are opt-in per model. The digital screen intentionally ignores organic eye proportions. Use portable paths for this first set. For a textured book variant, load paintkit explicitly and fix seeds before comparing repeated panels.
