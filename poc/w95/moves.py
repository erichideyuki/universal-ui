#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""The movements of some reports of `scenes:moves`, side by side, as a table of
Markdown. Medians of the times a movement was made; with `auto`, the first time
and the others apart, because the `Pacer` learns.

  moves.py on=FILE off=FILE auto=FILE
"""
import re
import statistics
import sys

LINE = re.compile(r"go (.+): first (\d+), second (\d+), end (\d+), frames (\d+), each (\d+), most (\d+)(, slow)?")
SCENES = {"go-menu": "menu", "go-list": "list of a select", "go-dialog": "dialog", "go-expand": "expander", "go-side": "side bar", "go-tree": "tree", "go-tabs": "tabs", "go-switch": "switch", "go-hover": "hover", "go-scroll": "list"}


def read(path):
    found, scene = {}, None
    for line in open(path, encoding="latin1"):
        if line.startswith("== "):
            scene = line[3:].strip()
        m = LINE.match(line)
        if m and m[1] != "exposed":
            found.setdefault((scene, m[1]), []).append([int(v) for v in m.groups()[1:7]] + [bool(m[8])])
    return found


def cell(all_):
    """First picture, end, frames and ms of one."""
    v = [statistics.median(r[i] for r in all_) for i in range(6)]
    # what was there at once has one picture
    if v[3] == 0:
        return "%d" % round(v[0] / 1000)
    return "%d, %d / %d / %d" % (round(v[0] / 1000), round(v[2] / 1000), round(v[3]), round(v[4] / 1000))


files = dict(a.split("=", 1) for a in sys.argv[1:])
data = {k: read(v) for k, v in files.items()}
heads = []
for k in data:
    heads += ["auto, first time", "auto, after it"] if k == "auto" else [k]
print("| movement | " + " | ".join(heads) + " |\n|---|" + "---|" * len(heads))
keys = list(dict.fromkeys(k for d in data.values() for k in d))
for scene, name in keys:
    cells = []
    for k, d in data.items():
        rows = d.get((scene, name), [])
        if k == "auto":
            cells += [cell(rows[:1]) if rows else "-", cell(rows[1:]) if rows[1:] else "-"]
        else:
            cells.append(cell(rows) if rows else "-")
    print("| %s: %s | %s |" % (SCENES.get(scene, scene), name, " | ".join(cells)))
