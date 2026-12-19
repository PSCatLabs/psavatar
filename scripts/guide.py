"""Render only the reviewed gallery cards. Keep live profile data out of Pages."""
import html
import json
from pathlib import Path
import sys

out = Path(sys.argv[1])
catalog = {entry["id"]: entry for entry in json.load(sys.stdin)}
cards, options = [], []
for actor in json.loads(Path("cast/gallery.json").read_text()):
    entry = catalog[actor]
    title = html.escape(entry["name"])
    role = html.escape(entry["role"])
    delivery = entry["live"]["delivery"]
    # Editorial choice of thumbnail for each reading.
    thumb = {"deadpan": "0-doubtful", "happy": "0-amused",
             "dry": "1-doubtful", "skeptical": "0-surprised"}[delivery]
    cards.append(
        f'<button class="card" data-actor="{actor}" data-film="{actor}-{delivery}">'
        f'<img alt="" src="poses/{actor}-{thumb}.png"><span><b>{title}</b>{role}</span>'
        '<i><svg><use href="#play"/></svg></i></button>'
    )
    options.append(f'<option value="{actor}">{title}</option>')
    print(actor, delivery)

page = Path("site/index.html").read_text()
page = page.replace("<!-- cards -->", "\n    ".join(cards))
page = page.replace("<!-- actors -->", "".join(options))
(out / "index.html").write_text(page)
