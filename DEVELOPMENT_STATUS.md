# DEVELOPMENT_STATUS.md — Tatsächlicher Projektstand

- Stand: 2026-12-23
- Freigabestufe: **P0 · Vertrag in Arbeit**
- Entwicklungsstand: **Etappe 2 · Musikalisches Datenmodell umgesetzt (D01/D02-Kernumfang, DEC-0017)**
- Softwarestand: **technische Basis und musikalisches Kerndatenmodell vorhanden; keine Musik-Bedienfunktionen, keine Produktabnahme**

## 1. Kurzstatus

| Frage | Antwort |
|---|---|
| Wurde die vollständige Spezifikation gelesen? | Ja: `00-Start.md`, `Velin-Bauplan.md` einschließlich aller Fachkapitel, Matrix, Inventar und Einzelkapitel; V01–V03 wurden gesichtet. |
| Ist das dauerhafte Projektgedächtnis eingerichtet? | Ja; es wurde für Etappe 1 und Etappe 2 aktualisiert. |
| Gibt es Anwendungscode? | Ja: Rust-Workspace mit 21 Crates, D01/D02-Kerndatenmodell in `velin-model`, Qt-6.8.3/C++20-Fassade, minimale Qt-Quick-Diagnoseanwendung und C-ABI v1. Keine Musik-Bedienoberfläche. |
| Wurde kompiliert und gestartet? | Ja: Debug- und Release-Builds; CTest 6/6; native und Offscreen-Starts der Diagnoseanwendung; Qt-Rust-Integrationstest. |
| Wurden Produkttests ausgeführt? | Nein. Ausgeführt wurden Infrastruktur-, Unit-, Integrations-, Eigenschafts- und Fixturetests. Kein MS-, NT- oder W10-Produktfall wurde ausgeführt. |
| Wurden Leistungsmessungen durchgeführt? | Ja: Entwicklungsmikrobenchmarks aus Etappe 1 sowie Modellaufbau/-validierung S/M/L mit Peak-RSS aus Etappe 2. Keine P03-, UI-, Layout-, Audio- oder Produktspeichermessung. |
| Ist P0 abgeschlossen? | Nein. P0.1–P0.3 sind erledigt; P0.4, P0.8 und P0.9 sind teilweise erledigt; P0.5–P0.7, P0.10 und die vollständige Fassung offen. |
| Ist P1 begonnen? | Nein. Die Freigabestufen P0–P8 bleiben in Reihenfolge. |
| Ist Etappe 2 umgesetzt? | Ja, das D01/D02-Kerndatenmodell nach DEC-0017. D01-Felder für Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren und Sicht-Layout sind offen und den Fach-Etappen zugeordnet. |
| Ist Etappe 3 begonnen? | Nein. Sie beginnt nur auf ausdrücklichen neuen Auftrag. |
| Gibt es ein lokales Git-Repository? | Ja, Branch `main`, kein Remote. |

## 2. In dieser Sitzung tatsächlich umgesetzt

Arbeitspaket: **Etappe 2 · Musikalisches Datenmodell** (ausdrücklich beauftragt; DEC-0017) auf der in Etappe 1 gelegten technischen Basis.

- Neues musikalisches Kerndatenmodell in `velin-model` mit UUIDv4-Identitäten, Dokumenten, Sätzen, Abschnitten, Instrumenten, Notenzeilen, globalen Takten, vier Stimmen, Ereignissen, Akkorden, Pausen, Notenköpfen, Vorschlägen, Teilungen und verknüpften Sichten.
- Exakte rationale Zeit über `velin-time`; alle Notenwerte von Maxima bis 1/1024, 0–4 Punkte, verschachtelte Teilungsverhältnisse bis 16 Ebenen.
- Zeitanker als Takt-ID plus Offset und Grenzbindung; Normalisierung des Taktendes auf den Nullpunkt des Folgetakts bzw. das eigene Satzende.
- Zeichen mit typgerechten Ankern (Kopf, Ereignis, zwei Köpfe, Ereignisbereich, Position, Zeitspanne), Geltung, Parametern, Wiedergabemodus, Stilreferenz und Liniengeometrie.
- Halteketten mit Prüfung von Adjazenz, Stimme, Tonhöhe und Verzweigungen; Verknüpfung von Zeilen; Sichten und Stimmenauszüge ohne kopierte Musik.
- Öffentliche Modellvalidierung mit differenziertem Fehlercode und Objekt-ID; Prüfung von Identitätskollisionen, Takt-/Stimmenordnungen, Taktgrenzen, Teilungshierarchie, Vorschlagsregeln, Zeichenankern, Sichten und Satz-/Instrumentenstruktur.
- 16 Unit-Tests, 35 Integrationstests und ein Dokumentationstest in `velin-model`; deterministischer Eigenschafts-/Zufallstest; deterministische P03-M-Notenlast mit 36.864 Ereignissen; Speichergrößenprüfungen.
- Neuer Modellbenchmark `velin-model-bench` für den Notenereignis-Kern der P03-Profile S/M/L; drei Release-Läufe mit Aufbau-, Validierungs- und Peak-RSS-Werten.
- Neue externe Abhängigkeit `getrandom 0.4.4` für Betriebssystementropie der UUIDv4-Erzeugung; Lizenzprüfung und Fremdkomponentendokumentation erweitert (DEC-0018).
- Architektur-, Entscheidungs-, Anforderungs-, Test-, Leistungs-, Risiko-, README- und Übergabedokumentation auf den Etappe-2-Stand gebracht.

**Nicht umgesetzt:** D01-Felder für Stil, Mixer, Ressourcenverzeichnis, globale Form-/Zeitspuren, Schlüssel-/Tonartspuren und Sicht-Layout (OPEN-016); Befehle, Undo/Redo, Satz, Notenrendering, Wiedergabe, Audio, MIDI, Artefakte der Klangwiedergabe, native Dateiformate, Produkt-UI, Barrierefreiheits-APIs, Plattformpaketierung und die 360 Produkttests.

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
| `OPEN` | 1.692 |
| `IN_PROGRESS` | 6 |
| `IMPLEMENTED` | 0 |
| `VERIFIED` | 1 |
| `BLOCKED` | 0 |

- `IN_PROGRESS`: `STAGE-P0` (P0-Gate), `REQ-P01-01` (Produktionsaufbau), `REQ-D01-01` (D01-Typen; Kerndatenmodell vorhanden, Restfelder offen), `REQ-D01-02` (IDs/Zeitanker; D05-Löschregeln offen), `REQ-D02-01` (Zeit/Notenwerte/Teilungen; Projektion/UI offen), `REQ-D02-02` (Stimmen-/Lückenmodell; Projektion/Zerlegung offen).
- `VERIFIED`: ausschließlich `REQ-P00-01`; das ist ein auditierter Prozessnachweis (Codebasis erst nach ausdrücklicher Beauftragung), **keine musikalische Produktanforderung**.
- Alle 360 MS-Fälle, NT- und W10-Fälle sowie die Produktanforderungen bleiben ohne Produktverifikation. Die Modulzuordnung und die Modelltests sind Traceability beziehungsweise Teilnachweise, keine Produktabnahme.

Die finale Modulverteilung der 360 Matrixfälle steht in `TESTING.md`, Abschnitt 6. Jeder Fall besitzt genau ein Modul; die Summe ist 360.

## 4. P0-Checkliste

- [x] P0.1 Spezifikation, Matrix, Inventar und visuelle Referenzen gesichtet und auf Konsistenz geprüft.
- [x] P0.2 Projektgedächtnisdateien und Anforderungsregister angelegt.
- [x] P0.3 Lokale Git-Baseline ohne Remote angelegt.
- [ ] P0.4 Toolchain, Plattformen und Referenzschriften fixieren — **teilweise**: Rust 1.99.0, Qt 6.8.3, C++20, CMake 4.4.3 und die drei Schriften sind fixiert; Windows-/Ubuntu-Toolchains und weitere Plattform-SDKs fehlen.
- [ ] P0.5 Referenzartefakte und Lizenzen beschaffen und archivieren.
- [ ] P0.6 Inventar-Triage für 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen.
- [ ] P0.7 Befehls- und Feldregister sowie ABI-/Formatvertrag.
- [ ] P0.8 Native Prüfdaten, Designmaße und Referenzrenderer — **teilweise**: S/M/L-Testkit-Generator, Determinismus und Modellbenchmark vorhanden; native `.velin`-Dateien, „Faden“, NT-/W10-Eingaben, Korpora und Designmaße fehlen.
- [ ] P0.9 Vollständige Zuordnung — **teilweise**: 360 Modulzuordnungen final; Testdatei, Oberflächenpfad, Kernoperation und Verantwortlichkeit fehlen.
- [ ] P0.10 Unabhängiger Review und bestandenes `GATE-P0`.

P0 bleibt `IN_PROGRESS`, bis P0.4–P0.10 vollständig nachgewiesen sind. Die Etappen 1 und 2 wurden vor diesem Gate beauftragt; ein Gate-Abschluss wird nicht behauptet.

## 5. Test- und Messstatus

Ausgeführte Prüfungen (Details: `TESTING.md`):

- `./scripts/check.sh`: bestanden; CTest Debug **6/6** bestanden; 67 Rust-Tests.
- `./scripts/build-release.sh`: Release-Build bestanden; CTest **6/6** bestanden.
- `./scripts/reproducibility-check.sh`: bestanden; zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch; App-Hashes unverändert.
- Rust: **67 Tests bestanden**, 0 fehlgeschlagen (7 `velin-time`, 16 `velin-model`-Unit + 35 `velin-model`-Integration + 2 Dokumentationstests, 6 `velin-testkit`, 1 Fixture-Integrationstest).
- Davon `velin-model`: **16 Unit-Tests, 35 Integrationstests, 1 Dokumentationstest**. Dazu gehören rationale Dauer-/Teilungsberechnung, komplexe Taktarten, verschachtelte Triolen/Quintolen, Halteketten über Taktgrenzen, vier Stimmen, Vorschläge, enharmonische/mikrotonale Köpfe, Zeichen, Sichten, Fehler- und Überlauffälle, Determinismus und die P03-M-Notenlast.
- Qt/C++: 4 QtTest-Funktionen bestanden; C++-Static-Analyzer ohne Befunde; `clang-format` und `qmllint` bestanden.
- Lizenzprüfung: 21 Workspace-Pakete, 23 externe Cargo-Pakete, zulässige Lizenzen.
- Schriften: 3/3 mit Hash, Familie, Version und OFL 1.1 geprüft.
- Register: 1.699 Zeilen, 360/360 Matrix-IDs, je genau ein Modul.
- Reproduzierbarkeit: zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch.

Modellbenchmark (Release, drei getrennte Läufe, Modell-Notenlast ohne Layout/Marks/Auszüge; Details `PERFORMANCE.md`, Abschnitt 5.2):

| Profil | Tonereignisse | Aufbau | Validierung | Peak-RSS |
|---|---:|---:|---:|---:|
| S | 576 | 0,050–0,080 ms | 0,293–0,306 ms | 2,47 MiB |
| M | 36.864 | 2,290–2,591 ms | 15,982–17,763 ms | 25,4–25,5 MiB |
| L | 442.368 | 28,544–29,957 ms | 219,702–235,384 ms | 253,5–256,6 MiB |

Produktstatus:

- Produkttests: **0 ausgeführt**; 360 MS-, 15 NT- und 14 W10-Fälle offen.
- P03-Messung der Anwendung: **nicht durchgeführt** (keine Satz-/UI-/Audiofunktion).
- Entwicklungsmikrobenchmarks: Etappe 1 und neuer Modellbenchmark; Ergebnisse in `PERFORMANCE.md`.
- Build/Start: vorhanden und bestanden.

## 6. Umgebung und bekannte Lücken

- Host: macOS 27.0.1 arm64, Apple M1 Pro, 16 GB RAM; nicht die P03-Referenz.
- Qt 6.8.3 projektlokal unter `.tools`; Rust 1.99.0, C++20/AppleClang 21, CMake 4.4.3; Windows-11- und Ubuntu-24.04-Systeme fehlen.
- MuseScore-Referenzstand, FluidR3 GM, VST3-Testträger, FFmpeg, Testkorpora und zusätzliche Prüfdateien fehlen.
- Inventar-Triage, Befehls-/Feldregister, native Testdaten und unabhängiger P0-Review offen.
- D01-Restfelder (Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout) sind nicht Teil des Etappe-2-Kerndatenmodells; `Mark::style_ref` und `Instrument::sound_channel` bleiben unaufgelöste optionale Verweise (ISSUE-018, OPEN-016).
- QML-Buildcache ist für die Reproduzierbarkeit deaktiviert (OPEN-013); Qt-6.8.3/AGL-Linkstub benötigt den dokumentierten CMake-Arbeitseingriff; `clang-tidy` ist nicht installiert.
- keine Paketierung/Signierung, keine Qt-Framework-Bündelung, keine Plattformabnahme.
- Details und IDs: `KNOWN_ISSUES.md`; offene Entscheidungen: `DECISIONS.md`, Abschnitt 2.

## 7. Nächster konkreter Arbeitsschritt

Der aktive Entwicklungsstrang **Etappe 2** ist im Umfang des Kerndatenmodells abgeschlossen. **Etappe 3 · Bearbeitungslogik, Undo und Speicherung** beginnt nur auf ausdrücklichen neuen Auftrag. Unabhängig davon ist die Freigabestufe P0 weiterzuführen: Referenzartefakte (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Testdaten (P0.8), vollständige Zuordnung (P0.9), unabhängiger Review (P0.10) und plattformübergreifende Toolchains.

Vor einer P1-Freigabe müssen P0 und ein ausdrücklicher P1-Auftrag vorliegen. Etappe 2 schließt kein P-Gate ab. Die offenen D01-Felder nach OPEN-016 sind in den Fach-Etappen nachzuführen.

## 8. Änderungshistorie

| Datum | Paket | Änderung |
|---|---|---|
| 2026-12-23 | P0.1–P0.3 | Bestandsaufnahme, Projektgedächtnis, Anforderungsregister, lokale Baseline. Keine Anwendung. |
| 2026-12-23 | Etappe 1 | Architektur, Toolchain, Qt/Rust/C++-Basis, C-ABI v1, Diagnoseanwendung, Tests, P03-Generator, Schriften, reproduzierbare Builds; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 2 | D01/D02-Kerndatenmodell, Validierung, 52 Modelltests, Eigenschafts-/Determinismustests, P03-M-Modelllast, Modellbenchmark S/M/L, `getrandom`-Abhängigkeit, Dokumentation; P0-Gate weiter offen. |
