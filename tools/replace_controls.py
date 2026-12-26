#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Puts the controls of UniversalUI in the place of the original ones, as a replace-all of whole words does.

  python -I tools/replace_controls.py delphi  FROM TO   .pas, .dfm, .lfm, .dpr, .lpr
  python -I tools/replace_controls.py winforms FROM TO  .cs

The files of the folder FROM are copied to TO with the names changed (`bindings/names.json`), and nothing else but the unit or the
namespace of ours. FROM is never written.
"""
import json
import re
import sys
from pathlib import Path

NAMES = json.loads((Path(__file__).resolve().parent.parent / "bindings/names.json").read_text(encoding="utf-8"))


def delphi(text, suffix):
    changed = text
    for old, new in NAMES["pas"].items():
        changed = re.sub(rf"\b{old}\b", new, changed)
    if suffix == ".pas" and changed != text:
        # the first `uses` is that of the interface
        changed = re.sub(r"(?i)(\buses\b[^;]*?)(\s*);", r"\1, UniversalUI\2;", changed, count=1)
    return changed


def winforms(text, _):
    for old, new in NAMES["net"].items():
        text = re.sub(rf"\bSystem\.Windows\.Forms\.{old}\b", f"UniversalUI.WinForms.{new}", text)
        # not a member of something, as `e.Button`; nor a name that goes before one, as `CheckBox.Something` of a program
        text = re.sub(rf"(?<![\w.]){old}(?=\s+\w|\s*[(\[<>);,]|\b\s*$)", new, text, flags=re.M)
    if "using System.Windows.Forms;" in text and "using UniversalUI.WinForms;" not in text:
        text = text.replace("using System.Windows.Forms;", "using System.Windows.Forms;\nusing UniversalUI.WinForms;", 1)
    return text


def main():
    kind, source, to = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    change, suffixes = {"delphi": (delphi, {".pas", ".dfm", ".lfm", ".dpr", ".lpr"}), "winforms": (winforms, {".cs"})}[kind]
    if to.resolve() == source.resolve():
        sys.exit("FROM and TO are the same folder")
    to.mkdir(parents=True, exist_ok=True)
    for f in sorted(source.iterdir()):
        if f.suffix.lower() in suffixes:
            # as bytes that go and come back: a file of Delphi 7 is ANSI
            text = f.read_bytes().decode("latin-1")
            (to / f.name).write_bytes(change(text, f.suffix.lower()).encode("latin-1"))
            print(f.name)


main()
