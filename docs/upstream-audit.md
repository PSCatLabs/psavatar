# Baseline inspected 2026-12-18

| Source | Observed boundary | Decision |
|---|---|---|
| [PSCat v0.8.0](https://github.com/PSCatLabs/pscat/tree/a684c21a4d44d6e4f0463cb53ebbe90b2bc40989) | Interp::run_str, pages, host.rs typed push/pop and redraw, selftest.rs, embedded paintkit, fonts, RGB paths, raster images and transparent PNG. Default interpreter limits are open. | Use plain dictionaries for portable stills. Only trusted bundled source inside the movie, empty read roots and bounded operations. |
| [psanim v0.3.0](https://github.com/PSCatLabs/psanim/tree/ec90bdd077dbf03ae064bdacedf630d2e4d1b10d) | README, crates/psanim/src/{engine,ease,audio,signals}, docs/widgets.md. Movie::set_signal and render_at work on a loaded stateless scene. Stateful movies tick step at StepRate. Audio signals and sound cues leave device I/O to the host. No root HANDOFF in this tag. | Pin both crates exactly and use Cargo.lock. Seek from the external sample clock. Delegate curves and frame production to psanim. |
| [Widget #58](https://github.com/PSCatLabs/psanim/issues/58) | Closed. The [Mac host](https://github.com/PSCatLabs/psanim/tree/v0.3.0/hosts/macos/menubar) goes beyond the issue checklist. Images.swift consumes premultiplied RGBA in CoreGraphics. | Same pixel contract with a dedicated AppKit conversation window. |
| [OOP #1774](https://github.com/PSCatLabs/pscat/issues/1774), [traits #1796](https://github.com/PSCatLabs/pscat/pull/1796), [reservation #1824](https://github.com/PSCatLabs/pscat/pull/1824) | Epic closed, both PRs merged. No lib/oop.ps in the 0.8 crate. | Keep a single namespace. Revisit protocols and oop-reserve on upgrade. |
| [#1812](https://github.com/PSCatLabs/pscat/pull/1812), [design](https://github.com/PSCatLabs/pscat/blob/ea593880f81d55ceeff2d3adabfec219bc693f13/docs/design/news-on-pscat.md), [sketches](https://github.com/PSCatLabs/pscat/tree/ea593880f81d55ceeff2d3adabfec219bc693f13/examples/oop_psanim) | Merged. cast.ps sends step/draw, desk.ps simulates clipped children and event distribution. [Surfaces #1813](https://github.com/PSCatLabs/pscat/issues/1813) and [timers #1827](https://github.com/PSCatLabs/pscat/issues/1827) open. | Leave window policy and event dispatch to AppKit. No engine patches. |
| [Agora](https://github.com/PSCatLabs/Agora/tree/6f199f994b21e05f80cec5450e41f8f0f032e0e9) | Design kit. Stage owns display policy, Commons the provider boundary, Muse the appliance. | Later attach one surface to Stage and drive it with the same data stream. |
| [childrens_book](https://github.com/ArtColony/childrens_book/tree/2b02b5d796d0f02d35d8d5154fb4cef7e25f0e6d) | cb-moss parameterizes consistent landmarks. Pages run artkit, paintkit and cb_kit from the root under save/restore. pkwash and pkliner are candidates for a print treatment. | Load a cast once, use local viewports per panel. Keep stroke placement deterministic for motion. |

## Reproduction

[Meta Muse draft #605](https://github.com/PSCatLabs/psanim/pull/605) was open. Inspected avatar.ps, drive.py, events.json and jolly-talking.ps at the SHA below. psanim uses MIT OR Apache-2.0. No draft source vendored. Its eased P controls, seeded blinks and envelope bake informed the design. A migration from its second target maps frac 0.46 to at_us = round(0.46 × audio_duration_us) plus any lead, smile 0.95 to happy at 0.95, positive tilt to a nod. This is a semantic adaptation, with no arbitrary parameter injection.

```sh
mkdir -p target/audit
curl -fL https://raw.githubusercontent.com/PSCatLabs/psanim/82d480df7ecd2564332c5fc28fd99e9a8d71d734/examples/avatar/jolly-talking.ps -o target/audit/jolly-talking.ps
cargo run --locked --release --example spike
```

Apple arm64, 297 frames at 1280×720 in 220.06 ms (~0.74 ms/frame), serial, excluding load, presentation and encoding. Also changed a white square's position at fixed time and checked half-second sample conversion. Local Flite 2.2 slt -psdur produced segment ends and 16 kHz speech. CPU whisper.cpp v1.7.6 tiny.en transcribed “What a delightful surprise. Tell me more.” correctly. These tests informed adapter selection.
