# 01/01/2027 - exercise the release executable only on a private Windows desktop in session zero
# Usage: from a Windows session 0 test shell, run python -IB tests/verify_release.py
import ctypes as c
import os
import pathlib
import sys
import tempfile
import time
import uuid
from ctypes import wintypes as w

if not __debug__ or not sys.flags.isolated:
    raise SystemExit("Use python -IB without optimization.")
k = c.WinDLL("kernel32", use_last_error=True)
u = c.WinDLL("user32", use_last_error=True)
session = w.DWORD()
assert k.ProcessIdToSessionId(os.getpid(), c.byref(session)) and session.value == 0
for f in [k.OpenEventW, u.GetThreadDesktop, u.CreateDesktopW]:
    f.restype = w.HANDLE
assert (
    not k.OpenEventW(0x100000, False, r"Local\Quitter.Qt.Nicolas.v2")
    and c.get_last_error() == 2
)


class SI(c.Structure):
    _fields_ = [
        ("cb", w.DWORD),
        ("res", w.LPWSTR),
        ("desktop", w.LPWSTR),
        ("rest", c.c_byte * 128),
    ]


class PI(c.Structure):
    _fields_ = [
        ("proc", w.HANDLE),
        ("thread", w.HANDLE),
        ("pid", w.DWORD),
        ("tid", w.DWORD),
    ]


name = "TestQuitter_" + uuid.uuid4().hex
desk = w.HANDLE(u.CreateDesktopW(name, None, None, 0, 0xF01FF, None))
assert desk.value
old = w.HANDLE(u.GetThreadDesktop(k.GetCurrentThreadId()))
assert old.value and old.value != desk.value and u.SetThreadDesktop(desk)
root = pathlib.Path(__file__).resolve().parents[1]
exe = (root / "target/release/Quitter.exe").resolve(strict=True)


def start(opt=""):
    si = SI()
    si.cb = 104
    si.desktop = name
    pi = PI()
    cmd = c.create_unicode_buffer(f'"{exe}" {opt}')
    assert k.CreateProcessW(
        str(exe),
        cmd,
        None,
        None,
        False,
        0x08000000,
        None,
        None,
        c.byref(si),
        c.byref(pi),
    )
    k.CloseHandle(w.HANDLE(pi.thread))
    return pi


def clean(pi):
    handle = w.HANDLE(pi.proc)
    if k.WaitForSingleObject(handle, 2000) != 0:
        assert k.TerminateProcess(handle, 1)
        k.WaitForSingleObject(handle, 5000)
    k.CloseHandle(handle)


def windows(pi):
    found = []

    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def cb(h, lp):
        pid = w.DWORD()
        u.GetWindowThreadProcessId(w.HWND(h), c.byref(pid))
        if pid.value == pi.pid:
            cls = c.create_unicode_buffer(256)
            u.GetClassNameW(w.HWND(h), cls, 256)
            if cls.value == "Quitter.Native.Panel.v3":
                found.append(h)
        return 1

    u.EnumDesktopWindows(desk, cb, 0)
    return found


def wait(check, info):
    until = time.monotonic() + 15
    while not check():
        assert time.monotonic() < until, info
        time.sleep(0.08)


def send(hwnd, msg, wp=0):
    assert u.PostMessageW(w.HWND(hwnd), msg, wp, 0)


with tempfile.TemporaryDirectory(dir=exe.parent) as tmp:
    os.environ["LOCALAPPDATA"] = str(pathlib.Path(tmp).resolve())
    rules = pathlib.Path(tmp) / "QuitterLocal/Quitter/regles.json"
    rules.parent.mkdir(parents=True)
    original = b'{"regles":[],"auto":false,"exclusions":[]}'
    rules.write_bytes(original)
    pi = start()
    try:
        wait(lambda: len(windows(pi)) == 1, "main")
        h = windows(pi)[0]
        other = start("--background")
        try:
            assert k.WaitForSingleObject(w.HANDLE(other.proc), 10000) == 0
            rc = w.DWORD()
            assert (
                k.GetExitCodeProcess(w.HANDLE(other.proc), c.byref(rc))
                and rc.value == 0
            )
        finally:
            clean(other)
        print("Single instance: ok")
        for action in (3, 0, 3):
            send(h, 0x8000 + 15, action)
            wait(lambda: len(windows(pi)) == 2, "child")
            child = next(win for win in windows(pi) if win != h)
            time.sleep(0.4)
            send(child, 0x10)
            wait(lambda: windows(pi) == [h], "cancel")
            print("Child", action, "opened and cancelled")
        send(h, 0x10)
        assert k.WaitForSingleObject(w.HANDLE(pi.proc), 9000) == 0
        rc = w.DWORD()
        assert k.GetExitCodeProcess(w.HANDLE(pi.proc), c.byref(rc)) and rc.value == 0, (
            rc.value
        )
        assert rules.read_bytes() == original
        print("Exit ok, isolated profile intact")
    finally:
        clean(pi)
assert u.SetThreadDesktop(old)
assert u.CloseDesktop(desk)
