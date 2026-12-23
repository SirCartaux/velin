# DEVELOPMENT_STATUS.md — Tatsächlicher Projektstand

- Stand: 2026-12-23
- Freigabestufe: **P0 · Vertrag in Arbeit**
- Entwicklungsstand: **Etappe 2 · Musikalisches Datenmodell umgesetzt (D01 vollständig, D02-Modellkern; DEC-0017, DEC-0019)**
- Softwarestand: **technische Basis und musikalisches Kerndatenmodell vorhanden; keine Musik-Bedienfunktionen, keine Produktabnahme**

## 1. Kurzstatus

| Frage | Antwort |
|---|---|
| Wurde die vollständige Spezifikation gelesen? | Ja: `00-Start.md`, `Velin-Bauplan.md` einschließlich aller Fachkapitel, Matrix, Inventar und Einzelkapitel; V01–V03 wurden gesichtet. |
| Ist das dauerhafte Projektgedächtnis eingerichtet? | Ja; es wurde für Etappe 1 und Etappe 2 aktualisiert. |
| Gibt es Anwendungscode? | Ja: Rust-Workspace mit 21 Crates, vollständiges D01-Datenmodell und D02-Modellkern in `velin-model`, Qt-6.8.3/C++20-Fassade, minimale Qt-Quick-Diagnoseanwendung und C-ABI v1. Keine Musik-Bedienoberfläche. |
| Wurde kompiliert und gestartet? | Ja: Debug- und Release-Builds; CTest 6/6; native und Offscreen-Starts der Diagnoseanwendung; Qt-Rust-Integrationstest. |
| Wurden Produkttests ausgeführt? | Nein. Ausgeführt wurden Infrastruktur-, Unit-, Integrations-, Eigenschafts- und Fixturetests. Kein MS-, NT- oder W10-Produktfall wurde ausgeführt. |
| Wurden Leistungsmessungen durchgeführt? | Ja: Entwicklungsmikrobenchmarks aus Etappe 1 sowie Modellaufbau/-validierung S/M/L mit Peak-RSS aus Etappe 2. Keine P03-, UI-, Layout-, Audio- oder Produktspeichermessung. |
| Ist P0 abgeschlossen? | Nein. P0.1–P0.3 sind erledigt; P0.4, P0.8 und P0.9 sind teilweise erledigt; P0.5–P0.7, P0.10 und die vollständige Fassung offen. |
| Ist P1 begonnen? | Nein. Die Freigabestufen P0–P8 bleiben in Reihenfolge. |
| Ist Etappe 2 umgesetzt? | Ja: D01 vollständig und D02-Modellkern nach DEC-0017 und DEC-0019. Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte sind Teil des Modells; ihre fachliche Auswertung folgt in L/W. |
| Ist Etappe 3 begonnen? | Nein. Sie beginnt nur auf ausdrücklichen neuen Auftrag. |
| Gibt es ein lokales Git-Repository? | Ja, Branch `main`, kein Remote. |

## 2. In dieser Sitzung tatsächlich umgesetzt

Arbeitspaket: **Etappe 2 · Musikalisches Datenmodell** (ausdrücklich beauftragt; DEC-0017, DEC-0019) auf der in Etappe 1 gelegten technischen Basis.

- Neues musikalisches Kerndatenmodell in `velin-model` mit UUIDv4-Identitäten, Dokumenten, Sätzen, Abschnitten, Instrumenten, Notenzeilen, globalen Takten, vier Stimmen, Ereignissen, Akkorden, Pausen, Notenköpfen, Vorschlägen, Teilungen und verknüpften Sichten.
- Exakte rationale Zeit über `velin-time`; alle Notenwerte von Maxima bis 1/1024, 0–4 Punkte, verschachtelte Teilungsverhältnisse bis 16 Ebenen.
- Zeitanker als Takt-ID plus Offset und Grenzbindung; Normalisierung des Taktendes auf den Nullpunkt des Folgetakts bzw. das eigene Satzende.
- Zeichen mit typgerechten Ankern (Kopf, Ereignis, zwei Köpfe, Ereignisbereich, Position, Zeitspanne), Geltung, Parametern, Wiedergabemodus, Stilreferenz und Liniengeometrie.
- Halteketten mit Prüfung von Adjazenz, Stimme, Tonhöhe und Verzweigungen; Verknüpfung von Zeilen; Sichten und Stimmenauszüge ohne kopierte Musik.
- Öffentliche Modellvalidierung mit differenziertem Fehlercode und Objekt-ID; Prüfung von Identitätskollisionen, Takt-/Stimmenordnungen, Taktgrenzen, Teilungshierarchie, Vorschlagsregeln, Zeichenankern, Sichten und Satz-/Instrumentenstruktur.
- D01-Pflichtfelder nach DEC-0019 ergänzt: Stilregister mit Default-Stil, Ressourcenverzeichnis, Mixer mit Pflichtkanälen, globale Zeit- und Formspuren, Instrumentenwechselspur, Schlüssel-/Tonartspuren je Zeile, Sicht-Layout (Papier, Stilbasis, lokale Umbrüche, Positionsabweichungen), lokale Stilabweichungen an Zeichen und vollständige W06-Ausführungswerte (Zeitversatz, klingende Dauer, Feinabstimmung). Die Prüfungen decken Referenzen, Zyklen, Bereiche, Ordnungen und Kanalzuordnungen ab.
- 16 Unit-Tests, 47 Integrationstests und ein Dokumentationstest in `velin-model`; deterministischer Eigenschafts-/Zufallstest; deterministische P03-M-Notenlast mit 36.864 Ereignissen; Speichergrößenprüfungen.
- Neuer Modellbenchmark `velin-model-bench` für den Notenereignis-Kern der P03-Profile S/M/L; drei Release-Läufe mit Aufbau-, Validierungs- und Peak-RSS-Werten.
- Neue externe Abhängigkeit `getrandom 0.4.4` für Betriebssystementropie der UUIDv4-Erzeugung; Lizenzprüfung und Fremdkomponentendokumentation erweitert (DEC-0018).
- Architektur-, Entscheidungs-, Anforderungs-, Test-, Leistungs-, Risiko-, README- und Übergabedokumentation auf den Etappe-2-Stand gebracht.

**Nicht umgesetzt:** Befehle, Undo/Redo, Satz, Notenrendering, Wiedergabe, Audio, MIDI, Artefakte der Klangwiedergabe, native Dateiformate, Produkt-UI, Barrierefreiheits-APIs, Plattformpaketierung und die 360 Produkttests. Die fachliche Auswertung der neuen D01-Felder (Form-/Zeitspuren in W02/W03, Mixer in W08, Stilfelder in L/U) und die D02-Zerlegung/Projektion folgen in den Fach-Etappen.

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
| `IN_PROGRESS` | 5 |
| `IMPLEMENTED` | 0 |
| `VERIFIED` | 2 |
| `BLOCKED` | 0 |

- `IN_PROGRESS`: `STAGE-P0` (P0-Gate), `REQ-P01-01` (Produktionsaufbau), `REQ-D01-02` (IDs/Zeitanker; D05-Löschregeln offen), `REQ-D02-01` (Zeit/Notenwerte/Teilungen; Projektion/UI offen), `REQ-D02-02` (Stimmen-/Lückenmodell; Projektion/Zerlegung offen).
- `VERIFIED`: `REQ-P00-01` (auditierter Prozessnachweis; die Codebasis entstand erst nach ausdrücklicher Beauftragung) und `REQ-D01-01` (D01-Typen und Kardinalitäten einschließlich der nachgeführten D01-Pflichtfelder, belegt durch die Modelltests).
- Alle 360 MS-Fälle, 15 NT- und 14 W10-Fälle bleiben ohne Produktverifikation. `REQ-D01-01` ist als Typ-/Kardinalitätsanforderung des Modells verifiziert, keine Produktabnahme. Die Modulzuordnung und die Modelltests sind Traceability beziehungsweise Teilnachweise.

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

- `./scripts/check.sh`: bestanden; CTest Debug **6/6** bestanden; 79 Rust-Tests.
- `./scripts/build-release.sh`: Release-Build bestanden; CTest **6/6** bestanden.
- `./scripts/reproducibility-check.sh`: bestanden; zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch; App-Hashes unverändert.
- Rust: **79 Tests bestanden**, 0 fehlgeschlagen (7 `velin-time`-Unit + 1 `Rational64`-Dokumentationstest, 16 `velin-model`-Unit + 47 `velin-model`-Integration + 1 `ObjectId`-Dokumentationstest, 6 `velin-testkit`-Unit, 1 Fixture-Integrationstest).
- Davon `velin-model`: **16 Unit-Tests, 47 Integrationstests, 1 Dokumentationstest**. Neu hinzugekommen sind Prüfungen für Stil, Ressourcen, Mixer, Spielbereich, Instrumentenwechsel, Schlüssel-/Tonartspuren, Zeit-/Formspuren, Sicht-Layout und W06-Ausführungswerte. Dazu gehören weiterhin rationale Dauer-/Teilungsberechnung, komplexe Taktarten, verschachtelte Triolen/Quintolen, Halteketten über Taktgrenzen, vier Stimmen, Vorschläge, enharmonische/mikrotonale Köpfe, Zeichen, Sichten, Fehler- und Überlauffälle, Determinismus und die P03-M-Notenlast.
- Qt/C++: 4 QtTest-Funktionen bestanden; C++-Static-Analyzer ohne Befunde; `clang-format` und `qmllint` bestanden.
- Lizenzprüfung: 21 Workspace-Pakete, 23 externe Cargo-Pakete, zulässige Lizenzen.
- Schriften: 3/3 mit Hash, Familie, Version und OFL 1.1 geprüft.
- Register: 1.699 Zeilen, 360/360 Matrix-IDs, je genau ein Modul; 1.692 `OPEN`, 5 `IN_PROGRESS`, 2 `VERIFIED`.
- Reproduzierbarkeit: zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch.

Modellbenchmark (Release, drei getrennte Läufe, Modell-Notenlast ohne Layout/Marks/Auszüge; Details `PERFORMANCE.md`, Abschnitt 5.2):

| Profil | Tonereignisse | Aufbau | Validierung | Peak-RSS |
|---|---:|---:|---:|---:|
| S | 576 | 0,056–0,087 ms | 0,278–0,390 ms | 2,55 MiB |
| M | 36.864 | 2,555–3,360 ms | 15,637–18,459 ms | 28,5 MiB |
| L | 442.368 | 30,620–31,082 ms | 186,329–189,083 ms | 291,5 MiB |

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
- Die D01-Pflichtfelder sind strukturell umgesetzt und validiert (DEC-0019); ihre fachliche Auswertung in Satz, Wiedergabe, Mischung und Stil bleibt Etappenarbeit. `Mark::style_ref` und `Instrument::sound_channel` werden gegen Stil- beziehungsweise Mixermodelle aufgelöst. Feldregister und X01-Typkontrakt stehen noch aus (P0.7, OPEN-008).
- QML-Buildcache ist für die Reproduzierbarkeit deaktiviert (OPEN-013); Qt-6.8.3/AGL-Linkstub benötigt den dokumentierten CMake-Arbeitseingriff; `clang-tidy` ist nicht installiert.
- keine Paketierung/Signierung, keine Qt-Framework-Bündelung, keine Plattformabnahme.
- Details und IDs: `KNOWN_ISSUES.md`; offene Entscheidungen: `DECISIONS.md`, Abschnitt 2.

## 7. Nächster konkreter Arbeitsschritt

Der aktive Entwicklungsstrang **Etappe 2** ist vollständig umgesetzt (D01 vollständig, D02-Modellkern). **Etappe 3 · Bearbeitungslogik, Undo und Speicherung** beginnt nur auf ausdrücklichen neuen Auftrag. Unabhängig davon ist die Freigabestufe P0 weiterzuführen: Referenzartefakte (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Testdaten (P0.8), vollständige Zuordnung (P0.9), unabhängiger Review (P0.10) und plattformübergreifende Toolchains.

Vor einer P1-Freigabe müssen P0 und ein ausdrücklicher P1-Auftrag vorliegen. Etappe 2 schließt kein P-Gate ab. Die fachliche Auswertung der D01-Felder und die D02-Zerlegung/Projektion bleiben den Fach-Etappen vorbehalten; der X01-Feldvertrag folgt in P0.7/Etappe 3.

## 8. Änderungshistorie

| Datum | Paket | Änderung |
|---|---|---|
| 2026-12-23 | P0.1–P0.3 | Bestandsaufnahme, Projektgedächtnis, Anforderungsregister, lokale Baseline. Keine Anwendung. |
| 2026-12-23 | Etappe 1 | Architektur, Toolchain, Qt/Rust/C++-Basis, C-ABI v1, Diagnoseanwendung, Tests, P03-Generator, Schriften, reproduzierbare Builds; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 2 (Zwischenstand) | D01/D02-Kerndatenmodell, Validierung, 52 Modelltests, Eigenschafts-/Determinismustests, P03-M-Modelllast, Modellbenchmark S/M/L, `getrandom`-Abhängigkeit, Dokumentation; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 2 · D01-Abschluss | D01-Pflichtfelder (Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen, W06-Ausführungswerte) implementiert und validiert; 64 Modelltests/79 Workspace-Tests; Benchmark, Release und Reproduzierbarkeit erneut belegt; Etappe 2 vollständig; P0-Gate weiter offen. |
