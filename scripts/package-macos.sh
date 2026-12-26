#!/usr/bin/env bash
# Macht aus dem Release-Build eine App, die auch auf anderen Macs läuft:
# Qt kommt mit hinein, danach folgen Signatur ohne Zertifikat, Prüfung und ZIP.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "${VELIN_ROOT}"
FROM="build/macos-release/apps/velin-desktop/Vélin.app"
OUT="${VELIN_OUT:-build/dist}"
WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT
# Erst wenn alles stimmt, wandert das Ergebnis nach build/dist.
APP="${WORK}/Vélin.app"
[[ -d "${FROM}" ]] || { echo "Zuerst ./scripts/build-release.sh ausführen." >&2; exit 1; }
ditto "${FROM}" "${APP}"

# Das Werkzeug meldet fehlende Datenbanken für Treiber, die gleich entfallen.
"${QT_ROOT}/bin/macdeployqt" "${APP}" -qmldir=apps/velin-desktop/qml -verbose=0 2>/dev/null
CONTENTS="${APP}/Contents"
CONTROLS="${CONTENTS}/Resources/qml/QtQuick/Controls"
rm -rf "${CONTENTS}/PlugIns/sqldrivers" "${CONTENTS}/Resources/qml/QtQuick/LocalStorage" \
    "${CONTENTS}/PlugIns/quick/libqmllocalstorageplugin.dylib" \
    "${CONTENTS}/Frameworks/QtQmlLocalStorage.framework" "${CONTENTS}/Frameworks/QtSql.framework"
for style in FluentWinUI3 Imagine Material Universal iOS; do
    lower="$(tr '[:upper:]' '[:lower:]' <<<"${style}")"
    [[ "${style}" == iOS ]] && frame=IOS || frame="${style}"
    rm -rf "${CONTROLS:?}/${style}" "${CONTENTS}/Frameworks/QtQuickControls2${frame}"*.framework \
        "${CONTENTS}/PlugIns/quick/libqtquickcontrols2${lower}style"*.dylib
done
# Aufträge ohne Fenster brauchen eine eigene Ausgabe.
cp "${QT_ROOT}/plugins/platforms/libqoffscreen.dylib" "${CONTENTS}/PlugIns/platforms/"
# Vélin gibt es nur für Apple Silicon, der Intel-Teil von Qt entfällt.
while IFS= read -r -d '' file; do
    if lipo -info "${file}" 2>/dev/null | grep -q 'x86_64 arm64'; then
        lipo -thin arm64 "${file}" -output "${file}.arm64"
        mv "${file}.arm64" "${file}"
    fi
done < <(find "${CONTENTS}/Frameworks" "${CONTENTS}/PlugIns" -type f -perm -u+x -print0)

# Vélins eigene Klangbibliotheken. Ohne sie klingt die Bank des Systems.
for part in "strings:fetch.py:build.py" "winds:fetch_winds.py:build_winds.py" "guitars:fetch_guitars.py:build_guitars.py" "keys:fetch_keys.py:build_keys.py"; do
    IFS=: read -r name fetch build <<< "${part}"
    bank=".tools/klang/velin-${name}.bank"
    [[ -s "${bank}" ]] || { echo "${bank} fehlt. Zuerst scripts/strings/${fetch} und ${build} ausführen." >&2; exit 1; }
    cp "${bank}" "${CONTENTS}/Resources/"
done
cp resources/klang/LICENSE.txt "${CONTENTS}/Resources/velin-sounds-LICENSE.txt"
cp LICENSE "${CONTENTS}/Resources/LICENSE.txt"
cp THIRD_PARTY.md resources/fonts/OFL-*.txt "${CONTENTS}/Resources/"

# codesign erkennt eine Programmdatei mit „é“ nicht als solche und versiegelt
# sie falsch. Sichtbar bleibt überall der Name der App.
mv "${CONTENTS}/MacOS/Vélin" "${CONTENTS}/MacOS/velin"
plutil -replace CFBundleExecutable -string velin "${CONTENTS}/Info.plist"
# Von innen nach außen, in einem Zug stürzt codesign hier ab.
find "${CONTENTS}" -type f -name '*.dylib' -print0 | xargs -0 -n 8 codesign --force --sign - 2>/dev/null
find "${CONTENTS}/Frameworks" -maxdepth 1 -name '*.framework' -print0 | xargs -0 -n 4 codesign --force --sign - 2>/dev/null
codesign --force --sign - "${APP}"
codesign --verify --deep --strict "${APP}"

# Jede Bibliothek muss in der App liegen oder zum System gehören.
missing=0
while IFS= read -r -d '' file; do
    file -b "${file}" | grep -q 'Mach-O' || continue
    while read -r name; do
        case "${name}" in
            /System/* | /usr/lib/*) ;;
            @rpath/*) [[ -e "${CONTENTS}/Frameworks/${name#@rpath/}" ]] || { echo "Fehlt: ${name} für ${file#"${CONTENTS}/"}" >&2; missing=1; } ;;
            @executable_path/*) [[ -e "${CONTENTS}/MacOS/${name#@executable_path/}" ]] || { echo "Fehlt: ${name} für ${file#"${CONTENTS}/"}" >&2; missing=1; } ;;
            @loader_path/*) [[ -e "$(dirname "${file}")/${name#@loader_path/}" ]] || { echo "Fehlt: ${name} für ${file#"${CONTENTS}/"}" >&2; missing=1; } ;;
            *) echo "Fremder Pfad: ${name} in ${file#"${CONTENTS}/"}" >&2; missing=1 ;;
        esac
    done < <(otool -L "${file}" | awk '/^[[:space:]]/ {print $1}')
done < <(find "${CONTENTS}" -type f \( -perm -u+x -o -name '*.dylib' \) -print0)
if [[ "${missing}" != 0 ]]; then exit 1; fi

# Start ohne Zugriff auf den Projektordner, so wie auf einem anderen Mac.
cp tests/fixtures/muse-eins.mscx "${WORK}/"
alone() {
    (cd "${WORK}" && env -i HOME="${HOME}" PATH=/usr/bin:/bin TMPDIR="${TMPDIR:-/tmp}" \
        sandbox-exec -p "(version 1)(allow default)(deny file-read* (subpath \"${VELIN_ROOT}\"))" \
        "${CONTENTS}/MacOS/velin" "$@" 2>/dev/null)
}
alone --smoke-test | grep VELIN_SMOKE_OK
alone "${WORK}/muse-eins.mscx" --export "${WORK}/probe.pdf" >/dev/null
[[ -s "${WORK}/probe.pdf" ]] || { echo "Export ohne Fenster fehlgeschlagen." >&2; exit 1; }

# Das ZIP erhält die Verweise in den Frameworks auch auf fremden Datenträgern.
ditto -c -k --keepParent "${APP}" "${WORK}/Vélin.zip"
mkdir -p "${OUT}"
rm -rf "${OUT}/Vélin.app" "${OUT}/Vélin.zip"
mv "${APP}" "${WORK}/Vélin.zip" "${OUT}/"
printf 'Eigenständige App:  %s\n' "${VELIN_ROOT}/${OUT}/Vélin.app"
printf 'Zum Weitergeben:    %s\n' "${VELIN_ROOT}/${OUT}/Vélin.zip"
