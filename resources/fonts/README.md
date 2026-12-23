# Gebündelte Referenzschriften

Diese Schriften sind Bestandteil der verbindlichen Gestaltung (U01/V04) und
werden mit Vélin unter der **SIL Open Font License 1.1** weitergegeben. Sie
stehen nicht unter GPL-3.0-or-later; die jeweilige OFL-Datei gilt für die
Schrift.

Die Dateien wurden am 2026-12-23 aus den in V04 genannten Quellen geladen. Die
Prüfsummen stimmen mit den Vorgaben des Bauplans überein:

| Datei | Familie | Version | variable Achsen | SHA-256 |
|---|---|---|---|---|
| `Inter-Variable.ttf` | Inter | 4.001 | `opsz` 14–32 (Standard 14), `wght` 100–900 (Standard 400) | `29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031` |
| `SourceSerif4-Variable.ttf` | Source Serif 4 | 4.004 | `wght` 200–900 (Standard 400), `opsz` 8–60 (Standard 20) | `97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b` |
| `Bravura.otf` | Bravura | 1.482 | – | `cdf0f893ee1fdb64b7f6713d71ee0dcfc349c0ac01429a8e451b01a9e79f5f3b` |

Quellen:

- Inter 4.001: <https://github.com/google/fonts/tree/main/ofl/inter> (Datei
  `Inter[opsz,wght].ttf`),
- Source Serif 4.004: <https://github.com/google/fonts/tree/main/ofl/sourceserif4>
  (Datei `SourceSerif4[opsz,wght].ttf`),
- Bravura 1.482: <https://github.com/steinbergmedia/bravura> (Datei
  `redist/otf/Bravura.otf`).

Die Dateien wurden beim Übernehmen nicht verändert und umbenannt, damit die
Dateinamen ohne Klammern in Buildsystemen verwendet werden können. Die
Schriftinhalte sind durch die oben genannten Prüfsummen gebunden. Die
OFL-Texte liegen als `OFL-Inter.txt`, `OFL-SourceSerif4.txt` und
`OFL-Bravura.txt` bei; die Reserved Font Name „Bravura“ bleibt zu beachten.

## Verwendung

`apps/velin-desktop` bindet die Schriften als Qt-Ressourcen ein und registriert
sie beim Start. Inter ist die UI-Grundschrift; Source Serif 4 ist für
Dokumenttitel und Notensatztext, Bravura für Musikglyphen vorgesehen. Eine
systemweite Installation ist nicht erforderlich.

Die maschinelle Prüfung erfolgt durch `scripts/validate-fonts.py`; sie prüft
Dateihash, Familienname, Version und OFL-Text. Die Prüfung ist Bestandteil von
`scripts/check.sh` und CTest.
