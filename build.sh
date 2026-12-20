#!/usr/bin/env bash
# Build Kanebo OS ISO from the archiso profile.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROFILE="$ROOT/kanebo-profile"
WORKDIR="${WORKDIR:-$ROOT/work}"
OUTDIR="${OUTDIR:-$ROOT/out}"

if [[ ${EUID} -ne 0 ]]; then
  exec sudo --preserve-env=WORKDIR,OUTDIR "$0" "$@"
fi

mkdir -p "$WORKDIR" "$OUTDIR"
exec mkarchiso -v -w "$WORKDIR" -o "$OUTDIR" "$PROFILE"
