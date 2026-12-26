#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""The replace-all in Windows Forms: a form with the original controls, and the same after `tools/replace_controls.py`, say the same.

  python -I bindings/winforms/replace/replace.py [--pictures]

Build the library first (`build.ps1`). No window shows.
"""
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
THEMES = ["winui", "w10", "w9x", "material", "macos"]
FRAMEWORKS = ["net48", "net10.0-windows"]


def main():
    sources = HERE / "obj/replaced"
    subprocess.run([sys.executable, "-I", str(ROOT / "tools/replace_controls.py"), "winforms", str(HERE / "sample"), str(sources)], check=True, capture_output=True)
    for which in ([], ["-p:Ours=true", f"-p:Sources={sources}"]):
        # one after the other: they share the folder of what is restored
        done = subprocess.run(["dotnet", "build", str(HERE / "replace.csproj"), "-c", "Release", "-nologo", "-v", "q", *which], capture_output=True, text=True, errors="replace")
        if done.returncode:
            sys.exit("\n".join(sorted({l for l in done.stdout.splitlines() if "error" in l})))

    def run(job):
        which, framework, theme = job
        log = HERE / f"obj/{which}-{framework}-{theme}.log"
        log.unlink(missing_ok=True)
        picture = [str(log.with_suffix(".png"))] if "--pictures" in sys.argv else []
        done = subprocess.run([str(HERE / f"bin/{which}/{framework}/Replace.exe"), str(log), theme, *picture], timeout=60)
        return log.read_text(encoding="utf-8").splitlines() if log.exists() else [f"ended with {done.returncode}"]

    bad = []
    with ThreadPoolExecutor(5) as pool:
        for framework in FRAMEWORKS:
            want, *all_ = pool.map(run, [("original", framework, "none"), *(("ours", framework, t) for t in THEMES)])
            for theme, got in zip(THEMES, all_):
                if got != want:
                    pairs = [(w, g) for w, g in zip(want, got) if w != g][:8]
                    bad.append(f"{framework}, {theme}: {len(want)} lines and {len(got)}\n" + "\n".join(f"  original: {w}\n  ours:     {g}" for w, g in pairs))
            print(f"{framework}: {len(want)} lines")
    if bad:
        sys.exit("\n".join(bad))
    print(f"the same in {len(THEMES)} themes")


main()
