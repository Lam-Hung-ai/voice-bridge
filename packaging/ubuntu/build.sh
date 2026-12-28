#!/bin/bash
# Dựng gói .deb cho Ubuntu GNOME. Chạy trên Ubuntu cũ nhất còn hỗ trợ (22.04), để gói cài được trên mọi bản mới hơn.
# Kết quả ở target/release/bundle/deb.
set -euo pipefail
cd "$(dirname "$0")/../.."

gnome/build.sh target/gnome
cargo build --release --locked -p voice-bridge-engine
pnpm install --frozen-lockfile
pnpm tauri build --bundles deb --config packaging/ubuntu/tauri.conf.json
