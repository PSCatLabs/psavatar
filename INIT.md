# psavatar — Project initiation and implementation brief

**Owner:** Jerome Banks  
**Date:** 2026-12-18  
**Proposed repository:** `PSCatLabs/psavatar`  
**Status:** Owner-confirmed POC requirements; architectural details below are working instructions to validate against upstream.

## 1. Mission

Build a programmable 2D character studio and live talking-avatar runtime on PSCat and psanim. The first deliverable is a beautiful, responsive native macOS application that lets Jerome converse with a cast of distinct animated characters through a microphone and speakers.

This is an independent POC of a future magic-mirror / Muse-style Agora application. Do not wait for the Agora ecosystem to be finished. More importantly, do not make the character library dependent on a conversational runtime or a display server. The same authored character should be usable in a comic panel, a children's book illustration, a scripted animated film, or a live assistant.

**Product thesis:** AI agents author compact, reusable PostScript character programs and direct their performances through semantic instructions. PSCat renders them deterministically; psanim supplies animation primitives and offline movie rendering. No per-frame image generation, video diffusion, browser canvas drawing, or commercial character-animation service is required.

The POC must be compelling enough to show a human who knows nothing about PostScript why this architecture matters.

## 2. Confirmed scope and decisions

| Decision | Requirement |
|---|---|
| Platform | Native macOS desktop application first, targeting Apple Silicon; Linux later |
| STT and TTS | Local-first, with optional cloud adapters |
| Character anatomy | Head and shoulders initially; extensible to full-body characters |
| Viewpoints | Front and three-quarter views |
| LLM | Provider-agnostic interface; no hard requirement for one vendor |
| Animation | Hybrid procedural animation and authored performances |
| Input | Push-to-talk first; hands-free with interruption as a later milestone |
| Runtime | Rust core; Python adapters where genuinely useful |
| Rendering | Real PostScript programs rendered by PSCat; use psanim rather than recreating its animation system |
| Dependencies | PSCat 0.8.0 and psanim 0.3.0 baseline; selectively use NeWS components slated for PSCat 0.9.0 |
| Cast | At least three distinct character designs, animation styles, voices and personalities in the first POC |
| Future | Agora application on the display fabric; browser/WASM as a stretch goal |

The owner approved the first eight decisions in the design conversation. Other concrete targets in this brief are proposed implementation/acceptance defaults, not claims about existing upstream capabilities.

## 3. Upstream reconnaissance — start here

Inspect and record exact commits, releases, APIs and working examples before committing to an implementation design. Treat linked issues and PRs as sources, not as instructions to modify unrelated repositories.

1. [PSCatLabs/psanim PR #605: talking avatar driven by a metadata stream](https://github.com/PSCatLabs/psanim/pull/605) — Meta Muse's draft prototype. Inspect actual PR files and reproduce its demo. It describes:
   - `examples/avatar/avatar.ps`: rig parameter dictionary P (mouth, smile, brow, lid, gazeX/Y, tilt) and Jolly character.
   - `events.json`, `drive.py`, and `jolly-talking.ps`: timed emotional targets, speech envelope, easing, idle behavior, baked movie and audio muxing.
   - Offline demo reported ~0.7 ms/frame at 1280×720. Rebenchmark rather than treating that claim as a requirement or proof of live performance.
   - Preserve attribution and inspect source license before reusing code. Keep compatibility with its concepts via an importer or migration example; its draft schema is not a mandatory public API.
2. [PSCatLabs/pscat](https://github.com/PSCatLabs/pscat): inspect the 0.8.0 release, embedding API, render/host calls, libraries, fonts, color, image support, sandbox model and existing tests.
3. [PSCatLabs/psanim](https://github.com/PSCatLabs/psanim): inspect 0.3.0 availability and actual embedding, widget, signals, audio, timelines and stateful movie APIs. Review `README`, `HANDOFF`, relevant docs and examples. [Widget epic #58](https://github.com/PSCatLabs/psanim/issues/58) is relevant to interactive hosting; do not assume the desktop host or live signal APIs have the required behavior without a spike.
4. PSCat's object system and NeWS work:
   - [Object-oriented PostScript epic #1774](https://github.com/PSCatLabs/pscat/issues/1774)
   - [OOP traits, protocols and description PR #1796](https://github.com/PSCatLabs/pscat/pull/1796)
   - [NeWS explainer and working actor sketches PR #1812](https://github.com/PSCatLabs/pscat/pull/1812), especially `docs/design/news-on-pscat.md`, `examples/oop_psanim/cast.ps` and `desk.ps`
   - [Live surfaces roadmap #1813](https://github.com/PSCatLabs/pscat/issues/1813), including [host-neutral timers #1827](https://github.com/PSCatLabs/pscat/issues/1827) and [host word reservation PR #1824](https://github.com/PSCatLabs/pscat/pull/1824)
   - Verify which components have merged and which are release-only or still under review. The intent is to reuse rather than duplicate canvas trees, event distribution, persistent objects or timeline scheduling.
5. [PSCatLabs/Agora](https://github.com/PSCatLabs/Agora): read current architecture and application/display-fabric boundaries. Do not require a running Agora installation.
6. [ArtColony/childrens_book](https://github.com/ArtColony/childrens_book): identify its storyboard and character consistency problems, rendering conventions and library-loading path. The illustration API must support an analogous workflow without requiring live audio or an LLM.
7. Inspect related PSCat/ArtColony reusable drawing and paint libraries; use their actual APIs if appropriate.

Write `docs/upstream-audit.md`: link each source, identify exact refs, summarize demonstrated vs proposed APIs, report compatibility and a reproducible build/render command. Pin versions or commits; do not silently float dependencies. If requested releases are not yet available, document the limitation and use an explicitly pinned compatible development revision or build the released-version path first. Avoid blocking the core POC on unreleased APIs. Do not fork or patch the upstream engine casually; isolate a minimal reproducer and propose an upstream issue or PR if absolutely necessary.

## 4. Architectural boundaries

```mermaid
flowchart TD
  User[Microphone and push-to-talk] --> STT[Local STT adapter]
  STT --> Conversation[Conversation and personality]
  Conversation --> LLM[Provider-agnostic LLM]
  LLM --> Director[Performance director]
  LLM --> TTS[Voice and TTS adapter]
  TTS --> Audio[Audio output and playback clock]
  TTS --> Align[Phonemes / alignment / envelope]
  Director --> Stream[Timed semantic performance stream]
  Align --> Stream
  Audio --> Scheduler[Clocked pose evaluation]
  Stream --> Scheduler
  Scheduler --> Rig[Character rig and style in PostScript]
  Rig --> PSCat[PSCat / psanim host]
  PSCat --> Display[Native macOS window]
  Stream --> Replay[Performance recording and offline replay]
  Replay --> Movie[psanim movie and sound]
  Pose[Static pose / storyboard input] --> Rig
  PSCat -. future .-> Agora[Agora display-fabric adapter]
```

Keep these independently testable:

- **Illustration:** pure, reusable PostScript geometry, materials, feature construction, body/head proportions, outfit, pose, camera/view and style. Can render a still with no Rust runtime beyond PSCat itself.
- **Rig:** typed, normalized semantic controls with defaults, ranges and documented effect; maps to character-specific geometry. An eye expression or a viseme is not a particular curve.
- **Performance:** layered timed expression, motion and cue evaluation; deterministic when driven by a given seed, clock and inputs. Reuse psanim and relevant NeWS timing primitives where feasible.
- **Intelligence and personality:** dialogue, persona profile, behavior preferences, context and optional semantic performance cues. No rendering implementation in the LLM prompt.
- **Speech:** local audio capture/playback, STT, synthesized audio and timing metadata. A TTS backend must not own the rendering clock.
- **Host:** window/event loop, resource lifecycle, safe transport of data into PostScript, input, playback and presentation. Native host now, Agora/WASM host later.

Avoid an Agora-shaped cathedral before showing a face. No mesh networking, distributed scheduler, general window manager, arbitrary plugin marketplace, custom inference engine or new OOP framework in the POC.

## 5. Character library and programmable visual styles

### 5.1 Representation

A character asset should define its anatomical model (which can be stylized or nonhuman), colors/material definitions, identity landmarks, proportions, hair/ears/headgear, outfit and rig bindings. Keep identity separate from viewpoint, pose, expression and rendering style.

Use the upstream `lib/oop.ps` classes, protocols and traits when available and useful; reserve host words and avoid global collisions. Use explicit dictionaries/procedures and a small compatibility boundary if the pinned baseline lacks some functionality. Do not write a second object system. Static rendering should use portable PostScript where practical; document PSCat extensions required by any particular style.

Support composition of eyes, lids, brows, mouth, jaw, cheeks, nose, hair and neck/shoulders, with deliberate layer ordering, anchors, clipping and occlusion. Provide paired front and three-quarter geometry, not simply a scaled front portrait. Preserve identity, asymmetric features and consistent proportions across both views. A per-character override is encouraged when it improves the art.

Define a host-neutral contract (names below are illustrative, not frozen until design review):

- character description and supported controls
- evaluate pose from explicit time, view, controls and seed
- draw a pose into an arbitrary viewport without leaking graphics, dictionary or operand stack state
- optional persistent actor step/draw for interactive hosts
- inspect/describe style, character, rig capabilities and bounding box

A head-and-shoulders rig should not assume that future bodies are absent. Use a coordinate/anchor convention permitting later torso, arms, hands, legs and props. Do not implement full-body inverse kinematics in v0.1.

### 5.2 Style as an interpretation, not a recolor

A style functor takes a character model, pose and rendering context and produces its artistic representation. It can override feature geometry, stroke shapes, contour exaggeration, shading, materials, silhouette and motion interpretation. Think of Jerome's earlier PostScript font functors.

Proposed library lanes:
- line/ink with expressive contour and hatching
- fluid cartoon with squash/stretch and expressive shapes
- geometric/digital character with clean, unusual forms
- later painted storybook and sophisticated graphic-novel treatments, leveraging existing paint libraries if possible

Include a documented style protocol and a small working custom-style example that does not require changes to Rust. Demonstrate at least one character in two compatible styles, and at least two distinct characters using a shared style or shared feature construction. Do not claim all rigs and styles are universally interchangeable: capability negotiation and intentional fallback are acceptable. New styles must be able to be written programmatically in PostScript.

### 5.3 Initial cast

Names and designs are provisional; author original characters rather than deriving them from existing copyrighted characters.

- **The Companion:** jovial, expressive, warm, mischievous; friendly organic cartoon with elastic poses, clear brows, rhythmic gestures and a lively voice.
- **The Concierge:** composed, observant, dry wit; elegant illustrated / Art Deco or ink-inspired rendering, economical gestures, subtle gaze and smirk, measured voice.
- **The Machine:** curious, analytical, sometimes bemused; nonhuman geometric or luminous display-like features, distinctly mechanical or digital motion and voice.

Optional: a talking Pomeranian inspired by Mochi after the required cast works.

Do not build three identical circles with interchangeable colors. Each character must have an original recognizable silhouette, a deliberate palette, compelling visual composition, and a believable performance style. Take time to draw and refine assets. All illustration frames accepted for the POC must actually be rendered by PSCat.

### 5.4 Static illustration API

Provide documented runnable PostScript examples for character portraits, an emotion sheet, paired viewpoints, and a three-panel/storyboard sequence with a consistent character in different reactions. Produce high-resolution stills through PSCat, with alpha/background handling where supported. This is a required proof of utility for ArtColony; no application fork or conversational infrastructure is needed.

## 6. Acting and animation

A talking character is not just a mouth driven by amplitude. Separate semantic emotional intent from geometry and separate emotional state from speech articulation. Make composition rules explicit.

- **Mood:** slow-changing baseline; intensity, energy and disposition.
- **Emotion:** time-varying targets (neutral, happy, sad, angry, fearful, surprised, disgusted, contempt/skepticism), each with intensity; blends and asymmetric expression where supported.
- **Intent:** e.g. reassure, tease, marvel, challenge, explain, sympathize.
- **Rig controls:** lids, blink, brows including asymmetry, corners of mouth, jaw, cheeks, gaze, tilt/turn, breath and shoulder posture. Add new optional controls without breaking existing assets.
- **Speech:** viseme/mouth shape and coarticulation, with neutral/rest shape and closure, separate from smile or frown. Ensure speech does not erase the emotional expression.
- **Authored gestures:** anticipation, action, settle; head nod, head shake, glance, eye roll, sigh, smile, thoughtful pause. Use reusable animation clips/easing curves and named beats.
- **Procedural behavior:** continuous idle, variable blinks, gaze shifts, attentive listening, thinking and speaking indicators. Seed randomness, avoid repetitive mechanical cycling.
- **Personality:** tune baseline posture, gesture amplitude/speed, latency, blink/gaze patterns, expressiveness and reaction style independently from the art style and LLM persona.

Start with compact normalized rig controls inspired by PR #605 and a practical viseme set; support richer action-unit-inspired controls later. Do not pretend that an emotion label captures the full human emotional repertoire. Characters need not be anthropomorphic and may map a cue to different visible behaviors.

The director interprets semantic cues into animation layers and handles blending, easing, priorities, interruption and cancellation. Document conflict resolution (e.g. articulation owns jaw openness while expression influences mouth corners, blinking temporarily owns eyelid closure, gesture offsets head pose). Clamp limits, use bounded transitions and avoid discontinuities. A missing cue, missing rig channel or unavailable personality behavior should degrade gracefully.

Use performance beats, not one LLM call per frame. A character should perform the same sentence in three different ways (enthusiastic, skeptical, dry/sarcastic) without changing the spoken words, and express emotion without speech. Demonstrate anticipation, timing, holds, and recovery rather than simple sinusoidal motion.

## 7. Performance stream and replay

Define a versioned, validated, serializable event format as the stable boundary. It must support offline and incremental live streams. Use an integer timeline (e.g. microseconds relative to utterance/performance start), ordered sequence IDs, explicit turn/generation IDs and stable cue types. Define precedence for simultaneous cues, defaults, supported capabilities, cancellation and unknown fields/version handling.

Illustrative JSON Lines (proposed design, not an upstream schema):

```jsonl
{"v":1,"turn":"t12","seq":1,"at_us":0,"kind":"mood","name":"curious","intensity":0.45}
{"v":1,"turn":"t12","seq":2,"at_us":120000,"kind":"expression","name":"skeptical","intensity":0.7,"transition_us":250000}
{"v":1,"turn":"t12","seq":3,"at_us":240000,"kind":"viseme","name":"MBP","duration_us":90000}
{"v":1,"turn":"t12","seq":4,"at_us":500000,"kind":"gesture","name":"raise_brow","intensity":0.65}
```

Include clip/character identity, asset version, initial state and RNG seed in replay manifest; if audio is recorded, associate audio asset and timing. Store optional conversation logs separately and only with consent. Replay must reproduce the same logical pose sequence across repeated runs; compare frame hashes for identical pinned rendering environment, and use visual tolerance when platform/font differences are documented. Define exact behavior for a dropped frame, a late cue, a clock pause and a canceled turn.

The audio playback clock is authoritative during speech (actual consumed audio samples, not request completion time). During idle, use an explicit monotonic host clock. Convert clocks to a consistent animation timebase. When rendering offline, use the same event evaluator and audio timing. Never pace audio by waiting for visual rendering. Keep frame evaluation bounded; skip/re-evaluate stale frames rather than accumulating latency. Support idle-to-speech transitions without resetting character identity.

Implement at least two lip-sync paths: timed phoneme or viseme metadata when obtainable, and a conservative audio-envelope fallback clearly labeled as such. If the local TTS engine has no timing metadata, investigate local forced alignment or synthesis-side durations for a higher-quality route. Do not pass amplitude off as accurate articulation.

## 8. Runtime and local-first voice interface

Use Rust for lifecycle, rendering/presentation, state/events, audio clock and adapter interfaces. Python is acceptable behind a clean process/API boundary for an ML model or tooling if it saves substantial effort. Avoid running Python per rendered frame, unnecessary service proliferation, or a large web stack.

Start with a small native macOS host: a window or full-screen view displaying the character, microphone permission handling, push-to-talk control (button and/or key), selected persona, clear listening/thinking/speaking/error status, text transcript and optional text input for debugging/accessibility. Audio and image presentation should stay responsive during inference. Select native UI and audio libraries after inspecting existing host code and doing an embedding spike; no Electron or browser frontend required.

Proposed interfaces (implementation names are flexible):
- AudioCapture / AudioPlayback
- SpeechRecognizer: audio -> partial/final transcript (final is sufficient POC)
- VoiceSynthesizer: text + voice settings -> audio and optional timings
- ConversationProvider: session/messages -> text and optional structured acting cues
- PerformanceDirector / TimelineEvaluator
- RenderHost / DisplaySurface

Investigate local STT candidates such as Whisper-family runtimes on Apple Silicon and local TTS (system speech or neural engines with distributable voices). Choose one genuinely usable local STT and one local TTS and document model requirements, download, licensing, CPU/memory and measured latency. Check exact APIs and licenses rather than assuming candidate support. Local inference is required for STT/TTS after setup; optional cloud adapter boundaries are required, working cloud integrations can follow. Provide one working LLM adapter to a configurable endpoint/model (local or cloud), plus a deterministic mock and a documented adapter contract. No mandatory cloud account or token for scripted/fixture demonstrations. Do not rely on credentials from another application or embed any API keys. Keep raw microphone audio local by default; explicit configuration and indication for cloud routing. No continuous recording, logging or transmission by default.

Conversation flow: key down/click -> capture/listen -> stop -> STT -> thinking state -> LLM -> semantic beat/text -> TTS -> align -> playback with scheduled frames -> idle. Gracefully handle silence, invalid audio, unavailable model, model loading, permissions, malformed output, canceled requests and playback failure. A stop/cancel control and cancellation tokens/generation IDs are needed in POC even before hands-free. Later hands-free work adds VAD, echo handling, turn-taking and barge-in with cancellation flushing audio and cues, not merely dropping new input.

Treat LLM responses and external character/event payloads as data, not executable PostScript. Validate ranges/types/length, escape text safe for PostScript, avoid arbitrary evaluation, restrict trusted asset loading and rendering resources, and keep secrets outside prompts and generated artifacts.

## 9. Proposed repository structure

```text
psavatar/
  INIT.md
  README.md
  AGENTS.md
  Cargo.toml
  docs/
    upstream-audit.md
    architecture.md
    character-authoring.md
    style-authoring.md
    acting-and-performance.md
    performance-schema.md
    local-voice-setup.md
    agora-integration.md
    milestones.md
  lib/
    core/
    anatomy/
    rigs/
    styles/
    expressions/
    gestures/
    performance/
  cast/
    companion/
    concierge/
    machine/
  crates/
    psavatar-core/
    psavatar-render/
    psavatar-app/
  adapters/
    python/                # only if needed
  demos/
    stills/
    storyboards/
    performance/
    interactive/
  tests/
    fixtures/
    golden/
  skills/
    character-design/
    style-design/
    performance-direction/
    visual-review/
  scripts/
```

Prefer a small number of crates initially; grow only justified boundaries. Keep generated renders outside the source tree or in a clearly designated gallery; avoid committing model weights or huge media binaries. Include pinned dependencies, reproducible scripts, model source manifest, license/attribution inventory, and an offline test fixture that does not require private API credentials.

## 10. Milestones and acceptance gates

Work vertically. Every milestone leaves something Jerome can run and see. Keep M0/M1 and a small M2/M3 integration spike close together to retire host risk; do not polish all static art before validating the live host. Log real commands, outputs, limitations and next steps.

| Milestone | Required result and gate |
|---|---|
| M0 — Reconnaissance/spike | Reproduce Muse's demo or document exact obstacle. Pin upstream refs. Render a native window/frame, drive changing parameters without a browser, test playback/clock alignment with a fixture. Choose host and voice adapters based on evidence. |
| M1 — Illustration library | Three original head/shoulder characters; front and three-quarter reference portraits; expression contact sheets; one cross-style demonstration; short storyboard; direct PSCat CLI use documented. |
| M2 — Acting | Silent 10–20-second behavior clip per character. Show listening, thinking, emotion transition, gaze, blink and gesture. Three distinct readings of identical text/intent scene; smooth transitions and seeded replay. |
| M3 — Talking performance | Audio + synchronized character animation, using real local TTS plus timing/alignment or declared envelope fallback. A replayable recording and exported psanim movie for each character; no microphone or LLM dependency for replay. |
| M4 — Native conversational POC | Mic -> local STT -> configurable LLM -> local TTS -> animated actor. Character selector switches actual art, voice, persona, motion policy; stop works; text/mock fallback; at least several real conversation turns and one independent scripted demo. |
| M5 — Ensemble and polish (later) | More advanced acting, multi-character scripted dialogues, hands-free interruption; more styles/body support as prioritized. |
| M6 — Agora (later) | Implement display-fabric adapter against actual Agora contracts, sharing character packages and the performance stream. |
| M7 — WASM (stretch) | Browser-rendered character and playback driven by the same host-neutral assets/events; audio/inference may reside elsewhere. |

POC release requires M0–M4. M5–M7 are not blockers. Show the best working path early, even while library coverage grows.

### Proposed measurable targets

Set and measure targets on Jerome's Apple Silicon Mac (M4 target; available environment may differ). These are POC engineering goals, not previously demonstrated results.

- Render at 30 fps sustained at 1280×720, with 60 fps a stretch; report p50/p95 frame cost, missed deadlines, presentation overhead, CPU and memory for each style.
- Audio/visual alignment: test timing against a fixture and aim for p95 cue presentation error within one 30-fps frame for scheduled cues (phoneme quality evaluated separately).
- Maintain interactive idle/listening behavior while STT, LLM and TTS run; measure end-of-speech to first audible response for at least ten turns, separating stage times and model cold starts. Aim for median <= 3 seconds with appropriate local/remote model choices, document misses rather than hiding them.
- No unbounded queue growth, leaked runtime resources or accumulation of A/V drift in a 15-minute scripted session; test interruption and playback cancellation.
- Fully reproducible render/fixture pipeline, no microphone or API key needed for CI.
- Platform-specific live demonstration remains an explicit manual acceptance gate if no macOS runner or microphone is available to the coding agent. Never claim a native app was exercised based only on CI or cross-compilation.

### Visual quality gate (mandatory)

Create final deliverable contact sheets and clips, not only assertions. Review every required character in both viewpoints, at multiple resolutions and across expressions. Inspect rendered frames and motion, then refine.

- Recognizable consistent identity; deliberate line weights, silhouettes, palette, composition and lighting.
- Emotion readable without dialogue or labels, including lower-intensity variants and asymmetric reactions.
- No broken mouth/eye shapes, floating features, unintended clipping, layer holes, facial collapse or awkward occlusion in three-quarter views.
- No sliding eyes, mechanical repetitive-idle distraction, snapping pose transitions or frozen expression through speech.
- Three distinct performances of the same line, judged visually and aurally.
- Storyboard looks like a coherent illustrated sequence; style swap preserves recognizable identity.
- Motion/art quality is important enough to require iterative review rather than accepting the first implementation that compiles.

Publish a small gallery with portraits, emotion sheets, storyboard and actual MP4s (with sound for talking clips), plus commands to regenerate. Label procedural test assets as such. Do not substitute AI-generated concept images for successful PSCat results.

## 11. Testing and integration discipline

- Unit tests for semantic controls/range validation, interpolation, layer compositing, gestures, events, versioning, deterministic replay, time conversions, cancellation, failures and adapter contracts.
- PostScript tests for object protocols, stack balance, reentrancy, coordinate and graphics-state isolation; test malformed inputs at the host boundary.
- Rendering regression tests: golden stills, paired views, key frames and repeat runs with documented tolerances.
- Audio fixture tests: known event times, sample rates, playback clock conversion, dropped frames, drift and rest/closure. Verify muxed MP4 audio presence and duration.
- Mock STT/LLM/TTS end-to-end test so CI is deterministic and model-free; separately smoke-test selected real local models on macOS.
- Test bad/missing credentials, model/setup failure, microphone denied, unavailable audio output and unsupported character controls. Visible error/status, not a silent hang.
- Run formatting, lint, build and test commands appropriate for actual repository; document one setup command and one demo command where feasible. Test both production and mock/fallback paths.
- Keep privacy and licensing checks in the release checklist.
- Upstream changes only as small separately motivated proposals; no unsolicited changes to Agora, PSCat, psanim or ArtColony repositories.

## 12. Execution instructions for Astra

1. Inspect repository status and existing instructions. If this is a new repo, initialize a clean project with owner-approved scope; respect existing files. Verify whether repo is under PSCatLabs before publishing. Do not silently create a remote or choose a license/visibility on the owner's behalf.
2. Complete upstream audit and M0 spike. Capture rendered proof and a matrix of APIs actually available at the intended baseline vs the 0.9.0 additions. Record architecture decisions, including why the chosen host and local speech models work for the target.
3. Create architecture and milestone docs with concrete interfaces, proposed event schema and acceptance checks. Keep docs current as evidence revises decisions; keep an explicit "built / demonstrated / planned" distinction.
4. Use small vertical milestones and focused commits; maintain a short local implementation ledger (or GitHub issues if the repo is already provisioned and the workflow permits). Avoid broad speculative infrastructure.
5. Build the required demonstrations through M4, prioritizing beautiful design and credible acting. Present interim visual artifacts when possible, not just technical prose. Do not stop after generating more planning docs unless a real blocker or owner decision is needed.
6. Include actual scripts and test fixtures, clean reproduction instructions, artifact links, exact commands to launch the macOS POC and clear instructions for configuring providers/models.
7. Author reusable agent skills based on working code: character design, style extension, directing performances, reviewing visual output. Each skill must include API examples, commands, troubleshooting and a visual quality checklist; exercise them using a fresh simple custom character/style before calling them usable.
8. At handoff list what was completed, pinned versions, test/benchmark results and actual artifacts, unresolved gaps, manual Mac verification needs, proposed next steps for Agora and WASM. Do not conflate a diagram or proposed API with an implemented capability.

### Definition of success

Jerome can launch a native Mac application, choose one of three visually appealing and distinctly animated characters, press a key or button, speak and see the character react, listen, think and answer with a synchronized expressive voice. Separately, Jerome or an ArtColony agent can author a new character or style in PostScript, draw consistent illustrated panels, and replay a scripted animated performance without changing the application or calling a conversational model.

The implementation should be small enough to iterate on rapidly and general enough that the next magic-mirror or Agora integration adds a host adapter rather than requiring a new character engine.

-- 
Pay particular attention to the character, rig, style and performance abstractions. Review their extensibility using concrete examples from interactive avatars, children's book illustration and animated storytelling. Validate architectural assumptions with small working prototypes before committing to interfaces.

Use the GitHub repository for milestone tracking, implementation issues and focused commits. After the initial design and technical spikes, proceed with implementation rather than waiting for additional approval, unless a consequential architectural decision or genuine blocker requires my input.
