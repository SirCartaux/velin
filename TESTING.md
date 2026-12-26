# TESTING.md — Prüfstrategie, Nachweise und tatsächlich ausgeführte Prüfungen

- Stand: 2026-12-23
- Produktstatus: **Etappe 1 und Etappe 2 abgeschlossen; Etappe 3 (Befehlssitzung, Undo/Redo, vorläufiges `.velin`, Sicherung/Journal) in Bearbeitung; keine Musik-Bedienoberfläche; keine Produktabnahme.**
- Ausgeführt wurden Spezifikations-/Umgebungsvorprüfungen sowie die automatisierten Etappe-1-, Etappe-2- und Etappe-3-Zwischenstands-Prüfungen. Von den 360 Matrixfällen, NT- und W10-Fällen wurde **keiner** als Produktfall ausgeführt. `REQ-P00-01` (Prozessaudit) und `REQ-D01-01` (D01-Typen/Kardinalitäten, Modellnachweise) sind `VERIFIED`; beides ist kein Produktnachweis. Der Etappe-3-Zwischenstand umfasst **123 bestandene Rust-Tests**; die vollständige Etappenprüfung (check/release/repro) steht noch aus.

## 1. Grundregeln

- Ein Test gilt nur als bestanden, wenn er tatsächlich ausgeführt wurde und das Ergebnis nachweisbar ist.
- `REQUIREMENTS.tsv` enthält keine erfundenen Testergebnisse. Geplante Testfälle sind `VT-*` oder `GATE-P*` und gelten erst nach Ausführung als belegt.
- Ein Test oder Sollwert wird niemals verändert, weil eine Implementierung ihn nicht besteht.
- Tests prüfen generische Regeln; es gibt keine fest einprogrammierten Ergebnisse für Testpartituren.
- Jede musikalische Änderung wird mit Vorzustand, Operation, Rückgängig, Wiederholen, Speichern, Schließen und Wiederöffnen geprüft, soweit die gleichzeitige Prüfung zulässig ist.
- Getestet wird auf mehreren Ebenen: Modell, Befehl, Satz, Anzeige, Klang, Datei, Export, Barrierefreiheit, Plattform und Leistung. Eine dieser Ebenen allein genügt nicht.
- Testläufe werden mit Prüf-ID, Unterfall, Zielsystem, Build, Eingabestand, Befehlspfad, Ergebnis, Nachweisdatei und Verantwortlichkeit protokolliert (R03).
- Fehlende Fremdtreiber/Geräte blockieren nur den betroffenen Lauf und werden als Blockade dokumentiert. Sie werden nicht als bestanden gezählt.
- Tests dürfen nicht durch eine Abschwächung der Spezifikation, durch stilles Weglassen von Stimmen oder durch deaktivierte Prüfungen „grün“ werden.
- Ein grüner Infrastruktur- oder Modelltest ist ausdrücklich kein Nachweis einer vollständigen musikalischen Produktanforderung.

## 2. Test-IDs und Ebenen

| Testfamilie | Bedeutung | Status |
|---|---|---|
| `MS-001`–`MS-360` | Verbindliche Fälle aus `Velin-Pruefmatrix.tsv`; 353 Kern, 7 Extern. | definiert, nicht als Produktfall ausgeführt |
| `NT01`–`NT15` | Zusätzliche Übernahme-/Rückweg-/Persistenzfälle aus N11. | definiert, nicht ausgeführt |
| `W10.01`–`W10.14` | Exakte Wiedergabe-Abnahmefälle aus W10. | definiert, nicht ausgeführt |
| `VT-<Kapitel>-<nr>` | Aus abgeleiteten Anforderungen geplante Verifikationen; `VT-P00-01` wurde als Prozessaudit durchgeführt. | geplant; ein Prozessaudit ausgeführt |
| `VT-INST-###`, `VT-TMPL-###`, `VT-ACT-###`, `VT-DOC-###`, `VT-TUNE-###` | Geplante Einzelnachweise der 1.185 Inventareinträge. | geplant, nicht implementiert |
| `GATE-P0`–`GATE-P8` | Austrittsprüfungen der Baufolge. | P0 in Arbeit, P1–P8 offen |
| Etappen-Infrastruktur | CTest `velin.qt.integration`, `velin.desktop.smoke`, `velin.fonts.manifest`, `velin.requirements.register`, `velin.rust.workspace`, `velin.fixtures.p03`. | am 2026-12-23 ausgeführt und bestanden |

Ein Test-Ticket allein ist kein Test. Ein skizziertes Vorgehen ist kein Nachweis. Ein Screenshot ohne reproduzierbaren Eingabestand ist kein vollständiger Nachweis.

## 3. Vorgesehene Testarten

### 3.1 Modell- und Kernprüfung

- Eigenschaftstests für rationale Zeit, Kürzung, Überlauf, Teilungsfaktoren und Anker.
- 100.000 reproduzierbare Änderungen mit vollständigem Undo/Redo und Validierung nach jedem Schritt (P1).
- Vergleich von inkrementellem Satz und vollständigem Neusatz nach jeder Befehlsfolge (P02/P3).
- Roundtrip von `.velin` (Paket und Ordner), Manifest-/Prüfsummenprüfung, Migrationskopien.
- Schreibabbruch nach jedem einzelnen Schritt, Journalrecovery, Rotation, voller Datenträger, Fremdfassung.
- Identische Aktionen aus Tastatur, Maus, Befehlssuche, CLI und Erweiterungsschnittstelle erzeugen dieselbe normale Änderung.

### 3.2 Musikalische Abnahme

- NT01–NT15 mit Übernahme, Undo, Redo, Speichern, Schließen, Öffnen sowie Auszug/Sichten.
- 360 Matrixfälle, nach Bereich und Typ getrennt ausgewertet.
- W10.01–W10.14 mit Frame-, Pegel-, Routing- und Formnachweis auf Basis von 48 kHz, Startframe 0, 4/4, 120 Viertel/min, 100 % Übetempo, ohne Effekte/Einzähler.
- „Faden“ gemäß P06: 56 rhythmische Ereignisse, vier Auszüge, neun Taktbesuche, 18,55145658 s bis zur Schlussgrenze, Frame 890470, sieben gedruckte Takte; Violaauszug mit eigenem Umbruch und musikalisch gekoppelter Änderung.
- Inkonsistenzen zwischen Darstellung, Wiedergabe und Datei werden als Fehler gewertet.

### 3.3 Satz-, Druck- und Sichtprüfung

- V01–V04, L01–L04, U01–U05, B01–B05.
- Position/Größe ±1 dp, Grundlinien ±1 dp, Vollflächen ±1 je RGB-Kanal; Animationsphasen mit einem Bildintervall Toleranz; Kanten-Antialiasing innerhalb eines Gerätepixels zulässig.
- 760 × 520, 1024 × 768, 1440 × 900 und 1920 × 1080; jeweils hell/dunkel, 100 %/200 % UI-Skalierung, Standard und reduzierte Bewegung.
- Identische Satzentscheidung in Fenster und PDF; Schriften mit SHA-256 und eingebetteten Teilmengen/Pfaden.
- Auszüge: Musik gekoppelt, Seite/Umbruch/Position/Textsichtbarkeit lokal; kein Rückimport.

### 3.4 Wiedergabe- und Audioprüfung

- Formplan, Tempointegration, Fermaten, Atemzeichen, Swing, Dynamik, Artikulation, Verzierungen, Tremoli, Pedale, Bends, Klangwechsel.
- W10 exakte Frame-/Pegelwerte; Ereignisprotokoll verlustfrei als UTF-8-TSV.
- 30-Minuten-Lauf mit M in Schleife, Änderung/Ton alle 2 s, Speichern alle 10 s, Callback p99 < 1,6 ms.
- Geräteverlust, MIDI-Ausfall, VST3-Absturz/Timeout, hängende Töne, Pedalrückstände, Hilfsprozessausfall.
- Kein Test „hörbar ähnlich“ als Ersatz für die definierte Spezialklang-/Anbieterkompatibilität.

### 3.5 Zugänglichkeitsprüfung

- Vollständige Bedienung ohne Zeigegerät vom leeren Dokument bis zum Export.
- VoiceOver (macOS), NVDA (Windows), Orca (Ubuntu).
- Braille-Ausgabe, Braille-Navigation, sechspunktige Eingabe, BRF-Transkription.
- Fokusführung, Escape-Rückkehr, F6-Ziele, Ansageformat, Kontrastverhältnisse, reduzierte Bewegung, Touch-Profil.
- Virtuelle Erzeugung nur sichtbarer Systeme/Nachbarn; Zugriff auf beliebige Takte auf Anfrage.

### 3.6 Import-/Export- und Sicherheitsprüfung

- MusicXML 4.0, MXL, partwise/timewise, Vorschläge, Stimmen, Bindungstrennung, Richtungsoffsets, Schema-Validierung.
- MSCZ/MSCX, MEI Basic 5.1, MIDI-Typ 0/1, Altformate MS-294–MS-301, KAR-Silben, TAB, Schlagwerk.
- Isolierter Parser, Entpackgrenzen, keine XML-Entitäten/Skripte, symbolische Links, Pfadausbrüche, Dubletten.
- PDF/SVG/PNG/BRF, WAV/FLAC/MP3/Ogg/AAC, MP4 mit lokalem FFmpeg-Adapter.
- CLI-Vertrag: keine Rückfragen/Fenster, Exit-Codes 0–6, standardmäßige Ablehnung bei Verlust/Überschreiben.
- WASM-Erweiterungen: Manifest, Berechtigungen, Speicher-/Zeitlimits, Transaktionsabbruch.

### 3.7 Plattform- und Leistungsprüfung

- macOS 14+ Apple Silicon, Windows 11 x64, Ubuntu 24.04 x64 unter Wayland und X11.
- P03-Referenzgeräte und Gegenproben; S/M/L, p95-Verfahren, Start, Scrollen, Zoom, Leerlauf, 50 Öffnen-Schließen-Zyklen, Speicher, Audio, MIDI.
- Jede Plattform-, Speicher- und Energieklasse getrennt; keine Übertragung eines Ergebnisses auf eine andere Plattform.

## 4. Tatsächlich ausgeführte Spezifikations- und Umgebungsvorprüfungen

Diese Prüfungen wurden am 2026-12-23 auf dem Host ausgeführt. Sie prüfen die **Übergabedaten** und die Umgebung, nicht die Anwendung. Sie sind keine Produktabnahmen.

| ID | Prüfung | Ergebnis | Nachweis |
|---|---|---|---|
| SPEC-001 | Vollständiges Lesen von `00-Start.md`, `Velin-Bauplan.md` (2.581 Zeilen) einschließlich aller Kapitel, Matrix, Inventar und der 11 Einzelkapitel; Sichtung von V01–V03. | abgeschlossen | Sitzungsprotokoll; diese Datei. |
| SPEC-002 | Matrixstruktur und -inhalt: 360 Zeilen, 360 eindeutige IDs, exakt fortlaufend `MS-001`–`MS-360`, keine leeren Felder, 25 Bereiche, 138 Quellen, 353 Kern / 7 Extern. | bestanden | Python-Prüflauf, seinerzeit dokumentiert. |
| SPEC-003 | Abgleich der Matrix mit dem M-Kapitel des Bauplans: 360 Einträge, ID, Bereich, Funktion, Soll-Test, Quelle und Typ stimmen überein. | bestanden | Python-Prüflauf. |
| SPEC-004 | Abgleich der 12 Matrix-Kapiteldateien (je 30 Fälle) mit der Gesamtmatrix: alle 360 Zeilen identisch. | bestanden | Python-Prüflauf. |
| SPEC-005 | Inventar: 1.185 Zeilen, 1.185 eindeutige Paare aus Klasse und Kennung; Klassen 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen; exakte Übereinstimmung mit dem Inventarabschnitt des Bauplans. | bestanden | Python-Prüflauf. |
| SPEC-006 | Einzelkapitel `01-A.md` bis `11-R.md`: alle 11 Dateien sind byteinhaltlich mit den entsprechenden Abschnitten des Bauplans identisch (jeweils nach Entfernen des abschließenden Zeilenumbruchs). | bestanden | Python-Prüflauf. |
| SPEC-007 | Visuelle Referenzen: V01, V02 und V03 sind lesbare PNG-Dateien, jeweils 1440 × 900, RGB. Inhaltliche Sichtung: V01 Schreibzustand „Faden“; V02 Dynamikeditor am p; V03 Taktartdialog mit 7/8-Vorschau 2+2+3. | bestanden (Sichtprüfung, keine Pixelabnahme) | Bilddateien; SHA-256 in DEC-0001. |
| SPEC-008 | SHA-256-Baseline der Übergabedateien erfasst. | bestanden | DEC-0001. |
| SPEC-009 | Registerprüfung: 1.699 Zeilen, 11 Spalten, 360 Matrixfälle lückenlos, 1.185 Inventareinträge; aktuelle Statusverteilung siehe Abschnitt 9. | bestanden | `scripts/validate-requirements.py`, CTest `velin.requirements.register`. |
| ENV-001 | Ursprüngliche Hostprüfung vor dem Bootstrap: macOS 27.0.1 arm64 (Apple M1 Pro, 16 GB), Rust 1.99.0, CMake 4.4.3, Apple Clang 21.0.0, Git 2.54.0, Python 3.14.3; Qt 6.8.3 damals nicht auf dem Host installiert. | erfasst; Qt-Lücke nachinstalliert | Historie `0-Start`/Projektgedächtnis. |
| ENV-002 | Umgebung nach Bootstrap: lokale Toolchains unter `.tools/`; Qt 6.8.3, Rust/Cargo 1.99.0, Apple Clang 21.0.0.21000503, CMake 4.4.3, Python 3.14.3, aqtinstall 3.3.0, GNU Make 3.81; Referenzschriften mit SHA-256 gebündelt. | bestanden | `scripts/check.sh`; `resources/fonts/`. |

Zusätzliche Feststellungen:

- Die Spezifikationsdateien liegen direkt in der Projektwurzel; DEC-0001 löst die abweichende Startbeschreibung auf.
- Vor dem Bootstrap war Qt 6.8.3 nicht systemweit vorhanden. Es wurde projektlokal unter `.tools/Qt/6.8.3/macos` installiert; das System wurde nicht verändert.
- Die initial im Benutzerfontordner gefundene Datei `InterVariable.ttf` war kein Nachweis der geforderten Fassung. Die exakten Dateien wurden inzwischen beschafft, per SHA-256 geprüft und gebündelt.
- Die PDF-Lesefassung wurde als Datei mit Prüfsumme archiviert; der inhaltliche Abgleich erfolgte maßgeblich gegen die führende Markdown-Fassung und die Einzelkapitel.

## 5. Ausgeführte Etappenprüfungen

### 5.1 Umgebung

| Merkmal | Wert |
|---|---|
| Host | macOS 27.0.1 arm64, Apple M1 Pro, 16 GB RAM |
| Rust | 1.99.0, Edition 2024, `rust-toolchain.toml`; Cargo-Workspace mit 21 Paketen |
| Qt | 6.8.3 (`macos clang_64`), projektlokal unter `.tools/Qt` |
| C++ | C++20, AppleClang 21.0.0.21000503 |
| Build | CMake 4.4.3, GNU Make 3.81, Presets `macos-debug`/`macos-release` |
| Python/Hilfswerkzeuge | Python 3.14.3, aqtinstall 3.3.0 (gepinnt in `scripts/requirements-bootstrap.txt`) |
| Schriften | Inter 4.001, Source Serif 4.004, Bravura 1.482; SHA-256 und OFL-Texte in `resources/fonts/` |

Der Host ist **nicht** die P03-Referenz (MacBook Air M1/8 GB). Die Werte sind keine Plattform- oder P03-Abnahme.

### 5.2 Build, Start und CTest

| Prüfung | Befehl | Ergebnis |
|---|---|---|
| Letztes vollständiges Debug-Qualitätsgate (Etappe 2) | `./scripts/check.sh` | bestanden; Formatierung, Clippy, Lizenz-, Schrift- und Registerprüfung, CMake-Build, C++-Analyzer, QML-Lint, CTest. Nach den Etappe-3-Änderungen **nicht erneut ausgeführt**. |
| Debug-CTest (Etappe 2) | `ctest --preset macos-debug` | 6/6 bestanden (D01-Abschlusslauf, 523,81 s; der Fixture-Test erzeugte die Testdaten frisch) |
| Release-Build und -Test (Etappe 2) | `./scripts/build-release.sh` | Build bestanden, CTest 6/6 bestanden (6,19 s); nach Etappe 3 nicht erneut ausgeführt |
| Native Anwendung starten (Etappe 2) | `velin-desktop --smoke-test` ohne `QT_QPA_PLATFORM` | Debug und Release: Exit 0, `VELIN_SMOKE_OK core=0.1.0 abi=1 application=Vélin`, keine stderr-Meldung |
| Offscreen-Test (Etappe 2) | CTest | bestanden, keine Font-Fallback-Warnung |

Die sechs CTest-Einträge sind:

1. `velin.qt.integration` — Qt-Test mit ABI-/Header-Abgleich und Rust-Metadaten über Qt Quick; 4 QtTest-Funktionen (inklusive init/cleanup).
2. `velin.desktop.smoke` — startet die Anwendung mit `--smoke-test`.
3. `velin.fonts.manifest` — prüft Hash, Familie, Version und OFL-Text der drei Schriften.
4. `velin.requirements.register` — prüft 1.699 Zeilen, alle 360 MS-IDs und die finale Modulzuordnung.
5. `velin.rust.workspace` — `cargo test --workspace --locked`.
6. `velin.fixtures.p03` — erzeugt S/M/L-Testdaten mit dem Fixture-Generator.

Rust-Testlauf nach dem Etappe-3-Zwischenstand (`cargo test --workspace --locked`, Log `build/workspace-tests-stage3-12.log`): **123 bestanden, 0 fehlgeschlagen**. Aufschlüsselung: 8 `velin-time`-Unit-Tests + 1 `Rational64`-Dokumentationstest, 17 `velin-model`-Unit-Tests + 47 `velin-model`-Integrationstests + 1 `ObjectId`-Dokumentationstest, 1 `velin-document`-Unit-Test, 25 `velin-command`-Integrationstests, 1 `velin-format`-Unit-Test + 9 `velin-format`-Integrationstests, 6 `velin-session`-Integrationstests, 6 `velin-testkit`-Unit-Tests + 1 Manifest-Integrationstest. Der frühere Etappe-2-Lauf mit 79 Tests bleibt unter `build/workspace-tests-d01.log` erhalten. `velin-model-bench` und `velin-bench` sind Entwicklungsbenchmarks ohne eigene Tests.

Weitere Nachweise (soweit nicht anders vermerkt, Etappe-2-Stand):

- `cargo fmt --all --check`: bestanden (Etappe 2); nach Etappe 3 wurde `cargo fmt --all` ausgeführt, aber kein neuer `--check`-Lauf protokolliert.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: bestanden (Etappe 2). Nach Etappe 3 gezieltes Clippy für `velin-time`, `velin-model`, `velin-document`, `velin-command`, `velin-format` und `velin-session` mit denselben Flags: bestanden (`build/clippy-stage3-15.log`).
- C++-Static-Analyzer (`scripts/analyze-cpp.py`): drei eigene Übersetzungseinheiten, keine Befunde (Etappe 2; keine neuen C++-Änderungen in Etappe 3).
- `clang-format --dry-run --Werror`: bestanden (Etappe 2).
- `qmllint`: keine Ausgabe, Exit 0 (Etappe 2).
- `scripts/audit-licenses.py`: nach Etappe 3 **21 Workspace-Pakete und 37 externe Cargo-Pakete** mit zulässigen Lizenzen (`build/license-stage3-2.log`). Neu sind unter anderem `flate2`, `unicode-normalization`, `zip` und die Deflate-/ZIP-/Unicode-Transitivität.
- `scripts/validate-fonts.py`: 3 Schriften mit Hash, Familie, Version und OFL 1.1 geprüft (Etappe 2).
- `scripts/validate-requirements.py`: nach der Registeränderung **1.699 Zeilen, 360 Matrixfälle lückenlos, jeder mit genau einem finalen Modul; Status 1.682 `OPEN`, 15 `IN_PROGRESS`, 2 `VERIFIED`**.
- `clang-tidy` ist auf dem Referenzhost nicht installiert. Die CMake-Option und `.clang-tidy` sind vorbereitet; die statische Analyse erfolgt derzeit über Clippy und den Clang-Static-Analyzer.

### 5.3 Reproduzierbarkeit

`scripts/reproducibility-check.sh` wurde am 2026-12-23 für Etappe 1 ausgeführt und nach Etappe 2 erneut bestanden; die Artefakthashes blieben unverändert, weil die Modellcrate noch nicht in die Qt-Anwendung gelinkt ist.

| Artefakt | Nachweis |
|---|---|
| Rust-Brücke (`libvelin_ui_bridge.a`) | Zwei getrennte Cargo-Targets: `df7c482a8ee3946ae08322d78cb1f3b24af6b829ae5ad616156e3fa58771d22f`, byteidentisch. |
| Anwendungsbundle | Zwei getrennte CMake-Release-Builds (Preset und separates Verzeichnis): byteidentisch; Binär-SHA-256 beider: `c65b7d0dfd8c66aab89b08a4d89a0e1dfc198afaebf72a90854e0cc1622c2c22`. |
| Qt-Integrationstest | Zwei getrennte CMake-Release-Builds: byteidentisch; SHA-256: `5460f59721c94580973aff4518094d0e1d146a9473fa9cdd77a43559ad905172`. |
| P03-Testdaten | Zwei unabhängige Generatorläufe: byteidentisch; alle Hashwerte stimmen mit `fixtures/P03_MANIFEST.tsv` überein. |

Der Reproduzierbarkeitslauf nutzt dasselbe gepinnte Toolchain- und Qt-Setup. Die QML wird ohne Buildcache und ohne generierte `qmldir`-Hilfsressourcen verwendet (DEC-0013). Das ist eine bewusste Einschränkung der QML-Laufzeitperformance, die als OPEN-013 geführt wird.

### 5.4 Prozess- und D01-Typverifikation

`VT-P00-01` wurde als Audit der Auftrags- und Git-Historie durchgeführt: Die Baseline `f42cf0b`/`c42ec92` enthielt keine Build- oder Anwendungsdateien; die Codebasis wurde erst nach dem ausdrücklichen Etappe-1-Auftrag angelegt. Ergebnis: bestanden. `REQ-P00-01` ist im Register `VERIFIED`.

`VT-D01-01` wurde mit dem Modelltestlauf am 2026-12-23 bestanden: 16 Unit-Tests, 47 Integrationstests und ein Dokumentationstest prüfen die D01-Typen und Kardinalitäten einschließlich der nachgeführten D01-Pflichtfelder und W06-Ausführungswerte. `REQ-D01-01` ist daher `VERIFIED`; die Nachweise belegen Typen, Referenzen und Invarianten, nicht die fachliche Auswertung in Satz, Wiedergabe oder Mischung und keinen MS-/NT-/W10-Produktfall.

### 5.5 Produkttests

**Keine** der 360 Matrixfälle, 15 NT-Fälle oder 14 W10-Fälle wurde als Produktfall ausgeführt. Es gibt das D01-Datenmodell und den D02-Modellkern aus Etappe 2 sowie Befehlssitzung und vorläufige `.velin`-Speicherung aus Etappe 3, aber keine sichtbare Musik-Bedienfunktion, keinen Satz, keine Wiedergabe und keine Audioausgabe. Die 360 Modulzuordnungen sind Traceability, keine Testergebnisse.

### 5.6 Etappe-2-Modellprüfungen

Ausgeführt am 2026-12-23 im Debug-Profil und, soweit angegeben, im Release-Profil. Die Modelltests liegen in `crates/velin-model/tests/model.rs` und in den Unit-Testmodulen der Crate.

| Prüfung | Umfang | Ergebnis | Nachweis |
|---|---|---|---|
| Modell-Unit-Tests | 16 Tests: Notenwerte von Maxima bis 1/1024, Punktierungen, Standard- und verschachtelte Teilungsverhältnisse, Tonhöhen/Transpositionen, UUIDv4 | bestanden | `build/workspace-tests-d01.log` |
| Modell-Integrationstests | 47 Tests: komplexe Taktarten, verschachtelte Triolen/Quintolen, Halteketten über Taktgrenzen, vier Stimmen, Vorschläge, enharmonische und mikrotonale Köpfe, Zeichenanker, verknüpfte Zeilen, Sichten, große Partitur, Fehler- und Überlauffälle, Determinismus sowie die D01-Feldgruppen | bestanden | `build/workspace-tests-d01.log` |
| Davon D01-Pflichtfelder | 12 neue Tests: Stilbasis/-felder/Referenzen, Ressourcenfelder/-verweise, Mixerziele/-kanäle/-bereiche, Spielbereich, Instrumentenwechselspur, Schlüssel-/Tonartspuren, globale Zeitspuren, Formverbindungen, Sicht-Layout, W06-Ausführungswerte, Mixerziel auf Instrumentenwechsel | bestanden | `build/workspace-tests-d01.log` |
| Eigenschafts-/Zufallstest | 2.000 deterministisch erzeugte Dauerfälle, zweimal mit demselben Seed berechnet; positive exakte Brüche und Übereinstimmung mit der manuellen Faktorproduktberechnung | bestanden | `random_duration_law_is_reproducible` |
| P03-M-Notenlast | 16 Instrumente × 256 Takte, 36.864 Tonereignisse; vollständige `Score::validate`-Prüfung | bestanden | `large_p03_m_score_validates`, `build/workspace-tests-d01.log` |
| Deterministischer Aufbau | Zwei getrennte Aufbauten mit gleichem Seed erzeugen strukturell gleiche Sätze | bestanden | `identical_seeded_builds_are_identical` |
| Speicherlayout | `Event` 232 B, `NoteHead` 112 B, `EventExecution` 80 B; Ereignisvektoren ohne Überkapazität im S/M/L-Benchmark | bestanden | `storage_sizes_remain_compact`, `build/model-bench-runs-d01.tsv` |
| Modellbenchmark S/M/L | Release-Profil, drei getrennte Prozessläufe je Profil; Aufbau, Validierung und Prozessspitze | bestanden | `build/model-bench-runs-d01.tsv`, `build/model-bench-rss-d01.log`, PERFORMANCE.md Abschnitt 5.2 |
| Clippy (Workspace) | `--all-targets --all-features --locked -- -D warnings` | bestanden | `build/check-d01.log` |

Der Modellbenchmark enthält den Notenereignis-Kern der P03-Profile, aber nicht deren Gabel-/Bogen-/Probenzeichen oder Auszüge. Er ist ein Entwicklungsmikrolauf des Modells, keine P03-Produkt- oder Speicherabnahme.

### 5.7 Etappe-3-Zwischenstand: Befehlssitzung, Format, Sicherung und Journal

Ausgeführt am 2026-12-23 auf demselben macOS-Host, Debug-Profil, mit `cargo test --workspace --locked` (`build/workspace-tests-stage3-12.log`):

| Prüfung | Umfang | Ergebnis | Nachweis |
|---|---|---|---|
| Befehlssitzung | 25 Integrationstests in `crates/velin-command/tests/commands.rs`: Einfügen/Entfernen, Werte/Kopfhöhen, Akkordköpfe, Takt einfügen/löschen, letzter-Takt-Regel, Zeichenbindungs-Rollback, Taktart-/Taktlängenänderung, Taktteilung/-verbindung, Zeiterhalt-Umverteilung samt Ausgleichstakt, ID-Wiederverwendung, Anker-, Auswahl-/Cursor- und Undo/Redo-Rundlauf, „Taktzahl halten“ samt Sperren, Vorschau-/Ablehnungsfälle, ungültige Ziele, veraltete Revision, Dirty-Nachführung, Wiederholungszweig-Verwerfung | bestanden | `build/workspace-tests-stage3-12.log` |
| 100.000-Änderungen-Rundlauf | Ein Ereignis, 100.000 wechselnde `SetHeadPitch`-Operationen, 100.000× Undo, 100.000× Redo; Vergleich Ausgangs-/Enddokument; Revision und Verlaufslänge geprüft | bestanden | `hundred_thousand_changes_validate_and_round_trip` |
| Dokumentrevision | Monotone Revision, Überlaufschutz, `DocumentSnapshot` | bestanden | `velin-document`-Unit-Test |
| Serde | Exakte rationale Brüche im JSON; vollständiger Modellrundlauf über Formatfixture; 53-Bit-sichere Ganzzahlen in Modell, Manifest und Journal | bestanden | `rational_serde_uses_exact_string_components`, `large_values_use_strings_and_small_values_use_numbers`, Format-Rundlauftests |
| Formattests | 1 Unit- und 9 Integrationstests: kanonisches JSON/NFC, Ordner-/ZIP-Rundlauf mit 33 Takten und zwei Blöcken, Korruption/Prüfsumme, Versions-/Pflichtmerkmale, bestehende Ordner, Fremdfassung/Sicherung, Journalrecovery, 53-Bit-sichere Ganzzahlen, exklusive Neuanlage, Ausgleichstakt-Kennzeichen | bestanden | `build/format-tests-9.log` |
| Sitzung | 6 Integrationstests in `crates/velin-session/tests/workspace.rs`: automatische Journalisierung über Execute/Undo/Redo, Recovery, Sicherung mit Vorfassung, Fremdfassungsschutz, ausdrückliches Journal-Verwerfen, Neuanlage, Speichern einer wiederhergestellten Kopie, Kopie ohne Zielwechsel und Recovery-Metadaten | bestanden | `build/session-tests-4.log` |
| Gezieltes Clippy | `velin-time`, `velin-model`, `velin-document`, `velin-command`, `velin-format`, `velin-session`; `--all-targets --all-features --locked -- -D warnings` | bestanden | `build/clippy-stage3-15.log` |
| Lizenzprüfung | 21 Workspace-Pakete, 37 externe Cargo-Pakete | bestanden | `build/license-stage3-2.log` |
| Registerprüfung | 1.699 Zeilen, 360 Matrixfälle mit je einem Modul; Status 1.682/15/2 | bestanden | `scripts/validate-requirements.py`; Ausgabe im Sitzungsprotokoll |

**Nicht ausgeführt nach Etappe 3:** `./scripts/check.sh`, `./scripts/build-release.sh`, `./scripts/reproducibility-check.sh`, CTest/QML/C++-Analyse, ein vollständiger Workspace-Clippy-Lauf, ein Formatprüfungslauf, ein C-ABI-/Qt-Integrationstest der neuen Kernschnittstellen und alle Produktprüfungen. Der 100.000-Änderungen-Test belegt die Transaktions-, Validierungs- und Undo/Redo-Fähigkeit für wechselnde Kopfhöhen; er ersetzt nicht die vollständige D04-/D05-Befehlssemantik.

## 6. Matrixumfang nach Bereich

| Bereich | IDs | Anzahl |
|---|---|---:|
| Projekt | 001–009 | 9 |
| Navigation | 010–020 | 11 |
| Zugänglichkeit | 021–027 | 7 |
| Eingabe | 028–045 | 18 |
| Bearbeiten | 046–061 | 16 |
| Besetzung | 062–075 | 14 |
| Auszüge | 076–083 | 8 |
| Takt und Rhythmus | 084–113 | 30 |
| Tonhöhe | 114–130 | 17 |
| Ausdruck | 131–161 | 31 |
| Ablauf | 162–172 | 11 |
| Tasten und Spezialnotation | 173–182 | 10 |
| Gitarre und TAB | 183–198 | 16 |
| Schlagwerk | 199–205 | 7 |
| Text und Harmonie | 206–230 | 25 |
| Satz und Druck | 231–249 | 19 |
| Tempo und Transport | 250–262 | 13 |
| Klang | 263–279 | 17 |
| Dateien | 280–301 | 22 |
| Ausgabe | 302–313 | 12 |
| Externe Arbeitsweisen | 314–318 | 5 |
| Anpassung | 319–330 | 12 |
| Erweiterungen | 331–337 | 7 |
| Stapelbetrieb | 338–345 | 8 |
| Ergänzende Werkzeuge | 346–360 | 15 |
| **Summe** | **001–360** | **360** |

Die 7 externen Fälle sind MS-270, MS-271 und MS-314 bis MS-318. Für sie sind lokale Ersatzwege verbindlich; Anbieterzugang und Anbieterkompatibilität werden separat bilanziert und nie als bestanden ausgegeben, wenn nur der Ersatzweg geprüft wurde.

Die finale Modulverteilung der 360 Fälle (Summe 360):

| Modul | Fälle |
|---|---:|
| `apps/velin-desktop` | 13 |
| `velin-accessibility` | 7 |
| `velin-audio` | 14 |
| `velin-cli` | 8 |
| `velin-command` | 75 |
| `velin-document` | 3 |
| `velin-extensions` | 7 |
| `velin-external` | 6 |
| `velin-format` | 36 |
| `velin-instruments` | 14 |
| `velin-layout` | 30 |
| `velin-midi` | 3 |
| `velin-model` | 2 |
| `velin-notation` | 96 |
| `velin-playback` | 33 |
| `velin-session` | 11 |
| `velin-tuning` | 2 |

## 7. Noch fehlende Testgrundlagen

- 360 konkrete Produkt-Eingabedateien/Szenarien mit Erwartungswerten, Prüfsummen und Vorbedingungen.
- Native S/M/L-Dateien, „Faden“, Erkennungsmelodie, W10-Partituren und NT-Eingaben. Die S/M/L-Generatoren schreiben derzeit nur das Testkit-Format `velin.p03-fixture/1`.
- Referenz- und Altformatkorpora, inklusive Rücklesefähigkeit durch MuseScore 4.7.8.
- Referenzrenderer und Bildschirmaufnahmen für V04.
- Vollständiger Produkt-Testharnisch mit Datei-/Kommandobindung, Ergebnisformat und Nachweisablage sowie die 360 konkreten Abnahmeszenarien. Die Infrastruktur aus Etappe 1 ist dafür vorhanden.
- Befehls- und Feldregister (P0.7), native Formatdefinition (X01) und vollständige Test-/Verantwortungszuordnung (P0.9).
- Zielsysteme Windows 11, Ubuntu 24.04 (Wayland/X11) und macOS-14+-Prüfprofile.
- Audiohardware, MIDI-Geräte, VST3-Testinstrument, Hardware-Loopback, Screenreader und Braillezeilen.
- Referenzhardware für P03 (MacBook Air M1 8 GB, Ryzen 5 5600U).

Die drei Referenzschriften und die lokale Toolchain sind vorhanden; die ursprünglichen Font-/Qt-Lücken sind damit geschlossen. Das behebt nicht die offenen Produkt- und Plattformprüfungen.

## 8. Nachweisformat für spätere Läufe

Jeder Lauf wird mit folgenden Angaben archiviert:

- Prüf-ID und Unterfall,
- Datum/Zeit, verantwortliche Person bzw. Agentenrolle,
- Repository-Commit und Build-ID,
- Betriebssystem, Gerät, Speicher, Energie-/Temperaturzustand,
- geladene Schriften und Font-Prüfsummen,
- Klangstand/SoundFont-Fingerabdruck und relevante Geräte,
- Eingabedatei(en) mit SHA-256 und Vorbedingungen,
- ausgeführte Schritte einschließlich Auswahl, Optionen und Reihenfolge,
- erwartetes Ergebnis und tatsächliches Ergebnis,
- Status `offen`, `in Prüfung`, `bestanden`, `Ersatz bestanden`, `fehlgeschlagen` oder `blockiert`,
- Nachweisdatei (Log, TSV/JSON, Screenshot, Audio, PDF, Modellvergleich),
- bekannte Abweichungen und Entscheidungsverweis.

Ein Testfall mit mehreren Varianten wird je Variante geführt. Eine Abdeckungsquote zählt nur tatsächlich bestandene Varianten; offene, blockierte und nur dokumentierte Fälle zählen nicht als bestanden. Die Etappe-1-Logs liegen lokal unter `build/` und sind nicht versioniert; die dauerhafte Zusammenfassung steht in dieser Datei und in `SESSION_HANDOFF.md`.

## 9. Statuswechsel im Anforderungsregister

1. Implementierung vorhanden, Nachweis fehlt → `IMPLEMENTED`.
2. Zugehöriger Test tatsächlich ausgeführt und bestanden, Nachweis dokumentiert → `VERIFIED`.
3. Test ausgeführt und fehlgeschlagen, Nachweis vorhanden → Status bleibt `OPEN`/`IN_PROGRESS` oder wird gemäß Ursache auf `BLOCKED` gesetzt, sofern die Blockade dauerhaft ist; das Fehlerbild steht in `limitations`.
4. Fehlende Hardware/Treiber blockiert den Lauf → `BLOCKED`, nur für den betroffenen Bereich; andere Arbeiten laufen weiter.
5. Ein Statuswechsel ohne Test oder mit unklarem Nachweis ist unzulässig.

Aktueller Registerstand: **1.682 `OPEN`, 15 `IN_PROGRESS` (`STAGE-P0`, `MS-087`, `MS-088`, `MS-091`, `REQ-P01-01`, `REQ-D01-02`, `REQ-D02-01`, `REQ-D02-02`, `REQ-D04-01`, `REQ-D04-02`, `REQ-D05-02`, `REQ-D05-03`, `REQ-X01-01`, `REQ-X01-02`, `REQ-X01-03`), 2 `VERIFIED` (`REQ-P00-01`, Prozessaudit; `REQ-D01-01`, D01-Typen/Kardinalitäten), 0 `IMPLEMENTED`, 0 `BLOCKED`.** Keine MS-, NT- oder W10-Produktanforderung ist verifiziert; `REQ-D01-01` ist ein Modellnachweis.

## 10. Prüfprotokoll Etappen 1 bis 3

| Lauf-ID | Datum | Umfang | Build | Zielsystem | Ergebnis | Nachweis | Verantwortlich |
|---|---|---|---|---|---|---|---|
| E1-DEBUG | 2026-12-23 | `./scripts/check.sh` | Debug, Commit-Arbeitsstand | macOS 27.0.1 arm64 | bestanden, CTest 6/6 | `build/check-stage1.log` | Entwicklungssitzung |
| E1-RELEASE | 2026-12-23 | `./scripts/build-release.sh` | Release | macOS 27.0.1 arm64 | Build bestanden, CTest 6/6 | `build/build-release.log` | Entwicklungssitzung |
| E1-REPRO | 2026-12-23 | `./scripts/reproducibility-check.sh` | Release, zwei Buildverzeichnisse | macOS 27.0.1 arm64 | bestanden | `build/reproducibility-check.log` | Entwicklungssitzung |
| E1-START | 2026-12-23 | Debug/Release `--smoke-test`, native Plattform | Debug/Release | macOS 27.0.1 arm64 | bestanden | Terminalausgabe in `SESSION_HANDOFF.md` | Entwicklungssitzung |
| E2-DEBUG | 2026-12-23 | `./scripts/check.sh` mit 67 Rust-Tests und Modellcrate | Debug | macOS 27.0.1 arm64 | bestanden, CTest 6/6 | `build/check-stage2.log` | Entwicklungssitzung |
| E2-RELEASE | 2026-12-23 | `./scripts/build-release.sh` mit Modellcrate und neuem Modellbenchmark | Release | macOS 27.0.1 arm64 | Build bestanden, CTest 6/6 | `build/build-release-stage2.log` | Entwicklungssitzung |
| E2-REPRO | 2026-12-23 | `./scripts/reproducibility-check.sh` | Release, zwei Buildverzeichnisse | macOS 27.0.1 arm64 | bestanden, unveränderte App-Hashes | `build/reproducibility-check-stage2.log` | Entwicklungssitzung |
| E2-TESTS | 2026-12-23 | `cargo test --workspace --locked` | Debug | macOS 27.0.1 arm64 | 67 bestanden, 0 fehlgeschlagen | `build/workspace-tests-stage2.log` | Entwicklungssitzung |
| E2-CLIPPY | 2026-12-23 | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Debug | macOS 27.0.1 arm64 | bestanden | `build/workspace-clippy-stage2.log` | Entwicklungssitzung |
| E2-MODEL | 2026-12-23 | `velin-model-bench` S/M/L, drei Prozessläufe je Profil | Release | macOS 27.0.1 arm64 | bestanden; Werte in PERFORMANCE.md | `build/model-bench-runs.tsv` | Entwicklungssitzung |
| E2-START | 2026-12-23 | Release-Anwendung `--smoke-test`, native Plattform | Release | macOS 27.0.1 arm64 | Exit 0, `VELIN_SMOKE_OK core=0.1.0 abi=1 application=Vélin` | `build/smoke-stage2.log` | Entwicklungssitzung |
| E2-D01-DEBUG | 2026-12-23 | `./scripts/check.sh` mit 79 Rust-Tests, Format, Clippy, Lizenzen, C++-Analyse, QML-Lint, CTest 6/6 | Debug | macOS 27.0.1 arm64 | bestanden | `build/check-d01.log` | Entwicklungssitzung |
| E2-D01-RELEASE | 2026-12-23 | `./scripts/build-release.sh` | Release | macOS 27.0.1 arm64 | Build bestanden, CTest 6/6 | `build/release-d01.log` | Entwicklungssitzung |
| E2-D01-REPRO | 2026-12-23 | `./scripts/reproducibility-check.sh` | Release, zwei Buildverzeichnisse | macOS 27.0.1 arm64 | bestanden, App-/Bridge-/Test-Hashes unverändert | `build/repro-d01.log` | Entwicklungssitzung |
| E2-D01-TESTS | 2026-12-23 | `cargo test --workspace --locked`; `VT-D01-01` | Debug | macOS 27.0.1 arm64 | 79 bestanden, 0 fehlgeschlagen (davon 47 Integrations-, 16 Unit- und 1 Dokumentationstest in `velin-model`) | `build/workspace-tests-d01.log` | Entwicklungssitzung |
| E2-D01-BENCH | 2026-12-23 | `velin-model-bench` S/M/L, drei Prozessläufe je Profil, Peak-RSS | Release | macOS 27.0.1 arm64 | bestanden; Werte in PERFORMANCE.md | `build/model-bench-runs-d01.tsv`, `build/model-bench-rss-d01.log` | Entwicklungssitzung |
| E2-D01-REGISTER | 2026-12-23 | `validate-requirements.py` und CTest `velin.requirements.register` nach der Statusänderung | Debug | macOS 27.0.1 arm64 | bestanden; 1.692 `OPEN`, 5 `IN_PROGRESS`, 2 `VERIFIED` | `build/register-d01-final.log` | Entwicklungssitzung |
| E3-TESTS | 2026-12-23 | `cargo test --workspace --locked`; 25 Befehlstests inkl. 100.000 Änderungen, Takt-, Taktart-, Taktteilungs-/Taktverbindungs-, Zeiterhalt-Umverteilungs- und Taktzahl-halten-Befehle, 10 Formattests, 6 Sitzungstests | Debug | macOS 27.0.1 arm64 | 123 bestanden, 0 fehlgeschlagen | `build/workspace-tests-stage3-12.log` | Entwicklungssitzung |
| E3-CLIPPY | 2026-12-23 | Gezieltes Clippy für `velin-time`, `velin-model`, `velin-document`, `velin-command`, `velin-format`, `velin-session` | Debug | macOS 27.0.1 arm64 | bestanden | `build/clippy-stage3-15.log` | Entwicklungssitzung |
| E3-LICENSE | 2026-12-23 | `scripts/audit-licenses.py` nach neuen Formatabhängigkeiten | Debug | macOS 27.0.1 arm64 | bestanden; 21 Workspace-/37 externe Pakete | `build/license-stage3-2.log` | Entwicklungssitzung |
| E3-REGISTER | 2026-12-23 | `scripts/validate-requirements.py` nach Statusänderung | Debug | macOS 27.0.1 arm64 | bestanden; 1.682 `OPEN`, 15 `IN_PROGRESS`, 2 `VERIFIED` | Standardausgabe im Sitzungsprotokoll | Entwicklungssitzung |
| E3-GATE | 2026-12-23 | `./scripts/check.sh`, `./scripts/build-release.sh`, `./scripts/reproducibility-check.sh` nach Etappe 3 | — | — | **nicht ausgeführt** | — | Entwicklungssitzung |

Die E2-Einträge ohne `-D01` dokumentieren den Zwischenstand vor DEC-0019; die Nachweise `E2-D01-*` sind für den abgeschlossenen Etappe-2-Stand maßgeblich. Die E3-Einträge belegen nur den Etappe-3-Zwischenstand; **E3-GATE ist offen** und muss vor einem Etappenabschluss nachgeholt werden.

Produktprüfungen: **keine**. Die nächsten tatsächlichen Produktprüfungen setzen die vollständige Befehls-/Speicherlogik der Etappe 3, die UI-Anbindung und die folgenden Produkt-Etappen voraus. Die Modell-, Befehls- und Formattests sind kein Ersatz für die 360 MS-, 15 NT- und 14 W10-Fälle.

## Nachprüfung Etappen 1 und 2 · 473e58a

macOS arm64, Debug. Basis edb172c plus die beiden Review-Commits. Im Arbeitsbaum 9/9 CTest-Gruppen erfolgreich (ctest --preset macos-debug --output-on-failure), einschließlich Start im Offscreen-Modus, Qt-Integration, Register, Schriften, Workspace, S/M/L-Erzeugung und Manifestvergleich sowie Bash und zsh. Separater Lauf cargo test --locked -p velin-model mit 70 bestandenen Tests einschließlich Doc-Test. Drei neue Deserialisierungstests waren vor der Korrektur rot und danach grün. Getestet wurden 256 Eingabewerte je Notenwert, Punktierung, Stimme und Maske sowie inkonsistente Teilungsfaktoren und Taktwerte. Weitere Regressionstests prüfen die Kürzung über 16 Ebenen und die Zuordnung in 2048 Takten.

./scripts/check.sh vollständig bestanden in getrennter Kopie von edb172c mit Review-Änderungen und lokaler Toolchain ohne unfertigen D04-Entwurf. Im Arbeitsbaum verhindert dieser Entwurf den vollständigen Clippy-Lauf. Lokale Protokolle unter build/ctest-final-review.log, build/model-review.log und build/review.log. Keine neue Release- oder Plattformabnahme.

## Klaviereditor und Umverteilung · 23. Dezember 2026

`./scripts/check.sh` bestand in macOS Debug mit 9/9 Gruppen, Clippy, C++-Analyse und QML-Lint. Die Rust-Tests prüfen Umverteilung, Undo/Redo, Vorzeichengültigkeit, Konvertierung in Pausen, ungültige Änderungen und Datei-Rundlauf. Der erweiterte Qt-Test lädt Main.qml mit den drei Projektschriften und sendet reale Tastaturereignisse, einschließlich H/B, Akkord, Pause und Löschen.

Für acht zusätzliche Fensteraufnahmen aus dem Projektordner nach dem Debug-Build ausführen.

```sh
source scripts/env.sh
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software VELIN_PREVIEW="$PWD/build/preview.png" build/macos-debug/tests/velin_qt_integration_test
```

Der Lauf prüfte 760 × 520, 1024 × 768, 1440 × 900 und 1920 × 1080 jeweils hell und dunkel, dunkel mit Eigenschaftenpanel. Keine Pixelabnahme, kein GPU-Benchmark und keine Prüfung nativer Dateidialoge.

## Satz und Vektorausgabe

`velin-layout` vergleicht alle 256 Achtelbelegungen mit vollständigem Neusatz, einschließlich umgekehrter Eingabereihenfolge. Leere Zeit wird grafisch aufgefüllt. Weitere Tests prüfen Balkengrenzen, Alterationen und gesperrte Intervalle. Der Qt-Test schreibt eine PDF und eine SVG ins temporäre Testverzeichnis oder beim obigen Aufruf neben die Vorschau. Die Ausgabe enthält Vektorpfade. Mit pdfinfo wurde eine A4-Seite bestätigt und mit pdftoppm gerendert. Die vollständige Debug-Prüfreihe bestand mit 9/9 Gruppen.

## Ausdruck im Editor

Der Qt-Test öffnet die Eingabe per Schrägstrich, tippt mf und prüft das Bestätigen von Tempo, Fermate, rit. und ff sowie die Vektorausgabe. Rust prüft zusätzlich Gültigkeit, Abweisung ungültiger Befehle, Identität beim Ersetzen, Rücknahme und Dateirundlauf.

## Audio-Vorschau

Die Planertests vergleichen für W10.01 bis W10.03 die erwarteten Frames 51 276, 110 470, 220 940, 60 000 und 108 000. Parametertests sind noch keine Abnahme kompletter Referenzdateien. Der Synthesetest vergleicht 128er-Blöcke bitgenau mit durchgehendem Rendering. Der Qt-Test schreibt eine WAV-Datei über einen Hintergrundauftrag. Separat gelesen wurden 132 783 Frames, 48 kHz, Stereo, PCM 24 Bit. Das Pausenintervall von Frame 84 000 bis vor 108 000 ist auf beiden Kanälen null. Offscreen-Tests öffnen kein Gerät. Eine Hörprüfung, Startlatenz und Aussetzer auf echter Hardware sind offen.

## Dynamikgabeln

Bei vier Vierteln mit p bis f entsprechen die vier Anschlagwerte 48, 64, 80 und 96. Der Test prüft auch Überlappungsablehnung, Satzende, Ersetzen des Anfangswerts und einen einzelnen Undo-Schritt für alle drei Zeichen. Der Qt-Test gibt die Gabel einschließlich der Endpunkte aus.

## Ansichten und Beispielstück

Der Offscreen-Test öffnet den Werktitel per Mausklick. Er setzt den Titel, wählt Fokus und Druckprobe, prüft die Position und kehrt mit Esc zurück. Ein Absturz im macOS-Textfeld bei Offscreen-Darstellung wurde mit einem eigenen Qt-Quick-Eingabefeld behoben. Rust prüft zusätzlich Titel, Autor, Undo und erneutes Öffnen.

Der Test `pianoExample` setzt die originale 16-taktige Klavieretüde „Morgenlicht“ aus Einzelbefehlen zusammen, speichert sie in einem temporären Verzeichnis und vergleicht nach dem erneuten Öffnen alle Ereignisse, Zeichen, Titel und Autor. Mit einem freien Dateipräfix entstehen zusätzlich PDF, SVG und WAV. Vorhandene Projekte werden nicht ersetzt.

```sh
source scripts/env.sh
mkdir -p build/Beispiele
QT_QPA_PLATFORM=offscreen VELIN_EXAMPLE="$PWD/build/Beispiele/Morgenlicht" build/macos-debug/tests/velin_qt_integration_test pianoExample
```

Abschließende Prüfung am 23. Dezember 2026 mit `scripts/check.sh` und `scripts/build-release.sh` jeweils 9/9 CTest-Gruppen erfolgreich. Beide Protokolle liegen lokal unter `build/current-debug.log` und `build/current-release.log`. Der native Release-Start mit bereinigter Umgebung und `--smoke-test` meldete ABI 3 und Exitcode 0. Die Beispiel-PDF wurde mit Poppler als eine A4-Seite gerendert. afinfo bestätigte 39,563 Sekunden Stereo-PCM mit 48 kHz und 24 Bit.

## Taktwechsel und Punktierung · 24. Dezember 2026

Qt-Tastatureingabe für 7/8 2+2+3 mit Rückkehr zu 4/4 sowie Rust-Tests für Taktgrenzen, Abweisung, Dateirundlauf, Gruppenbalken und punktierte Werte in 6/8 bestanden.

## Mehrseitige Klavierpartituren · 24. Dezember 2026

scripts/check.sh bestanden (9/9). Qt pianoEditor legt 256 Takte in 6/8 an, erweitert 16 auf 32 Takte, navigiert zu Takt 17, setzt und trifft eine Note auf Seite 2 und prüft PDF und SVG. pdfinfo meldet zwei A4-Seiten. Rust prüft Takt-IDs und Undo/Redo.

## Noten kopieren und skaliert einsetzen · 24. Dezember 2026

scripts/check.sh 9/9. Editor-Tests scaled_clipboard_and_repeat_are_atomic und clipboard_protects_gaps_and_preserves_chords_and_rests prüfen IDs, Platzkonflikte, Pausen, Akkorde, beide Skalierungen, Dokumentwechsel und Undo/Redo. Qt pianoEditor prüft Kopieren, Einsetzen, R, Undo/Redo auf Seite 2.

## Transponieren mit Vorschau · 24. Dezember 2026

Sieben Tests in `velin-notation` prüfen Intervalle, Rückweg, Oktavgrenze, H und B, Tonstufen, freie Schreibweise und Mikrotöne. Zwei Tests in `velin-command` prüfen Halteketten, Feinstimmung und veraltete Pläne. Fünf Editor-Tests prüfen C–E–G nach D–Fis–A, E nach F, Takt 16/17 mit belegter linker Hand, Ablehnungen, Wiedergabehöhen, Undo/Redo und Wiederöffnen. Qt `transposeWithPreview` bedient den Dialog nur per Tastatur, bei 1200 × 850 hell und 760 × 520 dunkel. Bilder entstehen mit `VELIN_PREVIEW`.

## 26.12.2026 · Eigene Klangbibliothek · DEC-0129a

REQ-W04-01, REQ-W07-01. Lokaler Stand auf Basis von `fe6a074`, macOS arm64, Rust 1.99.0, Qt 6.8.3, Python 3.9.6, NumPy 1.26.4, FFmpeg 7.1. Durchführung durch Codex. Eingabe waren die drei vorhandenen Banken, die Gitarrenquellen und 126 nach Git-Objekt-ID geprüfte CC0-Aufnahmen. Bau gemäß README.md mit `fetch_keys.py`, `build_keys.py` und `build_guitars.py`. Nach dem Bau gelten folgende SHA-256-Werte für diesen Lauf.

| Datei | Bytes | SHA-256 |
|---|---:|---|
| velin-keys.bank | 21655002 | `92d61728ce50fa48fffe1b23c1cab3b54fe2ef03c6d68a795fae39c3fd3258df` |
| velin-guitars.bank | 88926046 | `5eeaa08b960d3a39865375f68e1c62f5ce8b9d1517c05461d7e7e474ec500bd3` |

```bash
export VELIN_STRINGS="$PWD/.tools/klang"
cargo test --locked --workspace
cargo test --locked -p velin-audio check_concert_guitar_and_keys -- --ignored
cargo clippy --locked -p velin-audio -p velin-ui-bridge --all-targets -- -D warnings
```

Der Zusatztest lädt die echten Aufnahmen. Er prüft für fünf Klänge insgesamt 1244 Anschläge über die vorgesehenen Tonumfänge bei 32, 80, 112 und 127 auf hörbare, nicht übersteuerte Einzelstimmen. Zusätzlich vergleicht er an E3 auf der vierten Saite der Konzertgitarre die ersten drei Teiltöne mit Es3. Die normalen Tests prüfen kurze Striche, Legato, Zungenstoß, Akzente, Saitenpaare, Dämpfung und Profilwahl. Die Katalogprüfung umfasst auch Klänge aus der Systembank.

Hörprobe und Pegelmessung am trockenen Release-Spieler mit 48 kHz, Stereo, 128 Frames, sechs Wiederholungen, Abstand 10560 Frames, Dauer 9600 Frames, Stärke 83. Für den Abstand der Striche je Wiederholung RMS der letzten 600 Frames zum RMS von Frame 4000 bis vor 7900 im Monomittel, dann Mittelwert in dB. Beim Cello (MIDI 52) von +0,64 auf −7,57 dB, bei der Violine (MIDI 65) von +1,72 auf −6,60 dB. Bei der Konzertgitarre (D-Saite, Bund 2) lag das spektrale Maximum zwischen 148 und 173 Hz im ersten Anschlag bei 155,3 Hz, nach dem Neuschnitt bei 164,4 Hz. Hann-Fenster von Frame 1800 bis vor 9400, Raster 0,1 Hz. Die Hörproben vergleichen einzelne Klänge. Kein unabhängiger Hörtest und keine Laufzeitmessung nach P03.

712 Rust-Tests bestanden. Der separat aufgerufene Banktest bestand ebenfalls. Der Importtest mit externem Beispielordner blieb aus. Clippy für Audio und Brücke mit `-D warnings`, Formatierung und Anforderungsregister bestanden. Zwei Bauten der vierten Bank waren bytegleich. Vor der abschließenden Schärfung des Bläserakzents bestanden alle neun CTest-Gruppen, Qt mit 168 bestandenen und zwei ausgelassenen Fällen (Zwischenablage und echtes Audiogerät). Danach erneuter Workspace-Lauf, Banktest und acht ausgewählte Qt-Fälle für Klang, Instrumente, Mischer und Export erfolgreich. Das unveränderte QML meldete eine zyklische Höhenbindung eines Popups. Paket mit vier geprüften Banken, lokaler Signatur, Start und PDF-Export ohne Projektzugriff geprüft. Lokale Protokolle unter `build/Klangprobe-20261226/Nachweise/` im ursprünglichen Arbeitsverzeichnis.

## 26.12.2026 · VT-W08-01 und MS-266 · DEC-0129b

macOS arm64, Rust 1.99.0, Qt 6.8.3, Basis `14efab0`. Der Limiter auf der Summe hat drei eigene Tests für Pegel unter der Schwelle, Vorschau, Spitzen über Blockgrenzen, Stereo, Pegelanzeige, Erholung, Pufferteilung und fehlerhafte Eingangswerte. `editor::mixer::tests::limiter_on_the_sum_preserves_export_timing_and_bypass` vergleicht den Lauf im Pult mit dem Export und prüft Stummschalten des Effekts, Undo, Redo und Wiederöffnen. `mixesInstruments` prüft das Anlegen über den Summenzug, `/limiter`, die Anzeige und die Schwelle über Tastatur.

- `cargo test --workspace --locked --offline` bestand mit 716 Tests. Den ausgelassenen Banktest mit `VELIN_STRINGS` separat an beiden lokalen Bankverzeichnissen bestanden. Der Importordner-Test blieb aus.
- `cargo fmt --all -- --check`, `cargo clippy -p velin-audio -p velin-ui-bridge --all-targets -- -D warnings` und `python3 scripts/validate-requirements.py` bestanden.
- Alle neun Gruppen in `ctest --preset macos-release --output-on-failure` bestanden. Im Qt-Lauf waren 168 Fälle erfolgreich, die Tests mit Systemzwischenablage und echtem Audiogerät blieben aus.
- Nach dem zusätzlichen Kurzbefehl sechs ausgewählte Qt-Fälle im Release-Build bestanden, darunter `mixesInstruments`, `speaksEnglish` und `namesEveryTextInEnglish`. Das separat gebündelte Paket bestand Signaturprüfung, Start und PDF-Export ohne Zugriff auf den Arbeitsbaum.

### Vergleich der Summenbearbeitung

Lokaler, vom Nutzer vorgegebener Vergleichsausschnitt von acht Takten, 731429 Stereoframes bei 48 kHz. Die Partitur und das Audio bleiben außerhalb von Git. Vom Beginn mit dem Exportspieler in Blöcken zu 128 Frames gerendert, die Grenzen dem ersten Durchlauf der Zeitachse entnommen. Vélin mit vier Klangbanken, Hall und Summenregler bei 0 dB. Die Stereo-Audio-Unit L4 Modern erhielt den unbehandelten Export nach Vélins gewöhnlicher weicher Ausgangsbegrenzung. Clip und Release auf ×1, Stereo Link 100 %, Upward 0, Dither, Oversampling und True Peak aus. 72 Frames gemeldete Latenz abgezogen. Der neue Insert arbeitet vor dem Summenregler, ohne das zusätzliche weiche Knie. Rücklauf 100 %, elf Frames Latenzausgleich im Export. Die Einzeldateien wurden als 24-Bit-WAV ausgegeben und zurückgelesen.

Bei −0,9 dB Obergrenze lagen die Sample-Spitzen mit beiden Limitern bei −0,90 dBFS. FFmpeg 7.1, `ebur128=peak=true`, gemessen am Float-Signal vor der Quantisierung. Ohne zusätzlichen Limiter −10,0 LUFS. Für Schwellen von −3, −6, −9, −12 und −18 dB erreichte die Referenz −8,1 / −6,4 / −5,9 / −5,6 / −4,9 LUFS, der Vélin-Insert −8,1 / −6,5 / −6,0 / −5,6 / −5,1 LUFS. Bei −6 dB erreichten beide −0,5 dBTP. Mittlere absolute Abweichung der RMS-Pegel je 100 ms bei −6 dB über beide Kanäle gemeinsam 0,17 dB für die beiden vollständigen Wege, 0,11 dB für beide Algorithmen am selben Export. Alle fünf Vélin-Exporte waren nach der letzten Codebereinigung mit einer im Layout geänderten Revision bitgleich. Keine allgemeine Gleichheit der Algorithmen, keine True-Peak- oder P03-Abnahme.

Lokale Nachweise unter `build/Klangprobe-20261226/Nachweise/Limiter/`, Messbericht bei den Hörproben unter `Limiter/Vergleich.md`. Verantwortlich für diesen Lauf ist Codex.
