#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Runs w95.exe in a Windows 95 inside the Rust-DOS emulator (Linux or WSL).

  guest.py start                       boots a copy of the disk image, keeps the
                                       desktop as a saved state
  guest.py run OUT.txt [KEY:VALUE...]  one run from the saved desktop:
                                       w95.exe with these arguments
       --cycles N    instructions a millisecond (25000)
       --state NAME  another saved desktop (desktop)
       --keep NAME   save the state after the run
       --shot F.png[@SECONDS]  the screen at this moment of the run
       --trace F     counts the instructions at each address, in windows of
                     100,000 along the run, for hot.py; --trace-from S starts
                     that many seconds after the program
       --exe F       another build of the program
       --limit S     longest wait, in seconds (300)
  guest.py mode NAME WIDTH HEIGHT BITS  starts Windows again in this mode of the
                                       display and saves the desktop as NAME
  guest.py key KEY... | shot F.png | status | stop

The emulator, the disk and the port come from the environment: W95_EMULATOR,
W95_IMAGE (it is copied, never written), W95_HOME and W95_PORT.
"""
import fcntl
import json
import os
import shutil
import signal
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
HOME = os.environ.get("W95_HOME", os.path.expanduser("~/uui-w95-motion"))
EMULATOR = os.environ.get("W95_EMULATOR", os.path.expanduser("~/uui-rustdos/app/rust-dos/rust-dos"))
IMAGE = os.environ.get("W95_IMAGE", os.path.expanduser("~/uui-w95/w95.img"))
PORT = int(os.environ.get("W95_PORT", "8097"))
EXE = os.environ.get("W95_EXE", "/mnt/d/tmp/cargo-target/uui-w95/i586-win9x/release/w95.exe")
FAST = 400000
FLOPPY = HOME + "/floppy.img"


def call(path, body=None, method=None, raw=False, timeout=120):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request("http://127.0.0.1:%d%s" % (PORT, path), data=data, method=method, headers={"Content-Type": "application/json"} if data else {})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as r:
            got = r.read()
    except urllib.error.HTTPError as e:
        sys.exit("%s: %s" % (path, e.read().decode(errors="replace")[:500]))
    return got if raw else json.loads(got)


def emulated():
    return call("/api/status")["activity"]["emulated_ns"] / 1e9


def speed(cycles):
    call("/api/speed", {"cycles": str(cycles)})


def key(name):
    parts = name.split("+")
    call("/api/input/key", {"key": parts[-1], "mods": parts[:-1]})


def shot(path):
    with open(path, "wb") as f:
        f.write(call("/api/screenshot", raw=True))


# ----- floppy, FAT12 -----

def floppy(path, files):
    """A floppy of 1.44 MB with these files, {name: bytes}, in its root."""
    sector, total, fat_sectors, root_size = 512, 2880, 9, 224
    boot = bytearray(sector)
    boot[0:3] = b"\xeb\x3c\x90"
    boot[3:11] = b"MSDOS5.0"
    struct.pack_into("<HBHBHHBHHHIIBBBI", boot, 11, sector, 1, 1, 2, root_size, total, 0xF0, fat_sectors, 18, 2, 0, 0, 0, 0, 0x29, 0x55554931)
    boot[43:54], boot[54:62], boot[510:512] = b"UUI        ", b"FAT12   ", b"\x55\xaa"
    fat, root, data = [0xFF0, 0xFFF], bytearray(root_size * 32), bytearray()
    for n, (name, content) in enumerate(files.items()):
        stem, _, ext = name.upper().partition(".")
        first, count = len(fat), max(1, -(-len(content) // sector))
        fat += [first + i + 1 for i in range(count - 1)] + [0xFFF]
        data += content + bytes(count * sector - len(content))
        struct.pack_into("<8s3sB10xHHHI", root, n * 32, stem.ljust(8).encode(), ext.ljust(3).encode(), 0x20, 0, 0x21, first, len(content))
    if len(fat) > 2849:
        sys.exit("the files do not fit in the floppy")
    table = bytearray(fat_sectors * sector)
    for i in range(0, len(fat), 2):
        a, b = fat[i], fat[i + 1] if i + 1 < len(fat) else 0
        table[i // 2 * 3:i // 2 * 3 + 3] = bytes([a & 0xFF, a >> 8 | (b & 0xF) << 4, b >> 4])
    image = bytes(boot) + bytes(table) * 2 + bytes(root) + bytes(data)
    with open(path, "wb") as f:
        f.write(image + bytes(total * sector - len(image)))


def read_floppy(path):
    """The files in the root of a floppy, {name: bytes}."""
    with open(path, "rb") as f:
        image = f.read()
    fat, root, found = image[512:512 * 10], image[512 * 19:512 * 33], {}
    for at in range(0, len(root), 32):
        e = root[at:at + 32]
        if e[0] in (0, 0xE5) or e[11] & 0x18:
            continue
        name = (e[0:8].decode("latin1").rstrip() + "." + e[8:11].decode("latin1").rstrip()).rstrip(".")
        cluster, size = struct.unpack_from("<HI", e, 26)
        content = b""
        while 2 <= cluster < 0xFF0 and len(content) < size:
            content += image[512 * (31 + cluster):512 * (32 + cluster)]
            pair = struct.unpack_from("<H", fat, cluster * 3 // 2)[0]
            cluster = pair >> 4 if cluster & 1 else pair & 0xFFF
        found[name] = content[:size]
    return found


# ----- commands -----

def start():
    os.makedirs(HOME, exist_ok=True)
    disk = HOME + "/w95.img"
    if not os.path.exists(disk):
        for end in ("", ".rdelta"):
            if os.path.exists(IMAGE + end):
                shutil.copyfile(IMAGE + end, disk + end)
    with open(HOME + "/w95.conf", "w") as f:
        f.write("[emulator]\nmachine=svga_s3\ncpu=pentium\nmemsize=32\ncycles=%d\n[drives]\nC=%s\n[autoexec]\nBOOT -l C\n" % (FAST, disk))
    env = dict(os.environ, SDL_VIDEO_DRIVER="dummy", SDL_VIDEODRIVER="dummy")
    out = open(HOME + "/rd.out", "w")
    p = subprocess.Popen([EMULATOR, "-c", "w95.conf", "--mute", "--log", "rd.log", "--debug-server", "127.0.0.1:%d" % PORT], cwd=HOME, env=env, stdout=out, stderr=out, stdin=subprocess.DEVNULL, start_new_session=True, close_fds=True)
    with open(HOME + "/pid", "w") as f:
        f.write(str(p.pid))
    time.sleep(5)
    if state("desktop", exists=True):
        return
    # the first time, Windows finds the hardware in a small screen and asks to
    # start again: Enter
    end = time.time() + 300
    while call("/api/status")["video"]["width"] < 800:
        if time.time() > end:
            shot(HOME + "/failed.png")
            sys.exit("the desktop did not come: %s/failed.png" % HOME)
        time.sleep(40)
        if call("/api/status")["video"]["width"] == 640:
            key("enter")
    time.sleep(60)
    save("desktop")


def state(name, exists=False):
    path = "%s/%s.state" % (HOME, name)
    return os.path.exists(path) if exists else path


def save(name):
    call("/api/state/save", {"path": state(name)}, timeout=600)


def option(args, name, default):
    if name in args:
        i = args.index(name)
        value = args[i + 1]
        del args[i:i + 2]
        return value
    return default


def running():
    return any(p["name"].upper().startswith("UUI95") for p in call("/api/win9x").get("processes") or [])


def launch(program, args):
    """Starts the program from the desktop, with a floppy that has it."""
    with open(program, "rb") as f:
        exe = f.read()
    # from the hard disk, or the pages of the program would come from the floppy
    # while it is measured
    floppy(FLOPPY, {"W95.EXE": exe, "GO.BAT": b"@copy a:\\w95.exe c:\\uui95.exe\r\n@c:\\uui95.exe %1 %2 %3 %4 %5 %6 %7 %8 %9\r\n"})
    call("/api/drive/A", {"path": FLOPPY, "type": "floppy"}, method="PUT")
    speed(FAST)
    time.sleep(0.5)
    key("ctrl+esc")
    time.sleep(1.5)
    key("r")
    time.sleep(1.5)
    call("/api/input/type", {"text": "command /c a:\\go.bat " + " ".join(args) + "\n"})
    end = time.time() + 60
    while not running():
        if time.time() > end:
            shot(HOME + "/failed.png")
            sys.exit("the program did not start: %s/failed.png" % HOME)
        time.sleep(0.05)


def mode(name, width, height, bits):
    call("/api/state/load", {"path": state("desktop")}, timeout=600)
    launch(EXE, ["mode", width, height, bits, "0", "1"])
    time.sleep(10)
    end = time.time() + 180
    while True:
        v = call("/api/status")["video"]
        if (v["width"], v["height"], v["scanout"]["bpp"]) == (int(width), int(height), int(bits)):
            break
        if time.time() > end:
            shot(HOME + "/failed.png")
            sys.exit("the mode did not come: %s/failed.png" % HOME)
        time.sleep(2)
    # the desktop, and what starts with it
    time.sleep(45)
    call("/api/drive/A", method="DELETE")
    save(name)


def window(seen, count=100000):
    """Adds the instructions of a moment to the count of each address."""
    call("/api/trace", {"clear": True, "count": count})
    end = time.time() + 5
    while call("/api/status")["trace"]["active"] and time.time() < end:
        time.sleep(0.01)
    text = call("/api/trace?last_n=%d&limit=%d&format=text" % (count, count), raw=True)
    for line in text.split(b"\n")[1:]:
        at = line[25:40].split(b" ")[0].decode()
        if ":" in at:
            seen[at] = seen.get(at, 0) + 1


def run(args):
    cycles = int(option(args, "--cycles", "25000"))
    base = option(args, "--state", "desktop")
    keep = option(args, "--keep", "")
    picture, _, when = option(args, "--shot", "").partition("@")
    trace = option(args, "--trace", "")
    trace_from = float(option(args, "--trace-from", "5"))
    seen = {}
    limit = float(option(args, "--limit", "300"))
    program = option(args, "--exe", EXE)
    out, args = args[0], args[1:]
    call("/api/state/load", {"path": state(base)}, timeout=600)
    launch(program, args)
    speed(cycles)
    began = emulated()
    shown = not picture
    end = time.time() + limit
    while running():
        if not shown and emulated() - began >= float(when or 5):
            shot(picture)
            shown = True
        if time.time() > end:
            shot(HOME + "/failed.png")
            sys.exit("the program did not end: %s/failed.png" % HOME)
        if trace and emulated() - began >= trace_from:
            window(seen)
        else:
            time.sleep(0.2)
    took = emulated() - began
    if trace:
        with open(trace, "w") as f:
            json.dump({"top": [{"addr": a, "samples": n} for a, n in seen.items()]}, f)
    speed(FAST)
    time.sleep(1.5)
    call("/api/drive/A", method="DELETE")
    files = read_floppy(FLOPPY)
    if "PANIC.TXT" in files:
        sys.exit(files["PANIC.TXT"].decode(errors="replace"))
    if "OUT.TXT" not in files:
        shot(HOME + "/failed.png")
        sys.exit("no report in the floppy; %s" % list(files))
    crt = call("/api/status")["video"]
    with open(out, "w") as f:
        f.write("# %s, %d cycles, state %s, %s, %.0f s\n" % (" ".join(args), cycles, base, crt["crt"], took))
        f.write(files["OUT.TXT"].decode(errors="replace").replace("\r\n", "\n"))
    if keep:
        save(keep)
    print(open(out).read())


def stop():
    with open(HOME + "/pid") as f:
        pid = int(f.read())
    with open("/proc/%d/cmdline" % pid, "rb") as f:
        if EMULATOR.encode() not in f.read():
            sys.exit("process %d is not the emulator" % pid)
    os.kill(pid, signal.SIGTERM)


# one run at a time in a machine: the next one waits
os.makedirs(HOME, exist_ok=True)
lock = open(HOME + "/lock", "w")
what, rest = (sys.argv[1:2] or ["help"])[0], sys.argv[2:]
if what in ("start", "run", "mode", "stop"):
    fcntl.flock(lock, fcntl.LOCK_EX)
if what == "start":
    start()
elif what == "run":
    run(rest)
elif what == "mode":
    mode(*rest)
elif what == "key":
    for k in rest:
        key(k)
        time.sleep(1)
elif what == "shot":
    shot(rest[0])
elif what == "status":
    s = call("/api/status")
    print(s["cycles_per_ms"], s["video"]["crt"], s["video"]["width"], s["video"]["height"], s["video"]["scanout"])
elif what == "stop":
    stop()
else:
    sys.exit(__doc__)
