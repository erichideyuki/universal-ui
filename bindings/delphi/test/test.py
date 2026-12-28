#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""The tests of the controls for Delphi, in Lazarus. No window shows: they run on a desktop of their own (`desk.py`).

  python -I bindings/delphi/test/test.py [--lazarus FOLDER] [--dll FILE] [--out FOLDER] [--pictures]

1. The files made from the description are up to date.
2. What is written is what Delphi 7 takes, as far as words can tell: it is not compiled there.
3. The sample form is compiled with the original controls, and again after the replace-all of `tools/replace_controls.py`. Both are used
   in the same way, and say the same: every published property, what is typed, what is pressed, what the program changes.
4. A form that opens and closes leaves nothing.
"""
import argparse
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
DELPHI, ROOT = HERE.parent, HERE.parent.parent.parent
THEMES = ["winui", "w10", "w9x", "w311", "material", "material-dense", "macos", "ios", "7-like", "xp-like"]

# what came after Delphi 7, with a name for each
NEWER = {
    r"\bfor\s+\w+\s+in\b": "for in",
    r"\bstrict\s+(private|protected)\b": "strict",
    r"\binline\b": "inline",
    r"\bclass\s+(var|operator|property|constructor|destructor)\b": "class var, operator...",
    r"\b(record|class)\s+helper\b": "helper",
    r"\b(sealed|abstract)\s*(\(|$)": "sealed class",
    r"\b(UnicodeString|RawByteString|UTF8Encode|UTF8Decode|NativeInt|NativeUInt|PtrInt|PtrUInt|UIntPtr|IntPtr|SetWindowLongPtr)\b": "a type or function",
    r"\bT\w+<\w": "generics",
    r"[-+*/]=": "assignment with an operation",
    r"\b(static|experimental)\s*;": "static",
    r"\{\$(REGION|SCOPEDENUMS|WARN\s+IMPLICIT)": "a directive",
    r"\breference\s+to\b": "anonymous methods",
    r"^\s*(var|const)\b[^;]*;.*\bbegin\b": "a variable in the code",
}


def for_delphi(text):
    """The text as Delphi sees it: without what is for Lazarus, without comments and texts."""
    out, keep = [], [True]
    for part in re.split(r"(\{\$(?:IFDEF|IFNDEF|ELSE|ENDIF)[^}]*\})", text):
        word = part[2:-1].split() if part.startswith("{$") else [""]
        if word[0] == "IFDEF":
            keep.append(word[1] != "FPC")
        elif word[0] == "IFNDEF":
            keep.append(word[1] == "FPC")
        elif word[0] == "ELSE":
            keep[-1] = not keep[-1]
        elif word[0] == "ENDIF":
            keep.pop()
        elif all(keep):
            out.append(part)
        else:
            out.append("\n" * part.count("\n"))
    text = "".join(out)
    text = re.sub(r"'(?:[^'\n]|'')*'", "''", text)
    return re.sub(r"\{(?!\$)[^}]*\}|//[^\n]*", lambda m: "\n" * m[0].count("\n"), text)


def check_words():
    bad = []
    for f in sorted(DELPHI.glob("*.pas")):
        raw = f.read_bytes()
        if not raw.isascii():
            bad.append(f"{f.name}: a letter that is not ASCII, which the page of each system reads in its way")
        for n, line in enumerate(for_delphi(raw.decode()).split("\n"), 1):
            bad += [f"{f.name}:{n}: {what}: {line.strip()}" for rule, what in NEWER.items() if re.search(rule, line)]
    return bad


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--lazarus", type=Path, default=Path("D:/Tools/lazarus"))
    a.add_argument("--dll", type=Path, default=ROOT / "bindings/winforms/native/x86/uui.dll")
    a.add_argument("--out", type=Path)
    a.add_argument("--pictures", action="store_true", help="leaves a picture of the form in each theme in the folder of --out")
    a.add_argument("--here", action="store_true", help=argparse.SUPPRESS)
    a = a.parse_args()
    if not a.here:
        # with -I the folder of the script is not one of those searched
        sys.path.insert(0, str(HERE))
        sys.dont_write_bytecode = True
        import desk
        sys.exit(desk.run(Path(__file__).resolve(), [*sys.argv[1:], "--here"]))
    out = (a.out or Path(tempfile.mkdtemp(prefix="uui-delphi-"))).resolve()
    bad = check_words()
    made = subprocess.run([sys.executable, "-I", str(ROOT / "tools/bindings.py"), "--check"], capture_output=True, text=True)
    if made.returncode:
        bad.append(made.stdout + made.stderr)

    fpc = next(a.lazarus.glob("fpc/*/bin/i386-win32/fpc.exe"))
    units = [f"-Fu{a.lazarus / p}" for p in ("lcl/units/i386-win32", "lcl/units/i386-win32/win32", "components/lazutils/lib/i386-win32")]
    replaced = out / "replaced"
    subprocess.run([sys.executable, "-I", str(ROOT / "tools/replace_controls.py"), "delphi", str(HERE / "sample"), str(replaced)], check=True, capture_output=True)

    def build(name, *more):
        to = out / name
        to.mkdir(parents=True, exist_ok=True)
        # notes and hints of units that are not ours are left out
        run = subprocess.run([str(fpc), "-Mdelphi", "-Sh", "-O1", "-gl", "-WC", "-vew", "-vm5024,5057,5058,5091,4055,4056", *units, *more, f"-FU{to}", f"-o{to / name}.exe", str(HERE / "Probe.lpr")],
                             capture_output=True, text=True, errors="replace")
        return [] if run.returncode == 0 else [f"{name}: " + "\n".join(l for l in run.stdout.splitlines() if re.search("Error|Fatal", l))]

    with ThreadPoolExecutor(4) as pool:
        bad += sum(pool.map(lambda x: build(*x), [("original", f"-Fu{HERE / 'sample'}"), ("ours", "-dOURS", f"-Fu{replaced}", f"-Fu{DELPHI}"),
                                                  ]), [])
        if bad:
            sys.exit("\n".join(bad))
        (out / "ours/uui.dll").write_bytes(a.dll.read_bytes())

        def run(name, theme, *more):
            log = out / f"{name}-{theme}{'-leaks' if more == ('leaks',) else ''}.log"
            log.unlink(missing_ok=True)
            done = subprocess.run([str(out / name / f"{name}.exe"), str(log), theme, *more], timeout=60)
            return log.read_text(encoding="utf-8").splitlines() if log.exists() else [f"FAILED: ended with {done.returncode}"]

        want = run("original", "none")
        if a.pictures:
            run("original", "none", str(out / "original.bmp"))
        for theme, got in zip(THEMES, pool.map(lambda t: run("ours", t, *([str(out / f"{t}.bmp")] if a.pictures else [])), THEMES)):
            if got != want:
                pairs = [(w, g) for w, g in zip(want, got) if w != g][:5]
                bad.append(f"{theme}: {len(want)} lines and {len(got)}\n" + "\n".join(f"  original: {w}\n  ours:     {g}" for w, g in pairs))
        # one after another: a window that becomes the active one, as another program ends, is given objects by the system, once
        for theme in THEMES[:3]:
            got = run("ours", theme, "leaks")
            if got != ["NameEdit entered", "no leaks"]:
                bad.append(f"{theme}: {got[-3:]}")
    if bad:
        sys.exit("\n".join(bad))
    print(f"{len(want)} lines, the same in {len(THEMES)} themes; no leaks; the words of Delphi 7")


main()
