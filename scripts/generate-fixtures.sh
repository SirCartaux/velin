#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=env.sh
source "${SCRIPT_DIR}/env.sh"
cd "${VELIN_ROOT}"

if [[ ! -d "${RUSTUP_HOME:-.none}" ]]; then
    echo "Rust-Toolchain fehlt. Zuerst ./scripts/bootstrap-macos.sh ausführen." >&2
    exit 1
fi

cargo run --release --locked \
    --package velin-testkit --bin velin-fixturegen -- \
    --profile all \
    --out "${VELIN_ROOT}/fixtures/generated" \
    --summary "${VELIN_ROOT}/fixtures/P03_MANIFEST.tsv"
