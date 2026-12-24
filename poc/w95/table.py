#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Reports of w95.exe as tables of Markdown, a theme in each.

  table.py DIR        reads DIR/THEME-CYCLES.txt, as measure.sh writes them
"""
import glob
import os
import re
import sys

SPEEDS = {9000: "486DX2-66 *", 25000: "P100", 41500: "P166", 58000: "P233"}
# what the user sees: scene, line of the report, name in the table
MOVES = [("bar1", "1 busy bar"), ("bar4", "4 busy bars"), ("ring1", "1 busy ring"), ("ring4", "4 busy rings"), ("wave", "1 wavy bar"), ("loading", "1 loading indicator"), ("load4", "4 loading indicators"), ("toggle", "a press on a control"), ("expand", "a press on an expander")]
INPUTS = [("still", "first paint", "first paint of 50 controls"), ("hover", "hover", "hover"), ("toggle", "press", "press"), ("type", "type", "a letter in a field"), ("open", "open menu", "open a menu"), ("open", "hover in menu", "next item of a menu"),
          ("open", "open select", "open a list"), ("open", "open dialog", "open a dialog"), ("expand", "expand", "an expander"), ("scroll", "scroll", "a step of a list")]


def read(path):
    scenes, scene = {}, None
    for line in open(path, encoding="latin1"):
        line = line.strip()
        if line.startswith("== "):
            scene = scenes.setdefault(line[3:], {})
        elif scene is None:
            continue
        elif line.startswith("first paint"):
            scene["first paint"] = [int(re.search(r"\d+", line)[0]) * 1000] * 2
        elif line.startswith("frames "):
            scene["rate"] = float(re.search(r"([\d.]+) a second", line)[1])
            between = re.search(r"\(us\) (\d+), (\d+)", line)
            scene["between"] = [int(between[1]), int(between[2])] if between else None
        elif line.startswith("thread "):
            scene["share"] = int(re.search(r"all (\d+)", line)[1])
            late = re.search(r"\(us\) \d+, \d+, (\d+)", line)
            scene["late"] = int(late[1]) if late else 0
        else:
            m = re.match(r"([a-z ]+): \d+; all (\d+), (\d+)", line)
            if m:
                scene[m[1]] = [int(m[2]), int(m[3])]
    return scenes


def ms(us):
    return "%.1f" % (us / 1000) if us < 10000 else "%d" % round(us / 1000)


found = {}
for path in glob.glob(os.path.join(sys.argv[1], "*-*.txt")):
    m = re.fullmatch(r"([\w-]+)-(\d+)\.txt", os.path.basename(path))
    if m and int(m[2]) in SPEEDS:
        found.setdefault(m[1], {})[int(m[2])] = read(path)
for theme, by_speed in sorted(found.items()):
    speeds = [s for s in SPEEDS if s in by_speed]
    head = "| %s | " + " | ".join(SPEEDS[s] for s in speeds) + " |\n|---|" + "---|" * len(speeds)
    print("### %s\n" % theme)
    print("What moves by itself: frames a second (cost of one in ms, median).\n")
    print(head % "scene")
    for scene, name in MOVES:
        cells = []
        for s in speeds:
            d = by_speed[s].get(scene, {})
            if "frame" not in d:
                cells.append("nothing moves")
            else:
                # between frames of one movement, not of the whole scene
                # a movement of a frame or two has no rate
                cells.append("%s (%s)" % (round(1e6 / d["between"][0]) if d.get("between") else "-", ms(d["frame"][0])))
        if any(c != "nothing moves" for c in cells):
            print("| %s | %s |" % (name, " | ".join(cells)))
    print("\nAnswer to an input: ms from the input to the pixels, median / 95 of 100.\n")
    print(head % "input")
    for scene, line, name in INPUTS:
        cells = []
        for s in speeds:
            v = by_speed[s].get(scene, {}).get(line)
            cells.append("-" if v is None else ms(v[0]) if v[0] == v[1] else "%s / %s" % (ms(v[0]), ms(v[1])))
        print("| %s | %s |" % (name, " | ".join(cells)))
    print()
