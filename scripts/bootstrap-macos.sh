#!/usr/bin/env bash
set -euo pipefail

VELIN_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${VELIN_ROOT}"

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "Dieses Bootstrap-Skript ist für macOS bestimmt." >&2
    exit 1
fi
if [[ "$(uname -m)" != "arm64" ]]; then
    echo "Die Erstauslieferung ist für Apple Silicon vorgesehen; gefunden: $(uname -m)." >&2
    exit 1
fi

for tool in python3 rustup cmake make clang; do
    if ! command -v "${tool}" >/dev/null 2>&1; then
        echo "Benötigtes Werkzeug fehlt: ${tool}" >&2
        exit 1
    fi
done

mkdir -p .tools/rustup .tools/cargo .tools/home

export RUSTUP_HOME="${VELIN_ROOT}/.tools/rustup"
export CARGO_HOME="${VELIN_ROOT}/.tools/cargo"

if ! rustup toolchain list | grep -q '^1\.99\.0'; then
    rustup toolchain install 1.99.0 \
        --profile minimal \
        --component rustfmt \
        --component clippy \
        --no-self-update
fi

RUSTUP_TOOLCHAIN=1.99.0 rustc --version
RUSTUP_TOOLCHAIN=1.99.0 cargo --version

if [[ ! -x ".tools/Qt/6.8.3/macos/bin/qmake" ]]; then
    if [[ ! -x ".tools/venv/bin/aqt" ]]; then
        python3 -m venv .tools/venv
        PIP_NO_CACHE_DIR=1 .tools/venv/bin/python -m pip install \
            --disable-pip-version-check \
            --requirement scripts/requirements-bootstrap.txt
    fi

    echo "Installiere Qt 6.8.3 (macOS clang_64) nach .tools/Qt ..."
    (
        cd .tools
        HOME="${VELIN_ROOT}/.tools/home" \
            "${VELIN_ROOT}/.tools/venv/bin/aqt" install-qt \
            mac desktop 6.8.3 clang_64 \
            --outputdir "${VELIN_ROOT}/.tools/Qt"
    )
fi

if [[ ! -x ".tools/Qt/6.8.3/macos/bin/qmake" ]]; then
    echo "Qt 6.8.3 wurde nicht installiert." >&2
    exit 1
fi

.tools/Qt/6.8.3/macos/bin/qmake -v
cmake --version | head -1
clang++ --version | head -1

if ! xcrun clang-format --version >/dev/null 2>&1; then
    echo "Warnung: clang-format wurde nicht gefunden; die Formatprüfung benötigt es." >&2
fi

cat <<'EOF'

Bootstrap abgeschlossen.

Lokale Toolchain:
  Rust 1.99.0        .tools/rustup
  Cargo-Cache        .tools/cargo
  Qt 6.8.3           .tools/Qt/6.8.3/macos

Nächste Schritte:
  ./scripts/check.sh
  ./scripts/build-release.sh
  ./scripts/generate-fixtures.sh
EOF
