#!/bin/bash
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
mkdir -p "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
if grep -qE 'kanebo\.mode=(lxqt|calamares)' /proc/cmdline; then
  export QT_QPA_PLATFORM=xcb XDG_CURRENT_DESKTOP=LXQt DISPLAY=:0
  exec dbus-run-session -- startx /usr/local/bin/kanebo-lxqt-session.sh -- -keeptty
else
  exec /usr/local/bin/kanebo-install
fi
