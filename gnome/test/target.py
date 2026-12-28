"""Cửa sổ thử: một ô nhập nhiều dòng, ghi nội dung ra tệp mỗi khi đổi. `target.py <tệp>`"""

import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk  # noqa: E402

out = sys.argv[1]
GLib.set_prgname("vb-target")


def changed(buffer):
    with open(out, "w") as file:
        file.write(buffer.get_text(buffer.get_start_iter(), buffer.get_end_iter(), False))


def activate(app):
    view = Gtk.TextView()
    view.get_buffer().connect("changed", changed)
    window = Gtk.ApplicationWindow(application=app, title="vb-target", default_width=600, default_height=400)
    window.set_child(view)
    window.present()
    view.grab_focus()


app = Gtk.Application(application_id="io.github.lam_hung_ai.vb-target")
app.connect("activate", activate)
app.run([])
