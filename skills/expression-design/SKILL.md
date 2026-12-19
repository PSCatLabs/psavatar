---
name: expression-design
description: Compose or extend PSAvatar semantic still expressions, adjust individual face channels and compare a directed pose with an animated beat across rigs.
---

Inspect `/companion describe /expressions get` inside Avatar after loading the package. From the root, inspect a target with `echo '(cast/companion/load.ps) run Avatar begin /companion describe /expressions get /happy get == end' | target/tools/bin/pscat --headless -`. Use `/companion << /expression /skeptical /intensity .4 /leftBrow .65 >> pose` to inspect the result. Intensity scales the five targets before explicit overrides. Specify roundness separately when overriding jaw. See docs/character-authoring.md.

Prefer existing targets for a single page. For a new shared expression add one literal row to lib/expressions.ps in smile, brow, asym, lid, jaw order. Keep neutral zero and preserve existing rows for replay. Update docs/performance-schema.md and cover the new name in tests/direction.rs. Timed visemes own the jaw during speech. The two independent brow overrides are still-only.

Run `target/tools/bin/pscat --png target/direction.png examples/direction.ps` and `cargo test --locked --release --test direction`. Inspect both rigs at low and full intensity, turned and front. Check eye openness, brow separation, lip shape and identity. If a label looks neutral, check the name and spelling. For timing discrepancies sample a hold with Clip::directed, then compare normal playback with idle and personality restored.
