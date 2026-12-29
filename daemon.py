#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=13"]
# ///
"""Server của Voice bridge. Chạy qua `voice_bridge.py serve`. Thiết kế: docs/02-thiet-ke-chi-tiet.md.

Ba việc chạy độc lập để không việc nào làm chậm việc nào:
  capture  thu âm ngay khi nhấn phím, giữ toàn bộ âm thanh của lượt
  Player   phát âm thanh đó vào micro ảo khi trang thật sự đang nghe, tua lại được
  attempt  điều khiển một trang; hỏng thì phát lại lượt nói cho lần thử sau
"""
import array, asyncio, base64, collections, fcntl, json, os, re, signal, subprocess, sys, threading, time
from pathlib import Path

EXT_ID = "amhcioodpgpempepjkchdoaodfhaedjg"
PORT = int(os.environ.get("VOICE_BRIDGE_PORT", 8766))
RUN = Path(os.environ.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}")  # không lùi về /tmp: ở đó người dùng khác dựng sẵn được socket giả
SOCK = Path(os.environ.get("VOICE_BRIDGE_SOCK") or RUN / "voice-bridge.sock")
WINDOWS = Path(str(SOCK) + ".windows")  # host -> địa chỉ cửa sổ Hyprland, do `open` ghi
STATS = Path(os.environ.get("VOICE_BRIDGE_STATS") or Path.home() / ".local/state/voice-bridge/turns.jsonl")
VERSION = json.loads((Path(os.environ.get("VOICE_BRIDGE_EXT") or Path(__file__).parent / "ext") / "manifest.json").read_text())["version"]
PREFER = ["claude.ai", "grok.com", "chatgpt.com", "gemini.google.com"]  # theo số đo trên trang thật
ALIAS = {"chatgpt": "chatgpt.com", "gemini": "gemini.google.com", "claude": "claude.ai", "grok": "grok.com"}

MS = 20
FRAME = 48 * MS * 2          # s16 mono 48 kHz
SILENCE = bytes(FRAME)
QMIN = 40                    # dưới mức này luôn là im lặng
RISE = 1.7                   # to hơn nền chừng này lần thì tính là có tiếng. Nền thật trong dải giọng nói rất phẳng: p95 chỉ bằng 1,3 lần p5
DEEP = 20                    # nhỏ hơn giọng chính chừng này lần thì là tiếng động trong phòng, không phải lời nói
HP0, HP1, HP2 = 0.9286, -1.8521, 0.8623  # lọc bỏ dưới 200 Hz (Butterworth bậc 2 ở 12 kHz)
HANG = 6                     # giữ 120 ms sau âm cuối: phụ âm cuối thường rất nhỏ
TAIL = int(os.environ.get("VOICE_BRIDGE_TAIL", 5))  # khung phát thêm để âm cuối qua hết ống, PipeWire và Chrome
# Trang cần nghe thêm im lặng sau âm cuối (ms), nếu không máy chủ của nó chốt sớm và bỏ mất câu cuối. Đo trên trang thật: docs/04-kinh-nghiem.md, mục 3.
TRAIL = {"gemini.google.com": 600}
if "VOICE_BRIDGE_TRAIL" in os.environ: TRAIL = {"*": int(os.environ["VOICE_BRIDGE_TRAIL"])}
CUSHION = 4                  # 80 ms đệm chống giật: thu và phát chạy theo hai đồng hồ khác nhau
INPUT = os.environ.get("VOICE_BRIDGE_INPUT", "pipewire")  # "page": THỬ NGHIỆM, đưa âm thanh thẳng vào trang thay cho micro ảo
POST = 0.3                   # nhả phím sớm khi chưa dứt lời: thu thêm tối đa chừng này
MAX_TURN = 600

now = time.monotonic
DIE = ["setpriv", "--pdeathsig", "KILL"]  # chương trình này tắt kiểu gì thì tiến trình con cũng tắt theo
def log(*a): print(*a, file=sys.stderr, flush=True)
def run(*a): return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def host_of(site): return ALIAS.get(site, site)
def sparse(text, audio):
    """Chữ ít bất thường so với thời gian có tiếng. Đo thật: lượt bị cụt 2,5 đến 6 ký tự/giây, lượt đủ từ 14 trở lên."""
    n = sum(2.5 if "\u2e80" <= c <= "\uffef" else 1 for c in text); secs = audio.n_loud * MS / 1000
    return secs >= 2.5 and n / secs < 8
def no_dot(s):
    """Trang nào cũng tự thêm dấu chấm ở cuối lượt nói, người dùng không muốn. Giữ "?", "!", "..." và chữ viết tắt như "v.v."."""
    if re.search(r"(\.\.|(?<!\w)[^\W\d_]\.[^\W\d_]\.|^\W)$", s): return s
    return s.removesuffix(".").removesuffix("。")
class Fail(Exception):
    def __init__(self, msg, retry=False): super().__init__(msg); self.retry = retry


# ================= âm thanh =================
def mic_exists(): return "voice-bridge:input_MONO" in run("pw-link", "-i").split()

def create_mic():
    """Nguồn ảo ưu tiên thấp, để không giành làm micro mặc định khi máy có micro thật."""
    subprocess.run(["pw-cli", "create-node", "adapter",
        "{ factory.name=support.null-audio-sink node.name=voice-bridge node.description=voice-bridge media.class=Audio/Source/Virtual "
        "object.linger=true audio.position=[MONO] priority.session=1 priority.driver=1 }"], capture_output=True)
    for _ in range(40):
        if mic_exists(): return
        time.sleep(0.05)
    raise Fail("không tạo được micro ảo (PipeWire có đang chạy không?)")

def ensure_mic():
    """PipeWire có thể khởi động lại giữa chừng và làm mất micro ảo."""
    if not mic_exists(): log("! micro ảo đã mất, tạo lại"); create_mic(); return True

def destroy_mic(): subprocess.run(["pw-cli", "destroy", "voice-bridge"], capture_output=True)

def real_mic():
    """Micro thật đang cắm. Không bao giờ trả về chính micro ảo."""
    default, usable = run("pactl", "get-default-source"), []
    for s in json.loads(run("pactl", "-f", "json", "list", "sources") or "[]"):
        if s["name"] == "voice-bridge" or s["name"].endswith(".monitor"): continue
        ports = s.get("ports") or []
        if ports and all(p.get("availability") == "not available" for p in ports): continue
        usable.append(s["name"])
    if not usable: raise Fail("không có micro nào đang cắm")
    return default if default in usable else usable[0]


class Audio:
    """Toàn bộ âm thanh của một lượt, kèm mức to nhỏ từng khung. Giữ lại hết để phát lại được."""
    def __init__(self):
        self.f, self.lv, self.recent = [], [], collections.deque(maxlen=250)
        self.thr, self.last_loud, self.z, self.floor, self.top = QMIN, -1, None, 0, 0
        self.stopped = self.closed = False  # đã nhấn dừng / không còn khung nào nữa

    def level(self, frame):
        """Độ to trong dải giọng nói. Bỏ phần dưới 200 Hz: tiếng ù của quạt, bàn, micro nằm hết ở đó và to hơn cả giọng."""
        a = array.array("h", frame); e = 0.0
        x1, x2, y1, y2 = self.z or (sum(a[:4]), sum(a[:4]), 0.0, 0.0)  # khởi đầu ngay tại mức lệch sẵn có, khỏi tạo tiếng bụp giả
        for p, q, r, s in zip(a[::4], a[1::4], a[2::4], a[3::4]):  # 12 kHz là đủ
            x = p + q + r + s; y = HP0 * (x - 2 * x1 + x2) - HP1 * y1 - HP2 * y2
            x2, x1, y2, y1 = x1, x, y1, y; e += y * y
        self.z = [x1, x2, y1, y2]; return (e / (len(a) // 4)) ** 0.5 / 4

    def add(self, frame):
        v = self.level(frame); self.lv.append(v); self.recent.append(v); self.f.append(frame); n = len(self.lv)
        if n >= 25 and n % 5 == 0:  # ngưỡng theo tiếng ồn nền, nhưng không vượt 1/4 mức giọng (trừ khi cả lượt chỉ có nền); áp dụng lại cho cả các khung trước
            s = sorted(self.recent); lo, hi = self.floor, self.top = s[len(s) // 20], s[len(s) * 95 // 100]
            self.thr = max(QMIN, min(max(RISE * lo, hi / DEEP), max(hi / 4, 1.4 * lo)))
            self.last_loud = next((i for i in range(n - 1, -1, -1) if self.lv[i] >= self.thr), -1)
        elif v >= self.thr: self.last_loud = n - 1

    def loud(self, i, j=None): return any(v >= self.thr for v in self.lv[i:j or i + 1])
    @property
    def n_loud(self): return sum(v >= self.thr for v in self.lv)
    @property
    def speech(self): return self.n_loud >= 4


class Player(threading.Thread):
    def __init__(self, audio, wake, trail=0):
        super().__init__(daemon=True)
        self.a, self.wake, self.tail = audio, wake, max(TAIL, trail // MS - HANG)
        self.pos = self.clock = self.quiet = self.skipped = self.gaps = 0; self.filling = True
        self.at = {}                      # khung -> thời điểm phát, để biết âm cuối đã đi qua hết ống chưa
        self.open, self.linked = threading.Event(), threading.Event()
        self.p, self.dead, self.drained, self.error = None, False, False, None
        self.node = f"voice-bridge-player-{time.monotonic_ns()}"

    def run(self):
        p = self.p = subprocess.Popen([*DIE, "pw-cat", "-p", "--raw", "--rate", "48000", "--channels", "1", "--format", "s16", "--latency", "20ms",
                              "--target", "0", "-P", "{ node.name=%s }" % self.node, "-"], stdin=subprocess.PIPE, stderr=subprocess.DEVNULL, bufsize=0)
        fcntl.fcntl(p.stdin, fcntl.F_SETPIPE_SZ, 4096)  # ống nhỏ: ghi bị chặn đúng theo nhịp phát
        threading.Thread(target=self.link, daemon=True).start()
        try:
            while not self.dead:
                f = self.next() if self.open.is_set() and self.linked.is_set() else SILENCE
                p.stdin.write(f); self.clock += 1
                if not self.drained and self.check(): self.drained = True; self.wake()
        except OSError:
            if not self.dead: self.error = "luồng phát vào micro ảo bị ngắt"; self.wake()
        finally: p.kill(); p.wait()

    def close(self):
        """Phải giết từ bên ngoài: chưa nối dây thì luồng phát kẹt ở lệnh ghi và không thấy được cờ dead."""
        self.dead = True
        if self.p: self.p.kill()

    def link(self):
        for _ in range(150):
            if self.dead: return
            o = [x for x in run("pw-link", "-o").split() if x.startswith(self.node)]
            if o and not subprocess.run(["pw-link", o[0], "voice-bridge:input_MONO"], capture_output=True).returncode: self.linked.set(); return
            time.sleep(0.02)
        self.error = "không nối được vào micro ảo"; self.wake()

    def next(self):
        a, n = self.a, len(self.a.f)
        # Đang trễ so với người nói: rút ngắn khoảng nghỉ, nhưng chừa 60-120 ms để còn ranh giới câu, và 60 ms trước âm kế tiếp.
        while n - self.pos > CUSHION and self.quiet >= (3 if n - self.pos > 12 else 6) and not a.loud(self.pos, self.pos + 4):
            self.at[self.pos] = self.clock; self.pos += 1; self.skipped += 1
        if self.pos >= n and not a.stopped and not self.filling:
            self.filling = True; self.gaps += self.quiet == 0  # hụt giữa lúc đang có tiếng
        if self.filling and n - self.pos < CUSHION - 1 and not a.stopped: return SILENCE  # gom lại đủ đệm rồi mới phát tiếp
        self.filling = False
        if self.pos >= n: return SILENCE
        i = self.pos; self.at[i] = self.clock; self.pos += 1
        self.quiet = 0 if a.loud(i) else self.quiet + 1
        return a.f[i]

    def check(self):
        a = self.a
        if not a.stopped: return False
        t = a.last_loud + 1 + HANG
        if a.closed: t = min(t, len(a.f))
        return t > 0 and self.pos >= t and self.played() - self.at[t - 1] >= self.tail

    def played(self): return self.clock  # số khung đã ra khỏi ống

    def rewind(self):
        """Trang vừa tự đóng micro. Tiếng phát ra quanh lúc đó có thể đã mất: lùi về chỗ nghỉ gần nhất."""
        self.open.clear(); self.drained = False
        i = self.pos
        while i > max(0, self.pos - 50) and self.a.loud(max(0, i - 4), i): i -= 1
        self.pos = i; self.quiet = 0


class PagePlayer(Player):
    """Như Player, nhưng gửi khung cho trang tự phát (`play` trong page.js), không qua PipeWire. Nhịp ở đây chỉ cần đúng trung bình:
    trang xếp lịch trước vài chục ms và báo lại đã phát tới khung nào."""
    def __init__(self, audio, wake, trail, send):
        super().__init__(audio, wake, trail); self.send, self.heard, self.lead = send, 0, []
        self.sent, self.over, self.mark, self.page_gaps, self.quiet_gaps, self.want = [], 0, 0, 0, 0, 0
        self.tail = max(int(os.environ.get("VOICE_BRIDGE_TAIL", 2)), trail // MS - HANG)  # trang báo đúng khung đã phát, nên không cần bù cho phần ống không nhìn thấy như PipeWire

    def start(self): self.task = asyncio.create_task(self.pump())
    def close(self): self.dead = True
    def join(self, timeout=None): pass
    def played(self): return self.heard

    async def pump(self):
        t = None
        while not self.dead:
            if not self.open.is_set(): t = None; await asyncio.sleep(0.005); continue
            first = t is None; t = t or now(); a = self.a
            if self.over >= MS and self.quiet >= 3 and self.pos < len(a.f) and not a.loud(self.pos, self.pos + 4):  # trang vừa bận, tiếng dồn lại: bỏ bớt khoảng lặng
                self.at[self.pos] = self.clock; self.pos += 1; self.skipped += 1; self.over -= MS; self.mark = self.clock
            else:
                f = self.next(); self.sent.append(self.pos - 1)
                await self.send(type="pcm", n=self.clock, first=first, d=base64.b64encode(f).decode()); self.clock += 1
            t += MS / 1000; await asyncio.sleep(max(0, t - now()))

    def report(self, m):
        if m["gaps"] > self.page_gaps + self.quiet_gaps:  # chỉ tính là hụt khi rơi vào lúc đang có tiếng
            i = self.sent[m["i"]]
            if self.a.loud(max(0, i - 1), i + 1): self.page_gaps += 1
            else: self.quiet_gaps += 1
        self.heard, self.want = m["n"], m["want"]; self.lead.append(m["lead"])
        if m["i"] >= self.mark: self.over = m["lead"] - m["want"]
        if not self.drained and self.check(): self.drained = True; self.wake()


# ================= một lượt nói =================
class Turn:
    def __init__(self, plan, file=None, learn=False, trace=False, input=None):
        self.input = input or INPUT
        self.trace = trace
        self.plan, self.file, self.learn = plan, file, learn
        self.audio, self.stop, self.cancelled = Audio(), asyncio.Event(), False
        self.result = asyncio.get_running_loop().create_future()
        self.t0, self.t_stop, self.t_first, self.t_closed, self.warn, self.best = now(), None, None, None, [], None

    def end(self):
        if not self.t_stop: self.t_stop = now()
        self.stop.set()

    def finish(self, r):
        if self.result.done(): return
        a = self.audio
        if self.t_stop: r["ms"] = {**r.get("ms", {}), "tong": round((now() - self.t_stop) * 1000)}
        if self.t_first: r.setdefault("ms", {})["thu_dau_tien"] = round((self.t_first - self.t0) * 1000)
        if self.warn: r["canh_bao"] = self.warn
        r["giay_noi"] = round(len(a.f) * MS / 1000, 1)
        self.result.set_result(r)


class Attempt:
    def __init__(self, id, host, player, wake):
        self.id, self.host, self.player, self.wake = id, host, player, wake
        self.reply = self.clean = None; self.mic = False; self.closed = False; self.segments = 0
        self.t_mic = self.t_end = None


class Daemon:
    def __init__(self):
        self.conns, self.owner, self.tabs, self.at, self.rec, self.lost, self.ext, self.reloads = {}, {}, {}, None, None, 0, None, 0
        self.lock, self.waiting, self.seq = asyncio.Lock(), 0, time.time_ns() // 1_000_000
        self.last, self.last_turn, self.changed, self.poked, self.failed, self.reloading = None, None, asyncio.Event(), {}, {}, {}
        self.background = set()

    def spawn(self, coro):
        """Chạy ngầm. asyncio không tự giữ tác vụ: không ai giữ thì Python có thể dọn mất khi nó còn đang chờ."""
        t = asyncio.create_task(coro); self.background.add(t); t.add_done_callback(self.background.discard)

    # ---------- tiện ích ----------
    async def on_ws(self, ws):
        from websockets.exceptions import ConnectionClosed
        self.conns[ws] = []  # mỗi profile Chrome có tiện ích là một kết nối; lệnh phải tới đúng kết nối đang giữ tab
        try:
            async for raw in ws: self.on_msg(ws, json.loads(raw))
        except ConnectionClosed: pass  # trình duyệt tắt đột ngột
        finally:
            self.conns.pop(ws); mine = [h for h, w in self.owner.items() if w is ws]
            for h in mine: del self.owner[h]; self.tabs.pop(h, None)
            if mine: self.lost = now()
            if self.at and self.at.host in mine: self.reply({"type": "error", "error": "mất kết nối với tiện ích", "retry": True}, clean=True)

    def reply(self, m, clean=False):
        if a := self.at:
            if not a.reply: a.reply = m
            if clean: a.clean = {"clean": False}
            a.wake.set()

    def on_msg(self, ws, m):
        t, a = m["type"], self.at
        if t == "tabs":
            hosts = [h for h in m["hosts"] if now() - self.reloading.get(h, -9) > 1]
            for h in [h for h, w in self.owner.items() if w is ws and h not in hosts]: del self.owner[h]; self.tabs.pop(h, None)
            for h in hosts: self.owner[h] = ws; self.tabs.setdefault(h, {})
            self.changed.set(); self.changed = asyncio.Event()
            if hosts or not self.ext: self.ext = m.get("version")
            if m.get("version") != VERSION and self.reloads < 4:  # mã tiện ích trên đĩa mới hơn bản đang chạy
                self.reloads += 1; log("· nạp lại tiện ích:", m.get("version"), "->", VERSION); self.spawn(ws.send('{"type":"reload"}'))
        elif t == "info":
            self.owner[m["host"]] = ws
            self.tabs[m["host"]] = {k: m.get(k) for k in ("ready", "active", "start", "mic", "visible")}
            if m.get("ready") and not m.get("active"): self.spawn(self.key(m["host"], "F24"))
        elif t == "gone":
            if self.owner.get(m["host"]) is not ws: return
            del self.owner[m["host"]]; self.tabs.pop(m["host"], None)
            if a and a.host == m["host"]: self.reply({"type": "error", "error": "tab đã đóng hoặc tải lại", "retry": True}, clean=True)
        elif t == "draft":
            p = STATS.parent / "o-nhap-cu.txt"; p.parent.mkdir(parents=True, exist_ok=True)
            with open(p, "a", opener=lambda f, k: os.open(f, k, 0o600)) as f: f.write(f"--- {time.ctime()} {m['host']}\n{m['text']}\n")
            log("· ô nhập có sẵn chữ, đã sao lưu vào", p)
        elif t == "state": log("·", m["state"])
        elif not a or a.id != m.get("id"):
            return
        elif t == "pos":  # 50 tin mỗi giây: không đánh thức vòng điều khiển
            if isinstance(a.player, PagePlayer): a.player.report(m)
            return
        elif t == "trace":
            for ms, s in m["trace"]: log(f"  {ms:>6} {s}")
        elif t == "need": self.spawn(self.key(a.host, m["key"]))
        elif t == "mic":
            if m["open"]: a.mic, a.closed = True, False; a.t_mic = a.t_mic or now(); a.segments += 1; a.player.open.set()
            else: a.closed = True; a.player.rewind(); log("· trang tự đóng micro giữa lượt, sẽ mở lại khi còn tiếng nói")
        elif t in ("result", "learned", "error"): self.reply(m)
        elif t == "clean":
            a.clean = m
            if m.get("reload"): self.tabs.pop(a.host, None); self.reloading[a.host] = now()
            if not m["clean"]: log("! chưa dọn được ô nhập", a.host)
        elif t == "late":
            log("! trang ra thêm chữ sau khi đã trả; lượt sau sẽ chờ lâu hơn")
            if self.last: self.last["text_muon"] = m["text"]
        if a: a.wake.set()

    async def send(self, **m):
        try:
            if ws := self.owner.get(m["host"]): await ws.send(json.dumps(m))
        except Exception: pass  # on_ws sẽ báo mất kết nối

    async def key(self, host, key):
        """Phím thật qua Hyprland: mở khóa âm thanh của trang (F24: vô hại; Shift không được Chrome tính là thao tác người dùng), hoặc nhấn nút đang được focus khi trang bỏ qua cú bấm do mã tạo."""
        if self.poked.get((host, key), 0) > now() - 0.3: return
        self.poked[host, key] = now()
        try: addr = json.loads(WINDOWS.read_text()).get(host)
        except (OSError, ValueError): return
        def go():
            if any(c["address"] == addr and "chrom" in c["class"].lower() for c in json.loads(run("hyprctl", "clients", "-j") or "[]")):
                return run("hyprctl", "dispatch", f'hl.dsp.send_shortcut({{ mods = "", key = "{key}", window = "address:{addr}" }})')
        r = await asyncio.to_thread(go)
        log(f"· gửi phím {key} tới {host}: {r}")

    async def wait_tab(self, host, secs):
        end = now() + secs
        while host not in self.tabs and now() < end:
            try: await asyncio.wait_for(self.changed.wait(), end - now())
            except asyncio.TimeoutError: pass
        return host in self.tabs

    # ---------- thu ----------
    async def capture(self, t):
        a, proc = t.audio, None
        async def frames():
            nonlocal proc
            if t.file:  # phát đúng nhịp như người nói thật; hết file coi như nhả phím
                p = await asyncio.create_subprocess_exec("ffmpeg", "-loglevel", "error", "-i", t.file, "-f", "s16le", "-ar", "48000", "-ac", "1", "-",
                                                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE)
                data = (await p.communicate())[0]
                if len(data) < FRAME: raise Fail("không đọc được file âm thanh")
                t0, i = now(), 0
                while True:
                    await asyncio.sleep(max(0, t0 + (i + 1) * MS / 1000 - now()))
                    f = data[i * FRAME:(i + 1) * FRAME]
                    if len(f) < FRAME: t.end(); f = SILENCE
                    yield f; i += 1
            proc = await asyncio.create_subprocess_exec(*DIE, "pw-record", "--raw", "--rate", "48000", "--channels", "1", "--format", "s16", "--latency", "20ms",
                "--target", t.mic, "-P", "{ node.dont-fallback=true node.dont-reconnect=true }", "-", stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            while True:
                try: yield await asyncio.wait_for(proc.stdout.readexactly(FRAME), 2)
                except (asyncio.IncompleteReadError, asyncio.TimeoutError): raise Fail("micro bị ngắt")
        try:
            n = 0
            async for f in frames():
                t.t_first = t.t_first or now(); a.add(f)
                if t.cancelled: break
                if now() - t.t0 > MAX_TURN and not t.stop.is_set(): t.warn.append("quá 10 phút, tự dừng"); t.end()
                if t.stop.is_set():
                    n += 1
                    if n < 3: continue  # tiếng nói ngay trước lúc nhả phím còn nằm trong bộ đệm của micro
                    a.stopped = True
                    if len(a.f) - a.last_loud > HANG or now() - t.t_stop > POST: break
        except Fail as e:
            if a.f: t.warn.append(str(e))
            else: t.finish({"type": "error", "error": str(e)}); t.cancelled = True
            t.end()
        finally:
            a.stopped = a.closed = True; t.t_closed = now()
            if self.rec is t and t.file: self.rec = None
            if proc and proc.returncode is None: proc.kill(); await proc.wait()

    # ---------- điều khiển ----------
    async def drive(self, t):
        self.waiting += 1
        try:
            async with self.lock:  # một micro ảo, một lượt tại một thời điểm; lượt sau vẫn đang được thu
                self.waiting -= 1; err, empty = None, 0
                for n, host in enumerate(t.plan):
                    if t.cancelled: break
                    try: return await self.attempt(t, host, n)
                    except Fail as e:
                        err = e; log(f"! {host}: {e}"); self.failed[host] = now()
                        if not e.retry and len(set(t.plan)) == 1: break
                        empty += "không trả chữ" in str(e)
                        if empty == 2: err = Fail("hai trang đều không nghe ra lời nào"); self.failed.pop(host, None); self.failed.pop(t.plan[0], None); break
                if t.best and not t.cancelled: t.best["nghi_thieu"] = True; return self.deliver(t, t.best)
                t.finish({"type": "error", "error": "đã hủy" if t.cancelled else str(err)})
                if t.file: t.cancelled = True; t.end()
        except Exception as e:
            log("! lỗi nội bộ:", repr(e)); t.finish({"type": "error", "error": f"lỗi nội bộ: {e!r}"})

    async def attempt(self, t, host, n):
        if not await self.wait_tab(host, 12 if n or now() - self.reloading.get(host, -99) < 15 or now() - self.lost < 10 else 0.5): raise Fail(f"tab {host} không còn kết nối", retry=True)
        page = t.input == "page"
        if not page and await asyncio.to_thread(ensure_mic): await asyncio.sleep(0.3)  # chờ Chrome thấy thiết bị mới
        loop, wake, a = asyncio.get_running_loop(), asyncio.Event(), t.audio
        self.seq += 1; id, trail = self.seq, TRAIL.get(host, TRAIL.get("*", 0))
        p = PagePlayer(a, wake.set, trail, lambda **m: self.send(id=id, host=host, **m)) if page else Player(a, lambda: loop.call_soon_threadsafe(wake.set), trail)
        p.start(); at = self.at = Attempt(self.seq, host, p, wake)
        t_begin, limit, want, backlog = now(), None, "run", None
        try:
            await self.send(type="begin", id=at.id, host=host, learn=t.learn, trace=t.trace, input=t.input)
            while True:
                if t.stop.is_set() and backlog is None: backlog = max(0, len(a.f) - p.pos) * MS
                silent = a.closed and not a.speech
                if t.cancelled or silent:
                    want = "cancel"
                    t.finish({"type": "error", "error": "đã hủy" if t.cancelled else "không có tiếng nói nào trong lượt này"})
                elif at.closed: want = "more" if a.last_loud >= p.pos else "end" if a.closed else "run"
                elif p.drained: want = "end"
                else: want = "run"
                if want in ("end", "cancel"):
                    if not at.t_end: at.t_end = now(); limit = now() + 35
                await self.send(type="tick", id=at.id, host=host, want=want, next=self.waiting > 0)
                if at.reply and not t.result.done():
                    if (m := at.reply)["type"] == "error": break
                    if not m["text"] and not t.learn: m.update(type="error", retry=True, error="trang không trả chữ nào" + (
                        ": bộ xử lý âm thanh của trang đang bị khóa, hãy click vào trang một lần" if m.get("audioContext") == "suspended" else "")); break
                    r = self.pack(t, at, m, t_begin, backlog)
                    if t.best and len(t.best["text"]) > len(r["text"]): r = t.best
                    if not t.learn and sparse(r["text"], a):
                        t.best = r
                        if n + 1 < len(t.plan) and t.plan[n + 1] != host and len(a.f) * MS < 20000: at.reply = {"type": "error", "retry": True, "error": f"nghi thiếu chữ ({len(r['text'])} ký tự)"}; break
                        r["nghi_thieu"] = True
                    self.deliver(t, r)
                if at.clean: break  # xét sau at.reply: hai tin có thể về cùng lúc
                if at.reply: limit = min(limit or 1e18, now() + 12)
                if p.error and not at.reply: raise Fail(p.error, retry=True)
                if not at.mic and not at.reply and not t.learn and now() - t_begin > 15: raise Fail("trang không phản hồi", retry=True)
                if limit and now() > limit:
                    if t.result.done(): break
                    raise Fail("hết giờ chờ trang", retry=True)
                try: await asyncio.wait_for(wake.wait(), 0.025)
                except asyncio.TimeoutError: pass
                wake.clear()
            if not t.result.done():
                m = at.reply if at.reply and at.reply["type"] == "error" else {"error": "trang kết thúc bất thường", "retry": True}
                end = now() + 6
                p.close()
                while not at.clean and now() < end:  # để trang dọn xong rồi mới thử lại
                    await self.send(type="tick", id=at.id, host=host, want="cancel")
                    try: await asyncio.wait_for(wake.wait(), 0.03)
                    except asyncio.TimeoutError: pass
                    wake.clear()
                raise Fail(m["error"], retry=m.get("retry", False))
        except Fail:
            await self.send(type="tick", id=at.id, host=host, want="cancel"); raise
        finally:
            p.close(); self.at = None
            await asyncio.to_thread(p.join, 1)

    def pack(self, t, at, m, t_begin, backlog):
        r = {k: m.get(k) for k in ("type", "text", "recipe", "warn", "api", "uses", "audioContext", "chot") if m.get(k)}
        r["text"] = no_dot(r.get("text", "")); r["trang"] = at.host
        r["ms"] = {**m.get("ms", {}), "mo_mic": round((at.t_mic - t_begin) * 1000) if at.t_mic else None, "ton_dong": backlog,
                   "xa": round((at.t_end - t.t_stop) * 1000) if at.t_end and t.t_stop else None,
                   "thu_them": round((t.t_closed - t.t_stop) * 1000) if t.t_closed and t.t_stop else None}
        r["nen_giong"] = [round(t.audio.floor), round(t.audio.top)]
        r["bo_im_lang_ms"] = at.player.skipped * MS
        r["nhip_chu"] = round(len(r["text"]) / max(0.5, t.audio.n_loud * MS / 1000), 1)  # ký tự trên giây có tiếng
        gaps = at.player.gaps + getattr(at.player, "page_gaps", 0)  # PagePlayer
        if gaps: r["hut_tieng"] = gaps
        if t.input == "page": r["dau_vao"] = "page"; r["dem_trang_ms"] = [round(f(at.player.lead or [0])) for f in (min, max)]; r["mo_khoa"] = m.get("mo_khoa"); r["dem_dat_ms"], r["hut_luc_im"] = at.player.want, at.player.quiet_gaps
        if at.host != t.plan[0]: r["chuyen_trang"] = f"{t.plan[0]} -> {at.host}"
        r["so_doan"] = at.segments; return r

    def deliver(self, t, r):
        t.finish(r); log(f"✓ {r['trang']}  {r['ms'].get('tong', 0) / 1000:.2f} giây  {r['text']}"); self.last = r; self.failed.pop(r["trang"], None)
        try:  # chỉ ghi số đo, không ghi nội dung nói
            STATS.parent.mkdir(parents=True, exist_ok=True)
            with STATS.open("a") as f: f.write(json.dumps({"luc": int(time.time()), "trang": r["trang"], "giay_noi": r["giay_noi"], "so_doan": r["so_doan"], "nhip": r["nhip_chu"], "nen_giong": r["nen_giong"], "chot": r.get("chot"), "ms": r["ms"]}) + "\n")
        except OSError: pass

    # ---------- lệnh ----------
    def plan(self, site):
        if not self.tabs and now() - self.lost > 10: raise Fail("tiện ích chưa kết nối (đã nạp ở chrome://extensions và chạy `open` chưa?)")
        if site:
            h = host_of(site)
            if self.tabs and h not in self.tabs and now() - self.reloading.get(h, -99) > 15: raise Fail(f"chưa mở tab {h}; đang có: {', '.join(self.tabs)}")
            return [h, h]
        # Trang vừa hỏng trong 10 phút qua thì để sau cùng, còn lại theo thứ tự ưu tiên.
        ok = sorted(self.tabs or PREFER[:1], key=lambda h: (self.failed.get(h, -1e9) > now() - 600, self.tabs.get(h, {}).get("ready") is False, PREFER.index(h) if h in PREFER else 99))
        return ok if len(ok) > 1 else ok * 2

    async def begin(self, op, site, file, input=None):
        t = Turn(self.plan(site)[:1 if op in ("learn", "trace") else None], file, op == "learn", op == "trace", input)
        if not file:
            t.mic = await asyncio.to_thread(real_mic)
            if self.rec: raise Fail("đang thu một lượt khác")
        if op != "retry": self.rec = t
        if op == "start": log("● đang nghe")
        self.last_turn = t
        t.tasks = [asyncio.create_task(self.capture(t)), asyncio.create_task(self.drive(t))]
        return t

    async def command(self, c):
        op, site = c["op"], c.get("site")
        if op == "status":
            return {"type": "status", "tien_ich": bool(self.conns), "ban_tien_ich": self.ext, "tab": self.tabs, "dang_thu": bool(self.rec), "dang_xu_ly": bool(self.at)}
        if op == "last": return self.last or {"type": "error", "error": "chưa có lượt nào"}
        if op in ("start", "file", "learn", "trace"):
            if self.rec: raise Fail("đang thu một lượt khác")
            t = await self.begin(op, site, c.get("file"), c.get("input"))
            return {"type": "ok"} if op == "start" else await t.result
        if op in ("stop", "cancel"):
            t = self.rec
            if not t or (op == "stop" and t.file): raise Fail("chưa bắt đầu")  # nhả phím không được cắt ngang một lượt đọc từ file
            self.rec = None; t.cancelled = op == "cancel"; t.end()
            return await t.result
        if op == "retry":  # phát lại lượt vừa rồi, ví dụ sang trang khác
            old = self.last_turn
            if not old or not old.audio.closed: raise Fail("chưa có lượt nào để phát lại")
            t = Turn(self.plan(site), input=c.get("input")); t.audio = old.audio; t.end(); self.last_turn = t
            await self.drive(t); return await t.result
        if op in ("inspect", "forget"):
            if self.at: raise Fail("đang bận")
            h = self.plan(site)[0]; wake = asyncio.Event(); self.seq += 1; at = self.at = Attempt(self.seq, h, None, wake)
            try:
                await self.send(type=op, id=at.id, host=h); await asyncio.wait_for(wake.wait(), 5)
                return at.reply or {"type": "error", "error": "trang không trả lời"}
            except asyncio.TimeoutError: raise Fail("trang không trả lời")
            finally: self.at = None
        if op == "key":  # chẩn đoán: gửi một phím thật vào ô nhập của trang
            h = self.plan(site)[0]; await self.send(type="focus", id=0, host=h); await asyncio.sleep(0.1); await self.key(h, c["file"]); return {"type": "ok"}
        raise Fail(f"lệnh lạ: {op}")

    async def on_cli(self, r, w):
        try: res = await self.command(json.loads(await r.readline()))
        except Exception as e: res = {"type": "error", "error": str(e) or repr(e)}
        try: w.write(json.dumps(res).encode() + b"\n"); await w.drain()
        except ConnectionError: pass
        w.close()

    async def serve(self):
        from websockets.asyncio.server import serve
        quit_ = asyncio.Event()
        for s in (signal.SIGINT, signal.SIGTERM): asyncio.get_running_loop().add_signal_handler(s, quit_.set)
        # Chỉ nhận đúng tiện ích này: trang web bất kỳ cũng có thể thử nối tới 127.0.0.1.
        async with serve(self.on_ws, "127.0.0.1", PORT, origins=[f"chrome-extension://{EXT_ID}"], compression=None):
            destroy_mic(); create_mic()
            SOCK.unlink(missing_ok=True); old = os.umask(0o177)
            srv = await asyncio.start_unix_server(self.on_cli, SOCK, limit=1 << 20); os.umask(old)
            async def ping():
                while True:
                    await asyncio.sleep(15)
                    for ws in list(self.conns):  # giữ service worker không ngủ
                        try: await ws.send('{"type":"ping"}')
                        except Exception: pass
            k = asyncio.create_task(ping()); log("voice-bridge sẵn sàng")
            try: await quit_.wait()
            finally: k.cancel(); srv.close(); SOCK.unlink(missing_ok=True); destroy_mic(); log("đã tắt voice-bridge")


def only_one():
    """Chặn server thứ hai. Phải giữ tệp trả về tới khi tắt: đóng nó là nhả khóa."""
    lock = open(str(SOCK) + ".lock", "w")
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError: sys.exit("voice-bridge đang chạy rồi")
    return lock


if __name__ == "__main__":
    lock = only_one()
    asyncio.run(Daemon().serve())
