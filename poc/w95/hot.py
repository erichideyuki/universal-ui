#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Where the time of the program goes, by function: the instructions counted by
`guest.py run --trace FILE` against the map of the linker. Shares are of the
instructions of the program, without those of Windows.

  hot.py PROFILE.json w95.map [LINES]
"""
import bisect
import json
import re
import sys

names = []
with open(sys.argv[2], encoding="utf-8", errors="replace") as f:
    for line in f:
        m = re.match(r"\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{16})\s", line)
        if m:
            names.append((int(m[2], 16), m[1]))
names.sort()
starts = [n[0] for n in names]


def plain(name):
    """The parts of a mangled name."""
    # a crate has a number before its name
    parts, rest = [], re.sub(r"Cs[0-9A-Za-z]+_(?=\d)", "", re.sub(r"^_+(ZN|R)", "", name))
    for m in re.finditer(r"(\d+)", rest):
        n = int(m[1])
        part = rest[m.end():m.end() + n].lstrip("_")
        if 2 < n < 60 and len(part) >= n - 1 and re.fullmatch(r"[A-Za-z_][\w.$]*", part or "0"):
            parts.append(part)
    return "::".join(p for p in parts if not re.fullmatch(r"h[0-9a-f]{16}|w95", p)) or name


with open(sys.argv[1]) as f:
    profile = json.load(f)
total, ours, all_ = 0, 0, {}
for place in profile["top"]:
    n = place["samples"]
    total += n
    selector, _, at = place["addr"].partition(":")
    # the flat segment of the programs
    at = int(at, 16) if selector == "0137" else 0
    if starts[0] <= at < starts[-1]:
        name = plain(names[bisect.bisect(starts, at) - 1][1])
        ours += n
    else:
        name = "(Windows and the emulator)"
    all_[name] = all_.get(name, 0) + n
print("%d instructions, %.0f%% in the program" % (total, 100 * ours / max(total, 1)))
all_.pop("(Windows and the emulator)", 0)
for name, n in sorted(all_.items(), key=lambda x: -x[1])[:int(sys.argv[3]) if len(sys.argv) > 3 else 25]:
    print("%5.1f%%  %s" % (100 * n / max(ours, 1), name))
