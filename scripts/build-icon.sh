#!/usr/bin/env bash
# Erzeugt resources/icon/velin.icns aus der Zeichnung velin.svg.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../resources/icon"
WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT
mkdir "${WORK}/velin.iconset"
sips -s format png velin.svg --out "${WORK}/voll.png" >/dev/null
for size in 16 32 128 256 512; do
    sips -z "${size}" "${size}" "${WORK}/voll.png" \
        --out "${WORK}/velin.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z "$((size * 2))" "$((size * 2))" "${WORK}/voll.png" \
        --out "${WORK}/velin.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns "${WORK}/velin.iconset" --output velin.icns
