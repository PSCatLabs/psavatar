# PSAvatar agent workflows

Start at the PSAvatar checkout root. Each linked SKILL.md is a complete task brief. A human can follow the same examples. An agent can open one directly by path, for example “Use skills/talking-avatar-movie/SKILL.md to have Pip read examples/postcard.txt with a skeptical delivery.”

| Workflow | Example request |
|---|---|
| [character-design](character-design/SKILL.md) | Draw a new portrait rig in front and turned views. |
| [style-design](style-design/SKILL.md) | Give Pip a new contour and change the eye geometry. |
| [avatar-packaging](avatar-packaging/SKILL.md) | Export just Vesper and her illustration dependencies. |
| [book-illustration](book-illustration/SKILL.md) | Place Pip in a book scene with a foreground prop. |
| [expression-design](expression-design/SKILL.md) | Make Orbit skeptical at 40% and raise the left brow. |
| [performance-direction](performance-direction/SKILL.md) | Retime a silent reaction and hold the glance for another beat. |
| [talking-avatar-movie](talking-avatar-movie/SKILL.md) | Turn my short script into a standalone voiced MP4. |
| [visual-review](visual-review/SKILL.md) | Inspect key poses, mouth closures and replay continuity. |

## Discovery and setup

[AGENTS.md](../AGENTS.md) points contributors here. To install a skill for personal Codex discovery, link the desired folder from a trusted checkout. Run from the repository root. Use a free name and start a new session after linking.

```sh
home="${CODEX_HOME:-$HOME/.codex}/skills"
mkdir -p "$home"
name=talking-avatar-movie
if [ ! -e "$home/$name" ] && [ ! -L "$home/$name" ]; then
  ln -s "$PWD/skills/$name" "$home/$name"
fi
```

Invoke it by name, for example `$talking-avatar-movie`. Run project commands from the checkout even when the skill is linked elsewhere. Links to project docs are relative to the source skill directory.

* For drawing, use [PSCat 0.8.0](../docs/illustration-library.md). [Packaging](../docs/catalog.md) also uses Python 3. The exported folder itself needs PSCat alone.
* For timing and replay use `cargo build --locked --release` and FFmpeg. [Movie setup](../docs/talking-movie.md) also builds Flite. Full native setup is separate.
* Use the [book fixture](../examples/book-page.ps) with a trusted ArtColony checkout. Other tests can run independently.

When maintaining skills, include a runnable example, failure diagnosis and visual checks. Exercise the result with fresh files under target/. Use the skill-creator quick_validate.py on each skill directory when available. Inspect art before changing references. Publish only approved scripted examples.
