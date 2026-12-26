# Architecture

The application has one Rust library, a replay CLI, a thin AppKit host and an egui host for Linux. src/lib.rs defines the semantic channel and event boundary. src/render.rs loads a single psanim Movie per stage from the selected [package](catalog.md) and its reviewed dependencies. Its scene reads numeric signals. Rust owns the timeline and psanim evaluates curves and redraws the scene at a fixed local time. A seek costs one pose evaluation and one render. There is no second tick history inside the movie.

## Three uses of the contract

* Book. demos/story.ps loads Avatar once. Each panel translates and clips independently. The firefly belongs to the story. The illustrated actor has no microphone or session dependency.
* Film. The [movie command](talking-movie.md) reads one script from stdin, applies the selected profile and delivery through local synthesis and validates a temporary clip before encoding it. Only an explicit --save-clip retains the editable performance. A Clip manifest plus JSONL describes the performance. The CLI evaluates each movie timestamp at 30 fps and pipes frames to FFmpeg with the recorded WAV. A producer can change the delivery by editing gestures in a copy. A new drawing can reuse the pose vocabulary. The [approved catalog](../cast/approved.json) and [public gallery](../cast/gallery.json) have separate allowlists.
* Window. mac/main.swift owns AppKit and AVFoundation devices. src/host.rs keeps a thread-local render stage and uses a narrow C ABI. Swift reads the live descriptors from Rust and passes stable IDs for both stage changes and replies. The borrowed RGBA image is copied into a CGImage provider before another draw. A 30 Hz timer pulls current samples from AVAudioPlayerNode. Swift hands Rust sample position, rate and monotonic uptime. Rendering has no audio callback and no queued frames.
* Linux window. hosts/linux is a separate workspace member, so the Mac build and movie setup never compile its dependencies. controller.rs owns the turn, history, worker and devices and knows nothing about egui. view.rs sends select, submit, talk, finish and cancel, then draws the frame. src/surface.rs is the live stage shared by both hosts. The egui view is temporary. The intended replacement is a PostScript application on Agora.

## Resource ownership

Only explicit Talk starts AVAudioRecorder. The serial worker runs a Rust Job with SpeechRecognizer, Conversation and Synthesizer adapters. A private temporary directory holds the WAV and timing data. Stop changes the generation, flushes the player and invalidates the worker. Children poll cancellation every 8 ms with a 40 s timeout. A completion checks generation before presenting results. Maximum chat history is four pairs. The model server is separate and can stay warm across requests.

The host embeds only the approved source and restricts read roots and psanim budgets. External values become validated numeric channels. No endpoint response becomes code. Direct PSCat demos assume trusted source. The optional audit spike also requires trusted input.

## Boundaries to revisit

The renderer and director have no device dependencies. Device lifecycle currently lives in Swift while Rust owns job lifecycle, clock conversion and rendering. There is one window and one active generation. Multiwindow hosts should move cancellation into a session object. External live cue transport, a general asset loader, cloud speech implementations and hands-free recording are outside this build.
