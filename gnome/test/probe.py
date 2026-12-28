"""Thử từng khả năng của tiện ích trên GNOME thật: phím (cả nhấn lẫn nhả), cửa sổ đang dùng, dán chữ, giấu cửa sổ.

Phím thật được bơm vào màn hình làm việc qua `org.gnome.Mutter.RemoteDesktop`, như một bàn phím ảo của chính mutter.
"""

import os
import subprocess
import sys
import time

from gi.repository import Gio, GLib

NAME = "io.github.lam_hung_ai.VoiceBridge.Shell"
PATH = "/io/github/lam_hung_ai/VoiceBridge/Shell"
KEY_F9, KEY_ESC = 67, 1  # mã phím evdev
F9_SYM = 0xFFC6

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
failures = []


def check(what, ok, detail=""):
    print(f"  {'ĐẠT ' if ok else 'HỎNG'} {what} {detail}", flush=True)
    if not ok:
        failures.append(what)


def call(method, signature=None, *args, name=NAME, path=PATH, interface=NAME):
    body = GLib.Variant(signature, args) if signature else None
    reply = bus.call_sync(name, path, interface, method, body, None, Gio.DBusCallFlags.NONE, 5000, None)
    values = reply.unpack()
    return values[0] if len(values) == 1 else values


def read(path):
    try:
        with open(path) as file:
            return file.read()
    except FileNotFoundError:
        return ""


def spin(seconds):
    context = GLib.MainContext.default()
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        context.iteration(False)
        time.sleep(0.01)


def until(what, predicate, seconds=60):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        try:
            if predicate():
                return True
        except GLib.Error:
            pass
        spin(0.2)
    check(what, False, f"(đợi quá {seconds} giây)")
    return False


class Keyboard:
    def __init__(self):
        remote = "org.gnome.Mutter.RemoteDesktop"
        self.session = call("CreateSession", name=remote, path="/org/gnome/Mutter/RemoteDesktop", interface=remote)
        self._call("Start")
        spin(0.5)

    def _call(self, method, signature=None, *args):
        remote = "org.gnome.Mutter.RemoteDesktop"
        body = GLib.Variant(signature, args) if signature else None
        bus.call_sync(remote, self.session, remote + ".Session", method, body, None, Gio.DBusCallFlags.NONE, 5000, None)

    def key(self, code, down):
        self._call("NotifyKeyboardKeycode", "(ub)", code, down)

    def tap(self, code):
        self.key(code, True)
        spin(0.05)
        self.key(code, False)


signals = []


def heard(_bus, _sender, _path, _interface, signal, parameters):
    signals.append((signal, parameters.unpack(), time.monotonic()))


def main():
    version = subprocess.run(["gnome-shell", "--version"], capture_output=True, text=True).stdout.strip()
    print(version)
    if not until("tiện ích lên D-Bus", lambda: call("Locked") is False):
        return
    check("tiện ích lên D-Bus", True)
    # GNOME khởi động vào màn hình Tổng quan; ở đó chưa cửa sổ nào nhận phím.
    call("Set", "(ssv)", "org.gnome.Shell", "OverviewActive", GLib.Variant("b", False), name="org.gnome.Shell",
         path="/org/gnome/Shell", interface="org.freedesktop.DBus.Properties")
    bus.signal_subscribe(None, NAME, None, PATH, None, Gio.DBusSignalFlags.NONE, heard)

    # Cửa sổ thử: một ô nhập GTK, ghi nội dung ra tệp mỗi khi đổi.
    typed = os.path.join(os.environ["WORK"], "typed")
    target = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(__file__), "target.py"), typed])
    until("cửa sổ thử hiện ra", lambda: any("vb-target" in w[1] or "vb-target" in w[2] for w in call("Windows")), 30)
    spin(1.5)
    # Người thật thì bấm vào cửa sổ; GNOME không tự trao focus cho cửa sổ do tiến trình khác mở.
    call("Show", "(s)", next(w[0] for w in call("Windows") if "vb-target" in w[1] or "vb-target" in w[2]))
    spin(0.8)
    keyboard = Keyboard()

    check("giành được F9", call("GrabTalkKey", "(sau)", "F9", [F9_SYM]) is True)
    signals.clear()
    keyboard.key(KEY_F9, True)
    spin(1.2)  # giữ lâu hơn thời gian lặp phím
    held = [s for s in signals if s[0] == "Talk"]
    check("nhấn giữ F9: đúng một tin nhấn, chưa có tin nhả", [s[1][0] for s in held] == [True], str([s[1][0] for s in held]))
    keyboard.key(KEY_F9, False)
    spin(0.5)
    talk = [s[1][0] for s in signals if s[0] == "Talk"]
    check("nhả F9: có tin nhả", talk == [True, False], str(talk))
    signals.clear()
    keyboard.tap(KEY_F9)
    spin(0.3)
    keyboard.tap(KEY_F9)
    spin(0.5)
    talk = [s[1][0] for s in signals if s[0] == "Talk"]
    check("chạm hai lần: hai cặp nhấn nhả", talk == [True, False, True, False], str(talk))

    call("HoldCancel", "(b)", True)
    signals.clear()
    keyboard.tap(KEY_ESC)
    spin(0.4)
    check("Esc khi đang giữ phím hủy", [s[0] for s in signals] == ["Cancel"], str([s[0] for s in signals]))
    signals.clear()
    keyboard.key(KEY_F9, True)
    spin(0.4)
    keyboard.tap(KEY_ESC)
    spin(0.4)
    keyboard.key(KEY_F9, False)
    spin(0.5)
    names = [s[0] if s[0] == "Cancel" else s[1][0] for s in signals]
    check("Esc giữa lúc đang giữ F9", names == [True, "Cancel", False], str(names))
    call("HoldCancel", "(b)", False)

    def focused_is_target():
        focused = call("FocusedWindow")
        return any(w[0] == focused and ("vb-target" in w[1] or "vb-target" in w[2]) for w in call("Windows"))

    check("cửa sổ đang dùng là ô nhập", focused_is_target())

    # Dán: clipboard cũ phải quay lại.
    call("Copy", "(s)", "chữ có sẵn của người dùng")
    keyboard.key(KEY_F9, True)
    spin(0.3)
    keyboard.key(KEY_F9, False)
    spin(0.3)
    check("sau khi giữ phím nói, focus về lại ô nhập", focused_is_target())
    pasted = call("Paste", "(s)", "xin chào Ubuntu")
    spin(1.0)
    got = read(typed)
    check("dán chữ vào ô nhập", pasted and got == "xin chào Ubuntu", repr(got))
    spin(2.0)
    keyboard.key(29, True)  # Ctrl+A rồi Ctrl+V để xem clipboard đang giữ gì
    keyboard.tap(30)
    keyboard.tap(47)
    keyboard.key(29, False)
    spin(0.8)
    got = read(typed)
    check("clipboard cũ quay lại sau khi dán", got == "chữ có sẵn của người dùng", repr(got))

    call("Notify", "(ssu)", "● Đang nghe", "", 0)
    call("Dismiss")

    mine = next(w[0] for w in call("Windows") if "vb-target" in w[1] or "vb-target" in w[2])
    check("giấu cửa sổ", call("Hide", "(sb)", mine, False) is True)
    spin(0.8)
    check("cửa sổ đã giấu không còn được focus", call("FocusedWindow") != mine)
    check("hiện lại cửa sổ", call("Show", "(s)", mine) is True)
    spin(0.8)
    check("hiện lại thì được focus", call("FocusedWindow") == mine)
    check("đóng cửa sổ", call("Close", "(s)", mine) is True)
    until("cửa sổ đã đóng", lambda: all(w[0] != mine for w in call("Windows")), 10)
    check("mã cửa sổ cũ bị từ chối", call("Hide", "(sb)", mine, False) is False)

    call("ReleaseKeys")
    signals.clear()
    keyboard.tap(KEY_F9)
    spin(0.4)
    check("trả phím rồi thì F9 không còn báo", signals == [], str(signals))
    target.kill()


main()
sys.exit(1 if failures else 0)
