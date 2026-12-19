# Style protocol

A style dictionary sits above the model during drawing. It can replace an eye, an entire head, a material or a stage procedure. The `paint` procedure consumes the current path with the model's fill color already selected. Save and restore around a fill to retain the path for an outline. Set `elastic` for jaw-driven stretch, `eyeRatio` for brightEye geometry and `hatch` for engrave at model-selected locations. Orbit uses its own display geometry. Keep clips local with gsave, newpath and grestore.

For a new page treatment, register the style and opt the model in explicitly.

```postscript
<< /PageSize [320 320] >> setpagedevice
(cast/companion/load.ps) run
Avatar begin
styles /etching << /paint /etch load /elastic .09 /eyeRatio .8 /hatch true >> put
actors /companion get /compatible get /etching true put
0 0 320 320 /companion /etching << /expression /happy >> draw
end showpage
```

`/companion describe /styles get` lists compatibility. `/machine /midnight resolveStyle` returns /silk even when Krampus has loaded midnight. An unknown, incompatible or unloaded style falls back to the preferred style, as does /auto. In a reviewed package, put the style module under lib/styles and declare it in the [descriptor and loader](catalog.md). Compare [Pip in two styles](../gallery/styles.png) or read [Lumen’s stitched felt](../lib/styles/felt.ps) and [Pebble's stamp](../lib/styles/stamp.ps).

The [wash example](../examples/wash.ps) adds [a page-only treatment](../lib/styles/wash.ps) using the same paintkit operators as the book. Load PSCat's artkit and paintkit first, seed before painting, and keep the page's paper, style opt-in and model calls together. The wash and liner consume random values. The native packages have no paintkit imports. Render twice with `target/tools/bin/pscat --lint-strict --png target/wash.png examples/wash.ps` and inspect the contour and far eye at 144 dpi.
