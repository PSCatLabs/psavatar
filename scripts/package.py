"""Export one illustration, or make an editable draft based on Pebble."""
import argparse
import json
from pathlib import Path
import re
import shutil

root = Path(__file__).resolve().parents[1]


def checked(relative):
    source = root / relative
    if not source.is_file() or source.resolve() != source:
        raise SystemExit(f"Missing or indirect dependency {relative}")
    return source


def package(actor, destination, starter=False):
    approved = json.loads(checked("cast/approved.json").read_text())
    if not re.fullmatch("[a-z][a-z0-9_]{0,39}", actor):
        raise SystemExit("Expected a lowercase character ID")
    if starter and actor in approved:
        raise SystemExit("Use a new ID for --starter")
    if not starter and actor not in approved:
        raise SystemExit("Expected an approved character ID")
    source = "pebble" if starter else actor
    folder = Path("cast") / source
    data = json.loads(checked(folder / "avatar.json").read_text())
    if data["id"] != source or data["preview"] != "preview.png":
        raise SystemExit("Invalid descriptor")
    modules = data["dependencies"]
    if not all(re.fullmatch(r"(features/|styles/)?[a-z][a-z0-9_]*", m) for m in modules):
        raise SystemExit("Invalid module ID")
    imports = [Path("lib") / f"{m}.ps" for m in modules]
    loader = checked(folder / "load.ps").read_text()
    if loader != "".join(f"({path}) run\n" for path in [*imports, folder / "model.ps"]):
        raise SystemExit("Loader disagrees with descriptor")
    model = checked(folder / "model.ps").read_text()
    data.pop("profile", None)
    if starter:
        loader = loader.replace("cast/pebble/", f"cast/{actor}/")
        model = model.replace("actors /pebble ", f"actors /{actor} ")
        data.update(id=actor, name=actor.capitalize(), role="Draft portrait",
                    description="Editable Pebble study", tags=["portrait"],
                    provenance="Derived from PSAvatar Pebble")
    files = [(checked(path), path) for path in imports]
    folder = Path("cast") / actor
    files.extend([
        (checked(f"cast/{source}/preview.png"), folder / "preview.png"),
        (checked("docs/illustration-api.md"), Path("API.md")),
        (checked("schemas/avatar.schema.json"), Path("avatar.schema.json")),
    ])
    destination.mkdir(parents=True, exist_ok=False)
    for src, relative in files:
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, target)
        print(relative)
    generated = {
        folder / "avatar.json": json.dumps(data, indent=2) + "\n",
        folder / "load.ps": loader,
        folder / "model.ps": model,
        "example.ps": f"""%!PS
<< /PageSize [192 192] >> setpagedevice
(cast/{actor}/load.ps) run Avatar begin
0 0 192 192 /{actor} /auto << /view 1 /smile .52 /asym .32 /gx -.5 >> draw
end showpage
""",
        "README.md": f"""# {data['name']} · /{actor}

From this directory with PSCat 0.8.0 on PATH, run

    pscat --read-root . --lint-strict --png proof.png example.ps

Compare [the preview]({folder}/preview.png). Edit a copy of [example.ps](example.ps)
to try /expression /happy or /view 0. For an alpha PNG add /transparent true
to the drawing dictionary and --transparent to the command.

Use the [API reference](API.md) with actorID set by `/actorID /{actor} def`.
Find the preferred style in the [descriptor]({folder}/avatar.json)
and [schema](avatar.schema.json). Keep cast/ and lib/ together under the read root.
Only load trusted PostScript. This export includes no live voice profile.
""",
    }
    for relative, content in generated.items():
        (destination / relative).write_text(content)
        print(relative)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--starter", action="store_true")
    parser.add_argument("actor")
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    package(args.actor, args.destination, args.starter)
