#!/bin/bash
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
mkdir -p "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"

/usr/local/bin/kanebo-pipewire-init.sh >/dev/null 2>&1 || true
xsetroot -solid "#1e1e2e" 2>/dev/null || true

/usr/bin/startlxqt &
LXQT_PID=$!

(
  sleep 3
  mkdir -p /root/.config/pcmanfm-qt/lxqt
  if [ -f /usr/share/backgrounds/kanebo.jpg ]; then
    cat > /root/.config/pcmanfm-qt/lxqt/settings.conf <<'CONF'
[Desktop]
Wallpaper=/usr/share/backgrounds/kanebo.jpg
WallpaperMode=zoom
CONF
    cat > /root/.config/pcmanfm-qt/lxqt/desktop-items-0.conf <<'CONF'
[*]
wallpaper=/usr/share/backgrounds/kanebo.jpg
wallpaper_mode=zoom
CONF
    pcmanfm-qt --set-wallpaper /usr/share/backgrounds/kanebo.jpg --wallpaper-mode zoom >/dev/null 2>&1 || true
  fi
  pgrep -x pcmanfm-qt >/dev/null 2>&1 || pcmanfm-qt --desktop >/dev/null 2>&1 &
) &

wait "$LXQT_PID"
