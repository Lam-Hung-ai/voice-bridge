#!/usr/bin/env bash
# Dựng mọi biểu tượng của ứng dụng và extension từ icon.svg, icon-nho.svg. Cần rsvg-convert, magick và pnpm install.
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
app=.. ext=../../../ext/icons
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
ve() { rsvg-convert -w "$2" -h "$2" "$1" -o "$3"; } # ve <nguồn> <cỡ> <tệp ra>

for n in 16 24 32; do ve icon-nho.svg $n "$tmp/$n.png"; done
for n in 48 64 128 256; do ve icon.svg $n "$tmp/$n.png"; done
cp "$tmp/32.png" $app/32x32.png
cp "$tmp/128.png" $app/128x128.png
cp "$tmp/256.png" "$app/128x128@2x.png"
# Cỡ 32 đứng đầu cho cửa sổ lúc phát triển. Cỡ 256 phải nén PNG mà magick không làm được, nên ghép tay vào cuối.
magick "$tmp"/{32,16,24,48,64}.png "$tmp/nho.ico"
python3 -I - "$tmp/nho.ico" "$tmp/256.png" $app/icon.ico <<'PY'
import struct, sys
nho, png = open(sys.argv[1], "rb").read(), open(sys.argv[2], "rb").read()
n = struct.unpack_from("<H", nho, 4)[0]
muc = [list(struct.unpack_from("<4B2H2I", nho, 6 + 16 * i)) for i in range(n)]  # 8 trường, trường cuối là vị trí dữ liệu
hinh = [nho[m[7]:m[7] + m[6]] for m in muc] + [png]
muc.append([0, 0, 0, 0, 1, 32, len(png), 0])  # rộng, cao ghi 0 nghĩa là 256
cho = 6 + 16 * len(muc)
with open(sys.argv[3], "wb") as f:
    f.write(struct.pack("<3H", 0, 1, len(muc)))
    for m, h in zip(muc, hinh):
        m[7] = cho
        cho += len(h)
        f.write(struct.pack("<4B2H2I", *m))
    f.writelines(hinh)
PY
(cd ../../.. && pnpm --silent tauri icon src-tauri/icons/nguon/icon.svg -o "$tmp/tauri") >"$tmp/log" 2>&1 || { cat "$tmp/log"; exit 1; }
cp "$tmp/tauri/icon.icns" $app/icon.icns

mkdir -p $ext
cp "$tmp/16.png" "$tmp/32.png" "$tmp/48.png" $ext/
# Chrome Web Store: hình 96 điểm ảnh, chừa 16 điểm trong suốt mỗi bên. https://developer.chrome.com/docs/webstore/images
sed 's/viewBox="0 0 512 512"/viewBox="-42.667 -42.667 597.333 597.333"/' icon.svg >"$tmp/store.svg"
ve "$tmp/store.svg" 128 $ext/128.png
