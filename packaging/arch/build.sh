#!/bin/bash
# Dựng gói Arch từ đúng một commit, không lấy gì đang sửa dở trong thư mục làm việc.
#   packaging/arch/build.sh [commit] [tùy chọn của makepkg...]
# Kết quả nằm ở target/arch, kèm SHA256SUMS.
set -euo pipefail
cd "$(dirname "$0")/../.."

commit=$(git rev-parse --verify "${1:-HEAD}^{commit}")
shift || true
out=$PWD/target/arch
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXX")
trap 'rm -rf "$work"' EXIT

git archive "$commit" packaging/arch | tar -x -C "$work" --strip-components=2
packaged=$(bash -c 'source "$1" && echo "$pkgver"' _ "$work/PKGBUILD")
version=$(git show "$commit:Cargo.toml" | sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p')
if [[ $packaged != "$version" ]]; then
  echo "PKGBUILD ghi bản $packaged, còn Cargo.toml ghi $version" >&2
  exit 1
fi
git archive --prefix="voice-bridge-$version/" -o "$work/voice-bridge-$version.tar.gz" "$commit"

rm -f "$out"/*.pkg.tar.zst "$out/SHA256SUMS"
(cd "$work" && PKGDEST=$out PKGEXT=.pkg.tar.zst makepkg --force "$@")
cd "$out"
sha256sum -- *.pkg.tar.zst | tee SHA256SUMS
