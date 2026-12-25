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

section() {
    printf '\n=== %s ===\n' "$1"
}

section "Rust-Formatierung"
cargo fmt --all -- --check

section "Rust-statische Analyse (clippy)"
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

section "Lizenzprüfung der Rust-Abhängigkeiten"
python3 scripts/audit-licenses.py

section "Schriften"
python3 scripts/validate-fonts.py

section "Anforderungsregister"
python3 scripts/validate-requirements.py

section "C++-Formatierung"
CPP_FILES=(
    crates/velin-ui-bridge/include/velin/ui_bridge.h
    apps/velin-desktop/src/main.cpp
    apps/velin-desktop/src/ScorePage.cpp
    apps/velin-desktop/src/ScorePage.h
    apps/velin-desktop/src/PianoOutput.cpp
    apps/velin-desktop/src/PianoOutput.h
    apps/velin-desktop/src/VelinBridge.cpp
    apps/velin-desktop/src/VelinBridge.h
    tests/qt_bridge_integration_test.cpp
)
if command -v clang-format >/dev/null 2>&1; then
    clang-format --dry-run --Werror "${CPP_FILES[@]}"
else
    xcrun clang-format --dry-run --Werror "${CPP_FILES[@]}"
fi

section "CMake konfigurieren und bauen"
cmake --preset macos-debug
cmake --build --preset macos-debug --parallel

section "C++-Static-Analyzer"
python3 scripts/analyze-cpp.py --build-dir build/macos-debug

section "QML-Lint"
QML_LINT_OUTPUT="$("${QT_ROOT}/bin/qmllint" -I apps/velin-desktop/lint apps/velin-desktop/qml/Main.qml 2>&1)"
if [[ -n "${QML_LINT_OUTPUT}" ]]; then
    printf '%s\n' "${QML_LINT_OUTPUT}" >&2
    echo "qmllint meldet Befunde." >&2
    exit 1
fi

section "Automatisierte Testserie"
ctest --preset macos-debug --output-on-failure

printf '\nAlle Prüfungen erfolgreich.\n'
