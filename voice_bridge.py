#!/usr/bin/python3 -IS
"""voice-bridge: nói -> web chat -> chữ.

  voice_bridge.py serve                   chạy server: micro ảo, nối với tiện ích (Ctrl+C để tắt)
  voice_bridge.py open <site>...          mở trang trong Chrome (cửa sổ riêng, workspace ẩn); trang đã mở thì bỏ qua
  voice_bridge.py close [site...]         đóng các cửa sổ đó
  voice_bridge.py press | release         giữ phím để nói, nhả phím thì chèn chữ vào con trỏ (dành cho phím tắt)
  voice_bridge.py toggle                  như trên, nhấn một lần để bắt đầu, lần nữa để chèn
  voice_bridge.py status
  voice_bridge.py start [site]            bắt đầu nghe micro
  voice_bridge.py stop                    dừng, in chữ ra stdout, số đo ra stderr
  voice_bridge.py cancel                  bỏ lượt đang nói
  voice_bridge.py retry [site]            phát lại lượt vừa nói (khi trang lỗi, hoặc để thử trang khác)
  voice_bridge.py last                    in lại kết quả gần nhất
  voice_bridge.py stats                   độ trễ các lượt đã nói, theo trang
  voice_bridge.py file <audio> [site]     phát file thay cho micro
  voice_bridge.py learn <site> [audio]    dạy công thức: bạn tự bấm nút mic trên trang
  voice_bridge.py trace <audio> <site>    như file, và ghi diễn biến ô nhập, nút, micro vào nhật ký của serve
  voice_bridge.py inspect <site>          xem trang có nút gì quanh ô nhập
  voice_bridge.py forget <site>           quên công thức đã lưu

site: chatgpt | gemini | claude | grok. Không ghi site: theo thứ tự Claude, Grok, ChatGPT, Gemini; lỗi thì tự chuyển trang khác.
Biến môi trường: VOICE_BRIDGE_PROFILE (mặc định "Default"), VOICE_BRIDGE_BROWSER, VOICE_BRIDGE_VISIBLE=1 để không ẩn cửa sổ.
"""
# Chỉ nạp thư viện khi cần: lệnh này chạy mỗi lần nhấn phím.
import json, os, socket, sys

HERE = os.path.dirname(os.path.realpath(__file__))
SOCK = os.environ.get("VOICE_BRIDGE_SOCK") or os.path.join(os.environ.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}", "voice-bridge.sock")
URLS = {"chatgpt": "https://chatgpt.com/", "gemini": "https://gemini.google.com/app", "claude": "https://claude.ai/new", "grok": "https://grok.com/"}

def call(**c):
    if os.environ.get("VOICE_BRIDGE_INPUT"): c["input"] = os.environ["VOICE_BRIDGE_INPUT"]  # "page" hoặc "pipewire", xem docs/02, mục 2
    s = socket.socket(socket.AF_UNIX); s.connect(SOCK); s.sendall(json.dumps(c).encode() + b"\n")
    return json.loads(s.makefile().readline() or '{"type":"error","error":"daemon đã tắt giữa chừng"}')

def run(*a, **k):
    import subprocess
    return subprocess.run(a, capture_output=True, text=True, **k).stdout.strip()
def hypr(what, *a): return json.loads(run("hyprctl", what, "-j", *a) or "[]")
def do(lua): return run("hyprctl", "dispatch", lua)
def active(): return (hypr("activewindow") or {}).get("address")

# ---------- cửa sổ ----------
# Gemini chỉ mở micro khi cửa sổ thật sự được vẽ, nên phải nằm trên một màn hình ảo. Các trang khác nằm ở workspace ẩn là đủ.
NEED_FRAMES, OUTPUT = {"gemini.google.com"}, "VOICE-BRIDGE"
def windows():
    try: return json.load(open(SOCK + ".windows"))
    except (OSError, ValueError): return {}
def save(w):
    with open(SOCK + ".windows", "w") as f: json.dump(w, f)

def hide(host, addr, focus):
    import time
    ws = "special:voice-bridge"
    if host in NEED_FRAMES:
        find = lambda: next((m["activeWorkspace"]["name"] for m in hypr("monitors") if m["name"] == OUTPUT), None)
        if not find():
            # Nhịp vẽ thấp, đặt xa mọi màn hình thật để con trỏ không đi lạc sang.
            run("hyprctl", "eval", f'hl.monitor({{ output = "{OUTPUT}", mode = "1280x800@15", position = "-20000x-20000", scale = 1 }})')
            run("hyprctl", "output", "create", "headless", OUTPUT)
            for _ in range(40):
                if find(): break
                time.sleep(0.05)
        ws = find() or ws
    do(f'hl.dsp.window.move({{ workspace = "{ws}", follow = false, window = "address:{addr}" }})')
    if focus: do(f'hl.dsp.focus({{ window = "address:{focus}" }})')

def url_of(site):
    """Chỉ mở bốn trang đã biết, và trang mô phỏng trên chính máy này khi thử."""
    if site in URLS: return URLS[site]
    import re
    if re.fullmatch(r"http://[a-z0-9-]+\.localhost:[0-9]+/[\w.?=&-]*", site, re.ASCII): return site
    sys.exit(f"không biết trang {site}")

def open_sites(sites):
    import subprocess, time
    on_hypr = bool(os.environ.get("HYPRLAND_INSTANCE_SIGNATURE")); hidden = not os.environ.get("VOICE_BRIDGE_VISIBLE")
    try: up = call(op="status")["tab"]
    except OSError: sys.exit("daemon chưa chạy: voice_bridge.py serve")
    known, hosts = windows(), []
    for s in sites:
        url = url_of(s)
        host = url.split("/")[2].split(":")[0]; hosts.append((s, host))
        if host in up:
            print(f"{s}: đã mở sẵn")
            if on_hypr and hidden and host in NEED_FRAMES and known.get(host): hide(host, known[host], active())
            continue
        if on_hypr: focus = active(); before = {c["address"] for c in hypr("clients")}
        # Cửa sổ kiểu ứng dụng: Chrome không tính nó là cửa sổ duyệt web, nên người dùng tắt rồi mở lại Chrome vẫn được khôi phục tab cũ.
        subprocess.Popen([*os.environ.get("VOICE_BRIDGE_BROWSER", "google-chrome-stable").split(), f"--profile-directory={os.environ.get('VOICE_BRIDGE_PROFILE', 'Default')}",
                          f"--app={url}#voice-bridge"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        if not on_hypr: continue
        for _ in range(600):  # Chrome chưa chạy sẵn thì lần đầu mất vài giây
            new = next((c["address"] for c in hypr("clients") if c["address"] not in before and "chrom" in c["class"].lower()), None)
            if new: break
            time.sleep(0.025)
        if not new: print(f"{s}: không thấy cửa sổ mới", file=sys.stderr); continue
        known[host] = new; save(known)
        if hidden: hide(host, new, focus)
    end = time.time() + 20  # báo ngay trang nào chưa dùng được, đừng để tới lúc nói mới biết
    ok = lambda h: (call(op="status")["tab"].get(h) or {}).get("start")
    while time.time() < end and not all(ok(h) for _, h in hosts): time.sleep(0.3)
    for s, h in hosts: print(f"{s}: " + ("sẵn sàng" if ok(h) else "CHƯA dùng được (chưa đăng nhập, có hộp thoại che, hoặc trang không có nút đọc chính tả)"))

def close_sites(sites):
    known = windows()
    for h in [URLS[s].split("/")[2] if s in URLS else s for s in sites] or list(known):
        if h in known: do(f'hl.dsp.window.close({{ window = "address:{known.pop(h)}" }})'); print(f"đã đóng {h}")
    save(known)
    if not NEED_FRAMES & set(known): run("hyprctl", "output", "remove", OUTPUT)

# ---------- phím tắt và chèn chữ ----------
NID = SOCK + ".nid"
def notify(title, body="", ms=0, urgent=False):
    """Một thông báo duy nhất, cập nhật tại chỗ. ms=0: giữ tới khi được thay."""
    try: old = open(NID).read().strip()
    except OSError: old = ""
    new = run("notify-send", "-a", "voice-bridge", "-p", "-t", str(ms), *(["-u", "critical"] if urgent else []), *(["-r", old] if old else []), title, body)
    with open(NID, "w") as f: f.write(new)
def unnotify():
    try: run("gdbus", "call", "--session", "--dest", "org.freedesktop.Notifications", "--object-path", "/org/freedesktop/Notifications",
             "--method", "org.freedesktop.Notifications.CloseNotification", open(NID).read().strip()); os.unlink(NID)
    except OSError: pass

def insert(text, target):
    """Dán qua clipboard rồi trả lại clipboard cũ. Người dùng đã sang cửa sổ khác thì không dán bừa."""
    import subprocess, time
    if active() != target:
        subprocess.run(["wl-copy", "--type", "text/plain;charset=utf-8"], input=text.encode()); return False
    types = run("wl-paste", "--list-types", timeout=2).splitlines()
    keep = next((t for t in ("text/uri-list", "image/png", "text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "image/jpeg") if t in types), None)
    old = subprocess.run(["wl-paste", "--no-newline", "--type", keep], capture_output=True, timeout=3).stdout if keep else None
    subprocess.run(["wl-copy", "--sensitive", "--type", "text/plain;charset=utf-8"], input=text.encode())
    if do("o.universal_paste") != "ok":  # không phải Omarchy
        do('hl.dsp.send_shortcut({ mods = "CTRL", key = "V", window = "activewindow" })')
    time.sleep(0.4)  # ứng dụng cần kịp đọc trước khi clipboard cũ quay lại
    if old is not None: subprocess.run(["wl-copy", "--type", keep], input=old)
    else: run("wl-copy", "--clear")
    return True

def press(site):
    r = call(op="start", site=site)
    if r["type"] == "error": notify("voice-bridge", r["error"], 4000); sys.exit(r["error"])
    notify("● Đang nghe")
def release():
    target = active(); r = call(op="stop")
    if r["type"] == "error":
        quiet = "không có tiếng nói" in r["error"] or "chưa bắt đầu" in r["error"]
        unnotify() if quiet else notify("Chưa ra chữ", r["error"] + "\nChạy `voice_bridge.py retry` để thử lại, không phải nói lại.", 8000); sys.exit(r["error"])
    text = r["text"] + os.environ.get("VOICE_BRIDGE_SUFFIX", " ")
    if not insert(text, target): notify("Cửa sổ đã đổi", "Chữ đang ở clipboard, dán bằng Super+V.", 5000)
    elif r.get("nghi_thieu"): notify("Có thể thiếu chữ", "Trang trả về ít chữ hơn bình thường.", 5000)
    else: unnotify()
    print(r["text"])

def stats():
    p = os.environ.get("VOICE_BRIDGE_STATS") or os.path.expanduser("~/.local/state/voice-bridge/turns.jsonl")
    try: rows = [json.loads(l) for l in open(p)]
    except OSError: sys.exit("chưa có lượt nào")
    cols = ["thu_dau_tien", "mo_mic", "ton_dong", "xa", "trang_xu_ly", "cho_on_dinh", "tong"]
    print(f"{'trang':<20}{'lượt':>5}  " + "".join(f"{c:>15}" for c in cols) + "   (ms, trung vị/p95)")
    for h in sorted({r["trang"] for r in rows}):
        rs = [r["ms"] for r in rows if r["trang"] == h]; out = []
        for c in cols:
            v = sorted(r[c] for r in rs if r.get(c) is not None)
            out.append(f"{v[len(v) // 2]}/{v[min(len(v) - 1, len(v) * 95 // 100)]}" if v else "-")
        print(f"{h:<20}{len(rs):>5}  " + "".join(f"{c:>15}" for c in out))

def main():
    a = sys.argv[1:]; op = a[0] if a else ""
    if op == "serve": os.execvp("uv", ["uv", "run", "--script", os.path.join(HERE, "daemon.py")])
    if op == "open" and len(a) > 1: return open_sites(a[1:])
    if op == "close": return close_sites(a[1:])
    if op == "stats": return stats()
    if op == "insert" and len(a) > 1: return print("đã dán" if insert(a[1], active()) else "nằm ở clipboard")  # thử riêng phần chèn
    if op in ("press", "release", "toggle"):
        try:
            if op == "toggle": op = "release" if call(op="status")["dang_thu"] else "press"
            return press(a[1] if len(a) > 1 else None) if op == "press" else release()
        except (FileNotFoundError, ConnectionRefusedError): notify("voice-bridge chưa chạy", "Chạy voice_bridge.py serve", 4000); sys.exit(1)
    need = {"status": 1, "start": 1, "stop": 1, "cancel": 1, "retry": 1, "last": 1, "file": 2, "trace": 3, "key": 3, "learn": 2, "inspect": 2, "forget": 2}
    if op not in need or len(a) < need[op]: print(__doc__); return
    c = {"op": op}
    if op in ("file", "trace", "key"): c["file"] = a[1]; c["site"] = a[2] if len(a) > 2 else None
    elif len(a) > 1: c["site"] = a[1]
    if op == "learn" and len(a) > 2: c["file"] = a[2]
    if c.get("file") and op != "key":
        c["file"] = os.path.realpath(c["file"])
        if not os.path.isfile(c["file"]): sys.exit(f"không có file {c['file']}")
    try: r = call(**c)
    except (FileNotFoundError, ConnectionRefusedError): sys.exit("daemon chưa chạy: voice_bridge.py serve")
    if r["type"] == "error": sys.exit("lỗi: " + r["error"])
    if "text" in r: print(r["text"])
    if op not in ("inspect", "forget", "start"):
        print(json.dumps({k: v for k, v in r.items() if k not in ("type", "text") and v not in (None, [], {})}, ensure_ascii=False), file=sys.stdout if op == "status" else sys.stderr)

main()
