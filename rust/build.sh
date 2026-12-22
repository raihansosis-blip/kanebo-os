#!/usr/bin/env bash
# Build the Rust helpers and copy the release binaries into the ISO profile.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT/rust"

cargo build --release --locked

BIN="$ROOT/rust/target/release"
PROFILE="$ROOT/kanebo-profile/airootfs"
MAC="$PROFILE/usr/share/kanebo/MacShell"

install -Dm755 "$BIN/kanebo-fetch" "$PROFILE/usr/local/bin/kanebo-fetch"
install -Dm755 "$BIN/kanebo-boot-mode" "$PROFILE/usr/local/bin/kanebo-boot-mode"
install -Dm755 "$BIN/genius-lyrics" "$MAC/MacShell/genius-lyrics"
install -Dm755 "$BIN/genius-lyrics" "$MAC/MacLock/genius-lyrics"
install -Dm755 "$BIN/spotify-canvas" "$MAC/MacLock/spotify-canvas"
install -Dm755 "$BIN/fixfont" "$MAC/MacShell/fixfont"
install -Dm755 "$BIN/macshell-make-sounds" "$MAC/hypr-macshell/scripts/macshell-make-sounds"
install -Dm755 "$BIN/enable-sleep-lock" "$MAC/MacLock/enable-sleep-lock"

# Keep the distributable scripts archive in sync with hypr-macshell/scripts.
python3 - "$MAC/hypr-macshell/scripts" "$MAC/hypr-macshell/scripts.zip" <<'PY'
import os, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(dst, "w") as z:
    info = zipfile.ZipInfo("scripts/")
    info.external_attr = (0o040755 << 16) | 0x10
    z.writestr(info, "")
    for name in sorted(os.listdir(src)):
        path = os.path.join(src, name)
        if not os.path.isfile(path):
            continue
        info = zipfile.ZipInfo("scripts/" + name)
        info.external_attr = (0o100755 << 16)
        with open(path, "rb") as f:
            z.writestr(info, f.read())
PY

echo "Rust helpers installed into kanebo-profile/airootfs/"
