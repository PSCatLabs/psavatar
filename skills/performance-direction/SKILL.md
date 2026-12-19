---
name: performance-direction
description: Direct or retime PSAvatar JSONL clips using the sample clock, gesture layers, and speech cues.
---

Copy gallery/companion-silent to target/take and edit events.jsonl. For example, change cue 2 to `{"v":1,"turn":1,"seq":2,"at_us":700000,"kind":"gesture","name":"roll","intensity":0.7,"duration_us":980000}`. Keep the manifest turn, ascending sequence and nondecreasing microseconds. Stage an anticipation, a readable hold and a return. See docs/performance-schema.md.

Run `target/release/psavatar replay target/take target/take.mp4`. A stale error usually means order or cancellation. If jaw stays closed, inspect the latest viseme. Use expression for the corners. For a guest illustration, carry the peak through `/pebble /stamp << /gy .8 /tilt .2 >> draw` after the viewport coordinates.

Watch at normal speed, then check the gaze lead, head recovery, blink duration, and consonant closures frame by frame.

For a silent beat, compare examples/letter-beat.ps with examples/letter-silent at frame 42. Run `cargo test --locked --release --test direction`. Change targets in lib/expressions.ps and keep each literal array on one line.
