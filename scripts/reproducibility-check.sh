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

safe_remove() {
    local path="$1"
    case "${path}" in
        "${VELIN_ROOT}"/build/*)
            rm -rf -- "${path}"
            ;;
        *)
            echo "Unerwarteter Löschpfad: ${path}" >&2
            exit 1
            ;;
    esac
}

fail() {
    echo "Reproduzierbarkeitsprüfung fehlgeschlagen: $*" >&2
    exit 1
}

printf '\n=== Rust-Release-Build ===\n'
cargo build --workspace --release --locked

printf '\n=== Zwei getrennte Cargo-Targets für die Rust-Brücke ===\n'
safe_remove "${VELIN_ROOT}/build/repro-cargo-a"
safe_remove "${VELIN_ROOT}/build/repro-cargo-b"
CARGO_TARGET_DIR="${VELIN_ROOT}/build/repro-cargo-a" cargo build \
    --release --locked --package velin-ui-bridge
CARGO_TARGET_DIR="${VELIN_ROOT}/build/repro-cargo-b" cargo build \
    --release --locked --package velin-ui-bridge
cmp -s \
    "${VELIN_ROOT}/build/repro-cargo-a/release/libvelin_ui_bridge.a" \
    "${VELIN_ROOT}/build/repro-cargo-b/release/libvelin_ui_bridge.a" \
    || fail "Rust-Brücke ist nicht reproduzierbar"
sha256sum "${VELIN_ROOT}/build/repro-cargo-a/release/libvelin_ui_bridge.a" \
    2>/dev/null || shasum -a 256 "${VELIN_ROOT}/build/repro-cargo-a/release/libvelin_ui_bridge.a"
echo "Rust-Brücke: byteidentisch"

printf '\n=== Zwei getrennte CMake-Release-Builds ===\n'
safe_remove "${VELIN_ROOT}/build/macos-release"
safe_remove "${VELIN_ROOT}/build/repro-release"
cmake --preset macos-release
cmake --build --preset macos-release --parallel
cmake -S "${VELIN_ROOT}" -B "${VELIN_ROOT}/build/repro-release" -G "Unix Makefiles" \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_TESTING=ON \
    -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
    -DVELIN_WARNINGS_AS_ERRORS=ON \
    -DVELIN_QT_ROOT="${QT_ROOT}" \
    -DVELIN_CARGO_TARGET_DIR="${VELIN_ROOT}/build/cargo"
cmake --build "${VELIN_ROOT}/build/repro-release" --parallel

diff -qr \
    "${VELIN_ROOT}/build/macos-release/apps/velin-desktop/velin-desktop.app" \
    "${VELIN_ROOT}/build/repro-release/apps/velin-desktop/velin-desktop.app" \
    || fail "Anwendungsbundle weicht zwischen Release-Builds ab"
cmp -s \
    "${VELIN_ROOT}/build/macos-release/tests/velin_qt_integration_test" \
    "${VELIN_ROOT}/build/repro-release/tests/velin_qt_integration_test" \
    || fail "Qt-Integrationstest weicht zwischen Release-Builds ab"
echo "Anwendungsbundle und Qt-Integrationstest: byteidentisch"

printf '\n=== Zwei getrennte P03-Generatorläufe ===\n'
safe_remove "${VELIN_ROOT}/build/repro-fixtures-a"
safe_remove "${VELIN_ROOT}/build/repro-fixtures-b"
"${VELIN_ROOT}/build/cargo/release/velin-fixturegen" \
    --profile all \
    --out "${VELIN_ROOT}/build/repro-fixtures-a" \
    --summary "${VELIN_ROOT}/build/repro-fixtures-a/P03_MANIFEST.tsv"
"${VELIN_ROOT}/build/cargo/release/velin-fixturegen" \
    --profile all \
    --out "${VELIN_ROOT}/build/repro-fixtures-b" \
    --summary "${VELIN_ROOT}/build/repro-fixtures-b/P03_MANIFEST.tsv"
diff -qr "${VELIN_ROOT}/build/repro-fixtures-a" "${VELIN_ROOT}/build/repro-fixtures-b" \
    || fail "P03-Fixtures sind nicht reproduzierbar"
cmp -s \
    "${VELIN_ROOT}/fixtures/P03_MANIFEST.tsv" \
    "${VELIN_ROOT}/build/repro-fixtures-a/P03_MANIFEST.tsv" \
    || fail "P03-Manifest weicht von fixtures/P03_MANIFEST.tsv ab"
echo "P03-Fixtures und Manifest: byteidentisch"

printf '\nReproduzierbarkeitsprüfung erfolgreich.\n'
