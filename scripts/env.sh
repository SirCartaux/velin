#!/usr/bin/env bash
# Projektlokale Toolchain-Umgebung. Dieses Skript wird von den anderen
# Skripten gesourct und verändert keine Systeminstallation.

# Resolve this file, even when sourced by zsh or from a different directory.
if [[ -n "${ZSH_VERSION:-}" ]]; then
    _velin_source="${(%):-%x}"
else
    _velin_source="${BASH_SOURCE[0]}"
fi
VELIN_ROOT="$(cd -- "$(dirname -- "${_velin_source}")/.." && pwd)"
unset _velin_source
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
