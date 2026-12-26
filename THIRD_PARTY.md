# THIRD_PARTY.md — Abhängigkeiten, Lizenzen und Wartungsbewertung

Stand: 2026-12-23  
Bezug: Entwicklungsetappen 1 bis 3; keine Auslieferung, keine Veröffentlichung.

## 1. Projektlizenz

Der Quellcode von Vélin steht unter **GPL-3.0-or-later**. Der vollständige GPLv3-Text liegt in [LICENSE](LICENSE). Alle Workspace-Pakete tragen die SPDX-Kennung `GPL-3.0-or-later`.

Dieses Dokument ist eine technische und lizenzrechtliche Vorprüfung, keine Rechtsberatung. Vor einer Auslieferung ist die endgültige Distributionsprüfung (einschließlich Lizenztexten, SBOM und Quellangeboten) Teil der Freigabestufe P8.

## 2. Qt 6.8.3

Verwendet über die offizielle Open-Source-Ausgabe **Qt 6.8.3 für macOS `clang_64`**, die per Bootstrap aus den Qt-Onlinearchiven geladen wird. Die Installation enthält offizielle SPDX-SBOMs unter `.tools/Qt/6.8.3/macos/sbom`; diese sind wie `.tools/` nicht eingecheckt.

Genutzte Qt Module:

- Laufzeit: `QtCore`, `QtGui`, `QtSvg` (Vektorausgabe), `QtQml`, `QtQuick` sowie die von Qt Quick transitiv eingebundenen Module (`QtQmlModels`, `QtQmlMeta`, `QtQmlWorkerScript`, `QtNetwork`, `QtOpenGL`),
- Tests: `QtTest` (nicht Bestandteil der Anwendung),
- Build-/Werkzeugkonfiguration: `QtQmlTools`, `QtTools`.

Qt-Open-Source-Module stehen modulabhängig unter LGPLv3 und/oder GPLv3 zur Verfügung; hinzu kommt eine kommerzielle Lizenzoption. Vélin ist selbst GPL-3.0-or-later und linkt Qt dynamisch. Die Nutzung ist daher mit der Projektlizenz vereinbar; eine konkrete Modulprüfung anhand der Qt-SBOMs und die Bereitstellung der vorgeschriebenen Hinweise bleibt für die spätere Distributionsprüfung erforderlich.

Es wurden keine Qt-Quellen verändert. Qt-Binärdateien liegen nicht im Repository. Die veröffentlichte App enthält die unveränderten Qt-Frameworks als austauschbare dynamische Bibliotheken. Ihr Quelltext steht unter https://download.qt.io/archive/qt/6.8/6.8.3/ bereit. Die App ist ohne Apple-Zertifikat signiert.

## 3. Cargo-Abhängigkeiten

Geprüft mit `scripts/audit-licenses.py` gegen `Cargo.lock`. Die direkten Abhängigkeiten sind:

| Crate | Version | Lizenz | Zweck |
|---|---|---|---|
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 | Betriebssystementropie für `ObjectId::new_v4` (D01) |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 | Deflate-Stufe 3 für das native `.velin`-Paket; der Rust-Backend-Zweig wird direkt gewählt, damit keine systemweite zlib-Abhängigkeit entsteht. |
| `lewton` | 0.10.2 | MIT OR Apache-2.0 | Entpackt die mit Vorbis verdichteten Aufnahmen in SF3-Dateien. |
| `serde` | 1.0.230 | MIT OR Apache-2.0 | Verlustfreie Serialisierung des Modells sowie von Testmanifesten und Formatterminhalt. |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | Deterministische JSON-Manifeste und Nutzdateien. |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | SHA-256 für Fixture-, Manifest- und Journalnachweise. |
| `unicode-normalization` | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | NFC-Normalisierung von Texten im nativen Format. |
| `zip` | 2.6.1 | MIT | ZIP64-Container für `.velin`; ausschließlich der Deflate-Zweig, ohne Verschlüsselung, Fremdformate oder Zeitstempelabhängigkeit. |

Die aktuell aufgelösten transitiven Abhängigkeiten:

| Crate | Version | Lizenz |
|---|---|---|
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| `arbitrary` | 1.5.0 | MIT OR Apache-2.0 |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 |
| `byteorder` | 1.5.1 | Unlicense OR MIT |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 |
| `crossbeam-utils` | 0.8.23 | MIT OR Apache-2.0 |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 |
| `derive_arbitrary` | 1.5.0 | MIT OR Apache-2.0 |
| `digest` | 0.10.7 | MIT OR Apache-2.0 |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT |
| `generic-array` | 0.14.7 | MIT |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `libc` | 0.2.192 | MIT OR Apache-2.0 |
| `memchr` | 2.8.4 | Unlicense OR MIT |
| `ogg` | 0.8.0 | BSD-3-Clause |
| `miniz_oxide` | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 |
| `simd-adler32` | 0.3.10 | MIT |
| `syn` | 3.0.10 | MIT OR Apache-2.0 |
| `tinyvec` | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `version_check` | 0.9.5 | MIT/Apache-2.0 |
| `zmij` | 1.0.23 | MIT |

Alle aufgelösten Cargo-Lizenzen sind mit GPL-3.0-or-later vereinbar. Der Audit-Lauf prüft auch die Lizenzangabe aller 21 Workspace-Pakete und schlägt bei jeder unbekannten Ausdrucksform fehl. Die Versionen sind durch `Cargo.lock` gebunden; die Toolchain ist auf Rust 1.99.0 gepinnt. `getrandom` und die zielabhängige Transitivität `r-efi` kamen mit dem UUIDv4-Entropiebedarf der Etappe 2 hinzu (DEC-0018). Die ZIP-/Deflate- und Unicode-Kette kam mit dem nativen Format in Etappe 3 hinzu; aktuell werden 37 externe Cargo-Pakete aufgelöst, darunter optionale/dev-Auflösungen der Formatwerkzeuge.

**Aktueller Nutzungsumfang:** `getrandom` wird von `velin-model` für die Erzeugung neuer UUIDv4-Identitäten verwendet. `serde` wird von `velin-time` und `velin-model` für die verlustfreie Modellserialisierung genutzt; `serde_json`, `sha2`, `zip`, `flate2` und `unicode-normalization` werden von `velin-format` für Manifeste, Prüfsummen, ZIP64-Pakete und NFC-Normalisierung genutzt. `serde`, `serde_json` und `sha2` werden weiterhin vom Testkit und dessen Werkzeugen genutzt. Die ausgelieferte Qt-Anwendung bindet derzeit nur die GPL-lizenzierte Rust-Brücke ohne externe Cargo-Abhängigkeiten ein. Die Regeln gelten trotzdem für spätere Produktnutzung.

## 4. Python-Bootstrap-Abhängigkeiten

Diese Pakete werden ausschließlich verwendet, um Qt 6.8.3 zu installieren. Sie sind weder mit der Anwendung gelinkt noch Bestandteil eines Anwendungsbundles. Die exakten Versionen stehen in [scripts/requirements-bootstrap.txt](scripts/requirements-bootstrap.txt).

| Paket | Version | Lizenz laut Paketmetadaten |
|---|---|---|
| `aqtinstall` | 3.3.0 | MIT |
| `beautifulsoup4` | 4.15.0 | MIT |
| `brotli` | 1.2.1 | MIT |
| `bs4` | 0.0.2 | MIT |
| `certifi` | 2026.11.20 | MPL-2.0 |
| `charset-normalizer` | 3.5.3 | MIT |
| `defusedxml` | 0.7.1 | PSFL |
| `humanize` | 4.17.0 | MIT |
| `idna` | 3.22 | BSD-3-Clause |
| `inflate64` | 1.0.4 | LGPL-2.1-or-later |
| `multivolumefile` | 0.2.3 | LGPL-2.1+ |
| `patch-ng` | 1.19.1 | MIT |
| `psutil` | 7.2.2 | BSD-3-Clause |
| `py7zr` | 1.1.4 | LGPL-2.1-or-later |
| `pybcj` | 1.0.8 | LGPL-2.1-or-later |
| `pycryptodomex` | 3.24.2 | BSD, Public Domain |
| `pyppmd` | 1.3.3 | LGPL-2.1-or-later |
| `requests` | 2.34.2 | Apache-2.0 |
| `semantic-version` | 2.10.0 | BSD |
| `soupsieve` | 4.1.6 | MIT |
| `texttable` | 1.7.6 | MIT |
| `typing_extensions` | 4.16.0 | PSF-2.0 |
| `urllib3` | 2.8.1 | MIT |

Die LGPL-/MPL-Pakete sind reine Bootstrap-Werkzeuge und werden nicht weitergegeben. Ihre Nutzung ist von der GPL-Lizenz der Anwendung getrennt. Die Paketliste ist versionsgepinnt; die Qt-Pakete werden zusätzlich durch `aqtinstall` gegen die Qt-Archivprüfsummen geprüft.

## 5. System- und Buildwerkzeuge

| Werkzeug | Verwendeter Stand | Lizenz | Rolle |
|---|---|---|---|
| Rust/Cargo | 1.99.0 | MIT/Apache-2.0 | Compiler und Paketmanager |
| Python | 3.14.3 | PSF-2.0 | Bootstrap-/Prüfwerkzeuge |
| pip | 25.3 | MIT | Python-Paketinstallation |
| CMake | 4.4.3 | BSD-3-Clause | Buildkonfiguration |
| Apple Clang | 21.0.0.21000503 | Apache-2.0 mit LLVM-Ausnahme | C++20-Compiler und Static Analyzer |
| clang-format | 21.0.0 | Apache-2.0 mit LLVM-Ausnahme | C++-Formatierung |
| GNU Make | 3.81 | GPLv3-or-later | Generator der CMake-Builds |
| macOS/Xcode-SDK | 27.0.1 | Apple-Systemlizenz | Plattform-SDK |

Die Werkzeuge sind nicht Teil des ausgelieferten Programms. Die CMake-, Compiler- und Make-Versionen sind dokumentiert, aber nicht im Repository gepinnt; dafür sind Rust-Toolchain, Cargo.lock und Qt-Version gepinnt.

## 6. Referenzschriften

Die in U01/V04 geforderten Schriften sind unter `resources/fonts/` versioniert und mit ihren Lizenzen versehen. Sie stehen unter **SIL Open Font License 1.1**, nicht unter GPL-3.0-or-later, und sind in der Anwendung als Qt-Ressourcen eingebettet.

| Schrift | Datei | Version | SHA-256 | Lizenz |
|---|---|---|---|---|
| Inter | `Inter-Variable.ttf` | 4.001 | `29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031` | OFL 1.1 (`OFL-Inter.txt`) |
| Source Serif 4 | `SourceSerif4-Variable.ttf` | 4.004 | `97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b` | OFL 1.1 (`OFL-SourceSerif4.txt`) |
| Bravura | `Bravura.otf` | 1.482 | `cdf0f893ee1fdb64b7f6713d71ee0dcfc349c0ac01429a8e451b01a9e79f5f3b` | OFL 1.1 (`OFL-Bravura.txt`) |

Herkunft und Prüfung: [resources/fonts/README.md](resources/fonts/README.md). Die Dateien wurden nicht verändert. Die OFL-Texte werden mit den Schriftdateien in die Anwendung eingebettet und sind zusätzlich im Repository abgelegt. Die Reserved Font Name „Bravura“ ist zu beachten; eine Weitergabe modifizierter Bravura-Dateien unter demselben Namen ist nicht vorgesehen. Die OFL ist mit der GPL-3.0-or-later-Verwendung der Anwendung vereinbar, sofern die OFL-Hinweise und Namensrechte bei der Weitergabe erhalten bleiben.

### Aufnahmen der Klangbibliotheken

Die mitgelieferten Dateien `velin-strings.bank`, `velin-winds.bank`, `velin-guitars.bank` und `velin-keys.bank` sind aus fremden Aufnahmen gebaut (DEC-0124, DEC-0125, DEC-0129, DEC-0129a). Sie stehen nicht im Repository, der Lizenztext liegt unter `resources/klang/LICENSE.txt` und in der App.

| Quelle | Bedingung | Verwendung |
|---|---|---|
| VSCO 2 Community Edition, Versilian Studios LLC | CC0 1.0 | Solovioline, Gruppen der Violinen, Violen und Celli, Solokontrabass, Teile der Kontrabassgruppe, zweite Flöte, Piccolo, Oboe, Klarinette, Fagott, Horn, Trompete, Posaune, Tuba, [Pianino, Harfe, Marimba, Xylofon, Glockenspiel](https://github.com/sgossner/VSCO-2-CE/tree/52ceb8232052f43e60090dbdccc6eff7d0252ac2) |
| Versilian Community Sample Library, Versilian Studios LLC | CC0 1.0 | Tenorsaxophon |
| Musical Instrument Samples, University of Iowa Electronic Music Studios | „may be downloaded and used for any projects, without restrictions“ | Zweite Solovioline, Solobratsche, Solocello, Teile der Kontrabassgruppe, Flöte, Alt- und Bassflöte, Es- und Bassklarinette, Sopran- und Altsaxophon, Bassposaune, zweite Spieler von Oboe, Klarinette, Fagott, Horn, Trompete und Posaune, Konzertgitarre |
| Shinyguitar, Karoryfer Samples | CC0 1.0 | Westerngitarre, gedämpfte Anschläge und Geräusche beim Loslassen |
| FSBS Electric Guitar (direct), FreePats | CC0 1.0 | E-Gitarre |
| MTG Solo Saxophones, kinwie nach Aufnahmen der Music Technology Group, UPF Barcelona | CC BY 4.0, Nennung im beigelegten Lizenztext | Baritonsaxophon, zweites Alt- und Tenorsaxophon |

Für den späteren Qt-/App-Bundle-Versand sind die OFL-Texte beizulegen; dies ist Teil der Distributionsprüfung in P8.

## 7. Bewertung

- **Lizenzverträglichkeit:** Alle erfassten Laufzeit-, Schrift- und Entwicklungsabhängigkeiten sind mit GPL-3.0-or-later vereinbar. Es gibt keine erkannte inkompatible Lizenz.
- **Keine unnötige Laufzeitabhängigkeit:** Die Anwendung bindet derzeit weder eine Netzwerk-, Async- noch eine Weblaufzeit ein. Qt Quick ist die einzige UI-Laufzeit; Rust ist die Kernsprache.
- **Wartbarkeit:** Die direkten Cargo-Abhängigkeiten sind verbreitete, aktiv gepflegte Basiscrates. Die Transitivkette ist klein und durch `Cargo.lock` gebunden. Qt 6.8 ist die im Bauplan festgelegte LTS-nahe Linie und wird als Patchstand 6.8.3 verwendet.
- **Bootstrap-Risiko:** `aqtinstall` und seine Python-Kette sind nur Buildwerkzeug. Sie sind versioniert; ein späterer Ersatz durch ein lokales Qt-Archiv ist möglich.
- **Offene Punkte:** Die Referenzschriften sind fixiert, geprüft und gebündelt. Die Qt-Verteilung (Bundling, Hinweise, Sourceangebot), die vollständige App-Paketierung und VST3 sind noch nicht Bestandteil dieser Etappe. Windows-/Ubuntu-Toolchains fehlen.
- **Verifikation:** `scripts/audit-licenses.py` ist Bestandteil von `scripts/check.sh`. Ein neuer Lizenzausdruck schlägt fehl, bis er bewusst geprüft und in die Allowlist aufgenommen wurde.
