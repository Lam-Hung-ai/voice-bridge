#!/bin/bash
# Thử trên một bản Ubuntu sạch, trong container: gnome/test/in-docker.sh <bản Ubuntu> <gói .deb> <thư mục tiện ích đã dựng>
# Chạy lần lượt: tiện ích một mình (probe.py), cả đường ống với `vbctl serve`, rồi với chính ứng dụng (e2e.py).
set -euo pipefail
repository=$(realpath "$(dirname "$0")/../..")
ubuntu=$1 package=$(realpath "$2") extensions=$(realpath "$3")
image=voice-bridge-gnome-test:$ubuntu

docker build --quiet --build-arg UBUNTU="$ubuntu" --build-arg CHROME_VERSION="${CHROME_VERSION:-159.0.8154.112}" \
  -t "$image" "$repository/gnome/test"
mounts=(-v "$package:/package.deb:ro" -v "$extensions:/work/extensions:ro" -v "$repository/gnome:/work/gnome:ro" -v "$repository/test/www:/work/test/www:ro")
# CHROME của ảnh đi theo qua `env`.
as_user='setpriv --reuid=1000 --regid=1000 --clear-groups env HOME=/tmp bash /work/gnome/test/run.sh'

echo "== Ubuntu $ubuntu: tiện ích GNOME"
timeout 600 docker run --rm "${mounts[@]}" "$image" bash -c "$as_user /work/extensions"
for mode in "" app; do
  echo "== Ubuntu $ubuntu: cả đường ống ${mode:+trong ứng dụng}"
  timeout 600 docker run --rm "${mounts[@]}" "$image" bash -c "
    { apt-get update -qq && apt-get install -y -qq /package.deb; } >/tmp/apt.log 2>&1 || { tail -15 /tmp/apt.log; exit 1; }
    $as_user --installed /work/gnome/test/e2e.py $mode"
done
