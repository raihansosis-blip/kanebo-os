#!/usr/bin/env bash
# Build the Kanebo dwm/dwl packages and copy them into the ISO profile.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
PKGDEST="${PKGDEST:-$ROOT/../kanebo-profile/airootfs/usr/share/kanebo/packages}"
mkdir -p "$PKGDEST"

for pkg in dwm dwl; do
  echo ">>> Building $pkg..."
  (cd "$ROOT/$pkg" && PKGDEST="$PKGDEST" makepkg -f --noconfirm --cleanbuild)
done

ls -lh "$PKGDEST"/dwm-*.pkg.tar.zst "$PKGDEST"/dwl-*.pkg.tar.zst
