# Make a talking portrait

Give Pip a line, pick a reading and export a movie that plays in a standard video player. The finished MP4 contains its own picture and sound. You can keep an editable performance as well.

## First take

From the checkout root use Rust, Git, Make, a C compiler and FFmpeg with libx264, AAC and ffprobe. On the development Mac the command line tools provide Git, Make and the compiler. Initial setup fetches pinned Flite 2.2 and builds the Rust CLI. Subsequent renders can run offline. The full app setup already includes Flite.

```sh
bash scripts/setup.sh --movie
target/release/psavatar catalog --live
target/release/psavatar movie companion target/postcard.mp4 \
  --delivery skeptical --turned --save-clip < examples/postcard.txt
```

Pip asks how a postcard made it back from the moon. Open `target/postcard.mp4` in a player. For your own line use a fresh output name and pipe plain English text to standard input.

```sh
target/release/psavatar movie machine target/orbit.mp4 <<'LINE'
Message received. The moon would like its stamp back.
LINE
```

An illustration can borrow a voice for one movie. [Watch Lumen’s take](../examples/lantern.mp4) or render it from [the script](../examples/lantern.txt).

```sh
target/release/psavatar movie lumen target/lantern.mp4 --voice awb --delivery dry < examples/lantern.txt
```

The line goes directly to the local voice. No microphone, recognition model, window, endpoint or chat model participates. The CLI ignores the native voice environment override. An explicit movie voice leaves the live catalog unchanged.

| Argument | Meaning |
|---|---|
| `ID` | Use a stable ID from `catalog`. The four live speakers have default voices. |
| `--voice NAME` | Choose slt, rms, awb or kal16. Required for Lumen and Pebble, which default to happy delivery. |
| `OUT.mp4` | A fresh file. H.264, 960 × 540, 30 frames/s, AAC mono. Parent folders are created as needed. |
| `--turned` | Three-quarter view for the whole take. Default is front. |
| `--delivery NAME` | Override the actor's usual timing and expression. Happy nods, dry rolls the eyes, skeptical shakes the head and deadpan adds a delayed smile. Use lowercase. |
| `--save-clip` | Also create a fresh directory beside the movie with the same stem. Omit for a single-file delivery. |

Use short sentences. The input must fit 600 UTF-8 bytes including newlines. Raw Flite audio must be under one minute. Split longer scripts into separate shots. The movie and optional WAV contain the words you supplied. Keep private work in an ignored directory.

## Join longer scripts

Split at a natural pause and use the same actor, view and delivery for continuous narration. For two rendered shots named first.mp4 and second.mp4, decode both tracks at the join to avoid carrying AAC encoder padding into the middle of the line.

```sh
ffmpeg -i target/first.mp4 -i target/second.mp4 \
  -filter_complex '[0:v][0:a][1:v][1:a]concat=n=2:v=1:a=1[v][a]' \
  -map '[v]' -map '[a]' -r 30 -c:v libx264 -pix_fmt yuv420p \
  -c:a aac -ar 48000 -movflags +faststart target/story.mp4
```

Each take starts a new performance. Inspect the cut and listen for repeated or missing syllables. Keep each replay folder separately if you need editable timing.

## Direct a second take

With `--save-clip`, the folder holds clip.json, events.jsonl and voice.wav. Copy the folder to try different gestures, expression intensities or timing. Keep the [event order and clock](performance-schema.md) intact. Use a new render for changed words so the mouth cues follow the new audio.

```sh
target/release/psavatar replay target/postcard target/revised.mp4
ffprobe -v error -show_entries stream=codec_name,duration,width,height -of json target/revised.mp4
ffmpeg -v error -i target/revised.mp4 -vf 'fps=3,scale=256:144,tile=4x4' -frames:v 1 target/review.png
```

Review the first five seconds in the sheet and play the entire file at normal speed. Look for closed lips on M, B and P, rounded vowels, a clear last syllable and a readable expression. The voice is synthetic. Pitch and pace move together. If phoneme timing is unavailable the mouth follows audio energy. Duration checks alone cannot establish perceived sync.

If the CLI rejects a name, check the ID and profile with `catalog`. For missing tools run movie setup from the root. If the encoder reports an unknown codec, check `ffmpeg -encoders`. For an automated three-actor export and replay check run `bash scripts/check-movie.sh` with Python 3 installed. The separate `talk` command regenerates the curated gallery.
