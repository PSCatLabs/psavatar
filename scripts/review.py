"""Finish a drafted package's bookkeeping, then render sheets for visual review.

    python3 scripts/review.py ID            # load.ps, avatar.json, target/review/ID-*.png, frame time
    python3 scripts/review.py ID --read-only  # render and time without touching cast/ID
    python3 scripts/review.py ID --accept   # also replace cast/ID/preview.png after you inspected it

Write model.ps, any lib/styles module and the authored fields of avatar.json (name, role,
description, provenance, tags, collection, era, preferred, styles, motion, profile) by hand.
This fills in the fixed version 1 fields and measures the resting anchors from the artwork.
"""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess

root = Path(__file__).resolve().parents[1]
renderer = root / "target/tools/bin/pscat"
ORDER = ["schema", "id", "name", "asset", "core", "tags", "collection", "era", "preview", "provenance",
         "dependencies", "preferred", "styles", "views", "bounds", "anchors", "controls", "role",
         "description", "motion", "profile"]
SIGNED = ["smile", "brow", "asym", "lid", "gx", "gy", "tilt", "turn", "breath", "lift", "leftBrow", "rightBrow"]
UNIT = ["jaw", "roundness", "blink", "view"]
CELLS = [
    ("front", ""), ("turned", "/view 1"), ("tilt -1", "/tilt -1"), ("tilt +1 turned", "/tilt 1 /view 1"), ("blink", "/blink 1"),
    ("happy", "/expression /happy"), ("sad", "/expression /sad"), ("angry", "/expression /angry"),
    ("fearful", "/expression /fearful"), ("surprised", "/expression /surprised"),
    ("disgusted", "/expression /disgusted"), ("skeptical", "/expression /skeptical /view 1"),
    ("dry", "/expression /dry"), ("jaw 1", "/jaw 1"), ("jaw .5 round", "/jaw .5 /roundness 1"),
    ("look left", "/gx -1"), ("look right turned", "/gx 1 /view 1"), ("look up", "/gy 1 /breath 1 /lift 1"),
    ("look down", "/gy -1 /breath -1 /lift -1"), ("sing turned", "/view 1 /jaw 1 /smile .8 /tilt -1"),
]


def pscat(source, *options):
    result = subprocess.run([renderer, *options, "-"], input=source, text=True, cwd=root,
                            capture_output=True, timeout=120)
    if result.returncode:
        raise SystemExit(result.stderr or result.stdout)
    if result.stderr.strip() and "wrote" not in result.stderr:
        print(result.stderr.strip())
    return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("actor")
    parser.add_argument("--accept", action="store_true")
    parser.add_argument("--read-only", action="store_true")
    args = parser.parse_args()
    if args.accept and args.read_only:
        raise SystemExit("Choose --accept or --read-only")
    actor = args.actor
    if not re.fullmatch("[a-z][a-z0-9_]{0,39}", actor):
        raise SystemExit("Expected a lowercase character ID")
    folder = root / "cast" / actor
    descriptor = folder / "avatar.json"
    data = json.loads(descriptor.read_text())
    styles = data["styles"]
    if not all(re.fullmatch("[a-z][a-z0-9_]{0,39}", s) for s in styles) or data["preferred"] not in styles:
        raise SystemExit("Check styles and preferred")
    modules = ["core", "expressions", "features/face", *(f"styles/{s}" for s in styles)]
    loader = "".join(f"({path}) run\n" for path in [*(f"lib/{m}.ps" for m in modules), f"cast/{actor}/model.ps"])
    if not args.read_only:
        (folder / "load.ps").write_text(loader)
    load = f"(cast/{actor}/load.ps) run Avatar begin\n"

    measured = pscat(load + f"-160 -160 320 320 /{actor} /auto << >> anchors "
                     "[/leftEye /rightEye /neck /prop /gaze] {dup == 1 index exch get ==} forall "
                     f"/{actor} describe /styles get length == actors /{actor} get /tongue known == "
                     "pop count 1 gt {(operands left on the stack) == pstack} if end", "--headless")
    lines = measured.strip().splitlines()
    anchors = {}
    for key, pair in zip(lines[:10:2], lines[1:10:2]):
        anchors[key.strip("/")] = [round(float(v), 6) for v in pair.strip("[]").split()]
    if int(lines[10]) != len(styles):
        print(f"WARNING /compatible lists {lines[10]} styles, avatar.json lists {len(styles)}")
    data.update(schema=1, id=actor, asset=1, core=1, preview="preview.png", dependencies=modules,
                views=[0, 1], bounds=[-160, -160, 160, 160], anchors=anchors,
                controls={**{k: [-1, 1] for k in SIGNED}, **{k: [0, 1] for k in UNIT},
                          **({"tongue": [0, 1]} if lines[11] == "true" else {})})
    data = {k: data[k] for k in ORDER if k in data} | {k: v for k, v in data.items() if k not in ORDER}
    text = json.dumps(data, indent=2, ensure_ascii=False)
    text = re.sub(r"\[\s+([^\[\]{}]*?)\s+\]", lambda m: "[" + re.sub(r"\s*\n\s*", " ", m[1]) + "]", text)
    if not args.read_only:
        descriptor.write_text(text + "\n")

    out = root / "target/review"
    out.mkdir(parents=True, exist_ok=True)
    page = "<< /PageSize [{} {}] >> setpagedevice\n" + load
    preview = out / f"{actor}-preview.png"
    pscat(page.format(192, 192) + f"0 0 192 192 /{actor} /auto << /view 1 /smile .52 /asym .32 /gx -.5 >> draw\nend showpage",
          "--lint-strict", "--png", str(preview))
    sheet = page.format(1300, 1112) + "/Helvetica findfont 11 scalefont setfont\n"
    for i, (label, pose) in enumerate(CELLS):
        x, y = i % 5 * 260, 1112 - 278 * (i // 5 + 1)
        sheet += f"{x} {y + 18} 260 260 /{actor} /auto << {pose} >> draw 0 setgray {x + 6} {y + 5} moveto ({label}) show\n"
    pscat(sheet + "end showpage", "--lint-strict", "--png", str(out / f"{actor}-sheet.png"))
    pscat(page.format(1280, 640) + f"0 0 640 640 /{actor} /auto << /smile .3 >> draw "
          f"640 0 640 640 /{actor} /auto << /view 1 /expression /happy >> draw end showpage",
          "--lint-strict", "--png", str(out / f"{actor}-large.png"))
    wide = page.format(1280, 426) + "".join(
        f"{i * 426.67} 0 426 426 /{actor} /{s} << /view {i % 2} /smile .4 >> draw\n" for i, s in enumerate(styles[:3]))
    pscat(wide + "end showpage", "--lint-strict", "--png", str(out / f"{actor}-styles.png"))
    pscat(page.format(1280, 720) + f"0 0 1280 720 /{actor} /auto << /smile .3 >> draw end showpage",
          "--lint-strict", "--png", str(out / f"{actor}-stage.png"))
    cost = pscat(page.format(1280, 720) + "/began realtime def 0 1 39 {/i exch def "
                 f"0 0 1280 720 /{actor} /auto << /view i 2 mod /jaw i 40 div /smile .5 /gx i 20 div 1 sub >> draw}} for "
                 "realtime began sub 40 div == end", "--headless")
    print(f"{actor}: {float(cost):.1f} ms per 1280x720 frame (keep under 15)")
    print("Inspect " + " ".join(f"target/review/{actor}-{k}.png" for k in ["preview", "sheet", "large", "styles", "stage"]))
    if args.accept:
        shutil.copyfile(preview, folder / "preview.png")
        print(f"Accepted cast/{actor}/preview.png")


if __name__ == "__main__":
    main()
