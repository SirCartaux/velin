# SESSION_HANDOFF.md — Wiedereinstieg in die nächste Sitzung

- Stand: 2026-12-23
- Übergebenes Arbeitspaket: **Etappe 1 · Architektur und technische Vorbereitung** (umgesetzt)
- Freigabestufe: **P0 · Vertrag in Arbeit** (nicht abgeschlossen)
- Nächster Schritt: **Etappe 2 nur auf ausdrücklichen neuen Auftrag**; ohne neuen Auftrag P0-Fortsetzung
- Musikalische Kernimplementierung: **nicht begonnen**

## 1. Wichtigste Aussage

Vélin hat jetzt eine **technische Basis**: Cargo-Workspace mit 21 Rust-Paketen, Qt-6.8.3/C++20-Fassade, minimale startfähige Qt-Quick-Diagnoseanwendung, C-ABI v1, automatisierte Tests, P03-Generatoren und reproduzierbare Release-Builds. Das ist keine Musiknotationssoftware im Produktsinn: Datenmodell, Befehle, Satz, Wiedergabe, Audio, MIDI, native Dateiformate und Produkt-UI fehlen vollständig.

**P0 ist nicht abgeschlossen, P1 ist nicht begonnen, Etappe 2 ist nicht begonnen.** Etappe 1 wurde ausdrücklich beauftragt und vor dem P0-Gate umgesetzt (DEC-0009); die P-Stufen bleiben getrennte Freigabestufen. Die 360 Matrixfälle bleiben Produkt-Solltests; keiner wurde ausgeführt.

## 2. In dieser Sitzung tatsächlich umgesetzt

- Endgültige Modul-/Crate-Struktur mit 21 Rust-Paketen, `apps/velin-desktop`, `apps/velin-cli` und `release-tooling`; Verantwortung, Datenbesitz, Abhängigkeitsregeln und Ausschlüsse in `ARCHITECTURE.md`.
- Alle 360 Matrixfälle je genau einem finalen Modul zugeordnet; Register auf finale Modulbezeichner umgestellt.
- Rust-Workspace (Edition 2024, Rust 1.99.0, `Cargo.lock`) und CMake/C++20-Build mit Presets.
- Qt 6.8.3 projektlokal installiert, CMake-Anbindung, ABI-Header und statische Rust-Brücke.
- Minimale Qt-Quick-Anwendung mit `VelinBridge` und sichtbarem Rust-Metadatendurchstich; nativer und Offscreen-Start.
- C-ABI v1 mit `velin_abi_version`, `velin_core_version`, `velin_application_name`, `velin_is_debug_build`.
- CTest-Tests: `velin.qt.integration`, `velin.desktop.smoke`, `velin.fonts.manifest`, `velin.requirements.register`, `velin.rust.workspace`, `velin.fixtures.p03`.
- Deterministischer S/M/L-Fixture-Generator `velin-fixturegen` (`velin.p03-fixture/1`), Manifeste, SHA-256 und Integrationstest.
- Benchmark `velin-bench` (Rust-Arithmetik, P03-Ereignisiteration).
- Qualitätsgate `scripts/check.sh`, Release-Skript, Bootstrap-Skript und Reproduzierbarkeitsskript.
- Drei Referenzschriften mit den geforderten SHA-256-Werten und OFL-Texten gebündelt und in Qt registriert.
- Zwei getrennte Cargo-Targets, zwei getrennte CMake-Release-Builds und zwei unabhängige P03-Generatorläufe byteidentisch.
- Projektgedächtnis, Architektur, Register, Test-/Performance-/Risikodokumentation aktualisiert.

**Nicht umgesetzt:** Datenmodell, Befehle/Undo, Satz/Rendering, Wiedergabe/Audio/MIDI, native `.velin`-Dateien, Produkt-UI, Barrierefreiheits-APIs, Paketierung und alle musikalischen Produkttests.

## 3. Wichtige Dateien

| Datei | Zweck |
|---|---|
| `Cargo.toml`, `crates/*`, `apps/*` | Workspace, 21 Crates, CLI-/Desktop-Targets. |
| `crates/velin-time/src/lib.rs` | `Rational64` mit exakter Zeit, Kürzung, geprüften Operationen, 7 Tests + Dokumentationstest. |
| `crates/velin-model/src/lib.rs` | `ObjectId` (UUIDv4), 4 Tests + Dokumentationstest. |
| `crates/velin-testkit/src/p03.rs`, `fixture.rs` | S/M/L-Szenarien, Generator, Manifest. |
| `crates/velin-ui-bridge/include/velin/ui_bridge.h`, `src/lib.rs` | C-ABI v1. |
| `apps/velin-desktop/src/main.cpp`, `VelinBridge.cpp`, `qml/Main.qml` | Diagnoseanwendung, QML-Ressourcen, Schriftenregistrierung. |
| `tests/qt_bridge_integration_test.cpp` | Qt/Rust-Integrationstest. |
| `resources/fonts/` | Inter 4.001, Source Serif 4.004, Bravura 1.482, OFL-Texte, Prüfsummen. |
| `fixtures/P03_MANIFEST.tsv` | Geprüfte P03-Zusammenfassung. |
| `scripts/check.sh`, `build-release.sh`, `reproducibility-check.sh` | Prüfung, Release, Reproduzierbarkeit. |
| `scripts/bootstrap-macos.sh`, `requirements-bootstrap.txt` | Lokale Toolchain und gepinnte Python-Bootstrap-Pakete. |
| `scripts/validate-requirements.py`, `validate-fonts.py`, `audit-licenses.py`, `analyze-cpp.py` | Automatisierte Register-, Schrift-, Lizenz- und C++-Analyse. |
| `ARCHITECTURE.md`, `DECISIONS.md`, `ROADMAP.md`, `DEVELOPMENT_STATUS.md` | Verbindliche Architektur, Beschlüsse, Arbeitsfolge, Stand. |
| `TESTING.md`, `PERFORMANCE.md`, `KNOWN_ISSUES.md`, `REQUIREMENTS.tsv` | Nachweise, Messwerte, Risiken, Anforderungen. |
| `Prompts/` | Etappen-Prompts und Regeln (extern hinzugekommen; nicht verändert). |

Die Spezifikationsdateien `Velin-Bauplan.md`, `Velin-Bauplan.pdf`, `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, `00-Start.md`, V01–V03 und `Kapitel/*` wurden nicht verändert.

## 4. Tatsächlich ausgeführte Tests und Nachweise

| Prüfung | Ergebnis |
|---|---|
| `./scripts/check.sh` | bestanden; inkl. Format, Clippy, Lizenz-, Schrift- und Registerprüfung, C++-Analyzer, QML-Lint, Build, CTest. |
| CTest Debug | **6/6 bestanden**. |
| `./scripts/build-release.sh` | Release-Build und CTest **6/6 bestanden**. |
| `./scripts/reproducibility-check.sh` | bestanden; Rust-Brücke, App-Bundle, Qt-Integrationstest und P03-Dateien byteidentisch. |
| Native Anwendung (Debug/Release) | Exit 0, `VELIN_SMOKE_OK core=0.1.0 abi=1 application=Vélin`, keine stderr-Meldung. |
| Offscreen-Anwendung | bestanden, keine Font-Fallback-Warnung. |
| Rust-Tests (`cargo test --workspace --locked`) | **20 bestanden, 0 fehlgeschlagen**. |
| Qt-Testfunktionen | 4 bestanden (inkl. init/cleanup). |
| C++-Static-Analyzer | 3 Übersetzungseinheiten, keine Befunde. |
| `clang-format`, `qmllint`, `cargo fmt`, `clippy -D warnings` | bestanden. |
| Lizenzprüfung | 21 Workspace-Pakete und 21 externe Cargo-Pakete zulässig. |
| Schriftenprüfung | 3 Schriften mit Hash, Familie, Version und OFL 1.1 geprüft. |
| Registerprüfung | 1.699 Zeilen; 360 Matrixfälle, je genau ein Modul. |
| Produkttests | **0**; 360 MS-, 15 NT- und 14 W10-Fälle offen. |

Details und Befehle stehen in `TESTING.md`, Abschnitt 5.

## 5. Gemessene Leistungswerte

Nur Entwicklungsmikrobenchmarks, keine P03-Messung: `velin-bench` im Release-Profil, am 2026-12-23 auf M1 Pro/16 GB/macOS 27.0.1.

- `velin-time/rational-checked-add`: 2.000.000 Additionen, 42,105–43,675 ms, 21 ns/Operation.
- P03-Ereignisiteration: 6–7 ns/Ereignis (S 0,790–0,843 ms für 200×576; M 5,543–5,602 ms für 20×36.864; L 6,487–7,028 ms für 2×442.368).

Es wurden **keine** P03-UI-, Satz-, Speicher-, Audio- oder Hardwaremessungen durchgeführt. Einzelheiten: `PERFORMANCE.md`.

## 6. Bekannte Lücken, Risiken und Blockaden

- P0.5–P0.7 und P0.10 offen; P0.4 (Windows-/Ubuntu-Toolchains), P0.8 (native Testdaten) und P0.9 (Testdatei/Verantwortung) nur teilweise erledigt.
- Qt 6.8.3/AGL: macOS-27-SDK hat keinen Link-Stub; CMake-Arbeitseingriff aktiv, QtGui lädt AGL aus dem Systemcache (ISSUE-013).
- QML-Cachegen zugunsten der Reproduzierbarkeit deaktiviert (DEC-0013/ISSUE-014); spätere Performancearbeit muss die Reproduzierbarkeit erhalten.
- Keine Paketierung/Signierung/Qt-Framework-Bündelung (ISSUE-015).
- `clang-tidy` nicht installiert; Clippy/Clang-Analyzer vorhanden (ISSUE-016).
- Native `.velin`-Dateien und P03-Nativedateien fehlen (ISSUE-017).
- Windows-11-, Ubuntu-24.04-/Wayland-/X11-/macOS-14-Systeme, P03-Referenzhardware, MuseScore-Referenz, FluidR3 GM, VST3-Testträger, FFmpeg, Produkt-Testkorpora, Audio-/MIDI-/Braille-Hardware fehlen.
- Es gibt keine bekannten Fehler in den ausgeführten Etappe-1-Tests; über Produktkorrektheit sagt das nichts aus.

Details: `KNOWN_ISSUES.md`.

## 7. Offene Anforderungen und Entscheidungen

- Register: **1.696 `OPEN`, 2 `IN_PROGRESS` (`STAGE-P0`, `REQ-P01-01`), 1 `VERIFIED` (`REQ-P00-01`, Prozessaudit), 0 `IMPLEMENTED`, 0 `BLOCKED`**.
- Keine musikalische Produktanforderung ist verifiziert.
- P0-Gate und P1–P8 offen.
- Wichtigste offene Entscheidungen: OPEN-002 (ABI-Handle-/Puffervertrag), OPEN-003 (Qt-Rendererintegration/Textshaping), OPEN-005 (VST3-Details), OPEN-008 (Feld-/Befehlsregister), OPEN-009 (Test-/Nachweismapping), OPEN-013 (QML-Cachegen/Performance), OPEN-015 (nativer P03-Writer).
- Gelöst: OPEN-001 (Crates/Build) und OPEN-006 (Schriften); OPEN-002/009 teilweise. Siehe `DECISIONS.md`.

## 8. Verbindliche nächste Schritte

1. Zu Sitzungsbeginn `AGENTS.md`, `Prompts/README.md`, `DEVELOPMENT_STATUS.md`, `SESSION_HANDOFF.md` und die relevanten Fachkapitel lesen.
2. `git status` und `git log` prüfen; fremde Änderungen und `Prompts/` erhalten.
3. **Etappe 2** nur bei ausdrücklichem Auftrag beginnen. Zuständig: `Prompts/02-Datenmodell.md`; fachliche Grundlagen D01, D02 und relevante N-/W-Definitionen. Etappe 1 nicht neu aufbauen.
4. Ohne Etappenauftrag **P0** fortsetzen: Referenzartefakte/Lizenzen (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Prüfdaten (P0.8), vollständige Test-/Verantwortungszuordnung (P0.9), unabhängiger Review (P0.10). P0.4 nur für Plattform-SDKs nachführen.
5. Keine P-Stufe als abgeschlossen, keine Produktanforderung als verifiziert markieren, solange der jeweilige Nachweis fehlt. Keine andere Etappe automatisch starten.

**Nicht als Nächstes tun:** Etappe 2 ohne Auftrag beginnen, musikfachliche Tests vortäuschen, P0 als erledigt bezeichnen, Produkttests aus Infrastrukturtests ableiten, Spezifikationswerte abschwächen, `Prompts/` überschreiben, veröffentlichen oder ein Remote anlegen.

## 9. Schnellprüfung

```bash
./scripts/check.sh
./scripts/build-release.sh
./scripts/reproducibility-check.sh
```

Die Etappe-1-Logs liegen lokal unter `build/` (nicht versioniert); die dauerhaften Zusammenfassungen stehen in `TESTING.md` und `DEVELOPMENT_STATUS.md`.

## 10. Git-Zustand

- Lokales Repository, Branch `main`, **kein Remote**.
- Frühere Commits: `f42cf0b` (Spezifikation und Projektgedächtnis), `c42ec92` (Handoff-Nachführung), `83a1a51` (Etappen-Prompts und Kurzaufträge; extern hinzugekommen).
- Etappe-1-Commit: `149ec46` (`feat: establish stage 1 architecture and technical foundation`). Diese Handoff-Nachführung wird als weiterer lokaler Commit gesichert; `git log` ist maßgeblich.
- Die Spezifikationsdateien sind unverändert. `Prompts/` wurde extern hinzugefügt, ist versioniert und bleibt inhaltlich unverändert.
