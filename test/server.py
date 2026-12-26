#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=13"]
# ///
"""DỰ PHÒNG, dùng cho run.py. Bản chính: crates/e2e/src/site.rs.
Trang chat giả. "Nhận dạng" bằng cách đo cao độ: mỗi từ là một nốt, nên biết chính xác từ nào mất và mất bao nhiêu ms đầu/cuối."""
import array, asyncio, functools, http.server, json, os, subprocess, sys, threading, urllib.parse
from websockets.asyncio.server import serve
WORDS = {400: "ba", 600: "bon", 800: "nam", 1000: "sau", 1250: "bay", 1550: "tam"}
PORT, LOG = int(sys.argv[1]), sys.argv[2]
W = os.path.join(os.path.dirname(os.path.abspath(__file__)), "www")

class Asr:
    def __init__(s, rate): s.n = rate // 100; s.buf = []; s.runs = []; s.cur = None; s.len = 0
    def feed(s, x):  # khung 10 ms, đếm số lần đổi dấu
        s.buf += x; n = s.n
        while len(s.buf) >= 2 * n:
            w = s.buf[:2 * n]; del s.buf[:n]
            k = None
            if max(map(abs, w)) > 0.06:
                f = sum((a < 0) != (b < 0) for a, b in zip(w, w[1:])) * 25; k = min(WORDS, key=lambda v: abs(v - f)); k = k if abs(k - f) < 90 else -1
            if k == s.cur: s.len += 1
            else: s.end(); s.cur, s.len = k, 1
    def end(s):
        if s.cur and s.cur > 0 and s.len >= 3: s.runs.append((WORDS[s.cur], s.len * 10))
    def text(s, last=True): return " ".join([w for w, _ in s.runs] + ([WORDS[s.cur]] if last and s.cur and s.cur > 0 and s.len >= 3 else []))
    def log(s):
        s.end(); s.cur = None
        with open(LOG, "a") as f: f.write(json.dumps({"n": len(s.runs), "dau": s.runs[0][1] if s.runs else 0, "cuoi": s.runs[-1][1] if s.runs else 0}) + "\n")
        return s.text()

class H(http.server.SimpleHTTPRequestHandler):
    def log_message(s, *a): pass
    def do_POST(s):
        d = s.rfile.read(int(s.headers["content-length"])); args = []
        if d[:4] == b"F32 ": h, d = d.split(b"\n", 1); args = ["-f", "f32le", "-ar", h.split()[1].decode(), "-ac", "1"]
        o = subprocess.run(["ffmpeg", "-loglevel", "error", *args, "-i", "-", "-f", "f32le", "-ar", "16000", "-ac", "1", "-"], input=d, capture_output=True).stdout
        a = Asr(16000); a.feed(list(array.array("f", o[:len(o) // 4 * 4]))); r = a.log().encode()
        s.send_response(200); s.send_header("content-length", str(len(r))); s.end_headers(); s.wfile.write(r)

async def ws(c):
    q = dict(urllib.parse.parse_qsl(urllib.parse.urlparse(c.request.path).query)); a = Asr(int(q["rate"])); seen = ""
    async for m in c:
        if isinstance(m, str): break
        a.feed(list(array.array("f", m)))
        if int(q.get("interim", 0)) and a.text() != seen: seen = a.text(); await c.send(json.dumps({"text": seen}))
    await asyncio.sleep(int(q.get("final", 0)) / 1000)
    t = a.log() + ("." if "cham" in q else ""); w = t.split()
    if "fix" in q and len(w) > 2:  # bản sửa cuối về trễ
        await c.send(json.dumps({"text": " ".join(w[:-2])})); await asyncio.sleep(int(q["fix"]) / 1000)
    await c.send(json.dumps({"text": t, "final": True}))
    if int(q.get("bao", 0)): await c.send(json.dumps({"type": "xong", "ok": True}))
    if "sau" in q: await asyncio.sleep(int(q["sau"]) / 1000); await c.send(json.dumps({"text": t + " tam"}))  # chữ còn đến sau cả tin báo xong
async def main():
    async def slow(c, r): await asyncio.sleep(int(dict(urllib.parse.parse_qsl(urllib.parse.urlparse(r.path).query)).get("conn", 0)) / 1000)
    async with serve(ws, "127.0.0.1", PORT + 1, process_request=slow, compression=None): await asyncio.Future()
threading.Thread(target=http.server.ThreadingHTTPServer(("127.0.0.1", PORT), functools.partial(H, directory=W)).serve_forever, daemon=True).start()
asyncio.run(main())
