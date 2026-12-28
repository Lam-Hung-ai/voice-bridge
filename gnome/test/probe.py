"""Thử từng khả năng của tiện ích trên GNOME thật: phím (cả nhấn lẫn nhả), cửa sổ đang dùng, dán chữ, giấu cửa sổ.

Phím thật được bơm vào màn hình làm việc qua `org.gnome.Mutter.RemoteDesktop`, như một bàn phím ảo của chính mutter.
"""

import os
import subprocess
import sys
import time

from gi.repository import Gio

sys.path.insert(0, os.path.dirname(__file__))
from shell import NAME, PATH, Keyboard, bus, call, check, close_overview, failures, focus, read, spin, until  # noqa: E402

KEY_F9, KEY_ESC = 67, 1  # mã phím evdev
F9_SYM = 0xFFC6

signals = []


def heard(_bus, _sender, _path, _interface, signal, parameters):
    signals.append((signal, parameters.unpack(), time.monotonic()))


def main():
    version = subprocess.run(["gnome-shell", "--version"], capture_output=True, text=True).stdout.strip()
    print(version)
    until("tiện ích lên D-Bus", lambda: call("Locked") is False)
    check("tiện ích lên D-Bus", True)
    bus.signal_subscribe(None, NAME, None, PATH, None, Gio.DBusSignalFlags.NONE, heard)
    # Ứng dụng tự mở cùng máy thì giành phím ngay lúc đăng nhập, khi GNOME Shell còn đang khởi động.
    check("giành F9 ngay lúc đăng nhập", call("GrabTalkKey", "(sau)", "F9", [F9_SYM]) is True)
    close_overview()
    keyboard = Keyboard()
    keyboard.tap(KEY_F9)
    spin(0.5)
    check("phím giành từ lúc đăng nhập vẫn tới", [s[1][0] for s in signals if s[0] == "Talk"] == [True, False],
          str([s[1][0] for s in signals if s[0] == "Talk"]))
    call("ReleaseKeys")

    # Cửa sổ thử: một ô nhập GTK, ghi nội dung ra tệp mỗi khi đổi.
    typed = os.path.join(os.environ["WORK"], "typed")
    target = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(__file__), "target.py"), typed])
    until("cửa sổ thử hiện ra", lambda: any("vb-target" in w[1] or "vb-target" in w[2] for w in call("Windows")), 30)
    spin(1.5)
    focus(next(w[0] for w in call("Windows") if "vb-target" in w[1] or "vb-target" in w[2]))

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
