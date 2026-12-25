#!/bin/zsh
# Rundweg mit einem installierten MuseScore 4: Vélin liest die genannten
# Dateien, schreibt sie als mscz und mscx, MuseScore öffnet und sichert sie,
# Vélin liest das Ergebnis. Danach stehen alle Unterschiede in der Ausgabe.
# MuseScore bekommt einen eigenen Benutzerordner, eigene Einstellungen
# bleiben unberührt. Ohne Angabe laufen die Bezugstücke.
set -uo pipefail
root=${0:A:h:h}
app=${MUSESCORE:-/Applications/MuseScore 4.app/Contents/MacOS/mscore}
[[ -x $app ]] || { print "MuseScore 4 fehlt: $app"; exit 2; }
files=(${@:A})
(( $# )) || files=($root/tests/fixtures/muse-*.mscx)
work=$(mktemp -d); trap 'rm -rf $work' EXIT
cd $root; source scripts/env.sh
mkdir $work/hin $work/zurück $work/wieder
travel() {
    VELIN_OUT=$1 VELIN_MUSE=${(j:|:)@[2,-1]} cargo test --offline -q -p velin-ui-bridge \
        files_from_outside -- --nocapture 2>&1 | sed -n '/^==/,/^]/p;/^FEHLER/p;/panicked/,+3p;/^error/,+6p'
}
travel $work/hin $files
for kind in mscz mscx; do
    for file in $files; do
        name=${file:t:r}
        home=$work/home-$name-$kind; mkdir -p $home
        env -i HOME=$home CFFIXED_USER_HOME=$home TMPDIR=$TMPDIR $app \
            -o "$work/zurück/$name-$kind.mscz" "$work/hin/$name.$kind" >/dev/null 2>&1 &
        (( ${#jobstates} >= 4 )) && wait
    done
done
wait
failed=0
saved=($work/zurück/*.mscz(N))
(( $#saved )) && travel $work/wieder $saved
for file in $files; do
    for kind in mscz mscx; do
        name=${file:t:r}
        if [[ ! -f $work/wieder/$name-$kind.velin.xml ]]; then
            print "FEHLT  $name.$kind: MuseScore hat die Datei nicht angenommen"; failed=1
        elif diff "$work/hin/$name.velin.xml" "$work/wieder/$name-$kind.velin.xml"; then
            print "GLEICH $name.$kind"
        else
            print "ANDERS $name.$kind"; failed=1
        fi
    done
done
exit $failed
