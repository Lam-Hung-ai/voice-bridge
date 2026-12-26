#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=13"]
# ///
"""Tạo golden.json từ daemon.py, để golden.rs so bản Rust với bản Python từng khung. Bỏ cùng lúc với daemon.py."""
import json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parents[2]))
import daemon as D

def signal(n):
    """Chỉ dùng số nguyên, để hai ngôn ngữ tạo ra đúng cùng một tín hiệu: ù trầm, tiếng ồn, và vài đoạn "nói" to nhỏ khác nhau."""
    x, out = 1, []
    talk = [(30, 75, 6000), (95, 100, 2500), (140, 190, 9000), (196, 230, 1200), (300, 340, 7000)]
    for f in range(n):
        amp = next((a for lo, hi, a in talk if lo <= f % 400 < hi), 0); s = []
        for i in range(960):
            t = f * 960 + i; x = (x * 1103515245 + 12345) % 2**31
            hum = abs(t % 960 - 480) * 3 - 720; tone = amp if t % 80 < 40 else -amp
            s.append(max(-32768, min(32767, hum + tone + x // 65536 % 241 - 120 + 300)))
        out.append(D.array.array("h", s).tobytes())
    return out

frames = signal(460); a = D.Audio(); levels = []
for i, f in enumerate(frames):
    a.add(f)
    if i % 10 == 9: levels.append([round(a.lv[-1], 6), round(a.thr, 6), a.last_loud + 1, a.n_loud])

(HERE / "golden.json").write_text(json.dumps({"levels": levels}, separators=(",", ":")) + "\n")
