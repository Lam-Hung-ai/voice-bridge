"""Cả đường ống trên Ubuntu GNOME, với đúng gói đã cài: phím thật bơm vào mutter, micro ảo, trang giả `test/www/d.html` trong cửa sổ
chat ẩn, chữ dán vào một ô nhập đang dùng. Chạy bằng `gnome/test/run.sh --installed gnome/test/e2e.py` sau khi cài gói `.deb`;
thêm `app` thì engine chạy trong chính ứng dụng `voice-bridge`, không phải `vbctl serve`.

Cần: `CHROME` (Chrome for Testing), `ffmpeg`, `paplay`, và máy chủ âm thanh của bản Ubuntu đó (PulseAudio hay PipeWire).
"""

import json
import math
import os
import shutil
import struct
import subprocess
import sys
import threading
import time
import wave
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from gi.repository import Gio, GLib

sys.path.insert(0, os.path.dirname(__file__))
from shell import Keyboard, call, check, failures, focus, read, spin, until, windows  # noqa: E402

SPOKEN = "one two three"
WORDS, RATE = 8, 48_000
WORK = os.environ["WORK"]
REPOSITORY = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
KEY_F9, KEY_ESC = 67, 1
APP = "app" in sys.argv[1:]
processes = []


def start(args, log, env=None):
    out = open(os.path.join(WORK, log), "ab")
    process = subprocess.Popen(args, stdout=out, stderr=out, stdin=subprocess.DEVNULL, env=env)
    processes.append(process)
    return process


def process_alive():
    return run("pgrep", "-x", "voice-bridge")[0] == 0


def run(*args, env=None):
    done = subprocess.run(args, capture_output=True, text=True, env=env, timeout=60)
    return done.returncode, done.stdout.strip(), done.stderr.strip()


def write_tone(path):
    """Tám "từ" 250 ms, cách nhau 100 ms, từ thứ n cao 300 + 70n Hz."""
    word, gap = RATE // 4, RATE // 10
    frames = bytearray()
    for n in range((word + gap) * WORDS):
        pitch = 300 + (n // (word + gap)) * 70
        loud = 12_000 if n % (word + gap) < word else 0
        frames += struct.pack("<h", int(math.sin(n / RATE * pitch * math.tau) * loud))
    with wave.open(path, "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(RATE)
        out.writeframes(bytes(frames))


def words_in(audio):
    """Nghe lại tiếng trang gửi: mỗi đoạn có tiếng là một từ, biết từ nào nhờ cao độ."""
    pcm = subprocess.run(["ffmpeg", "-v", "error", "-i", "pipe:0", "-f", "s16le", "-ac", "1", "-ar", str(RATE), "pipe:1"],
                         input=audio, capture_output=True).stdout
    samples = struct.unpack(f"<{len(pcm) // 2}h", pcm[: len(pcm) // 2 * 2])
    words, sound = [], []
    for at in range(0, len(samples) + 480, 480):
        frame = samples[at : at + 480]
        if frame and max(map(abs, frame)) > 1000:
            sound.extend(frame)
        elif sound:
            middle = sound[len(sound) // 4 : len(sound) * 3 // 4]
            crossings = sum((a < 0) != (b < 0) for a, b in zip(middle, middle[1:]))
            word = max(crossings * (RATE // 2) // len(middle) - 265, 0) // 70
            if len(sound) > RATE // 10 and (not words or words[-1] != word):
                words.append(word)
            sound = []
    return words


heard = []


class Page(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        with open(os.path.join(REPOSITORY, "test/www/d.html"), "rb") as file:
            self.answer(file.read())

    def do_POST(self):
        audio = self.rfile.read(int(self.headers.get("content-length", 0)))
        words = words_in(audio)
        heard.append(words)
        print(f"    trang gửi {len(audio)} byte, nghe ra các từ {words}", flush=True)
        self.answer(SPOKEN.encode() if words == list(range(WORDS)) else b"")

    def answer(self, body):
        self.send_response(200)
        self.send_header("content-type", "text/html; charset=utf-8")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def start_audio():
    """Máy chủ âm thanh của bản Ubuntu này, và một micro ảo nghe từ một loa ảo."""
    if shutil.which("pipewire-pulse"):
        start(["wireplumber"], "wireplumber.log")
        start(["pipewire-pulse"], "pipewire-pulse.log")
    else:
        run("pulseaudio", "--start", "--exit-idle-time=-1")
    until("máy chủ âm thanh", lambda: run("pactl", "info")[0] == 0, 30)
    run("pactl", "load-module", "module-null-sink", "sink_name=fake")
    run("pactl", "load-module", "module-remap-source", "source_name=mic", "master=fake.monitor")
    run("pactl", "set-default-source", "mic")
    print("  máy chủ âm thanh:", [l for l in run("env", "LC_ALL=C", "pactl", "info")[1].splitlines() if "Server Name" in l])


def main():
    print(subprocess.run(["gnome-shell", "--version"], capture_output=True, text=True).stdout.strip(), flush=True)
    until("gnome-shell lên", lambda: call("Get", "(ss)", "org.gnome.Shell", "ShellVersion", name="org.gnome.Shell",
                                          path="/org/gnome/Shell", interface="org.freedesktop.DBus.Properties"))
    start_audio()
    server = ThreadingHTTPServer(("127.0.0.1", 0), Page)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    port = server.server_address[1]
    tone = os.path.join(WORK, "tone.wav")
    write_tone(tone)

    # Đúng tiện ích trong gói, chỉ thêm quyền chạy trên trang giả.
    extension = os.path.join(WORK, "browser-extension")
    shutil.copytree("/usr/share/voice-bridge/extension", extension)
    manifest = json.loads(read(os.path.join(extension, "manifest.json")))
    manifest["host_permissions"].append("http://*.localhost/*")
    for script in manifest["content_scripts"]:
        script["matches"].append("http://*.localhost/*")
    with open(os.path.join(extension, "manifest.json"), "w") as file:
        json.dump(manifest, file)

    browser = " ".join([os.environ["CHROME"], f"--user-data-dir={WORK}/profile", f"--load-extension={extension}",
                        "--no-first-run", "--no-default-browser-check", "--no-sandbox", "--password-store=basic",
                        "--ozone-platform=wayland", "--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream",
                        "--autoplay-policy=no-user-gesture-required"])
    env = dict(os.environ, WEBSTT_BROWSER=browser, VOICE_BRIDGE_TALK_KEY="F9", VOICE_BRIDGE_SITES="")
    status = lambda: json.loads(run("vbctl", "status", env=env)[1] or "{}")

    # Trình duyệt chạy sẵn, như của người dùng; extension nối tới engine rồi mới mở trang.
    start(browser.split() + ["about:blank"], "chrome.log")
    if APP:
        # Như người đã qua màn hình đầu: đã đồng ý, không chọn trang thật nào.
        settings = os.path.join(WORK, "settings.json")
        with open(settings, "w") as file:
            json.dump({"agreedTo": 1, "sources": [], "talkKey": "F9", "checkForUpdates": False}, file)
        env.update(VOICE_BRIDGE_SETTINGS=settings, VOICE_BRIDGE_LOGS=os.path.join(WORK, "logs"), VOICE_BRIDGE_UPDATES="")
        start(["voice-bridge", "--hidden"], "engine.log", env=env)
    else:
        start(["vbctl", "serve"], "engine.log", env=env)
    # Tiện ích GNOME cài theo gói nhưng chưa bật: engine phải tự bật.
    until("engine tự bật tiện ích GNOME", lambda: call("Locked") is False, 60)
    check("engine tự bật tiện ích GNOME", True)
    call("Set", "(ssv)", "org.gnome.Shell", "OverviewActive", GLib.Variant("b", False), name="org.gnome.Shell",
         path="/org/gnome/Shell", interface="org.freedesktop.DBus.Properties")
    until("extension trình duyệt nối tới engine", lambda: status().get("extensionConnected"), 60)

    url = f"http://ok.localhost:{port}/d.html?rec=mr&final=200"
    code, out, err = run("vbctl", "open", url, env=env)
    check("mở trang chat trong cửa sổ ẩn", code == 0, err)
    until("trang chat sẵn sàng", lambda: status().get("tab", {}).get("ok.localhost", {}).get("ready"), 60)
    chat = [w for w in windows() if "ok.localhost" in w[1] or "chrome" in w[1].lower() and "localhost" in w[2]]
    check("cửa sổ chat không giành focus", all(call("FocusedWindow") != w[0] for w in chat), str(chat))

    typed = os.path.join(WORK, "typed")
    start([sys.executable, os.path.join(os.path.dirname(__file__), "target.py"), typed], "target.log")
    target = until("ô nhập hiện ra", lambda: [w for w in windows() if "vb-target" in w[1] or "vb-target" in w[2]], 30)
    focus(target[0][0])
    keyboard = Keyboard()

    def speak():
        spin(0.6)
        start(["paplay", "--device=fake", tone], "paplay.log").wait()
        spin(0.4)

    print("  lượt 1: giữ F9 rồi nhả")
    keyboard.key(KEY_F9, True)
    speak()
    released = time.monotonic()
    keyboard.key(KEY_F9, False)
    try:
        until("chữ vào ô nhập", lambda: SPOKEN in read(typed), 30)
    except SystemExit:
        focused = call("FocusedWindow")
        print("    cửa sổ đang giữ phím:", [w[:3] for w in windows() if w[0] == focused] or repr(focused), "| ô nhập:", target[0][:2])
        print("    ô nhập đang có:", repr(read(typed)), "| thống kê:", run("vbctl", "stats", env=env)[1][-200:])
        raise
    check("giữ F9, nói, nhả: chữ hiện ở ô đang gõ", read(typed).strip() == SPOKEN,
          f"{read(typed)!r} sau {time.monotonic() - released:.1f}s")

    print("  lượt 2: chạm hai lần, nói rảnh tay, chạm một lần")
    spin(1.0)
    keyboard.tap(KEY_F9)
    spin(0.15)
    keyboard.tap(KEY_F9)
    speak()
    keyboard.tap(KEY_F9)
    until("chữ lượt hai vào ô nhập", lambda: read(typed).count(SPOKEN) == 2, 30)
    check("nói rảnh tay: thêm đúng một câu", read(typed).count(SPOKEN) == 2, repr(read(typed)))

    print("  lượt 3: đang nói thì Esc")
    spin(1.0)
    before = read(typed)
    keyboard.key(KEY_F9, True)
    speak()
    keyboard.tap(KEY_ESC)
    spin(0.3)
    keyboard.key(KEY_F9, False)
    spin(6.0)
    check("Esc: không dán gì", read(typed) == before, repr(read(typed)))
    check("ô nhập vẫn đang được dùng", call("FocusedWindow") == target[0][0])
    if APP:
        # GNOME không có lớp nổi: khung báo do tiện ích vẽ, ứng dụng không được mở cửa sổ nào của mình chen vào.
        mine = [w[1:3] for w in windows() if "voice" in w[1].lower()]
        check("ứng dụng không mở cửa sổ khung nổi", not mine and process_alive(), str(mine))

    code, out, err = run("vbctl", "close", url, env=env)
    check("đóng cửa sổ chat", code == 0 and not [w for w in windows() if w[0] in [c[0] for c in chat]], err)
    print("  số đo:", run("vbctl", "stats", env=env)[1].replace("\n", " | ")[:400])


try:
    main()
finally:
    for process in reversed(processes):
        process.kill()
    if failures:
        for log in ["engine.log", "chrome.log", "wireplumber.log", "pipewire-pulse.log"]:
            text = read(os.path.join(WORK, log))
            if text:
                print(f"--- {log}\n" + "\n".join(text.splitlines()[-25:]))
sys.exit(1 if failures else 0)
