# Một bản Ubuntu GNOME sạch để chạy `probe.py` và `e2e.py`: gnome-shell, máy chủ âm thanh đúng của bản đó, ffmpeg, Chrome for Testing.
ARG UBUNTU=22.04
FROM ubuntu:${UBUNTU}
ARG UBUNTU
ARG CHROME_VERSION
ENV DEBIAN_FRONTEND=noninteractive CHROME=/opt/chrome-linux64/chrome
# Ubuntu 22.04 còn PulseAudio và tên gói ALSA cũ.
RUN if [ "$UBUNTU" = 22.04 ]; then audio=pulseaudio alsa=libasound2; else audio="pipewire wireplumber pipewire-pulse" alsa=libasound2t64; fi \
    && apt-get update && apt-get install -y --no-install-recommends \
    gnome-shell gnome-settings-daemon gsettings-desktop-schemas dbus libglib2.0-bin libgl1-mesa-dri libegl-mesa0 pipewire procps \
    python3 python3-gi python3-dbusmock gir1.2-gtk-4.0 fonts-dejavu-core $audio pulseaudio-utils ffmpeg curl ca-certificates unzip \
    libnss3 libatk1.0-0 libatk-bridge2.0-0 libcups2 libgbm1 libxkbcommon0 libxcomposite1 libxdamage1 libxrandr2 $alsa
RUN curl -fsSL --proto '=https' -o /tmp/chrome.zip "https://storage.googleapis.com/chrome-for-testing-public/$CHROME_VERSION/linux64/chrome-linux64.zip" \
    && unzip -q /tmp/chrome.zip -d /opt && rm /tmp/chrome.zip
# Người dùng thường mang UID 1000; 22.04 chưa có sẵn.
RUN getent passwd 1000 >/dev/null || useradd --create-home --uid 1000 tester
