# Local voice and conversation

On Linux, see [below](#linux). Run from the repo root on Apple Silicon with cargo, cmake, Git, Swift and macOS Command Line Tools installed. No system services are installed. The app resolves tools relative to its bundle under target/. See [versions and model sources](attribution.md).

| Command | Result |
|---|---|
| `bash scripts/start.sh` | First setup as needed, a loopback Qwen server on port 18825, and the native app. Quit the app to stop this server. |
| `bash scripts/setup.sh` | Build local speech, fetch the verified English model and PSCat CLI, then build and ad hoc sign the app. |
| `bash scripts/build.sh` | Rebuild Rust and Swift using the existing tools. |
| `open target/PSAvatar.app` | Scripted replies with local voice by default. |
| `bash scripts/smoke.sh` | Muted native rendering and playback, text input, no microphone or LLM. |
| `bash scripts/start.sh --test` | Muted native test with generated questions, Whisper, Qwen and Flite. No microphone. |

## Linux

The same scripts work on x86_64 Linux and were exercised in a ChromeOS Linux container with Debian 12. Setup names any missing tools and packages. It builds `target/release/psavatar-linux` in place of the Mac app. Use that path wherever this page starts the Mac executable.

* The window runs under Wayland or X11. Enter sends, Escape stops the current turn. Audio uses the default ALSA input and output, which PipeWire and PulseAudio normally provide.
* Talk opens the microphone and Finish closes it. Capture is converted to mono 16 kHz. ChromeOS has a separate setting that lets Linux use the microphone. While it is off, capture may contain only silence and the app says so.
* The mouth follows the predicted playback time from the audio device, so container audio delay is included. Nobody has yet checked this by eye and ear.
* The chat server uses four threads on Linux. Its default of every core stalled some replies for up to 14 s while the window was drawing. Set `LLAMA_ARG_THREADS` to change it.

## Change the local voices or recognition model

Set `PSAVATAR_VOICE` to `slt`, `rms`, `awb` or `kal16` to use one Flite voice for every live character. Timing and effects still belong to the character. To change recognition, set `PSAVATAR_WHISPER_MODEL` to the absolute path of an English-compatible whisper.cpp GGML model. Try either example from a fresh terminal after quitting PSAvatar.

```sh
PSAVATAR_VOICE=rms bash scripts/start.sh
```

```sh
bash scripts/whisper-base.sh
PSAVATAR_WHISPER_MODEL="$PWD/target/ggml-base.en.bin" bash scripts/start.sh
```

Omit both variables for cast voices and tiny.en. Gallery generation always uses the cast voices.

## Use another chat provider

Set an OpenAI-compatible **full chat completions URL** and model on the executable. An existing local service might look like this.

```sh
PSAVATAR_URL=http://127.0.0.1:8080/v1/chat/completions \
PSAVATAR_MODEL=my-model target/PSAvatar.app/Contents/MacOS/PSAvatar
```

Use HTTPS for remote services. Supply an optional PSAVATAR_KEY through the launching environment, never the URL, repository or prompt. The status line displays the destination host. The adapter sends a system persona, up to four previous user/assistant pairs, the new text and a 56-token completion budget. It accepts choices[0].message.content up to 600 UTF-8 bytes. Completion text and user input stay out of PostScript. No automatic network fallback. Missing or rejected credentials, timeouts, missing models and malformed responses surface as errors.

## Speech boundary and privacy

* Capture is click-to-start and click-to-finish. No passive listening. A 30 s timer ends capture. AVAudioRecorder requests mono 16 kHz signed PCM. Whisper runs locally in a fresh CPU process per request. The quiet-input check is a basic threshold. Use short, clear phrases in English. Very quiet speech can be rejected and noise can produce bad transcripts.
* Flite -psdur emits segment end times. The adapter adds offsets across sentence boundaries and fits the resulting track to the rendered waveform. Missing or inconsistent timing selects the 40 ms RMS approximation. Pip uses slt, Vesper rms, Orbit awb with local modulation and Krampus kal16 with a slower delivery. These are compact synthetic voices.
* Microphone audio stays in a private temporary directory. The worker removes input after processing. Playback assets are deleted on normal completion or Stop. Abnormal termination may leave temporary files. There is no conversation log. A configured remote provider receives transcript text and may retain it. Changing character clears memory. SpeechRecognizer and Synthesizer are extension points. No cloud speech route is active.
* PSAVATAR_METRICS opts into duration output only. The explicit test harness writes generated questions and its view snapshot to target/. Avoid real personal data during these tests.

## Troubleshooting

If the OS denies recording, use System Settings → Privacy & Security → Microphone or type a message. Check the system input and output device. A rebuilt ad hoc signature may need a new permission grant. Check port 18825 if the launcher reports a conflict. The setup scripts verify revisions and model hashes. For a failed download, move just the incomplete artifact aside and rerun setup. The shell scripts expect FFmpeg with libx264 and AAC for movie export.

For a speech-only check, run

```sh
target/flite/bin/flite -voice slt -t 'What a delightful surprise. Tell me more.' -o target/check.wav
target/release/psavatar smoke target/check.wav
```

This explicit CLI diagnostic prints the recognized text. Use synthetic input.
