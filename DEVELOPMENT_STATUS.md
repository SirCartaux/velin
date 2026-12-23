# DEVELOPMENT_STATUS.md — Tatsächlicher Projektstand

- Stand: 2026-12-23
- Freigabestufe: **P0 · Vertrag in Arbeit**
- Entwicklungsstand: **Etappe 1 · Architektur und technische Vorbereitung umgesetzt**
- Softwarestand: **technische Basis und startfähige Diagnoseanwendung vorhanden; keine musikalischen Funktionen, keine Produktabnahme**

## 1. Kurzstatus

| Frage | Antwort |
|---|---|
| Wurde die vollständige Spezifikation gelesen? | Ja: `00-Start.md`, `Velin-Bauplan.md` einschließlich aller Fachkapitel, Matrix, Inventar und Einzelkapitel; V01–V03 wurden gesichtet. |
| Ist das dauerhafte Projektgedächtnis eingerichtet? | Ja; es wurde für Etappe 1 aktualisiert. |
| Gibt es Anwendungscode? | Ja: Rust-Workspace mit 21 Crates, Qt-6.8.3/C++20-Fassade, minimale Qt-Quick-Anwendung, C-ABI v1. Keine Musikimplementierung. |
| Wurde kompiliert und gestartet? | Ja: Debug- und Release-Build; native und Offscreen-Starts; Qt-Rust-Integrationstest. |
| Wurden Produkttests ausgeführt? | Nein. Ausgeführt wurden Infrastruktur-, Unit-, Integrations- und Fixturetests sowie Spezifikations-/Umgebungsvorprüfungen. Kein MS-, NT- oder W10-Produktfall wurde ausgeführt. |
| Wurden Leistungsmessungen durchgeführt? | Ja, drei Entwicklungsmikrobenchmarks (Rust-Arithmetik und P03-Ereignisiteration). Keine P03-, UI-, Audio- oder Speichermessung der Anwendung. |
| Ist P0 abgeschlossen? | Nein. P0.1–P0.3 sind erledigt; P0.4, P0.8 und P0.9 sind teilweise erledigt; P0.5–P0.7, P0.10 und die vollständige Fassung offen. |
| Ist P1 begonnen? | Nein. Die Freigabestufen P0–P8 bleiben in Reihenfolge. |
| Ist Etappe 2 begonnen? | Nein. Sie beginnt nur auf ausdrücklichen neuen Auftrag. |
| Gibt es ein lokales Git-Repository? | Ja, Branch `main`, kein Remote. |

## 2. In dieser Sitzung tatsächlich umgesetzt

Arbeitspaket: **Etappe 1 · Architektur und technische Vorbereitung** (ausdrücklich beauftragt; DEC-0009).

- Endgültige Modul-/Crate-Struktur mit 21 Rust-Paketen, `apps/velin-desktop`, `apps/velin-cli` und `release-tooling` festgelegt; Verantwortung, Datenbesitz, Abhängigkeitsregeln und Ausschlüsse in `ARCHITECTURE.md`.
- 360 Matrixfälle je genau einem finalen Modul zugeordnet; alle 1.699 Registerzeilen auf finale Modulbezeichner umgestellt.
- Rust-Workspace mit Edition 2024, `Cargo.lock`, Toolchain-Pin Rust 1.99.0, `.cargo/config.toml` und 21 Paketen eingerichtet.
- Qt 6.8.3 projektlokal installiert; CMake/C++20-Build mit Presets, C-ABI-Header und statischer Rust-Brücke eingerichtet.
- Minimale Qt-Quick-Anwendung mit C++20-Fassade `VelinBridge` und sichtbarem Rust-Metadatendurchstich gebaut; native und Offscreen gestartet.
- ABI v1 mit unveränderlichen Metadatenfunktionen festgelegt und im Header dokumentiert.
- Qt-Integrationstest, Anwendungs-Smoke-Test, Registervalidierung und Schriftenprüfung als CTest-Tests eingerichtet.
- Deterministischen S/M/L-Generator (`velin-fixturegen`) mit Manifest/SHA-256 und Integrationstest angelegt.
- Entwicklungsbenchmark `velin-bench` angelegt; drei Release-Läufe gemessen.
- Qualitätsgate `scripts/check.sh`, Release-Skript und Reproduzierbarkeitsskript eingerichtet.
- Bootstrap-Skript mit lokalen Toolchains und gepinnten Python-Bootstrap-Paketen eingerichtet.
- Drei Referenzschriften mit den geforderten SHA-256-Werten und OFL-Texten gebündelt und in Qt registriert.
- Zwei getrennte Cargo-Targets, zwei getrennte CMake-Release-Builds und zwei P03-Generatorläufe byteidentisch nachgewiesen.
- Projektgedächtnis, Architektur, Register, Test-/Performance-/Risikodokumentation auf den Stand gebracht.

**Nicht umgesetzt:** musikalisches Datenmodell, Befehle, Undo/Redo, Satz, Rendering, Wiedergabe, Audio, MIDI, native Dateiformate, Produkt-UI, Barrierefreiheits-APIs, Plattformpaketierung und die 360 Produkttests.

## 3. Anforderungsregister

Datei: `REQUIREMENTS.tsv`

| Kennung/Familie | Zeilen | Inhalt |
|---|---:|---|
| `MS-001`–`MS-360` | 360 | Verbindliche Prüfmatrix |
| `NT01`–`NT15` | 15 | Zusätzliche Abnahmefälle aus N11 |
| `W10.01`–`W10.14` | 14 | Exakte Wiedergabefälle |
| `REQ-*` | 111 | Aus den Fachkapiteln abgeleitete Anforderungen |
| `STAGE-P0`–`STAGE-P8` | 9 | Austrittsbedingungen |
| `INV-COV-*` | 5 | Abdeckungsanforderungen für Inventarklassen |
| `INV-*` | 1.185 | Einzelne Inventareinträge |
| **Gesamt** | **1.699** | |

Statusverteilung:

| Status | Zeilen |
|---|---:|
| `OPEN` | 1.696 |
| `IN_PROGRESS` | 2 |
| `IMPLEMENTED` | 0 |
| `VERIFIED` | 1 |
| `BLOCKED` | 0 |

- `IN_PROGRESS`: `STAGE-P0` (P0-Gate) und `REQ-P01-01` (Produktionsaufbau teilweise vorhanden).
- `VERIFIED`: ausschließlich `REQ-P00-01`; das ist ein auditierter Prozessnachweis (Codebasis erst nach ausdrücklicher Beauftragung), **keine musikalische Produktanforderung**.
- Alle 360 MS-Fälle, NT- und W10-Fälle sowie die Produktanforderungen bleiben ohne Produktverifikation. Die Modulzuordnung ist Traceability, kein Testergebnis.

Die finale Modulverteilung der 360 Matrixfälle steht in `TESTING.md`, Abschnitt 6. Jeder Fall besitzt genau ein Modul; die Summe ist 360.

## 4. P0-Checkliste

- [x] P0.1 Spezifikation, Matrix, Inventar und visuelle Referenzen gesichtet und auf Konsistenz geprüft.
- [x] P0.2 Projektgedächtnisdateien und Anforderungsregister angelegt.
- [x] P0.3 Lokale Git-Baseline ohne Remote angelegt.
- [ ] P0.4 Toolchain, Plattformen und Referenzschriften fixieren — **teilweise**: Rust 1.99.0, Qt 6.8.3, C++20, CMake 4.4.3 und die drei Schriften sind fixiert; Windows-/Ubuntu-Toolchains und weitere Plattform-SDKs fehlen.
- [ ] P0.5 Referenzartefakte und Lizenzen beschaffen und archivieren.
- [ ] P0.6 Inventar-Triage für 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen.
- [ ] P0.7 Befehls- und Feldregister sowie ABI-/Formatvertrag.
- [ ] P0.8 Native Prüfdaten, Designmaße und Referenzrenderer — **teilweise**: S/M/L-Testkit-Generator und Determinismus vorhanden; native `.velin`-Dateien, „Faden“, NT-/W10-Eingaben, Korpora und Designmaße fehlen.
- [ ] P0.9 Vollständige Zuordnung — **teilweise**: 360 Modulzuordnungen final; Testdatei, Oberflächenpfad, Kernoperation und Verantwortlichkeit fehlen.
- [ ] P0.10 Unabhängiger Review und bestandenes `GATE-P0`.

P0 bleibt `IN_PROGRESS`, bis P0.4–P0.10 vollständig nachgewiesen sind. Die technische Basis wurde als Etappe 1 vor diesem Gate beauftragt; ein Gate-Abschluss wird nicht behauptet.

## 5. Test- und Messstatus

Ausgeführte Etappe-1-Prüfungen (Details: `TESTING.md`):

- `./scripts/check.sh`: bestanden; CTest Debug **6/6** bestanden.
- `./scripts/build-release.sh`: Release-Build bestanden; CTest **6/6** bestanden.
- Anwendung: Debug und Release mit nativer macOS-Plattform und Offscreen gestartet; Ausgabe `VELIN_SMOKE_OK core=0.1.0 abi=1 application=Vélin`.
- Rust: **20 Tests bestanden**, 0 fehlgeschlagen (einschließlich Dokumentationstests).
- Qt/C++: 4 QtTest-Funktionen bestanden; C++-Static-Analyzer ohne Befunde; `clang-format` und `qmllint` bestanden.
- Lizenzprüfung: 21 Workspace-Pakete, 21 externe Cargo-Pakete, zulässige Lizenzen.
- Schriften: 3/3 mit Hash, Familie, Version und OFL 1.1 geprüft.
- Register: 1.699 Zeilen, 360/360 Matrix-IDs, je genau ein Modul.
- Reproduzierbarkeit: zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch.

Produktstatus:

- Produkttests: **0 ausgeführt**; 360 MS-, 15 NT- und 14 W10-Fälle offen.
- P03-Messung der Anwendung: **nicht durchgeführt** (keine Satz-/UI-/Audiofunktion).
- Entwicklungsmikrobenchmarks: 3 Läufe; Ergebnisse in `PERFORMANCE.md`, Abschnitt 5.
- Build/Start: vorhanden und bestanden.

## 6. Umgebung und bekannte Lücken

- Host: macOS 27.0.1 arm64, Apple M1 Pro, 16 GB RAM; nicht die P03-Referenz.
- Qt 6.8.3 projektlokal unter `.tools`; Rust 1.99.0, C++20/AppleClang 21, CMake 4.4.3; Windows-11- und Ubuntu-24.04-Systeme fehlen.
- MuseScore-Referenzstand, FluidR3 GM, VST3-Testträger, FFmpeg, Testkorpora und zusätzliche Prüfdateien fehlen.
- Inventar-Triage, Befehls-/Feldregister, native Testdaten und unabhängiger P0-Review offen.
- QML-Buildcache ist für die Reproduzierbarkeit deaktiviert (OPEN-013); Qt-6.8.3/AGL-Linkstub benötigt den dokumentierten CMake-Arbeitseingriff; `clang-tidy` ist nicht installiert.
- keine Paketierung/Signierung, keine Qt-Framework-Bündelung, keine Plattformabnahme.
- Details und IDs: `KNOWN_ISSUES.md`; offene Entscheidungen: `DECISIONS.md`, Abschnitt 2.

## 7. Nächster konkreter Arbeitsschritt

Der aktive Entwicklungsstrang **Etappe 1** ist abgeschlossen. **Etappe 2 · Musikalisches Datenmodell** beginnt nur auf ausdrücklichen neuen Auftrag. Unabhängig davon ist die Freigabestufe P0 weiterzuführen: Referenzartefakte (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Testdaten (P0.8), vollständige Zuordnung (P0.9), unabhängiger Review (P0.10) und plattformübergreifende Toolchains.

Vor einer P1-Freigabe müssen P0 und ein ausdrücklicher P1-Auftrag vorliegen. Etappe 2 darf Technik und Tests vorbereiten, schließt aber kein P-Gate ab.

## 8. Änderungshistorie

| Datum | Paket | Änderung |
|---|---|---|
| 2026-12-23 | P0.1–P0.3 | Bestandsaufnahme, Projektgedächtnis, Anforderungsregister, lokale Baseline. Keine Anwendung. |
| 2026-12-23 | Etappe 1 | Architektur, Toolchain, Qt/Rust/C++-Basis, C-ABI v1, Diagnoseanwendung, Tests, P03-Generator, Schriften, reproduzierbare Builds; P0-Gate weiter offen. |
