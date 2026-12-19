---
name: talking-avatar-movie
description: Make a standalone MP4 of one PSAvatar character speaking a supplied line with local synthetic voice, mouth animation and optional editable replay. Use for a scripted talking portrait or a new reading.
---

Work from the PSAvatar root. Run `bash scripts/setup.sh --movie` to build Flite and the CLI. This skips microphone capture, speech recognition, chat and the window. Match the requested name to a stable ID using `target/release/psavatar catalog`. Entries listed by `catalog --live` have a default voice. For an illustration without a profile specify `--voice slt`, rms, awb or kal16. This borrows a voice for one take. It does not change the native catalog.

Use the user's exact script when supplied. Keep it as data on stdin. For a synthetic example run

```sh
target/release/psavatar movie companion target/postcard.mp4 --turned --delivery skeptical --save-clip < examples/postcard.txt
```

Choose a fresh path. Default to front view and the profile's delivery, or happy when no profile is present. Other readings are happy, dry, skeptical and deadpan. Use a quoted heredoc or redirect a local plain-text file. The limit is 600 UTF-8 bytes including line endings and less than 60 seconds of raw English synthesis per take. For longer scripts split at sentence boundaries and keep the final deliverable a single MP4. Use the movie guide’s FFmpeg concat filter example to join takes with a single audio encode. Copying AAC packets across joins can leave extra encoder padding. Check sync and pauses across joins. Avoid altering the script silently. The separate `talk` command rewrites gallery fixtures.

The MP4 plays by itself. Omit `--save-clip` unless a replay or editing is useful. With that option edit gesture and expression cues in target/postcard/events.jsonl, preserve visemes, sequence and microsecond order, and run `target/release/psavatar replay target/postcard target/revised.mp4`. Use [the movie guide](../../docs/talking-movie.md) for setup and diagnostics.

Check both streams with `ffprobe -v error -show_entries stream=codec_name,duration,width,height -of json target/postcard.mp4`. Expect H.264 and AAC durations within about 34 ms. Inspect frames around an MBP closure and an open vowel. Watch for an obscured mouth, clipped head, distracting blinks and abrupt cuts. Listen for the exact words, voice, timing and final syllable when possible. Distinguish measured duration from human listening. Deliver the MP4 path and any requested replay. Keep private material out of commits.
