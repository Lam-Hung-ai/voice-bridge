#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=13"]
# ///
"""DỰ PHÒNG, để đối chiếu. Bộ thử chính là `cargo e2e` (crates/e2e), cùng tên từng phép kiểm.
Kiểm thử cả đường ống. Mỗi nhóm có PipeWire, màn hình ảo, trình duyệt, daemon riêng, nên chạy song song được và không đụng máy thật.
  run.py [--src DIR] [--exe TỆP] [nhóm...]   --exe: thử bản Rust (target/debug/vbctl) thay cho voice_bridge.py
  nhóm: tên@N đặt TAIL=N; kieu_a kieu_b kieu_c loi1 loi2 loi3 ket mic khoa ben claude grok chatgpt gemini hypr (mặc định: tất cả trừ hypr, nhóm này mở cửa sổ trên Hyprland thật)"""
import array, asyncio, json, math, os, random, shutil, signal, socket, subprocess, sys, tempfile, threading, time, urllib.request
from pathlib import Path
HERE = Path(__file__).resolve().parent; SRC = HERE.parent; EXE = None  # EXE: vbctl, bản Rust, cùng lệnh và cùng socket với voice_bridge.py
FREQ = {"ba": 400, "bon": 600, "nam": 800, "sau": 1000, "bay": 1250, "tam": 1550}
WORD, GAP = 140, 70  # ms

def speech(path, n, pauses=(), trail=0, seed=0):
    """n từ, nói NGAY tại thời điểm 0 và nhả phím ngay sau từ cuối (trường hợp khó nhất). Có tiếng ồn nền như micro thật."""
    r = random.Random(seed); ws, prev = [], None
    while len(ws) < n:
        w = r.choice(list(FREQ))
        if w != prev: ws.append(w); prev = w
    x = []
    for i, w in enumerate(ws):
        N = WORD * 48
        x += [9000 * min(1, k / 240, (N - k) / 240) * math.sin(2 * math.pi * FREQ[w] * k / 48000) for k in range(N)]
        if i < n - 1: x += [0] * ((dict(pauses).get(i + 1, GAP)) * 48)
    x += [0] * (trail * 48)
    a = array.array("h", [int(v + r.uniform(-50, 50)) for v in x])
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "s16le", "-ar", "48000", "-ac", "1", "-i", "-", str(path)], input=a.tobytes(), check=True)
    return " ".join(ws), len(x) / 48000

res_env = {}
class Env:
    def __init__(s, i, pages, src=SRC, flags=("--autoplay-policy=no-user-gesture-required",), tail="", real=False):
        s.i, s.out, s.procs, s.src, s.bad = i, [], {}, src, 0; res_env[i] = s  # để dọn được cả khi khởi động dở dang
        s.T = Path(tempfile.mkdtemp(prefix="voice-bridge-")); rt = s.T / "rt"; rt.mkdir(mode=0o700)
        s.port, s.web, s.cdp, disp = 8810 + i, 8840 + 2 * i, 8890 + i, f":{90 + i}"
        s.env = {**os.environ, "VOICE_BRIDGE_SOCK": str(s.T / "s"), "VOICE_BRIDGE_PORT": str(s.port), "VOICE_BRIDGE_STATS": str(s.T / "stats"), "VOICE_BRIDGE_EXT": str(s.T / "ext"), "XDG_RUNTIME_DIR": str(rt), "PIPEWIRE_RUNTIME_DIR": str(rt),
                 "PULSE_RUNTIME_PATH": str(rt / "pulse"), "PULSE_SERVER": f"unix:{rt}/pulse/native", "DISPLAY": disp, "XDG_SESSION_TYPE": "x11", "DBUS_SESSION_BUS_ADDRESS": "disabled:"}
        if tail: s.env["VOICE_BRIDGE_TAIL"] = tail
        pw = dict(s.env)
        if real:  # Hyprland thật, workspace ẩn; chỉ âm thanh và profile là tách riêng
            for k in ("XDG_RUNTIME_DIR", "DISPLAY", "XDG_SESSION_TYPE"): s.env[k] = os.environ.get(k, "")
        else:
            for k in ("WAYLAND_DISPLAY", "HYPRLAND_INSTANCE_SIGNATURE"): s.env.pop(k, None)
        shutil.copytree(src / "ext", s.T / "ext"); m = s.T / "ext/manifest.json"; d = json.loads(m.read_text())
        d["host_permissions"].append("http://*.localhost/*")
        for c in d["content_scripts"]: c["matches"].append("http://*.localhost/*")
        m.write_text(json.dumps(d)); b = s.T / "ext/background.js"; b.write_text(b.read_text().replace("8766", str(s.port)))
        if src != SRC:
            (s.T / "old.py").write_text((src / "voice_bridge.py").read_text().replace("PORT = 8766", f"PORT = {s.port}")); (s.T / "old.py").chmod(0o755)
        (s.T / "p/Default").mkdir(parents=True); (s.T / "p/Default/Preferences").write_text('{"extensions":{"ui":{"developer_mode":true}}}')  # tắt chế độ này thì tiện ích bị vô hiệu sau khi nạp lại
        s.asr = s.T / "asr.log"; s.asr.touch()
        s.spawn("pw", ["pipewire"], pw); time.sleep(.4); s.spawn("wp", ["wireplumber", "--profile=policy"], pw); s.spawn("pp", ["pipewire-pulse"], pw)
        s.spawn("x", ["Xvfb", disp, "-screen", "0", "1280x900x24", "-nolisten", "tcp"]); s.spawn("web", ["uv", "run", "--script", HERE / "server.py", s.web, s.asr]); time.sleep(.6)
        s.daemon(); s.urls = {p.split(".")[0]: f"http://{p.split('.')[0]}.localhost:{s.web}/{p.split('.', 1)[1]}#voice-bridge" for p in pages}
        for port in (s.web, s.web + 1):
            for _ in range(200):
                try: socket.create_connection(("127.0.0.1", port), .2).close(); break
                except OSError: time.sleep(.05)
            else: raise RuntimeError("máy chủ thử không lên: " + (s.T / "web.log").read_text()[-300:])
        if real:
            s.env["VOICE_BRIDGE_BROWSER"] = f"chromium --ozone-platform=wayland --password-store=basic --user-data-dir={s.T}/p --no-first-run --load-extension={s.T}/ext --use-fake-ui-for-media-stream --remote-debugging-port={s.cdp} --remote-allow-origins=*"
            for u in s.urls.values(): s.out.append("    " + " ".join(s.cli("open", u.removesuffix("#voice-bridge")))); time.sleep(.5)
            return s.wait_tabs() and None
        s.spawn("chrome", ["chromium", "--ozone-platform=x11", "--password-store=basic", f"--user-data-dir={s.T}/p", "--no-first-run", f"--load-extension={s.T}/ext",
                           "--use-fake-ui-for-media-stream", f"--remote-debugging-port={s.cdp}", "--remote-allow-origins=*", *flags, *s.urls.values()])
        s.wait_tabs()
    def spawn(s, name, cmd, env=None): s.procs[name] = subprocess.Popen([str(c) for c in cmd], env=env or s.env, stdout=open(s.T / f"{name}.log", "a"), stderr=subprocess.STDOUT, start_new_session=True)
    def daemon(s):
        s.spawn("daemon", [s.T / "old.py", "serve"] if s.src != SRC else [EXE or s.src / "voice_bridge.py", "serve"])
        for _ in range(100):
            if (s.T / "s").exists(): return
            time.sleep(.05)
        raise RuntimeError("daemon không chạy: " + (s.T / "daemon.log").read_text()[-300:])
    def wait_tabs(s, t=20):
        t0 = time.time()
        while time.time() - t0 < t:
            r = s.cli("status")[0]
            if r and len(json.loads(r).get("tab", [])) >= len(s.urls): time.sleep(.3); return time.time() - t0
            if time.time() - t0 > 5 and s.src == SRC:
                for h in s.urls:
                    if f'"{h}.localhost"' not in r:
                        seen = s.js(h, "sessionStorage.voiceBridge||'chua tiem'"); s.out.append(f"    (chú ý: {h} chưa nối sau 5 giây; mã tiện ích trong trang: {seen})"); s.js(h, "location.reload()")
                t0 += 6
            time.sleep(.1)
        raise RuntimeError(f"tab không kết nối: {r}; " + (s.T / "chrome.log").read_text()[-600:])
    def cli(s, *a, timeout=60):
        exe = s.T / "old.py" if s.src != SRC else EXE or s.src / "voice_bridge.py"
        p = subprocess.run([str(exe), *map(str, a)], env=s.env, capture_output=True, text=True, timeout=timeout); return p.stdout.strip(), p.stderr.strip()
    def bg(s, *a):
        box = {}; th = threading.Thread(target=lambda: box.update(r=s.cli(*a))); th.start(); box["join"] = lambda: (th.join(), box["r"])[1]; return box
    def js(s, host, expr):
        import websockets.sync.client as c
        for t in json.load(urllib.request.urlopen(f"http://127.0.0.1:{s.cdp}/json")):
            if (host + ".localhost" in t["url"]) if host != "sw" else (t["type"] == "service_worker" and "amhcioodpgpempepjkchdoaodfhaedjg" in t["url"]):
                with c.connect(t["webSocketDebuggerUrl"], max_size=None) as w:
                    w.send(json.dumps({"id": 1, "method": "Runtime.evaluate", "params": {"expression": expr, "returnByValue": True}}))
                    try: return json.loads(w.recv(timeout=3))["result"].get("result", {}).get("value")
                    except Exception: return None
    def ck(s, name, ok, note=""): s.bad += not ok; s.out.append(f"  {'ĐẠT ' if ok else 'HỎNG'} {name}" + (f"  [{note}]" if note else ""))
    def close(s):
        if "VOICE_BRIDGE_BROWSER" in s.env: subprocess.run(["pkill", "-f", "--", f"--user-data-dir={s.T}/p"])
        for n in ("chrome", "daemon", "web", "x", "pp", "wp", "pw"):
            p = s.procs.get(n)
            if p and p.poll() is None:
                try: os.killpg(p.pid, signal.SIGTERM); p.wait(5)
                except Exception: os.killpg(p.pid, signal.SIGKILL)
        s.log = (s.T / "daemon.log").read_text(); shutil.rmtree(s.T, ignore_errors=True)

idle = "document.querySelector('#mic')?.getAttribute('aria-label')==='Dictation' && !document.querySelector('#ed').textContent"
def g_kieu(s):
    def g(e):
        w, h = e.T / "w.wav", s + ".localhost"; ref, _ = speech(w, 8, [(4, 400)])
        if s != "a": r = e.cli("learn", h, w); e.ck(f"{s}: học nút", '"ms"' in r[1] or bool(r[0]), r[1][:150] if not r[0] else "")
        for i in range(3): r = e.cli("file", w, h); e.ck(f"{s}: đủ chữ, lượt {i + 1}", r[0] == ref, f"{r} != {ref}" if r[0] != ref else "")
        q = e.T / "q.wav"
        if s == "a":
            subprocess.run(["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "anullsrc=r=48000:cl=mono", "-t", "1", str(q)])
            r = e.cli("file", q, h); e.ck("im lặng thì báo, không trả chữ bịa", "không có tiếng nói" in r[1], r[1])
        if s == "b":
            speech(w, 3, seed=5); subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(w), "-af", "volume=-28dB", str(q)])
            r = e.cli("file", q, h); e.ck("giọng rất nhỏ không bị coi là im lặng", "không có tiếng nói" not in r[1], r[1][:80])
    return g

def g_loi1(e):
    w = e.T / "w.wav"; ref, sec = speech(w, 9, [(3, 1400), (6, 1500)])
    kieu = lambda x: {k: "trang" if k == "tab" else type(v).__name__ for k, v in x.items() if k not in ("type", "ban_tien_ich")}
    d, m = json.loads(e.cli("status")[0]), json.loads((HERE.parent / "tests/contract/daemon-status.json").read_text())
    e.ck("trả lời status khớp mẫu mà ứng dụng desktop dựa vào", kieu(d) == kieu(m) and d["tab"] and all(set(t) == set(m["tab"]["claude.ai"]) for t in d["tab"].values()), str(d)[:200])
    r = e.cli("file", w, "ep.localhost"); e.ck("trang tự ngắt giữa câu (nghỉ 1,4 giây): vẫn đủ chữ", r[0] == ref, r[0] + " | " + ref + r[1][-160:])
    e.ck("  không gửi tin nhắn nào", e.js("ep", "sent") == 0)
    ref, sec = speech(w, 8, [(4, 300)], seed=2)
    j = e.bg("file", w, "ws.localhost"); time.sleep(.9); e.js("ws", "location.reload()"); r = j["join"](); e.ck("tab tải lại giữa lượt: tự phát lại, đủ chữ", r[0] == ref, r[0] + r[1][-90:])
    subprocess.run(["pw-cli", "destroy", "voice-bridge"], env=e.env, capture_output=True)
    r = e.cli("file", w, "ws.localhost"); e.ck("micro ảo bị xóa: tự tạo lại, đủ chữ", r[0] == ref, r[0] + r[1][-120:])
    for _ in range(5): j = e.bg("file", w, "ws.localhost"); time.sleep(random.uniform(.05, .5)); e.cli("cancel"); j["join"]()
    r = e.cli("file", w, "ws.localhost"); e.ck("bấm rồi hủy liên tục 5 lần, lượt sau vẫn đúng", r[0] == ref, r[0] + r[1][-120:])
    for cho in (0, .02, .05, .08, .11, .14, .17, .2): j = e.bg("file", w, "ws.localhost"); time.sleep(.05 + cho); e.cli("cancel"); j["join"]()
    r = e.cli("file", w, "ws.localhost"); e.ck("hủy đúng lúc trang vừa bị bấm mà chưa mở micro: trang không kẹt", r[0] == ref, r[0] + r[1][-120:])
    time.sleep(1.2); e.ck("  sau đó trang nghỉ, ô nhập trống, không gửi gì", e.js("ws", idle) is True and e.js("ws", "sent") == 0)
    j = e.bg("file", w, "ws.localhost"); time.sleep(.8); e.cli("start"); r2 = e.cli("stop"); r = j["join"](); e.ck("bấm phím nói khi đang chạy một file: không cắt ngang, không trả chữ của file", r[0] == ref and "chưa bắt đầu" in r2[1], r2[0] + r2[1][:60])
    e.js("ws", "q.cham=1"); r = e.cli("file", w, "ws.localhost"); e.js("ws", "delete q.cham"); e.ck("trang thêm dấu chấm cuối: đã bỏ", r[0] == ref, r[0][-20:])
    import importlib.util as iu; sp = iu.spec_from_file_location("daemon", SRC / "daemon.py"); d = iu.module_from_spec(sp); sp.loader.exec_module(d)
    bad = [(a, d.no_dot(a)) for a, b in {"Xong. Rồi.": "Xong. Rồi", "Thật à?": "Thật à?", "Hay!": "Hay!", "Để xem...": "Để xem...", "cam, táo, v.v.": "cam, táo, v.v.", "bản 3.5.": "bản 3.5", "好的。": "好的", ".": ".", "": ""}.items() if d.no_dot(a) != b]
    e.ck("  giữ ?, !, ..., v.v. và dấu chấm giữa câu", not bad, str(bad))
    t = time.perf_counter(); d.no_dot("a." * 8000 + "x"); t = (time.perf_counter() - t) * 1000; e.ck("  chữ dài bất thường không làm server đứng", t < 100, f"{t:.0f}ms")
    if not EXE:  # chỉ có ở bản Python
        thu = "import sys; f = sys.argv[1]; g = {'__file__': f, '__name__': 'thu'}; exec(open(f).read().removesuffix('main()\\n'), g); print(g['SOCK'])"
        noi = [subprocess.run([sys.executable, "-c", thu, SRC / f], env={k: v for k, v in e.env.items() if k not in ("XDG_RUNTIME_DIR", "VOICE_BRIDGE_SOCK")}, capture_output=True, text=True).stdout.strip() for f in ("daemon.py", "voice_bridge.py")]
        e.ck("thiếu XDG_RUNTIME_DIR: hai chương trình cùng dùng thư mục riêng, không phải /tmp", noi == [f"/run/user/{os.getuid()}/voice-bridge.sock"] * 2, str(noi))
    la = [e.cli("open", u) for u in ("https://claude.ai.evil.com/", "http://evil.com/", "http://evil.com/.localhost:1/", "http://ws.localhost.evil.com:1/", "--app=x")]
    e.ck("open: từ chối địa chỉ lạ, vẫn nhận trang thử trên máy này", all("không biết trang" in r[1] for r in la) and "đã mở sẵn" in e.cli("open", e.urls["ws"].removesuffix("#voice-bridge"))[0], str(la)[:200])
    # hai lượt gối nhau: lượt 2 bắt đầu khi trang còn xử lý lượt 1
    v = e.T / "v.wav"; ref2, _ = speech(v, 5, seed=9); j = e.bg("file", w, "ws.localhost"); time.sleep(sec + .5); r2 = e.cli("file", v, "ws.localhost"); r1 = j["join"]()
    e.ck("nói lượt 2 khi lượt 1 chưa xong: cả hai đủ chữ", (r1[0], r2[0]) == (ref, ref2), f"{r1[0]} / {r2[0]} | {ref2}")
    r = subprocess.run([str(e.src / "voice_bridge.py"), "serve"], env=e.env, capture_output=True, text=True, timeout=10); r2 = e.cli("file", v, "ws.localhost")
    e.ck("chạy daemon thứ hai: bị từ chối, cái đang chạy không hỏng", "đang chạy" in r.stderr and r2[0] == ref2, r.stderr[-60:] + r2[0])

def g_loi2(e):
    w = e.T / "w.wav"; ref, sec = speech(w, 8, [(4, 300)], seed=3)
    t = time.time(); r = e.cli("file", w); e.ck("trang đầu hỏng nút: tự chuyển trang khác, đủ chữ", r[0] == ref, f"{time.time() - t - sec:.1f} giây sau khi nói xong" + r[1][-60:])
    t = time.time(); r = e.cli("file", w); e.ck("  lượt sau tránh trang hỏng, không phải chờ nữa", r[0] == ref and "chuyen_trang" not in r[1], f"{time.time() - t - sec:.1f} giây")
    t = time.time(); r = e.cli("file", w, "strict.localhost"); e.ck("trang chỉ nhận cú bấm thật: báo lỗi rõ, không treo", "không mở micro" in r[1], f"{time.time() - t:.0f} giây; {r[1][:80]}")
    r = e.cli("file", w, "fix.localhost"); time.sleep(1.2); r2 = e.cli("last"); late = "text_muon" in r2[1]; n = 1
    while n < 6:
        n += 1; r = e.cli("file", w, "fix.localhost"); time.sleep(1)
        if r[0] == ref: break
    e.ck("trang sửa chữ muộn 1 giây: phát hiện và tự chờ lâu hơn", r[0] == ref, f"đủ chữ từ lượt {n}")
def g_ket(e):
    """Tin báo hết chữ: tự học, dùng được, và không bao giờ làm mất chữ khi mạng chậm hoặc trang đổi cách làm."""
    w = e.T / "w.wav"; ref, _ = speech(w, 8, [(4, 300)], seed=6); h = "kt.localhost"
    def go(name, want=lambda d: True, ref=ref):
        r = e.cli("file", w, h); d = json.loads(r[1].splitlines()[-1]) if r[0] else {}; time.sleep(1.1)
        e.ck(name, r[0] == ref and want(d), f"{d.get('chot')}, chờ {d.get('ms', {}).get('cho_on_dinh')}ms" + ("" if r[0] == ref else f"; {r[0]} | {ref} {r[1][:90]}")); return d
    for i in range(3): go(f"học, lượt {i + 1}", lambda d: d["chot"] == "đứng yên")
    for i in range(2): go(f"đã học, lượt {i + 1}: chốt ngay khi có tin", lambda d: d["chot"] == "tin kết thúc" and d["ms"]["cho_on_dinh"] < 200)
    e.js("kt", "q.final=1100"); go("mạng chậm 1,1 giây, chữ cũ đứng yên: vẫn đợi đủ câu", lambda d: d["chot"] == "tin kết thúc")
    e.js("kt", "q.final=80;q.bao=0"); go("trang thôi gửi tin: vẫn đủ chữ", lambda d: d["chot"] == "đứng yên"); go("  lượt sau quay về cách cũ", lambda d: d["ms"]["cho_on_dinh"] < 1300)
    e.js("kt", "q.bao=1"); [e.cli("file", w, h) for _ in range(4)]; e.js("kt", "q.sau=400"); e.cli("file", w, h); time.sleep(1.2)
    r = e.cli("last"); e.ck("chữ đến sau tin báo hết: phát hiện được", "text_muon" in r[1], r[1][-90:]); go("  và thôi tin tin đó", lambda d: d["chot"] == "đứng yên", ref + " tam")
def giu_tac_vu(src):
    """Dọn bộ nhớ khi các việc chạy ngầm của daemon còn đang chờ; trả về những việc vẫn chạy tiếp được."""
    import gc, importlib.util, types, weakref
    spec = importlib.util.spec_from_file_location("daemon_thu", src / "daemon.py"); D = importlib.util.module_from_spec(spec); spec.loader.exec_module(D)
    async def go():
        d, cho, xong = D.Daemon(), [], []
        async def viec(*a):
            f = asyncio.get_running_loop().create_future(); cho.append(weakref.ref(f)); await f; xong.append(a[-1])
        d.key = viec; ws = types.SimpleNamespace(send=viec); d.at = types.SimpleNamespace(id=1, host="x", wake=asyncio.Event())
        d.on_msg(ws, {"type": "tabs", "hosts": ["x"], "version": "cũ"})
        d.on_msg(ws, {"type": "info", "host": "x", "ready": True, "active": False})
        d.on_msg(ws, {"type": "need", "id": 1, "key": "Return"})
        await asyncio.sleep(.01); gc.collect()
        for r in cho: (f := r()) and f.set_result(None)
        await asyncio.sleep(.01); return xong, len(d.background)
    return asyncio.run(go())

def g_loi3(e):
    w = e.T / "w.wav"; ref, sec = speech(w, 8, [(4, 300)], seed=3)
    if not EXE: giu = giu_tac_vu(e.src); e.ck("việc chạy ngầm không bị dọn mất khi đang chờ, xong thì thôi giữ", giu == (['{"type":"reload"}', "F24", "Return"], 0), str(giu))
    j = e.bg("file", w, "ok.localhost"); time.sleep(.9); os.killpg(e.procs["daemon"].pid, signal.SIGKILL); j["join"](); t = time.time()
    while e.js("ok", idle) is not True and time.time() - t < 15: time.sleep(.2)
    e.ck("daemon chết giữa lượt: trang tự đóng micro và dọn", time.time() - t < 14, f"{time.time() - t:.1f} giây"); (e.T / "s").unlink(missing_ok=True); e.daemon(); t = e.wait_tabs()
    r = e.cli("file", w, "ok.localhost"); e.ck("daemon bật lại: tự nối lại, đủ chữ", r[0] == ref, f"nối lại {t:.1f} giây; {r[0]}")
    m = e.T / "ext/manifest.json"; d = json.loads(m.read_text()); d["version"] = "0.9"; m.write_text(json.dumps(d)); os.killpg(e.procs["daemon"].pid, signal.SIGTERM); e.procs["daemon"].wait(); e.daemon(); time.sleep(3); t = e.wait_tabs()
    r = e.cli("file", w, "ok.localhost"); e.ck("mã tiện ích trên đĩa đổi: tự nạp bản mới", r[0] == ref and json.loads(e.cli("status")[0])["ban_tien_ich"] == "0.9", e.cli("status")[0][:60])
    import websockets.sync.client as c  # profile Chrome thứ hai cũng cài tiện ích nhưng không có trang nào
    with c.connect(f"ws://127.0.0.1:{e.port}", origin="chrome-extension://amhcioodpgpempepjkchdoaodfhaedjg") as w2:
        w2.send(json.dumps({"type": "tabs", "hosts": [], "version": "0.9"})); time.sleep(.3)
        r = e.cli("file", w, "ok.localhost"); e.ck("hai profile cùng nối: lệnh tới đúng profile có trang", r[0] == ref, r[0] + r[1][:80])
    r = e.cli("file", w, "ok.localhost"); e.ck("đóng một profile: vẫn chạy", r[0] == ref, r[0])
    j = e.bg("file", w, "ok.localhost"); time.sleep(.9); d = e.procs["daemon"]; os.killpg(d.pid, signal.SIGINT); t = time.time(); d.wait(8); j["join"](); time.sleep(.3)
    kids = subprocess.run("for p in /proc/[0-9]*; do tr '\\0' '\\n' < $p/environ 2>/dev/null | grep -qx VOICE_BRIDGE_SOCK=$VOICE_BRIDGE_SOCK && tr '\\0' ' ' < $p/cmdline; done | grep -oE 'pw-(cat|record)' | wc -l", shell=True, env=e.env, capture_output=True, text=True).stdout.strip()
    e.ck("Ctrl+C giữa lượt: tắt gọn, không sót tiến trình", kids == "0", f"{time.time() - t:.1f} giây, sót {kids}"); e.daemon(); e.wait_tabs()
    e.js("sw", "chrome.runtime.reload()"); time.sleep(2); t = e.wait_tabs(); r = e.cli("file", w, "ok.localhost"); e.ck("nạp lại tiện ích: tab tự phục hồi", r[0] == ref, f"{t + 2:.1f} giây; {r[0]}{r[1][-90:]}")

def g_hypr(e):
    w = e.T / "w.wav"; ref, _ = speech(w, 8, [(4, 300)], seed=4); act = lambda: json.loads(subprocess.run(["hyprctl", "activewindow", "-j"], capture_output=True, text=True).stdout or "{}").get("address")
    f = act(); time.sleep(1); e.out.append("    " + e.cli("status")[0])
    for h in ("ws", "strict", "ws", "strict"):
        r = e.cli("file", w, h + ".localhost"); e.ck(f"{h}: đủ chữ", r[0] == ref, r[0] + " " + r[1][-330:])
    e.ck("cửa sổ đang dùng không bị đổi", act() == f)
    r = e.cli("open", e.urls["ws"].removesuffix("#voice-bridge")); e.ck("mở lại trang đã mở thì bỏ qua", "đã mở sẵn" in r[0], r[0])
def micro_gia(e):
    """Cắm một micro vào PipeWire riêng của nhóm thử."""
    subprocess.run(["pw-cli", "create-node", "adapter", "{ factory.name=support.null-audio-sink node.name=fakemic media.class=Audio/Source/Virtual object.linger=true audio.position=[MONO] priority.session=1000 }"], env=e.env, capture_output=True); time.sleep(.6)
def g_mic(e):
    """Đường micro thật: start/stop, với một "micro" cắm vào PipeWire riêng."""
    pw = lambda *a: subprocess.run(a, env=e.env, capture_output=True, text=True).stdout.strip()
    r = e.cli("start"); e.ck("không có micro: báo ngay", "không có micro" in r[1], r[1])
    micro_gia(e)
    e.ck("có micro thật thì micro ảo không giành làm mặc định", pw("pactl", "get-default-source") == "fakemic", pw("pactl", "get-default-source"))
    ket = 0
    for cho in (0, 0, 0, 0, .01, .02, .04): j = e.bg("start"); time.sleep(cho); e.cli("stop"); j["join"](); time.sleep(.5); ket += json.loads(e.cli("status")[0])["dang_thu"]; e.cli("cancel")
    if EXE: e.ck("nhấn và nhả gần như cùng lúc: micro không bao giờ kẹt mở", ket == 0, f"kẹt {ket}/7")  # bản Python kẹt, sửa ở bản Rust
    time.sleep(2); w = e.T / "w.wav"; first, tong = [], []
    def say(seed, early=0, n=7):
        ref, sec = speech(w, n, [(3, 350)], seed=seed); t0 = time.time(); r = e.cli("start"); lag = time.time() - t0
        time.sleep(.15); p = subprocess.Popen(["pw-cat", "-p", "--target", "0", "-P", "{ node.name=mouth }", "--latency", "20ms", str(w)], env=e.env)
        while not (o := [x for x in pw("pw-link", "-o").split() if x.startswith("mouth")]): pass
        pw("pw-link", o[0], "fakemic:input_MONO"); return ref, sec, p, lag
    for i in range(4):
        ref, sec, p, lag = say(20 + i); p.wait(); r = e.cli("stop"); d = json.loads(r[1].splitlines()[-1]) if r[0] else {}
        # đầu file phát ra trước khi nối dây xong, nên chỉ so phần đuôi
        e.ck(f"start/stop lượt {i + 1}", r[0] and ref.endswith(" ".join(r[0].split()[1:])) and len(r[0].split()) >= len(ref.split()) - 1, f"{r[0]} | {ref} | lệnh start {lag * 1000:.0f}ms {d.get('ms')}"[:330])
    ref, sec, p, lag = say(30); time.sleep(1.0); e.cli("cancel"); p.wait(); ref, sec, p, lag = say(31); p.wait(); r = e.cli("stop"); e.ck("hủy rồi nói lại", ref.endswith(" ".join(r[0].split()[1:])) and r[0], r[0] + " | " + ref)
    ref, sec, p, lag = say(32, n=10); time.sleep(1.2); pw("pw-cli", "destroy", "fakemic"); t = time.time(); time.sleep(2.5); r = e.cli("stop"); p.kill()
    e.ck("rút micro giữa lượt: giữ phần đã nói, có cảnh báo", "micro bị ngắt" in r[1] and r[0] and ref.find(" ".join(r[0].split()[1:-1])) >= 0, r[0] + " | " + ref + " | " + r[1][:90])
def g_khoa(e):
    """Bơm trong trang khi Chrome còn khóa âm thanh: không cờ autoplay, không ai bấm vào trang."""
    e.env["VOICE_BRIDGE_INPUT"] = "page"; micro_gia(e); w = e.T / "w.wav"; ref, sec = speech(w, 8, [(4, 300)], trail=600)
    e.js("w1", "g=BaseAudioContext.prototype.createGain;BaseAudioContext.prototype.createGain=()=>{throw Error('hong thu')}"); t = time.time(); r = e.cli("file", w, "w1.localhost"); t = time.time() - t - sec; e.js("w1", "BaseAudioContext.prototype.createGain=g;0")
    e.ck("không dựng được đường âm thanh trong trang: báo đúng lỗi, không chờ hết giờ", "hong thu" in r[1] and t < 5, f"{t:.1f} giây sau khi nói xong; {r[1][:90]}")
    while json.loads(e.cli("status")[0])["dang_thu"]: time.sleep(.05)  # lỗi về trước cả khi ffmpeg đọc xong tệp, nên lượt đó còn giữ chỗ khoảng 0,1 giây
    for h in ("w1", "w2"):
        for i in range(3): r = e.cli("file", w, h + ".localhost"); e.ck(f"{h}: đủ chữ, lượt {i + 1}", r[0] == ref, r[0] or r[1][:120])
        e.ck(f"{h}: chưa hề có thao tác thật, nên bài thử có ý nghĩa", e.js(h, "navigator.userActivation.hasBeenActive") is False)

def g_ben(e):
    """Chạy lặp: có lượt nào hỏng, có rò bộ nhớ, tệp mở, node âm thanh không."""
    w = e.T / "w.wav"; pid = e.procs["daemon"].pid; ok = n = 0; t0 = time.time(); tongs = []
    kids = lambda: [pid] + [int(x) for x in subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True).stdout.split()]
    use = lambda: (sum(int(open(f"/proc/{k}/statm").read().split()[1]) * 4 for k in kids()) // 1024, sum(len(os.listdir(f"/proc/{k}/fd")) for k in kids()), e.js("m1", "gc&&gc(),Math.round(performance.memory.usedJSHeapSize/1e5)/10") or e.js("m1", "Math.round(performance.memory.usedJSHeapSize/1e5)/10"))
    while time.time() - t0 < 36:
        ref, sec = speech(w, 3, seed=n); r = e.cli("file", w, "m1.localhost" if n % 2 else "m2.localhost"); n += 1; ok += r[0] == ref
        if r[0] == ref: tongs.append(json.loads(r[1].splitlines()[-1])["ms"]["tong"])
        else: e.out.append(f"    sai: {r[0]} | {ref} {r[1][:100]}")
        if n == 4: a = use()
    time.sleep(1.2); b = use(); nodes = subprocess.run(["pw-link", "-o"], env=e.env, capture_output=True, text=True).stdout.count("voice-bridge-player")
    e.ck(f"{n} lượt ngắn liên tiếp không nghỉ, hai trang xen kẽ", ok == n, f"{ok}/{n}; tổng trễ trung vị {sorted(tongs)[len(tongs) // 2]}ms")
    e.ck("không rò rỉ", b[0] - a[0] < 15 and b[1] - a[1] <= 2 and not nodes, f"daemon {a[0]}->{b[0]}MB, tệp mở {a[1]}->{b[1]}, heap trang {a[2]}->{b[2]}MB, node âm thanh thừa {nodes}")
PROFILE = {  # theo số đo trên trang thật: docs/05-so-do-do-tre.md
    "claude": "rec=ws&pre=90&conn=150&interim=1&final=70", "grok": "rec=ws&pre=130&conn=200&interim=1&final=120",
    "chatgpt": "rec=mr&pre=120&final=950", "gemini": "rec=ws&pre=130&conn=250&interim=1&final=650&endpoint=1200"}
FINAL = {"claude": 70, "grok": 120, "chatgpt": 950, "gemini": 650}
def bench(name):
    def g(e):
        tail_only = "VOICE_BRIDGE_TAIL" in e.env
        shapes = [(5, [], 0), (14, [(5, 350), (10, 450)], 0), (12, [(6, 700)], 300)]; rows = []; w = e.T / "w.wav"; t0 = time.time(); k = 0
        while time.time() - t0 < 44:
            n, p, tr = shapes[k % 3]; ref, sec = speech(w, n, p, tr, seed=k); m = len(e.asr.read_text().splitlines()); t = time.time()
            out, err = e.cli("file", w, name + ".localhost"); total = (time.time() - t - sec) * 1000
            a = [json.loads(l) for l in e.asr.read_text().splitlines()[m:]]; ref, out = ref.split(), out.split()
            try: d = json.loads(err.splitlines()[-1])
            except Exception: d = {"loi": err}
            rows.append({"k": k % 3, "ok": ref == out, "sai": sum(x != y for x, y in zip(ref, out)) + abs(len(ref) - len(out)), "n": len(ref), "tong_ngoai": total,
                         "dau": a[0]["dau"] - WORD if a else None, "cuoi": a[-1]["cuoi"] - WORD if a else None, **d.get("ms", {}), "loi": d.get("loi"), "hut": d.get("hut_tieng", 0)}); k += 1
            if ref != out: e.out.append(f"    sai: {' '.join(out)} | {' '.join(ref)} {d.get('loi') or ''}")
            time.sleep(.3 if k % 2 else 1.2)
            if tail_only and k >= 9: break
        e.rows = rows; q = lambda c, p, rs=rows: (lambda v: round(v[min(len(v) - 1, int(len(v) * p))]) if v else None)(sorted(r[c] for r in rs if r.get(c) is not None))
        e.out.append(f"  {name}: {sum(r['ok'] for r in rows)}/{len(rows)} lượt đủ chữ, sai {sum(r['sai'] for r in rows)}/{sum(r['n'] for r in rows)} từ")
        for c in ("tong_ngoai", "mo_mic", "ton_dong", "xa", "dong_mic", "trang_xu_ly", "cho_on_dinh", "tong", "dau", "cuoi"):
            if q(c, .5) is not None: e.out.append(f"    {c:<13} trung vị {q(c, .5):>6}   p95 {q(c, .95):>6}   lượt cuối {[round(r[c]) if r.get(c) is not None else None for r in rows[-3:]]}")
        e.out.append(f"    phần do Voice bridge thêm vào (tổng - {FINAL[name]}ms của trang): trung vị {q('tong_ngoai', .5) - FINAL[name]}")
        e.out.append(f"TOM {'cũ ' if e.src != SRC else 'mới'} {name:<8} đủ chữ {sum(r['ok'] for r in rows)}/{len(rows)} | sai {sum(r['sai'] for r in rows)}/{sum(r['n'] for r in rows)} từ | hụt {sum(r['hut'] for r in rows)} | từ nói xong tới có chữ: " + "  ".join(f"{t} {q('tong_ngoai', .5, [r for r in rows if r['k'] == i])}" for i, t in enumerate(["ngắn", "dài", "dài+nghỉ"])) + f"  tất cả {q('tong_ngoai', .5)}/{q('tong_ngoai', .95)}" + f" | mất đầu/cuối xấu nhất {min(r['dau'] for r in rows if r['dau'] is not None)}/{min(r['cuoi'] for r in rows if r['cuoi'] is not None)}")
        e.bad += sum(not r["ok"] for r in rows)
    return g
GROUPS = {**{f"kieu_{x}": (g_kieu(x), [f"{x}.{x}.html"]) for x in "abc"},
          "loi1": (g_loi1, ["ep.d.html?rec=ws&conn=150&interim=1&final=100&endpoint=900", "ws.d.html?rec=ws&conn=250&interim=1&final=700"]),
          "loi2": (g_loi2, ["dead.d.html?dead=1", "strict.d.html?strict=1&rec=mr", "fix.d.html?rec=ws&interim=1&final=50&fix=1000", "ok.d.html?rec=mr&final=300"]),
          "loi3": (g_loi3, ["ok.d.html?rec=mr&final=300"]),
          "ket": (g_ket, ["kt.d.html?rec=ws&conn=100&interim=1&final=80&nhanh=1&bao=1"]),
          "mic": (g_mic, ["ok.d.html?rec=ws&conn=100&interim=1&final=100"]), "khoa": (g_khoa, ["w1.d.html?rec=ws&conn=100&interim=1&final=100", "w2.d.html?rec=mr&final=300"]), "ben": (g_ben, ["m1.d.html?rec=mr&final=100", "m2.d.html?rec=ws&interim=1&final=70"]),
          "hypr": (g_hypr, ["ws.d.html?rec=ws&conn=150&interim=1&final=100", "strict.d.html?rec=mr&strict=1&final=300"]),
          **{n: (bench(n), [f"{n}.d.html?{PROFILE[n]}"]) for n in PROFILE}}
def go(i, name, src, res):
    e = None; t = time.time()
    g, _, tail = name.partition("@")
    try: e = Env(i, GROUPS[g][1], src, tail=tail, real=g == "hypr", **({"flags": ()} if g == "khoa" else {})); GROUPS[g][0](e)
    except Exception as x: res[name] = [f"  HỎNG nhóm: {x!r}"[:900]]
    finally:
        e = res_env.get(i)
        if e: e.close(); res[name] = e.out + res.get(name, []) + ([f"    {l}" for l in e.log.splitlines()[-25:]] if e.bad or name in res else []); res["bad"] += e.bad
        res["bad"] += name in res and any("HỎNG nhóm" in l for l in res[name]); print(f"== {name} ({time.time() - t:.0f} giây)", *res[name], sep="\n", flush=True)
if __name__ == "__main__":
    a = sys.argv[1:]; src = SRC
    if a[:1] == ["--src"]: src = Path(a[1]).resolve(); a = a[2:]
    if a[:1] == ["--exe"]: EXE = Path(a[1]).resolve(); a = a[2:]
    off = 20 if src != SRC else 9 if "hypr" in a else 0; res = {"bad": 0}; ths = [threading.Thread(target=go, daemon=True, args=(i + off, n, src, res)) for i, n in enumerate(a or [g for g in GROUPS if g != "hypr"])]
    for t in ths: t.start(); time.sleep(.3)
    try:
        for t in ths: t.join()
    except KeyboardInterrupt:
        for e in res_env.values(): print(*e.out, (e.T / "daemon.log").read_text()[-1500:], sep="\n", flush=True); e.close()
        os._exit(1)
    print("KẾT QUẢ:", "có lỗi" if res["bad"] else "tất cả đạt"); sys.exit(bool(res["bad"]))
