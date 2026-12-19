"""Copy one approved illustration and its fixed imports to a fresh directory."""
import json
from pathlib import Path
import re
import shutil
import sys

root = Path(__file__).resolve().parents[1]


def checked(relative):
    source = root / relative
    if not source.is_file() or source.resolve() != source:
        raise SystemExit(f"Missing or indirect dependency {relative}")
    return source


def package(actor, destination):
    if not re.fullmatch("[a-z][a-z0-9_]*", actor) or actor not in json.loads(
        checked("cast/approved.json").read_text()
    ):
        raise SystemExit("Expected an approved character ID")
    folder = Path("cast") / actor
    data = json.loads(checked(folder / "avatar.json").read_text())
    if data["id"] != actor or data["preview"] != "preview.png":
        raise SystemExit("Invalid descriptor")
    modules = data["dependencies"]
    if not all(re.fullmatch(r"(features/|styles/)?[a-z][a-z0-9_]*", m) for m in modules):
        raise SystemExit("Invalid module ID")
    imports = [Path("lib") / f"{m}.ps" for m in modules] + [folder / "model.ps"]
    loader = folder / "load.ps"
    if checked(loader).read_text() != "".join(f"({path}) run\n" for path in imports):
        raise SystemExit("Loader disagrees with descriptor")
    files = [checked(path) for path in [loader, folder / "preview.png", *imports]]
    destination.mkdir(parents=True, exist_ok=False)
    for source in files:
        target = destination / source.relative_to(root)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        print(source.relative_to(root))
    data.pop("profile", None)
    (destination / folder / "avatar.json").write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("usage: python3 scripts/package.py ID NEW_DIRECTORY")
    package(sys.argv[1], Path(sys.argv[2]))
