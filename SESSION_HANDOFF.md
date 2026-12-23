# SESSION_HANDOFF.md — Wiedereinstieg in die nächste Sitzung

- Stand: 2026-12-23
- Übergebenes Arbeitspaket: **Etappe 2 · Musikalisches Datenmodell** (Kernumfang umgesetzt; DEC-0017)
- Freigabestufe: **P0 · Vertrag in Arbeit** (nicht abgeschlossen)
- Nächster Schritt: **Etappe 3 nur auf ausdrücklichen neuen Auftrag**; ohne neuen Auftrag P0-Fortsetzung
- Musikalische Kernimplementierung: **D01/D02-Kerndatenmodell vorhanden; keine Musik-Bedienfunktionen**

## 1. Wichtigste Aussage

Vélin hat die **technische Basis aus Etappe 1** und ein **musikalisches Kerndatenmodell** in `velin-model`. Enthalten sind Dokumente, Sätze, Abschnitte, Instrumente, Zeilen, Takte, vier Stimmen, Ereignisse, Notenköpfe, Pausen, Vorschläge, Teilungen, Zeitanker, Zeichen, Halteketten, verknüpfte Zeilen und Sichten mit Validierung. Dazu kommen 52 Modelltests und ein Modellbenchmark für die P03-Notenlast S/M/L.

Das ist weiterhin **keine Musiknotationssoftware im Produktsinn**: Befehle, Undo/Redo, Satz, Notendarstellung, Wiedergabe, Audio, MIDI, native Dateiformate und Produkt-UI fehlen vollständig. Die sichtbare Qt-Anwendung ist weiterhin die Diagnosehülle aus Etappe 1.

**P0 ist nicht abgeschlossen, P1 ist nicht begonnen, Etappe 3 ist nicht begonnen.** Etappe 2 wurde ausdrücklich beauftragt und für ihr Kerndatenmodell umgesetzt (DEC-0017); die P-Stufen bleiben getrennte Freigabestufen. Die 360 Matrixfälle bleiben Produkt-Solltests; keiner wurde ausgeführt. Die D01-Felder jenseits des Kerndatenmodells sind offen (OPEN-016, ISSUE-018).

## 2. In dieser Sitzung tatsächlich umgesetzt

- Neue Module in `velin-model`: Anker, Ereignisse/Köpfe/Vorschläge, Zeichen/Linien, Takt/Zeit, Tonhöhe, Rhythmus/Teilungen, Dokumentmodell, Validierung und Sichten.
- Dokument-, Satz-, Abschnitts-, Instrument-, Zeilen- und Taktmodell mit stabilen UUIDv4-Identitäten; Dokumente/Instrumente/Stimmen über die Modellvalidierung geprüft.
- Vier feste Stimmen pro Zeile; Akkorde und Pausen; Notenköpfe mit geschriebener/klingender Tonhöhe, Feinstimmung, optionalem Versetzungszeichen, Saite/Bund oder Schlag-ID.
- Exakte Zeit über `velin-time`; Notenwerte von Maxima bis 1/1024, 0–4 Punkte, geschachtelte Teilungen bis 16 Ebenen; Vorschlagsgruppen ohne metrische Dauer.
- Zeitanker als Takt-ID, rationaler Offset und Grenzbindung; Normalisierung des Taktendes auf den Folgetakt bzw. das Satzende.
- Zeichen mit typgerechten Ankern (Kopf, Ereignis, zwei Köpfe, Ereignisbereich, Position, Zeitspanne), Geltung, Parametern, Wiedergabemodus, Stilreferenz, Liniengeometrie und Erstellungsreihenfolge.
- Haltekettenprüfung (Adjazenz, Stimme, Tonhöhe, Verzweigungen), Zeilenverknüpfung, Sichten und Stimmmasen ohne kopierte Musik.
- Öffentliche Validierung (`Document::validate`, `Score::validate`) mit `ValidationCode`/`ValidationError`; Abfragen für Taktdauern, Ankerzeiten, Ereignisdauern und Halteketten.
- 16 Unit-Tests, 35 Integrationstests und ein Dokumentationstest in `velin-model`; deterministischer P03-M-Notentest mit 36.864 Ereignissen; Eigenschaftstest der Dauerarithmetik; Speichergrößenprüfungen.
- Neuer Benchmark `velin-model-bench` für den Notenereignis-Kern der P03-Profile S/M/L; drei Release-Läufe mit Aufbau-, Validierungs- und Peak-RSS-Werten.
- Neue Abhängigkeit `getrandom 0.4.4` für die UUIDv4-Erzeugung; Lizenzprüfung und `THIRD_PARTY.md` erweitert.
- Projektgedächtnis, Architektur, Register, Test-, Performance-, Risiko-, README- und Übergabedokumentation auf den Etappe-2-Stand gebracht.

**Nicht umgesetzt:** Befehle/Undo/Redo, Satz/Notenrendering, Wiedergabe, Audio, MIDI, native `.velin`-Dateien, Produkt-UI, Barrierefreiheits-APIs, Paketierung und alle Produkttests. D01-Felder für Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren und Sicht-Layout sowie die Auflösung von `Mark::style_ref`/`Instrument::sound_channel` sind nicht Teil des Etappe-2-Kerndatenmodells.

## 3. Wichtige Dateien

| Datei | Zweck |
|---|---|
| `crates/velin-model/src/lib.rs` | Crate-Wurzel, `ObjectId` (UUIDv4, `new_v4`), Modul-Reexports. |
| `crates/velin-model/src/structure.rs` | Dokument, Satz, Abschnitt, Instrument, Zeile, Stimmen, VoiceNumber. |
| `crates/velin-model/src/content.rs` | Ereignisse, Akkorde, Pausen, Köpfe, Vorschläge. |
| `crates/velin-model/src/rhythm.rs` | Notenwerte, Punkte, Teilungsverhältnisse, Tuplet, Dauern. |
| `crates/velin-model/src/meter.rs` | Taktarten, Gruppen, Taktgrenzen, Striche, Nummernregeln. |
| `crates/velin-model/src/pitch.rs` | Geschriebene/klingende Tonhöhe, Transposition, Vorzeichen. |
| `crates/velin-model/src/anchor.rs` | Zeitanker und Grenzbindung. |
| `crates/velin-model/src/mark.rs` | Zeichen, Anker, Liniengeometrie, Geltung. |
| `crates/velin-model/src/view.rs` | Sichten, Quellen, Stimmmasen, Auszüge. |
| `crates/velin-model/src/validation.rs` | Alle Modellinvarianten, öffentliche Validierungs- und Abfrage-APIs. |
| `crates/velin-model/tests/model.rs` | 35 Integrations-, Eigenschafts- und Großpartitur-Tests. |
| `crates/velin-bench/src/bin/velin-model-bench.rs` | Modellbenchmark S/M/L. |
| `Cargo.toml`, `crates/velin-model/Cargo.toml`, `crates/velin-bench/Cargo.toml`, `Cargo.lock` | neue Abhängigkeiten (`getrandom`, `r-efi` transitiv) und Benchmark-Binary. |
| `scripts/audit-licenses.py`, `THIRD_PARTY.md`, `DECISIONS.md` | Lizenzprüfung und Beschluss DEC-0018. |
| `TESTING.md`, `PERFORMANCE.md`, `DEVELOPMENT_STATUS.md`, `REQUIREMENTS.tsv`, `KNOWN_ISSUES.md` | Nachweise, Messwerte, Stand, Register, Risiken. |
| `crates/velin-time`, `crates/velin-testkit`, `crates/velin-ui-bridge`, `apps/velin-desktop` | unveränderte Basis aus Etappe 1. |
| `Prompts/` | Etappen-Prompts und Regeln (extern hinzugekommen; nicht verändert). |

Die Spezifikationsdateien `Velin-Bauplan.md`, `Velin-Bauplan.pdf`, `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, `00-Start.md`, V01–V03 und `Kapitel/*` wurden nicht verändert.

## 4. Tatsächlich ausgeführte Tests und Nachweise

| Prüfung | Ergebnis |
|---|---|
| `./scripts/check.sh` | bestanden; Format, Clippy, Lizenz-, Schrift- und Registerprüfung, CMake-Build, C++-Analyzer, QML-Lint, CTest. |
| CTest Debug | **6/6 bestanden** (6,73 s). |
| `./scripts/build-release.sh` | Release-Build und CTest **6/6 bestanden**. |
| `./scripts/reproducibility-check.sh` | bestanden; Rust-Brücke, App-Bundle, Qt-Integrationstest und P03-Dateien byteidentisch; App-Hashes unverändert. |
| Rust-Tests (`cargo test --workspace --locked`) | **67 bestanden, 0 fehlgeschlagen**; davon `velin-model` 16 Unit-, 35 Integrations- und 1 Dokumentationstest. |
| Modelltest P03 M | 16 Zeilen × 256 Takte, 36.864 Tonereignisse; vollständige Validierung bestanden. |
| Eigenschaftstest | 2.000 deterministisch erzeugte Dauerfälle, zweimal mit demselben Seed; bestanden. |
| Modellbenchmark S/M/L | Drei Release-Prozessläufe; Notenlast 576 / 36.864 / 442.368 Ereignisse; bestanden. |
| Release-Anwendung | nativer `--smoke-test`: Exit 0, `VELIN_SMOKE_OK core=0.1.0 abi=1 application=Vélin`. |
| Clippy-Workspace | `--all-targets --all-features --locked -- -D warnings` bestanden. |
| Lizenzprüfung | 21 Workspace-Pakete, 23 externe Cargo-Pakete zulässig. |
| Schriftenprüfung | 3 Schriften mit Hash, Familie, Version und OFL 1.1 geprüft. |
| Registerprüfung | 1.699 Zeilen; 360 Matrixfälle, je genau ein Modul; 6 `IN_PROGRESS`, 1 `VERIFIED` (Prozessaudit), 0 `IMPLEMENTED`. |
| Produkttests | **0**; 360 MS-, 15 NT- und 14 W10-Fälle offen. |

Details und Befehle stehen in `TESTING.md`, Abschnitt 5. Die Modelltest-Logs liegen unter `build/`, insbesondere `build/workspace-tests-stage2.log`, `build/model-tests-2.log` und `build/model-bench-runs.tsv`.

## 5. Gemessene Leistungswerte

**Etappe 1 (unverändert):** `velin-bench` im Release-Profil, M1 Pro/16 GB/macOS 27.0.1. Geprüfte `Rational64`-Addition 21 ns/Operation; P03-Ereignisiteration 6–7 ns/Ereignis.

**Etappe 2:** `velin-model-bench`, Release, drei getrennte Prozessläufe, Notenereignis-Kern ohne Marks/Layout/Auszüge:

| Profil | Tonereignisse | Aufbau | Validierung | Peak-RSS |
|---|---:|---:|---:|---:|
| S | 576 | 0,050–0,080 ms | 0,293–0,306 ms | 2,47 MiB |
| M | 36.864 | 2,290–2,591 ms | 15,982–17,763 ms | 25,4–25,5 MiB |
| L | 442.368 | 28,544–29,957 ms | 219,702–235,384 ms | 253,5–256,6 MiB |

`size_of::<Event>()` = 160 Byte, `size_of::<NoteHead>()` = 112 Byte; die Ereignisvektoren haben im Benchmark keine Überkapazität. Es wurden **keine** P03-UI-, Satz-, Produktspeicher-, Audio- oder Hardwaremessungen durchgeführt. Einzelheiten und Verfahren: `PERFORMANCE.md`, Abschnitte 5.1 und 5.2.

## 6. Bekannte Lücken, Risiken und Blockaden

- P0.5–P0.7 und P0.10 offen; P0.4 (Windows-/Ubuntu-Toolchains), P0.8 (native Testdaten) und P0.9 (Testdatei/Verantwortung) nur teilweise erledigt.
- D01-Restfelder (Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen) fehlen; `Mark::style_ref` und `Instrument::sound_channel` sind noch nicht aufgelöst (ISSUE-018, OPEN-016).
- Qt 6.8.3/AGL: macOS-27-SDK hat keinen Link-Stub; CMake-Arbeitseingriff aktiv, QtGui lädt AGL aus dem Systemcache (ISSUE-013).
- QML-Cachegen zugunsten der Reproduzierbarkeit deaktiviert (DEC-0013/ISSUE-014); spätere Performancearbeit muss die Reproduzierbarkeit erhalten.
- Keine Paketierung/Signierung/Qt-Framework-Bündelung (ISSUE-015).
- `clang-tidy` nicht installiert; Clippy/Clang-Analyzer vorhanden (ISSUE-016).
- Native `.velin`-Dateien und P03-Nativedateien fehlen (ISSUE-017); der X01-Feldvertrag ist nicht eingefroren.
- Windows-11-, Ubuntu-24.04-/Wayland-/X11-/macOS-14-Systeme, P03-Referenzhardware, MuseScore-Referenz, FluidR3 GM, VST3-Testträger, FFmpeg, Produkt-Testkorpora, Audio-/MIDI-/Braille-Hardware fehlen.
- Es gibt keine bekannten Fehler in den ausgeführten Etappe-1- und Etappe-2-Tests; über Produktkorrektheit sagt das nichts aus.

Details: `KNOWN_ISSUES.md`.

## 7. Offene Anforderungen und Entscheidungen

- Register: **1.692 `OPEN`, 6 `IN_PROGRESS` (`STAGE-P0`, `REQ-P01-01`, `REQ-D01-01`, `REQ-D01-02`, `REQ-D02-01`, `REQ-D02-02`), 1 `VERIFIED` (`REQ-P00-01`, Prozessaudit), 0 `IMPLEMENTED`, 0 `BLOCKED`**.
- Keine musikalische Produktanforderung ist verifiziert.
- P0-Gate und P1–P8 offen.
- Wichtigste offene Entscheidungen: OPEN-002 (ABI-Handle-/Puffervertrag), OPEN-003 (Qt-Rendererintegration/Textshaping), OPEN-005 (VST3-Details), OPEN-008 (Feld-/Befehlsregister), OPEN-009 (Test-/Nachweismapping), OPEN-013 (QML-Cachegen/Performance), OPEN-015 (nativer P03-Writer), OPEN-016 (D01-Restfelder).
- Gelöst: OPEN-001 (Crates/Build) und OPEN-006 (Schriften); OPEN-002/009 teilweise. Siehe `DECISIONS.md`.

## 8. Verbindliche nächste Schritte

1. Zu Sitzungsbeginn `AGENTS.md`, `Prompts/README.md`, `DEVELOPMENT_STATUS.md`, `SESSION_HANDOFF.md` und die relevanten Fachkapitel lesen.
2. `git status` und `git log` prüfen; fremde Änderungen und `Prompts/` erhalten.
3. **Etappe 3 · Bearbeitungslogik, Undo und Speicherung** nur bei ausdrücklichem Auftrag beginnen. Zuständig: `Prompts/03-Bearbeitung-und-Speicherung.md`; fachliche Grundlagen D03–D05 und X01. Etappe 1 und das Etappe-2-Kerndatenmodell nicht neu aufbauen.
4. Ohne Etappenauftrag **P0** fortsetzen: Referenzartefakte/Lizenzen (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Prüfdaten (P0.8), vollständige Test-/Verantwortungszuordnung (P0.9), unabhängiger Review (P0.10). P0.4 nur für Plattform-SDKs nachführen.
5. D01-Restfelder gemäß OPEN-016 in den Fach-Etappen 5, 9, 10, 11 und 12 nachführen; vor einer Format-/Feldregistereinfrierung klären.
6. Keine P-Stufe als abgeschlossen, keine Produktanforderung als verifiziert markieren, solange der jeweilige Nachweis fehlt. Keine andere Etappe automatisch starten.

**Nicht als Nächstes tun:** Etappe 3 ohne Auftrag beginnen, musikfachliche Tests vortäuschen, P0 als erledigt bezeichnen, Produkttests aus Infrastruktur- oder Modelltests ableiten, Spezifikationswerte abschwächen, `Prompts/` überschreiben, veröffentlichen oder ein Remote anlegen.

## 9. Schnellprüfung

```bash
./scripts/check.sh
./scripts/build-release.sh
./scripts/reproducibility-check.sh
./build/cargo/release/velin-model-bench M
```

Die Etappen-Logs liegen lokal unter `build/` (nicht versioniert); die dauerhaften Zusammenfassungen stehen in `TESTING.md` und `DEVELOPMENT_STATUS.md`.

## 10. Git-Zustand

- Lokales Repository, Branch `main`, **kein Remote**.
- Frühere Commits: `f42cf0b` (Spezifikation und Projektgedächtnis), `c42ec92` (Handoff-Nachführung), `83a1a51` (Etappen-Prompts und Kurzaufträge; extern hinzugekommen), `149ec46` (Etappe 1), `8aeca6a` (Etappe-1-Handoff).
- Der Etappe-2-Arbeitsstand wurde als lokaler Commit `712fce1` gesichert (`feat: implement stage 2 musical data model`). Diese Handoff-Nachführung folgt als weiterer lokaler Commit; `git log` ist maßgeblich.
- Die Spezifikationsdateien sind unverändert. `Prompts/` wurde extern hinzugefügt, ist versioniert und bleibt inhaltlich unverändert.
