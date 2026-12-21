#!/bin/bash
set -e
chmod 755 /usr/local/bin/kanebo-install \
          /usr/local/bin/kanebo-boot-mode.sh \
          /usr/local/bin/kanebo-fetch 2>/dev/null || true
chmod 644 /usr/share/backgrounds/kanebo.jpg 2>/dev/null || true
ln -sf kanebo-fetch /usr/local/bin/fastfetch 2>/dev/null || true
