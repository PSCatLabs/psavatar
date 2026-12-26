# Future hosts

The live app should become a PostScript application on Agora. The egui view in hosts/linux is a stopgap until a widget toolkit exists. Its controller already separates turns, devices and results from the window, so a new view can reuse it. Messages, transcripts and replies must reach a PostScript view only as bounded string data, never as program text.

Stage is the proposed display boundary. Start with one surface displaying Stage::frame output and translate host input into explicit start, finish, cancel and select events. Negotiate dimensions and pixel ownership with the actual Agora contract first. Keep device permissions, sample timestamps and session secrets local. Consider Commons only for authorized semantic event transport. Avoid copying a canvas tree or timer scheduler into the actor.

For WASM, first extract Clip and the pure signal mapping from the CLI, file and subprocess code. Load the same trusted PostScript into psanim-wasm, replay a checked-in JSONL fixture and compare pixels at known timestamps. A browser host would supply a playback clock. Neither integration is implemented.
