#!/bin/bash
set -e
systemctl --global enable pipewire.service pipewire-pulse.service wireplumber.service 2>/dev/null || true
chmod 755 /usr/local/bin/kanebo-install \
          /usr/local/bin/kanebo-install-gui.sh \
          /usr/local/bin/kanebo-boot-mode.sh \
          /usr/local/bin/kanebo-lxqt-session.sh \
          /usr/local/bin/kanebo-pipewire-init.sh \
          /usr/local/bin/kanebo-fetch 2>/dev/null || true
chmod 755 /root/Desktop/kanebo-install.desktop 2>/dev/null || true
chmod 644 /usr/share/backgrounds/kanebo.jpg 2>/dev/null || true
ln -sf kanebo-fetch /usr/local/bin/fastfetch 2>/dev/null || true
