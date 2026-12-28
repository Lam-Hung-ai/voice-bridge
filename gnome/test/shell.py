"""Dùng chung cho các bài thử trên GNOME: gọi D-Bus, đợi, và bàn phím ảo của mutter."""

import os
import time

from gi.repository import Gio, GLib

NAME = "io.github.lam_hung_ai.VoiceBridge.Shell"
PATH = "/io/github/lam_hung_ai/VoiceBridge/Shell"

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


def spin(seconds):
    context = GLib.MainContext.default()
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        context.iteration(False)
        time.sleep(0.01)


def until(what, predicate, seconds=60):
    """Đợi tới khi `predicate` trả thứ khác rỗng, rồi trả thứ đó."""
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        try:
            if found := predicate():
                return found
        except (GLib.Error, ValueError):
            pass
        spin(0.2)
    check(what, False, f"(đợi quá {seconds} giây)")
    raise SystemExit(1)


def read(path):
    try:
        with open(path) as file:
            return file.read()
    except FileNotFoundError:
        return ""


def close_overview():
    """GNOME khởi động vào màn hình Tổng quan, ở đó chưa cửa sổ nào nhận phím. Phải đợi khởi động xong mới được đóng nó: đóng giữa
    chừng thì hiệu ứng mở màn không bao giờ kết thúc, và GNOME Shell chặn mọi phím tắt mãi."""
    log = os.path.join(os.environ["WORK"], "shell.log")
    until("GNOME Shell khởi động xong", lambda: "GNOME Shell started at" in read(log), 120)
    call("Set", "(ssv)", "org.gnome.Shell", "OverviewActive", GLib.Variant("b", False), name="org.gnome.Shell",
         path="/org/gnome/Shell", interface="org.freedesktop.DBus.Properties")
    spin(1.0)


def windows():
    return call("Windows")


def focus(window):
    """Người thật thì bấm vào cửa sổ; GNOME không tự trao focus cho cửa sổ do tiến trình khác mở. Cửa sổ có trong danh sách trước
    khi hiện xong, nên bấm tới khi nó thật sự nhận phím."""

    def focused():
        call("Show", "(s)", window)
        spin(0.5)
        return call("FocusedWindow") == window

    until("cửa sổ thử nhận phím", focused, 20)
    spin(0.5)


class Keyboard:
    """Phím thật vào màn hình làm việc, qua bàn phím ảo của chính mutter."""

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
