---
name: book-illustration
description: Illustrate a children's book page or storyboard with reusable PSAvatar packages, including consistent staging, prop placement and ArtColony childrens_book binder checks.
---

From the PSAvatar root use docs/illustration-library.md and examples/book-page.ps. In an isolated export read README.md and API.md. Keep paper, lettering, props and scene order in the page. Use the same actor revision, style and costume across beats. Sketch the eye line before changing the face.

```postscript
(cast/companion/load.ps) run
Avatar begin
/p << /transparent true /view 1 /gx -.8 /gy -.6 /expression /happy >> def
96 96 400 400 /companion /print p draw
96 96 400 400 /companion /print p anchors /prop get aload pop
gsave translate gold 0 -12 6 gem grestore
end
```

Provide a page size and one showpage per file. Use gsave and grestore around crops. Anchors are already in caller coordinates. Use lookAt with a page point for automatic gaze. See examples/firefly.ps. If an attachment floats, compare all seven operands and the current transform. Use both transparent controls and the CLI alpha flag for standalone cutouts.

From the repository run `bash scripts/check-book.sh ../childrens_book` with the trusted sibling checkout and its pinned PSCat. For a new sequence, stage its pages and the exported cast and lib directories with the book resources in a temporary root. Copy scripts/book.sh, .pscat-version and lib/cb_*.ps from that checkout, preserving their paths. Run `TMPDIR="$PWD" bash scripts/book.sh pages proof.pdf` there. See examples/river-lights and scripts/check-book.sh for a three-page sequence. Keep changes out of the book checkout unless requested. See docs/catalog.md for packaging.

Verify page count, strict lint, occlusion order, matched scale, gaze direction, pose readability and continuity at 72 and 144 dpi. Compare the held beat to a replay with idle isolated if requested. Keep renderer pins separate when comparing pixels.
