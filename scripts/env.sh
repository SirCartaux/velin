#!/usr/bin/env bash
# Projektlokale Toolchain-Umgebung. Dieses Skript wird von den anderen
# Skripten gesourct und verändert keine Systeminstallation.

if [[ -z "${VELIN_ROOT:-}" ]]; then
    VELIN_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
fi
export VELIN_ROOT

if [[ -d "${VELIN_ROOT}/.tools/rustup" ]]; then
    export RUSTUP_HOME="${VELIN_ROOT}/.tools/rustup"
    export CARGO_HOME="${VELIN_ROOT}/.tools/cargo"
fi

if [[ -d "${VELIN_ROOT}/.tools/Qt/6.8.3/macos" ]]; then
    export QT_ROOT="${VELIN_ROOT}/.tools/Qt/6.8.3/macos"
fi

if [[ -d "${VELIN_ROOT}/.tools/venv/bin" ]]; then
    export PATH="${VELIN_ROOT}/.tools/venv/bin:${PATH}"
fi
