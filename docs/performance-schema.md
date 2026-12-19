# Performance stream v1

A directory identifies one clip. [Example manifest](../gallery/companion-happy/clip.json) and [JSONL](../gallery/companion-happy/events.jsonl). clip.json carries v=1, asset=1, actor (stable ID in the [catalog](catalog.md)), turn and seed (u64), duration_us (1 through 900 million), view (boolean), initial (neutral), and audio (absent, null or voice.wav). PCM starts at time zero. The renderer checks mono audio duration and rate.

```json
{"v":1,"turn":1,"seq":2,"at_us":700000,"kind":"gesture","name":"roll","intensity":0.7,"duration_us":980000}
```

Each line contains v, turn, seq (strictly increasing u32), at_us (nondecreasing u64 from zero through clip duration), kind and name (up to 32 UTF-8 bytes). intensity defaults to 1 in [0,1]. duration_us defaults to 350000, range 1 through 60000000. Up to 8192 events, 2 MB of lines, manifest under 4096 bytes. Unknown extra fields are ignored. Unsupported version, actor, kind or viseme fails validation. Unknown gestures and intents have no effect. Other unknown labels ease their layer to neutral.

| Kind | Names |
|---|---|
| mood | bright, quiet, neutral |
| expression | neutral, happy, sad, angry, fearful, surprised, disgusted, skeptical, dry |
| intent | reassure, tease, marvel, challenge, explain, sympathize |
| state | listening, thinking, idle |
| gesture | nod, shake, glance, roll, sigh, smile, pause |
| viseme | AA, EE, O, FV, mid, MBP, rest |
| cancel | stop |

Clip::push accepts validated incremental events. An ordered late event enters on the next evaluation at its elapsed phase. Out-of-order input fails. At equal times, fold in sequence order. Later state, mood and expression targets blend over the earlier result. Gesture offsets add, the last viseme owns speech. Cancel is terminal and returns to seeded idle. Live Stop also flushes audio and rejects stale completions. A dropped frame simply resamples. A stalled audio clock holds speech while live idle motion continues. Offline sample(t) uses t for both clocks. Each pose is computed from immutable inputs. The native UI prepares the full spoken clip before playback. It does not persist the user's session.


[The named targets](../lib/expressions.ps) supply both Rust and direct PSCat. `Clip::directed(t)` evaluates at unit gesture gain and speed without resting offsets, blink, breathing or idle gaze. Use it for illustration comparisons. Normal `sample(t)` and app playback retain the selected motion profile. V1 has one view per clip. The [letter example](../examples/letter-silent) follows the turned shot, and its first held skeptical glance matches [this page direction](../examples/letter-beat.ps) at 1,400,000 µs. Unknown actor IDs and unavailable asset revisions fail decoding.
