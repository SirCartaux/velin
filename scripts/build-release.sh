#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=env.sh
source "${SCRIPT_DIR}/env.sh"
cd "${VELIN_ROOT}"

if [[ ! -d "${RUSTUP_HOME:-.none}" || ! -x "${QT_ROOT:-.none}/bin/qmake" ]]; then
    echo "Entwicklungsumgebung unvollständig. Zuerst ./scripts/bootstrap-macos.sh ausführen." >&2
    exit 1
fi

printf '\n=== Release-Konfiguration ===\n'
cmake --preset macos-release

printf '\n=== Release-Build ===\n'
cargo build --workspace --release --locked
cmake --build --preset macos-release --parallel

printf '\n=== Release-Tests ===\n'
ctest --preset macos-release --output-on-failure

printf '\n=== Release-Artefakte ===\n'
printf 'Qt-Quick-Anwendung: %s\n' "${VELIN_ROOT}/build/macos-release/apps/velin-desktop/Vélin.app"
printf 'Rust-Brücke:        %s\n' "${VELIN_ROOT}/build/cargo/release/libvelin_ui_bridge.a"
printf 'Fixture-Generator:  %s\n' "${VELIN_ROOT}/build/cargo/release/velin-fixturegen"
printf 'Benchmark:          %s\n' "${VELIN_ROOT}/build/cargo/release/velin-bench"
printf 'Modellbenchmark:    %s\n' "${VELIN_ROOT}/build/cargo/release/velin-model-bench"
printf 'CLI-Gerüst:         %s\n' "${VELIN_ROOT}/build/cargo/release/velin"

printf '\n=== Eigenständige App ===\n'
./scripts/package-macos.sh
