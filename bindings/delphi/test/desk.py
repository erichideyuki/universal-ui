# SPDX-License-Identifier: MPL-2.0
"""Runs a script of Python on a desktop that nobody sees, as `Desk.cs` does for the tests of Windows Forms.

On the desktop of the user, what they press and the window they go to take the focus and the keys of the forms of the test, which then
lose a click or a letter here and there (seen on 2026-12-28: 5 of 8 runs failed with the user at the machine, and none of 6 like this).
"""
import ctypes
import msvcrt
import os
import subprocess
import sys
from ctypes import wintypes as w


class Startup(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR), ("title", w.LPWSTR), ("place", w.DWORD * 7), ("flags", w.DWORD),
                ("show", w.WORD), ("more", w.WORD), ("reserved2", ctypes.c_void_p), ("input", w.HANDLE), ("output", w.HANDLE), ("error", w.HANDLE)]


class Started(ctypes.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE), ("process_id", w.DWORD), ("thread_id", w.DWORD)]


GENERIC_ALL, STARTF_USESTDHANDLES, CREATE_NO_WINDOW, INFINITE = 0x10000000, 0x100, 0x08000000, 0xFFFFFFFF


def run(script, args):
    """Runs `script` there, with the output of this process, and gives its exit code."""
    user, kernel = ctypes.WinDLL("user32", use_last_error=True), ctypes.WinDLL("kernel32", use_last_error=True)
    user.CreateDesktopW.restype = w.HANDLE
    user.CreateDesktopW.argtypes = [w.LPCWSTR, ctypes.c_void_p, ctypes.c_void_p, w.DWORD, w.DWORD, ctypes.c_void_p]
    user.CloseDesktop.argtypes = [w.HANDLE]
    kernel.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]
    kernel.GetExitCodeProcess.argtypes = [w.HANDLE, ctypes.POINTER(w.DWORD)]
    kernel.CloseHandle.argtypes = [w.HANDLE]
    name = f"uui-delphi-{os.getpid()}"
    desktop = user.CreateDesktopW(name, None, None, 0, GENERIC_ALL, None)
    if not desktop:
        raise ctypes.WinError(ctypes.get_last_error())
    start, started, code = Startup(), Started(), w.DWORD(1)
    start.cb, start.desktop, start.flags = ctypes.sizeof(start), name, STARTF_USESTDHANDLES
    for stream, field in ((sys.stdout, "output"), (sys.stderr, "error")):
        stream.flush()
        handle = msvcrt.get_osfhandle(stream.fileno())
        os.set_handle_inheritable(handle, True)
        setattr(start, field, handle)
    line = ctypes.create_unicode_buffer(subprocess.list2cmdline([sys.executable, "-I", str(script), *args]))
    try:
        if not kernel.CreateProcessW(None, line, None, None, True, CREATE_NO_WINDOW, None, None, ctypes.byref(start), ctypes.byref(started)):
            raise ctypes.WinError(ctypes.get_last_error())
        kernel.WaitForSingleObject(started.process, INFINITE)
        kernel.GetExitCodeProcess(started.process, ctypes.byref(code))
        kernel.CloseHandle(started.thread)
        kernel.CloseHandle(started.process)
    finally:
        user.CloseDesktop(desktop)
    return code.value
