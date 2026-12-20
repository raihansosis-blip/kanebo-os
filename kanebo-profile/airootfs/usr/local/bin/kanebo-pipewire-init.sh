#!/bin/bash
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
mkdir -p "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && command -v dbus-launch >/dev/null 2>&1; then
  eval "$(dbus-launch --sh-syntax)"
  export DBUS_SESSION_BUS_ADDRESS
fi
pkill -x pulseaudio 2>/dev/null || true
pgrep -u "$(id -u)" -x pipewire >/dev/null 2>&1 || setsid pipewire >/tmp/pipewire.log 2>&1 < /dev/null &
sleep 0.5
pgrep -u "$(id -u)" -x wireplumber >/dev/null 2>&1 || setsid wireplumber >/tmp/wireplumber.log 2>&1 < /dev/null &
sleep 0.5
pgrep -u "$(id -u)" -x pipewire-pulse >/dev/null 2>&1 || setsid pipewire-pulse >/tmp/pipewire-pulse.log 2>&1 < /dev/null &
sleep 0.5
