# SPDX-License-Identifier: MPL-2.0
"""Runs the NVDA screen reader over a program and reads what it says.

    python -I tools/nvda/nvda.py tools/nvda/components.json HOST [PART...]

HOST is one of "hosts" in the file: the command that opens an example, the "files" its {work} folder starts with, and
the steps that lead to it (when one of these fails, no more keys are sent). Each part is
an example and its steps: ["label", "keys", ["text expected", "one|or another", ...]]. The same steps run on every host. A
fourth value lists the hosts where it is known not to be said; "hosts" in a part, the only ones it is for.

NVDA has its own settings folder and no voice: what it would say goes to its log. It reads only real keys, so the window
has to be visible and in front. The run waits until nobody has used the machine for a while, never sends a key to
another window, and when the window is no longer in front it closes NVDA, waits and starts that part again. It does not start when an NVDA is already running.

{work} in the command is a new empty folder, such as for the profile of a browser. Keys are separated by spaces: Tab, Shift+Tab, Down, Ctrl+Home, NVDA+Tab (NVDA is Insert), and 'text' to type.
Exits with 1 when something expected was not said.

Environment: NVDA_DIR, the folder of a portable NVDA; LEITOR, the leitor.exe of poc/leitor, for the desktop hosts;
NVDA_IDLE and NVDA_WAIT, seconds; NVDA_KEEP, where to copy the log. The browser hosts read the page from port 8340
(the docs-site server). Where the names used here come from: ORIGEM.md.
"""
import ctypes
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes as w

user32, kernel32 = ctypes.WinDLL("user32", use_last_error=True), ctypes.WinDLL("kernel32", use_last_error=True)
NVDA = os.path.join(os.environ.get("NVDA_DIR", ""), "nvda.exe")
IDLE = float(os.environ.get("NVDA_IDLE", 20))  # seconds without a key or a move of the mouse, before it starts
WAIT = float(os.environ.get("NVDA_WAIT", 600))  # seconds it waits for that

VK = dict(Tab=9, Enter=13, Shift=16, Ctrl=17, Alt=18, Esc=27, Space=32, PageUp=33, PageDown=34, End=35, Home=36, Left=37, Up=38,
          Right=39, Down=40, NVDA=45, Delete=46, Backspace=8, F1=112, F2=113, F4=115, F6=117, F10=121, Apps=93,
          Num2=98, Num4=100, Num5=101, Num6=102, Num8=104)
EXTENDED = {33, 34, 35, 36, 37, 38, 39, 40, 45, 46, 93}


# Runs inside this NVDA: messages of windows that are not in front are the user's, and are not read.
ONLY_IN_FRONT = """
import api
import globalPluginHandler


def in_front(obj):
    front = api.getForegroundObject()
    return front is not None and obj.processID == front.processID


class GlobalPlugin(globalPluginHandler.GlobalPlugin):
    def event_liveRegionChange(self, obj, nextHandler):
        if in_front(obj):
            nextHandler()

    def event_UIA_notification(self, obj, nextHandler, **args):
        if in_front(obj):
            nextHandler()

    def event_alert(self, obj, nextHandler):
        if in_front(obj):
            nextHandler()

    def event_nameChange(self, obj, nextHandler):
        if in_front(obj):
            nextHandler()
"""


class KeyInput(ctypes.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD), ("time", w.DWORD), ("extra", ctypes.c_size_t), ("pad", w.DWORD * 2)]


class Input(ctypes.Structure):
    _fields_ = [("type", w.DWORD), ("key", KeyInput)]


class LastInput(ctypes.Structure):
    _fields_ = [("size", w.UINT), ("time", w.DWORD)]


def send(vk, up, char=0):
    flags = (2 if up else 0) | (4 if char else 0) | (1 if vk in EXTENDED else 0)
    scan = char or user32.MapVirtualKeyW(vk, 0)
    item = Input(1, KeyInput(0 if char else vk, scan, flags, 0, 0))
    if user32.SendInput(1, ctypes.byref(item), ctypes.sizeof(Input)) != 1:
        raise SystemExit("SendInput failed: %d" % ctypes.get_last_error())


def idle():
    last = LastInput(ctypes.sizeof(LastInput))
    user32.GetLastInputInfo(ctypes.byref(last))
    return ((kernel32.GetTickCount() - last.time) & 0xFFFFFFFF) / 1000


def window_title(hwnd):
    buffer = ctypes.create_unicode_buffer(300)
    user32.GetWindowTextW(hwnd, buffer, 300)
    return buffer.value


class Process(ctypes.Structure):
    _fields_ = [("size", w.DWORD), ("usage", w.DWORD), ("pid", w.DWORD), ("heap", ctypes.c_size_t), ("module", w.DWORD), ("threads", w.DWORD),
                ("parent", w.DWORD), ("priority", w.LONG), ("flags", w.DWORD), ("name", w.WCHAR * 260)]


def family(pid):
    """A process and those it started: the one of Firefox starts another, which has the window, and ends."""
    kernel32.CreateToolhelp32Snapshot.restype = w.HANDLE
    all_of_them = w.HANDLE(kernel32.CreateToolhelp32Snapshot(2, 0))
    item, parents = Process(ctypes.sizeof(Process)), {}
    more = kernel32.Process32FirstW(all_of_them, ctypes.byref(item))
    while more:
        parents[item.pid] = item.parent
        more = kernel32.Process32NextW(all_of_them, ctypes.byref(item))
    kernel32.CloseHandle(all_of_them)
    out, size = {pid}, 0
    while len(out) != size:
        size = len(out)
        out |= {p for p, parent in parents.items() if parent in out}
    return out


def find(pids):
    """The window of these processes that has a title. Never by title alone: a window of the user may have the same one."""
    found = []
    each = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)

    def one(hwnd, _):
        owner = w.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value in pids and user32.IsWindowVisible(hwnd) and window_title(hwnd):
            found.append(hwnd)
        return True
    user32.EnumWindows(each(one), 0)
    return found[0] if found else None


def running():
    return "nvda.exe" in subprocess.run(["tasklist", "/fi", "imagename eq nvda.exe"], capture_output=True, text=True).stdout.lower()


class Reader:
    """An NVDA and the window it reads."""

    def __init__(self):
        self.at, self.hwnd = 0, None
        self.work = tempfile.mkdtemp(prefix="uui-nvda-")
        plugins = os.path.join(self.work, "cfg", "scratchpad", "globalPlugins")
        os.makedirs(plugins)
        with open(os.path.join(plugins, "only_in_front.py"), "w", encoding="utf8") as f:
            f.write(ONLY_IN_FRONT)
        with open(os.path.join(self.work, "cfg", "nvda.ini"), "w", encoding="utf8") as f:
            f.write("[general]\nlanguage = en\nshowWelcomeDialogAtStartup = False\naskToExit = False\nplayStartAndExitSounds = False\n"
                    "[development]\nenableScratchpadDir = True\n[update]\nautoCheck = False\naskedAllowUsageStats = True\nallowUsageStats = False\n[speech]\nsynth = silence\n"
                    "[audio]\naudioDuckingMode = 0\n[keyboard]\nspeakTypedCharacters = True\nspeakTypedWords = False\n")
        self.log = os.path.join(self.work, "nvda.log")
        self.args = [NVDA, "-c", os.path.join(self.work, "cfg")]
        subprocess.Popen(self.args + ["-f", self.log, "-l", "12", "--minimal"], creationflags=0x00000008)
        for _ in range(80):
            if "NVDA initialized" in self.text():
                return
            time.sleep(0.25)
        raise SystemExit("NVDA did not start: " + self.log)

    def text(self):
        try:
            with open(self.log, encoding="utf8", errors="replace") as f:
                return f.read()
        except OSError:
            return ""

    def front(self, pid):
        """Finds the window of a process and brings it to the front."""
        for _ in range(80):
            self.hwnd = find(family(pid))
            if self.hwnd:
                break
            time.sleep(0.25)
        else:
            raise SystemExit("the program opened no window")
        for _ in range(10):
            if user32.GetForegroundWindow() == self.hwnd:
                return
            # the system lets a program that has just sent a key choose the window in front
            send(VK["Alt"], False)
            user32.SetForegroundWindow(self.hwnd)
            send(VK["Alt"], True)
            time.sleep(0.3)
        raise Interrupted("the window did not come to the front")

    def after_title(self):
        """Skips what was said before the title of the window: it was about the windows of the user."""
        text = self.text()
        found = text.find(window_title(self.hwnd), self.at)
        self.at = self.began = len(text) if found < 0 else text.rfind("\n", 0, found) + 1

    def mine(self):
        if user32.GetForegroundWindow() != self.hwnd:
            raise Interrupted("another window came to the front")

    def keys(self, sequence):
        for token in re.findall(r"'[^']*'|\S+", sequence):
            self.mine()
            if token[0] == "'":
                for c in token[1:-1]:
                    self.mine()
                    send(0, False, ord(c))
                    send(0, True, ord(c))
                    time.sleep(0.12)
                continue
            codes = [VK[k] if k in VK else ord(k.upper()) for k in token.split("+")]
            for c, up in [(c, False) for c in codes] + [(c, True) for c in reversed(codes)]:
                send(c, up)
                time.sleep(0.03)  # sent all at once, NVDA sometimes keeps its own key as pressed
            time.sleep(0.09)

    def said(self, quiet=0.7, most=6):
        """What was said since the last time, once nothing more has been said for a while."""
        end, last, size = time.time() + most, time.time(), -1
        while time.time() < end and time.time() - last < quiet:
            self.mine()  # what is said of another window is not ours to read
            now = len(self.text())
            if now != size:
                size, last = now, time.time()
            time.sleep(0.05)
        text = self.text()
        fresh, self.at = text[self.at:], len(text)
        out = []
        for m in re.finditer(r"^Speaking (\[.*)$", fresh, re.M):
            parts = [a or b for a, b in re.findall(r"""(?<![\w(=])'((?:[^'\\]|\\.)*)'|(?<![\w(=])"((?:[^"\\]|\\.)*)\"""", m[1])]
            parts = [p for p in parts if p.strip()]
            if parts:
                out.append(" ".join(parts))
        return out

    def errors(self):
        # the silent voice has no language, and NVDA complains of it at every phrase
        found = re.findall(r"^(?:ERROR|CRITICAL).*(?:\n(?!\w+ - ).*)*", self.text()[self.began:], re.M)
        return [e for e in found if "getSpeechSequenceWithLangs" not in e]

    def quit(self):
        subprocess.run(self.args + ["-q"], timeout=20)
        for _ in range(40):
            if not running():
                break
            time.sleep(0.25)
        keep = os.environ.get("NVDA_KEEP")
        if keep:
            shutil.copy(self.log, keep)
        shutil.rmtree(self.work, ignore_errors=True)


class Interrupted(Exception):
    """Another window came to the front: somebody is using the machine."""


def wait_for_rest():
    start = time.time()
    while idle() < IDLE:
        if time.time() - start > WAIT:
            raise SystemExit("the machine was in use for %d minutes" % (WAIT / 60))
        time.sleep(1)


def play(reader, script, folder, say):
    """Runs one script; answers the labels of the steps where something expected was not said."""
    command = [c.replace("{work}", folder) for c in script["command"]]
    failed = []
    for name, lines in script["files"].items():
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, name), "w", encoding="utf8") as f:
            f.write("\n".join(lines) + "\n")
    reader.at = len(reader.text())
    program = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        say("== " + script["name"])
        reader.front(program.pid)
        time.sleep(script["settle"])
        reader.after_title()
        if not script["focused"]:
            say("%-4s %-28s %s" % ("", "start", " | ".join(reader.said(most=1.5))[:300]))
        for i, (label, keys, *expected) in enumerate(script["steps"]):
            reader.keys(keys)
            line = " | ".join(reader.said())
            if i == 0 and not line and not script.get("again"):
                script["again"] = True
                raise Interrupted("NVDA is not reading this window yet")
            missing = [e for e in (expected[0] if expected else []) if not any(one in line.lower() for one in e.lower().split("|"))]
            known = len(expected) > 1 and script["host"] in expected[1]
            verdict = "" if not expected else "gap" if missing and known else "FAIL" if missing else "ok"
            say("%-4s %-28s %s%s" % (verdict, label, line or "(nothing)", "   MISSING: %s" % missing if missing else ""))
            if missing and not known:
                failed.append(script["name"] + ": " + label)
                if i < script["ready"]:
                    say("the example was not reached: no more keys are sent to this window")
                    break
        for e in reader.errors()[:3]:
            say("NVDA error: " + e[:900])
    finally:
        for pid in family(program.pid):
            subprocess.run(["taskkill", "/f", "/pid", str(pid)], capture_output=True)
        time.sleep(0.5)
    return failed


def run(scripts, say=print):
    """Runs the scripts with one NVDA. When interrupted it closes NVDA, waits, and starts that script again."""
    at, failed, times = 0, [], 0
    while at < len(scripts):
        if running():
            raise SystemExit("an NVDA is already running; close it first")
        wait_for_rest()
        reader = Reader()
        try:
            while at < len(scripts):
                times += 1
                failed += play(reader, scripts[at], os.path.join(reader.work, str(times)), say)
                at += 1
        except Interrupted as e:
            say("interrupted (%s); waiting" % e)
            if times > 3 * len(scripts):
                raise SystemExit("interrupted too many times")
        finally:
            reader.quit()
    say("%d not said: %s" % (len(failed), "; ".join(failed)) if failed else "everything expected was said")
    return failed


if __name__ == "__main__":
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    sys.stdout.reconfigure(encoding="utf8", line_buffering=True)
    with open(sys.argv[1], encoding="utf8") as f:
        plan = json.load(f)
    if not os.path.isfile(NVDA):
        raise SystemExit("set NVDA_DIR to the folder of nvda.exe")
    host, wanted = plan["hosts"][sys.argv[2]], sys.argv[3:]
    scripts = []
    for part in plan["parts"]:
        only = part.get("hosts")
        if (wanted and part["name"] not in wanted) or (only and sys.argv[2] not in only):
            continue
        steps = [list(s) for s in part["steps"]]
        if host.get("focused"):  # the focus is already in the first component, where the others need a Tab
            steps[0][1] = re.sub(r"^Tab\b", "", steps[0][1])
        scripts.append({
            "name": sys.argv[2] + " " + part["name"],
            "command": [os.path.expandvars(c).replace("{example}", part.get("example", part["name"])) for c in host["command"]],
            "ready": len(host.get("before", [])),
            "files": host.get("files", {}),
            "host": sys.argv[2],
            "focused": host.get("focused"),
            "settle": host.get("settle", 1),
            "steps": host.get("before", []) + steps,
        })
    if any("%" in c for s in scripts for c in s["command"]):
        raise SystemExit("a variable of the command is not set: %s" % host["command"])
    sys.exit(1 if run(scripts) else 0)
