# DECISIONS.md — Versionierte Beschlüsse und offene Entscheidungen

Stand: 2026-12-23

Dieses Protokoll hält getroffene und offene Entscheidungen fest. Jede Abweichung von der Spezifikation braucht einen Beschluss mit Datum, Kontext, Entscheidung, Folgen und einem neuen Test. Es gibt keine stillen Annahmen.

Format:

- ID, Datum, Status (`ACCEPTED`, `OPEN`, `REJECTED`, `SUPERSEDED`),
- Kontext und betroffene Anforderungs-IDs,
- Entscheidung,
- Folgen und Nachweise,
- bei Abweichung: Begründung, kleinster reproduzierbarer Fall und Test.

## 1. Getroffene Beschlüsse

### DEC-0001 — Verbindliche Spezifikationsquelle und Baseline

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Übergabepaket, A02, P0.
- Entscheidung: Die Spezifikation liegt direkt im Projektwurzelverzeichnis, nicht in einem Unterordner `specification`. Maßgeblich sind `Velin-Bauplan.md` einschließlich Matrix und Inventar sowie `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, die drei Referenzbilder und die Startdatei. Die Einzelkapitel sind Lesefassungen. Die Spezifikationsdateien werden als unveränderte Baseline versioniert.
- Festgestellte SHA-256-Werte:

| Datei | SHA-256 |
|---|---|
| `Velin-Bauplan.pdf` | `f735149d902f05e7e962eef59f2f31c52ad36b867e70a085d3530b50b869bb10` |
| `Velin-Bauplan.md` | `989e0be89a4e8a31a9e58052b94f1b0a615a686331952e22387d7c1ba4d32eb1` |
| `Velin-Pruefmatrix.tsv` | `8ef389cfdf90aa888c420ec4b26c72bd73c56ab0f7a3cca04e082d483eb6d832` |
| `Inventar.tsv` | `47dfb3454f86b1afc25a86827f567b19008e75fd5f943a41024b5ea71bc1223f` |
| `00-Start.md` | `41f6c7318227a236bdae34626ab118d98ae7c40fa957dac28c3719b629d68880` |
| `V01.png` | `549acbb1c46b9cbcc7836d0dc221e59603fcbce82dd0600dc1c353df3081b21a` |
| `V02.png` | `97175dacc2ffe5b4b6c6930ff884e9841a7ed7ec0c4d60bde85a41d4669c1cd5` |
| `V03.png` | `e90f2b9b8bd033a2794c3e50783a3591e49e6faadbc4e766a1690ff65ac16d73` |

- Folgen: Keine Umbenennung oder Bereinigung der Spezifikationsdateien. `AGENTS.md`, `ARCHITECTURE.md` und `REQUIREMENTS.tsv` verweisen auf die Dateien an ihrem tatsächlichen Ort.

### DEC-0002 — Erster Auftrag endet beim Projektgedächtnis

- Datum: 2026-12-23
- Status: `SUPERSEDED` (für den Beginn der Codebasis durch DEC-0009)
- Kontext: Direkter Auftrag; P04.
- Entscheidung: In dieser Sitzung entstehen ausschließlich Spezifikationsprüfung und dauerhafte Projektdateien. Es wird keine Anwendung, keine Crate, kein Qt-Projekt und kein Produkttest-Harnisch angelegt. Die P0-Stufe bleibt bis zur Erledigung ihrer eigentlichen Artefakte `IN_PROGRESS`.
- Folgen: Softwareimplementierung, Build und Produktmessungen beginnen erst nach ausdrücklicher späterer Beauftragung. Die Vorarbeiten sind in `DEVELOPMENT_STATUS.md` und `SESSION_HANDOFF.md` dokumentiert.
- Nachführung: Der ausdrückliche Etappe-1-Auftrag erfolgte am 2026-12-23; DEC-0009 beschreibt den Geltungsbereich. Der historische erste Auftrag bleibt unverändert nachvollziehbar.

### DEC-0003 — Technologiestack bleibt unverändert

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A03, P01.
- Entscheidung: Rust 2024 für den Kern, Qt 6.8/Qt Quick für die native Oberfläche, kleine C++20-Brücke über versionierte C-Schnittstelle. Keine Weblaufzeit, kein Electron, keine browserbasierte Oberfläche. Die Abweichung wäre nur mit dokumentierter zwingender technischer Begründung und versioniertem Beschluss zulässig; ein solcher liegt nicht vor.
- Folgen: Jede spätere Bauentscheidung muss innerhalb dieser Grenzen liegen.

### DEC-0004 — Struktur des Anforderungsregisters

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A02, R02, R04; Projektauftrag.
- Entscheidung: `REQUIREMENTS.tsv` verwendet die Spalten `id`, `title`, `description`, `module`, `status`, `tests`, `test_result`, `limitations`, `source`, `spec_ref`, `kind`. Es enthält:
  - 360 Matrixfälle `MS-001`–`MS-360`,
  - 15 Fälle `NT01`–`NT15` und 14 Fälle `W10.01`–`W10.14`,
  - 111 abgeleitete Spezifikationsanforderungen `REQ-*`,
  - 9 Stufengates `STAGE-P0`–`STAGE-P8`,
  - 5 Abdeckungsanforderungen `INV-COV-*`,
  - 1.185 einzelne Inventareinträge `INV-*`.

  Damit umfasst das Register 1.699 Zeilen und jede der 1.185 Inventarkennungen ist einzeln nachverfolgbar. Die Beschreibungen der abgeleiteten Anforderungen sind Zuordnungs- und Prüfanker; der verbindliche Detailtext bleibt die angegebene Spezifikationsstelle.
- Folgen: Neue offizielle Fälle erhalten nach R02 die nächste freie Matrixnummer. Inventarkennungen werden nicht gelöscht, sondern bei Bedarf als entfallen/ersetzt markiert.

### DEC-0005 — Status, Tests und Evidenz

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A02, R03; Projektauftrag.
- Entscheidung: Entwicklungsstatus sind ausschließlich `OPEN`, `IN_PROGRESS`, `IMPLEMENTED`, `VERIFIED`, `BLOCKED`. `VERIFIED` verlangt einen tatsächlich ausgeführten, nachgewiesenen Test. Geplante Testfälle tragen `VT-*` bzw. `GATE-P*` und sind noch keine ausgeführten Tests. Das Register wird nicht zur Dokumentation von Erfolgen verwendet, die nicht belegt sind.
- Folgen: Zum Stand dieses Beschlusses sind 1.698 Zeilen `OPEN`, eine Zeile (`STAGE-P0`) ist `IN_PROGRESS`; es gibt keine Zeile mit `IMPLEMENTED` oder `VERIFIED`. Die Spezifikationskonsistenzprüfungen sind separate Vorprüfungen und begründen keine Produktverifikation.
- Nachführung: Die Zahlen sind historisch. Nach Etappe 1 stehen 1.696 `OPEN`, 2 `IN_PROGRESS` und 1 `VERIFIED` (Prozessaudit `REQ-P00-01`) im Register; maßgeblich ist die aktuelle Datei `REQUIREMENTS.tsv`.

### DEC-0006 — Vorläufige logische Modulgrenzen

- Datum: 2026-12-23
- Status: `SUPERSEDED` (durch DEC-0010)
- Kontext: P01; P0-Zuordnung.
- Entscheidung: Für das Register werden 22 logische Module verwendet: `accessibility`, `audio`, `bridge`, `cli`, `command-core`, `document-core`, `exchange`, `export`, `extensions`, `external`, `help`, `instruments`, `layout`, `notation`, `persistence`, `playback`, `qa`, `release`, `renderer`, `session`, `tuning`, `ui`. Die Zuordnung der einzelnen Anforderungen ist vorläufig, insbesondere bei bereichsweiten Matrixfällen. Endgültige Crate-/Projektstruktur, Oberflächenpfad, Kernoperation, Testdatei und Verantwortlichkeit werden in P0 festgelegt.
- Folgen: Keine Modulgrenze gilt als endgültige Codeorganisation, solange P0 nicht abgeschlossen ist.
- Nachführung: Die endgültige Crate-/Target- und Verantwortungsstruktur wurde mit Etappe 1 festgelegt (DEC-0010). Die 22 logischen Arbeitsnamen werden nicht weiter als Modulkennungen im Register verwendet.

### DEC-0007 — Lokale Git-Baseline, kein Remote

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Projektauftrag „Versionsverwaltung ausschließlich lokal“.
- Entscheidung: Das Projekt wird lokal als Git-Repository mit einer unveränderten Spezifikationsbasis und den Projektgedächtnisdateien initialisiert. Es wird kein Remote angelegt, nichts veröffentlicht und nichts gepusht.
- Folgen: Die Baseline ist lokal nachvollziehbar. Künftige Arbeitspakete werden nach bestandenen Prüfungen in getrennten Commits gesichert.

### DEC-0008 — Inventar ist Prüfumfang, keine automatische Produktanforderung

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A03, R04.
- Entscheidung: Die 1.185 Inventareinträge werden einzeln nachverfolgt, aber nicht pauschal als fertige Produktfunktionen deklariert. Instrumente, Vorlagen, Aktionen, Handbuchseiten und Stimmungen werden in P0 klassifiziert. Aktionen können nach A03 mit Begründung aus der Benutzerabnahme entfernt werden; Handbuchseiten können reine Informationsseiten sein; Instrumente mit identischen Daten dürfen denselben Datensatz nutzen, müssen aber einzeln auflösbar bleiben.
- Folgen: Jeder Inventareintrag hat einen eigenen Eintrag und einen geplanten Nachweis; daraus folgt nicht automatisch, dass jede Kennung ein eigenes sichtbares Bedienelement erhält.

### DEC-0009 — Ausdrücklicher Etappe-1-Auftrag und Trennung von Etappen und Freigabestufen

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Direkter Nutzerauftrag „Beginne mit Entwicklungsetappe 1 von VÉLIN“, `Prompts/README.md`, `Prompts/01-Architektur.md`, A02, P04.
- Entscheidung: Entwicklungsetappe 1 (Architektur und technische Vorbereitung) ist ausdrücklich beauftragt und umgesetzt. Sie umfasst Cargo-Workspace, Qt-6.8.3/C++20-Fassade, minimal startfähige Qt-Quick-Anwendung, C-ABI v1, Build-/Test-/Release-Pipeline, P03-Generatoren und die endgültige Modulzuordnung der 360 Matrixfälle. Eine musikalische Kernimplementierung (Datenmodell, Befehle, Satz, Wiedergabe, Audio, MIDI, Dateiformate) ist nicht Bestandteil von Etappe 1.
- Abgrenzung: Die 16 Etappennummern sind Arbeitspakete; P0–P8 bleiben getrennte fachliche Freigabestufen. Der Auftrag zur Etappe 1 schließt **kein** Gate ab. P0 bleibt in Arbeit. Etappe 2 beginnt nur auf einen neuen ausdrücklichen Auftrag.
- Nachführung: Der ausdrückliche Etappe-2-Auftrag erfolgte am 2026-12-23; DEC-0017 beschreibt Umfang, Umsetzung und Abgrenzung des musikalischen Kerndatenmodells.
- Abweichung zur bisherigen Auslegung: Die frühere strengere Regel, dass die Codebasis erst nach vollständigem P0-Gate beginne, wird für den ausdrücklich beauftragten Umfang der technischen Basis durch die Etappenregel abgelöst. Die fachlichen Bedingungen aus A02 und P04 bleiben gültig. Die Abweichung ist in `REQ-P04-01` dokumentiert.
- Folgen: Die in DEC-0002 beschriebene Codebasis-Sperre ist für diesen Auftrag abgelöst; der historische erste Auftrag bleibt nachvollziehbar. Es gibt keine Produktbehauptung und keine Produktverifikation.
- Nachweise: Build, Start, Qt-Rust-Integrationstest, P03-Fixturetest, Registervalidierung, Reproduzierbarkeitslauf; Einzelheiten in `TESTING.md` und `DEVELOPMENT_STATUS.md`. Die Baseline vor Etappe 1 enthielt keine Build-/Anwendungsdateien.

### DEC-0010 — Endgültige Modul-, Crate- und Ownership-Struktur

- Datum: 2026-12-23
- Status: `ACCEPTED`; löst DEC-0006 ab.
- Kontext: A02, P01, P02, P04; Etappe 1, Arbeitsschritt 3/4.
- Entscheidung: Der Workspace besteht aus 21 Rust-Paketen (`velin-time`, `velin-model`, `velin-document`, `velin-command`, `velin-instruments`, `velin-tuning`, `velin-notation`, `velin-layout`, `velin-render`, `velin-playback`, `velin-audio`, `velin-midi`, `velin-format`, `velin-extensions`, `velin-session`, `velin-accessibility`, `velin-external`, `velin-testkit`, `velin-bench`, `velin-ui-bridge`, `velin-cli`), der Qt/C++-Anwendung `apps/velin-desktop` und dem Werkzeugmodul `release-tooling`. Verantwortung, Datenbesitz, erlaubte Zielabhängigkeiten und Ausschlüsse stehen in `ARCHITECTURE.md`, Abschnitt 3.
- Festlegungen: `velin-extensions` ist die Grenze für lokale WebAssembly-Erweiterungen; VST3-Instrumente und -Effekte gehören gemäß W07 zu `velin-audio`. `velin-format` umfasst Persistenz, Import und Export. Native Accessibility-APIs liegen in der App, die plattformunabhängige Semantik in `velin-accessibility`. Es gibt keinen Abhängigkeitszyklus; Cargo-Abhängigkeiten werden erst mit nachweisbarem Bedarf aktiviert.
- Register: Alle 1.699 Registerzeilen verwenden finale Modulbezeichner; jeder der 360 Matrixfälle hat genau ein verantwortliches Modul. Die endgültige Zuordnung von Testdatei/Oberflächenpfad/Verantwortlichkeit bleibt P0.9.
- Nachweise: CTest `velin.requirements.register`; Cargo-Workspace mit 21 Paketen; Crate-Dokumentationen; `ARCHITECTURE.md`.

### DEC-0011 — Gepinnte Toolchain, Qt-Build und Rust/CMake-Anbindung

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: P01, P04, Entwicklungsumgebung; Etappe 1, Arbeitsschritt 1/2/5.
- Entscheidung: Rust 1.99.0 (Edition 2024) ist über `rust-toolchain.toml` und `Cargo.lock` gepinnt. Qt 6.8.3 (`macos clang_64`) wird projektlokal unter `.tools/Qt` installiert; Rust und Cargo liegen ebenso unter `.tools`. Build ist CMake ≥ 3.28 mit C++20, Presets `macos-debug`/`macos-release` und dem lokalen Ziel `build`. Die Rust-Brücke wird über das eigene CMake-Target `velin_rust_ui_bridge_build` als statische Bibliothek gebaut und gelinkt; Corrosion oder andere zusätzliche Build-Abhängigkeiten werden nicht eingeführt. Python-Bootstrap-Pakete sind in `scripts/requirements-bootstrap.txt` gepinnt.
- Plattformbesonderheit: Auf macOS 27 fehlt der SDK-Linkstub für das von Qt 6.8.3 deklarierte, veraltete `AGL.framework`. CMake entfernt den Link-Eintrag für `WrapOpenGL`; QtGui lädt AGL zur Laufzeit aus dem Systemcache. Keine Qt-Quelle wird verändert.
- Folgen: Die Entwicklungsumgebung ist reproduzierbar einrichtbar; es gibt keine Abhängigkeit von einer globalen Qt- oder Rust-Installation. Windows-/Ubuntu-Toolchains bleiben bis zur Bereitstellung geeigneter Systeme offen.
- Nachweise: `scripts/bootstrap-macos.sh`, `scripts/check.sh`, `scripts/build-release.sh`, `scripts/reproducibility-check.sh`; CMake-Build und CTest unter macOS.

### DEC-0012 — C-ABI v1 für unveränderliche Metadaten

- Datum: 2026-12-23
- Status: `ACCEPTED`; Gesamt-ABI-Vertrag bleibt teilweise offen (OPEN-002).
- Kontext: P01, P02, A02; Etappe 1, Durchstich.
- Entscheidung: `crates/velin-ui-bridge/include/velin/ui_bridge.h` definiert ABI v1 mit den unveränderlichen Funktionen `velin_abi_version`, `velin_core_version`, `velin_application_name` und `velin_is_debug_build`. Zeichenketten haben Programmlebensdauer; der Aufrufer kopiert und gibt sie nicht frei. Panics dürfen die `extern "C"`-Grenze nicht überschreiten.
- Vorausschau: Veränderliche Sitzungen/Dokumente erhalten opake Handles, explizite Lebensdauer und eine Pufferregel. Inkompatible Änderungen erhöhen die ABI-Version. Konkrete Handle-, Fehler- und Pufferverträge sind noch P0.7/OPEN-002.
- Nachweise: C++/Qt-Integrationstest `velin.qt.integration`; Anwendungs-Smoke-Test; ABI-Konstante im Header und Build.

### DEC-0013 — QML als feste Resource ohne buildpfadabhängige Cachegen-Metadaten

- Datum: 2026-12-23
- Status: `ACCEPTED`; Optimierungspotenzial als OPEN-013 geführt.
- Kontext: P01, P02, reproduzierbare Release-Builds; Etappe 1, Arbeitsschritt 5.
- Entscheidung: Die Diagnose-QML wird direkt aus `qrc:/qt/qml/Velin/Desktop/qml/Main.qml` geladen. Für den QML-Modultarget sind `NO_CACHEGEN`, `NO_GENERATE_QMLDIR` und `NO_GENERATE_EXTRA_QMLDIRS` gesetzt. Ohne diese Maßnahmen erzeugte Qt buildverzeichnisabhängige `qmldir`-Hilfsressourcen; zwei getrennte Release-Builds unterschieden sich dann in QML-Metadaten und LC_UUID/Signatur.
- Einschränkung: Der QML-Buildcache wird in Etappe 1 nicht genutzt. Diese Performanceentscheidung ist offen; eine spätere Aktivierung muss bitgleiche reproduzierbare Builds und die Laufzeittests erneut nachweisen.
- Nachweise: `scripts/reproducibility-check.sh`; zwei getrennte CMake-Release-Builds erzeugen byteidentische App-Bundles und Qt-Integrationstests.

### DEC-0014 — Referenzschriften fixiert, gebündelt und als Qt-Ressource registriert

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: U01, V04, P0.4; Etappe 1, Arbeitsschritt 5/6.
- Entscheidung: Die Schriften Inter 4.001, Source Serif 4.004 und Bravura 1.482 liegen mit den im Bauplan geforderten SHA-256-Werten unter `resources/fonts/`. Die Dateien wurden aus den in V04 genannten Quellen beschafft, nicht verändert und mit ihren OFL-1.1-Texten versioniert. Die Anwendung bindet sie als Qt-Ressourcen ein, registriert sie beim Start und verwendet Inter als UI-Grundschrift.
- Nachweise: `scripts/validate-fonts.py` und CTest `velin.fonts.manifest` prüfen Hash, Familie, Version und Lizenztext; der Anwendungs-Smoke-Test startet mit den registrierten Schriften ohne Font-Fallback-Warnung.
- Offen: Die vollständige Typografie-/Satzverwendung von Source Serif 4 und Bravura folgt in den Satz-/UI-Etappen. P0.4 bleibt wegen fehlender Windows-/Ubuntu-Toolchains formal offen.

### DEC-0015 — Deterministischer Testkit-Vertrag für P03, kein natives `.velin`

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: P03, X01, Etappe 1, Arbeitsschritt 8.
- Entscheidung: `velin-fixturegen` erzeugt die S/M/L-Testdaten als `velin.p03-fixture/1` (Ereignis-TSV plus JSON-Manifest mit SHA-256). Die Konventionen, die P03 offenlässt, sind im Manifest dokumentiert. Die Erzeugung ist deterministisch und wird gegen `fixtures/P03_MANIFEST.tsv` geprüft.
- Abgrenzung: Dies ist ausdrücklich nicht das native `.velin`-Produktformat. Ein nativer P03-Writer setzt den X01-Feldvertrag und das Datenmodell aus Etappe 2 voraus. Dieser Punkt bleibt in P0.8/OPEN-015 offen.
- Nachweise: `cargo test` der Testkit-Integration, CTest `velin.fixtures.p03`, zwei unabhängige Generatorläufe in `scripts/reproducibility-check.sh`.

### DEC-0016 — Abhängigkeits- und Lizenzentscheidung für Etappe 1

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: P0.4, P0.5, P01; Etappe 1, Arbeitsschritt 6.
- Entscheidung: Im Rust-Workspace werden in Etappe 1 ausschließlich `serde`, `serde_json` und `sha2` als externe Cargo-Abhängigkeiten aufgelöst (plus deren geprüfte Transitivkette). Sie sind mit GPL-3.0-or-later vereinbar. Qt 6.8.3 wird dynamisch in der Open-Source-Ausgabe genutzt, projektseitig GPL-3.0-or-later. Die WebAssembly-Erweiterungsgrenze bleibt ohne Laufzeitabhängigkeit. Python-/aqtinstall-Pakete sind reines Bootstrap-Werkzeug, versionsgepinnt und nicht Bestandteil des Produkts. Die Ermittlung der Python-Paketlizenzen aus den installierten Metadaten ist in `THIRD_PARTY.md` dokumentiert.
- Neue Abhängigkeiten: Benötigen Zweck, Lizenzprüfung, Wartungsbewertung und einen Audit-Eintrag; `scripts/audit-licenses.py` ist Bestandteil von `scripts/check.sh`.
- Nachweise: Lizenz-Audit der 21 Workspace-Pakete und der aufgelösten Cargo-Pakete; `THIRD_PARTY.md`; Quell- und SHA-256-Nachweis der Schriften. Die endgültige Distributionsprüfung (Qt-Bündelung, Hinweise, Sourceangebot) bleibt P8.

### DEC-0017 — Etappe-2-Auftrag, Kerndatenmodell und Abgrenzung

- Datum: 2026-12-23
- Status: `ACCEPTED` (D01-Feldabgrenzung durch DEC-0019 überholt; die Nachweise unten sind historisch)
- Kontext: Direkter Nutzerauftrag „Etappe 2 · Musikalisches Datenmodell“, `Prompts/02-Datenmodell.md`, D01, D02, relevante N-/W-Definitionen.
- Entscheidung: Etappe 2 implementiert das **musikalische Kerndatenmodell** in `velin-model`: Dokumente, Sätze, Abschnitte, Instrumente, Notenzeilen, Takte, vier Stimmen, Ereignisse als Akkorde oder Pausen, Notenköpfe, ausführbare rationale Zeitwerte, alle Notenwerte und Punktierungen, geschachtelte Teilungen bis 16 Ebenen, Vorschlagsgruppen, Zeitanker, Zeichen mit typgerechten Ankern, Liniengeometrie, stabile UUIDv4-Identitäten, verknüpfte Zeilen und Sichten sowie Stimmmasen. Die öffentliche Modellvalidierung prüft Identitäten, Kontexte, Taktgrenzen, Stimmenüberlappung, Teilungshierarchie, Bindungsregeln, Zeichenanker und Sichten.
- Abgrenzung: D01-Felder, die Aussehen, Layout, Wiedergabe, Mischung oder externe Ressourcen betreffen (Stil, Mixer, Ressourcenverzeichnis, globale Zeit-/Formspuren, Schlüssel-/Tonartspuren, Papier-/Umbruch-/Positionsangaben der Sichten und lokale Stilabweichungen), werden in dieser Etappe **nicht implementiert**. Sie sind offene Modellfelder für die zuständigen Fach-Etappen (insbesondere 5, 9, 10 und 11) und werden nicht als erledigt gezählt. Die Felder `Mark::style_ref` und `Instrument::sound_channel` bleiben als optionale Verweise auf diese späteren Modelle erhalten, werden in Etappe 2 aber noch nicht aufgelöst.
- Folgen: `REQ-D01-01` wird nicht abgeschlossen. Etappe 2 darf dennoch als Arbeitspaket abgeschlossen werden, weil ihr ausdrücklicher Umfang und ihre Abnahmekriterien das musikalische Kerndatenmodell und dessen Nachweise verlangen. Kein P-Gate und keine Produktanforderung wird allein dadurch als verifiziert behandelt.
- Nachweise: 16 Unit-Tests, 35 Integrationstests und ein Dokumentationstest in `velin-model`; Eigenschaftstest der Dauerarithmetik; deterministischer P03-M-Nachweis mit 36.864 Tonereignissen; Modellbenchmark für S/M/L; `cargo test --workspace --locked` und `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` bestanden.
- Nachführung: Der Folgebefehl vom 2026-12-23 hat die hier ausgegrenzten D01-Pflichtfelder nachimplementiert. DEC-0019 beschreibt den neuen Umfang; die damalige Abgrenzung bleibt als historischer Zwischenstand nachvollziehbar.

### DEC-0018 — Betriebssystementropie für UUIDv4 mit `getrandom`

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: D01 verlangt unveränderliche UUIDv4; `velin-model::ObjectId::new_v4` benötigt nicht vorhersagbare Entropie. Etappe 2.
- Entscheidung: `velin-model` hängt direkt von `getrandom 0.4.4` ab. Die Lizenz ist `MIT OR Apache-2.0`, die Wartung erfolgt im Rust-Ökosystem, und die Abhängigkeit wird ausschließlich zur Füllung von 16 UUID-Bytes aus der Betriebssystemquelle verwendet. `r-efi 7.2.0` wird als zielabhängige Transitivabhängigkeit mit der SPDX-Angabe `MIT OR Apache-2.0 OR LGPL-2.1-or-later` aufgelöst; die MIT-/Apache-Option ist mit GPL-3.0-or-later vereinbar. Es werden keine zusätzlichen Netz- oder Laufzeitdienste eingeführt.
- Folgen: `scripts/audit-licenses.py` prüft nun 23 externe Cargo-Pakete. Die Anwendung bindet die Modellcrate derzeit noch nicht ein; die Abhängigkeit ist Vorbereitung für die späteren Formate/Befehle in Etappe 3.
- Nachweise: Lizenz-Audit, `Cargo.lock`, `crates/velin-model/src/lib.rs` mit `ObjectId::new_v4` und UUIDv4-Tests; `THIRD_PARTY.md`.

### DEC-0019 — D01-Pflichtfelder in Etappe 2 nachgeführt

- Datum: 2026-12-23
- Status: `ACCEPTED`; erweitert den Etappe-2-Umfang und löst die D01-Feldabgrenzung aus DEC-0017 ab.
- Kontext: Direkter Folgebefehl mit der Maßgabe, eine noch unvollständige Etappe vor der nächsten zu beenden; D01, N02/N03, L01–L04, W02/W03/W06/W08. Der bisherige Stand enthielt das D01/D02-Kerndatenmodell, aber Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout und lokale Stilabweichungen fehlten.
- Entscheidung: Die D01-Pflichtfelder sind nun Bestandteil von `velin-model`:
  - Dokument: Stilregister mit Default-Stil, Mixer und Ressourcenverzeichnis; Pflichtkanäle der Instrumente im Mixer.
  - Satz: globale Zeitspuren als geordnete Verweise auf Positionszeichen; Formeinträge mit stabilen IDs, Ankern und Zielen; Instrumentenwechselspur; Notenschlüssel- und Tonartspuren je Zeile.
  - Sicht: Papier, Stilbasis, lokale Umbrüche, Positionsabweichungen und lokale Stilabweichungen; Zeichen: lokale Stilabweichungen.
  - Ausführung: `EventExecution` führt zusätzlich exakten Zeitversatz in Millisekunden (±500), klingende Dauer in Prozent (1–400) und Feinabstimmung in Cent (±1200) als rationale Werte. Die Anschlagsfelder bleiben absolut 0–127 beziehungsweise relativ ±127.
  - Instrumentenwechsel werden als eigenständige Einträge der Wechselspur geführt; die bisherige `MarkKind::InstrumentChange` entfällt, damit Wechselzustand und sichtbare Beschriftung nicht zu zwei Wahrheiten auseinanderlaufen. Die sichtbare Beschriftung folgt in der N02-/Satzetappe.
- Validierung: Neue Prüfungen umfassen Stilbasen und Zyklen, Stilfeld-Schlüssel, Referenzen von Zeichen und Sichten, Ressourcenfelder und Verweise, Mixerziele und Kanalzuordnung, Spielbereiche, Wechselspur, Schlüssel-/Tonartspuren, Zeit- und Formspuren, Papier, Umbrüche, Positionsangaben sowie die W06-Ausführungsgrenzen.
- Folgen: `REQ-D01-01` ist als Modelltyp-Anforderung mit den automatisierten Nachweisen `VERIFIED`; `OPEN-016` und `ISSUE-018` sind gelöst. Die semantische Auswertung der Form- und Zeitspuren (W02/W03), der Stilfelder (L/U) und die endgültige Mixer-/Wiedergabeauswertung (W08) bleiben spätere Facharbeit. Der X01-Feldvertrag und das Feldregister werden weiterhin in P0.7 eingefroren.
- Nachweise: 16 Unit-, 47 Integrations- und ein Dokumentationstest in `velin-model`; 79 Workspace-Tests; `./scripts/check.sh`, `./scripts/build-release.sh` und `./scripts/reproducibility-check.sh` bestanden; Eventgröße 232 Byte bei unverändert vollständigen Ereignisvektoren; Modellbenchmark S/M/L erneut gemessen. Einzelheiten in `TESTING.md`, `PERFORMANCE.md` und `DEVELOPMENT_STATUS.md`.

### DEC-0020 — Vorläufiges natives Format und Formatabhängigkeit (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` als Etappe-3-Zwischenstand; die endgültige X01-Konformität bleibt bis zur Einfrierung des Feldregisters (P0.7) offen.
- Kontext: Etappe-3-Auftrag, X01, P0.7/OPEN-008; `velin-format` benötigt Revisionen und unveränderliche Dokument-Snapshots.
- Entscheidung:
  - `velin-format` darf auf `velin-document` zugreifen. Die Kante ist azyklisch (`velin-document` → `velin-model`/`velin-time`); sie ist in `ARCHITECTURE.md` als erlaubte Zielabhängigkeit nachgeführt.
  - Das Paket folgt in der Grundstruktur X01: `manifest.json`, `score.json`, `music/<satz-id>/<erste-takt-id>.json` in 32-Takt-Blöcken, `styles/<id>.json`, `views/<id>.json`, `mixer.json`; ZIP64 und Ordner sind austauschbar. Manifest und Nutzdateien tragen SHA-256, Längen und kanonische JSON-Regeln (UTF-8-byte-sortierte Objektfelder, NFC, LF).
  - Das Format wird bis zur Einfrierung des Feldregisters ausdrücklich als **vorläufiger 1.0-Entwurf** geführt. Erzeugte Dateien sind bis dahin keine zugesicherte Langzeitkompatibilität. Die Abweichungen (u. a. Ressourcen in `score.json`, fehlende `assets/`-/`foreign/`-Blöcke, offene optionale Felder und Migrationen) stehen im Register und in `KNOWN_ISSUES.md`.
  - Das Journal speichert kanonisch serialisierte vollständige Dokumentstände mit Sequenz, Basis-Prüfsumme, Länge und Prüfsumme; die Wiederherstellung verwendet nur die Kette bis zum ersten ungültigen/unvollständigen Block.
  - Die Sicherungsschicht schreibt in eine temporäre Datei, validiert deren Inhalt erneut und ersetzt die Zieldatei atomar; die Vorfassung wird in fünf rotierenden Sicherungen gehalten und bei optionaler Erwartungsprüfung nur bei passender Fremd-/Vorfassungsprüfsumme ersetzt.
- Folgen: Die endgültige X01-Feldfassung, große Ganzzahlen als Zeichenketten, optionale Feld-/Vererbungssemantik, `assets/`/`foreign/`, `preview.png`, Migrationen und read-only Öffnen bleiben Etappe-3-/P0.7-Arbeit. `OPEN-015` ist damit teilweise adressiert. Die Kante `velin-format` → `velin-document` ist zulässig.
- Nachweise: 6 Formattests in `velin-format` (Rundlauf Ordner/ZIP, Korruption/Version/Pflichtmerkmale, bestehende Ordner, Fremdfassung/Sicherung, Journalrecovery, kanonisches JSON); `cargo test --workspace --locked` mit 95 bestandenen Tests; Commit `d6feaa7`.
- Nachführung: Große Ganzzahlen werden seit Commit `eaa0c43` gemäß X01 in Manifest, Journal und u64-Modellfeldern oberhalb der sicheren 53-Bit-Grenze als Dezimalzeichenketten geschrieben; der vorläufige Formatumfang umfasste zu diesem Commit 8 Formattests und 102 Workspace-Tests (nach der Sitzungsintegration 104, nach dem Taktartbefehl 106, nach Taktteilung/-verbindung 112). `assets/`/`foreign/`, optionale Felder, Feldregister, Migrationen und read-only Öffnen bleiben offen.

### DEC-0021 — Revisionssitzung mit inversen Befehlen und atomarem Rollback (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` für den Etappe-3-Zwischenstand.
- Kontext: D05-03, P01, Etappe-2-Modell; Undo/Redo muss Musik, Auswahl und Cursor wiederherstellen und Fehler dürfen keine Revision veröffentlichen.
- Entscheidung:
  - `velin-document` definiert eine monotone `Revision` und `DocumentSnapshot` mit geteiltem, unveränderlichem `Arc<Document>`.
  - `velin-command` hat genau einen Schreiber je Dokument (`DocumentSession`). Befehle erhalten Revision und Kontext, werden vor der Veröffentlichung validiert und über inverse Befehle rückgängig gemacht. Ein Fehler beim Ausführen oder nachgelagerten Validieren darf keine Musik- oder Revisionsänderung veröffentlichen.
  - Undo/Redo speichert je Schritt Auswahl und Cursor; eine neue Ausführung verwirft den Wiederholungszweig. Dirty wird über Inhaltsgleichheit zur gespeicherten Fassung bestimmt; `from_saved` übernimmt die geladene Revision und markiert den Stand als sauber.
  - Der Verlauf ist Sitzungszustand und nicht Teil des `.velin`-Pakets. Verlaufsspill ab 64 MiB und Hintergrund-/Verzögerungsregeln bleiben offen.
- Folgen: Die Sitzung ist headless nutzbar und passt zur Single-Writer-/Snapshot-Architektur. Die vollständige Befehlsfläche, Zwischenablage, Zeitfenster und die Anbindung an C-ABI/Oberfläche sind offen.
- Nachweise: 25 Integrationstests in `crates/velin-command/tests/commands.rs`, darunter 100.000 Änderungen mit vollständigem Undo/Redo, Takt-Einfügen/-Löschen, Taktart-/Taktlängenänderung, Taktteilung/-verbindung, Zeiterhalt-Umverteilung und „Taktzahl halten“; 1 Unit-Test in `velin-document`; Commits `bd8fce4`, `7534433`, `c85de29`, `06435d6`, `3bf7578` und `372e5cb`. Etappe-3-Zwischenstandstests sind in `TESTING.md`/`DEVELOPMENT_STATUS.md` aufgeführt; die vollständige Etappenprüfung steht aus.

### DEC-0022 — Sitzungskoordinator mit automatischer Journalisierung (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` für den Etappe-3-Zwischenstand.
- Kontext: X01-03, D05-03, P01; die Persistenzprimitive aus `velin-format` und die Befehlssitzung aus `velin-command` waren vorhanden, aber nicht zu einem automatischen Sicherungsablauf verbunden. Die Crate `velin-session` sollte keine Musikwahrheit duplizieren.
- Entscheidung:
  - `velin-session` darf `velin-command`, `velin-document`, `velin-format` und `velin-model` nutzen. Die Kante ist azyklisch.
  - `DocumentWorkspace` besitzt genau eine `DocumentSession`, ein Dateiziel mit erwarteter SHA-256-Prüfsumme und höchstens ein Journal. Musik wird ausschließlich über die Befehlssitzung verändert; es entsteht keine zweite Musikkopie.
  - Nach jeder erfolgreichen Ausführung, jedem Undo und jedem Redo wird der aktuelle kanonische Dokumentstand automatisch ans Journal angehängt und sofort synchronisiert. Scheitert das Schreiben, bleibt die musikalische Änderung im Speicher erhalten; das Journal wird abgehängt und der Fehler im Rückgabeergebnis geführt.
  - Das Speichern nutzt die atomare Sicherung aus `velin-format` mit Prüfung der erwarteten Vorfassung. Nach Erfolg wird die Sitzung als gespeichert markiert und die neue Dateiprüfsumme übernommen. Eine veränderte Fremdfassung wird nicht überschrieben.
  - Das Verwerfen eines Journals ist ein eigener ausdrücklicher Aufruf. `pending_recovery` liefert vorhandene Journaldaten, ohne die Datei stillschweigend zu verändern.
  - Der Arbeitsbereich öffnet vorerst bestehende `.velin`-Dateien; Neuanlage/Speichern unter neuem Namen, die Wiederherstellungsauswahl Original/Kopie und die C-ABI-/UI-Anbindung bleiben Folgearbeit.
- Folgen: `ARCHITECTURE.md` erlaubt die neuen Kanten `velin-session` → `velin-command`/`velin-document`/`velin-format`. X01-03 ist weiterhin `IN_PROGRESS`, weil die 60-s-/200-Änderungen-Kadenz, Abbruchsimulationen, Voll-Datenträger, Ordneraktualisierung und die Wiederherstellungsoberfläche fehlen. Jede Änderung erzeugt derzeit einen vollständigen Journalstand.
- Nachweise: 2 Integrationstests in `crates/velin-session/tests/workspace.rs` (automatische Journalisierung über Execute/Undo/Redo mit Recovery und Sicherung; Fremdfassungsschutz und ausdrückliches Verwerfen); `cargo test --workspace --locked` mit damals 104 bestandenen Tests (nach dem Taktartbefehl 106); gezieltes Clippy; Commit `8bc0577`.
- Nachführung: `velin-format::create_velin` legt neue Dateien exklusiv an; `DocumentWorkspace::new`, `from_recovered` und `save_as_new` erlauben Neuanlage und das Speichern eines wiederhergestellten Stands als Kopie, ohne das Original zu überschreiben. `save_copy` speichert eine Kopie, ohne Dateiziel oder Gespeichert-Zustand zu wechseln; `inspect_recovery` liefert Journal-Dateiname, Änderungszeit, gültige Einträge und ersten ungültigen Block. 6 Sitzungs- und 9 Formattests, 114 Workspace-Tests; Commits `0e9f0bc` und `9cc3a46`. Die UI-Auswahl zwischen Original und Kopie sowie die sichtbare Anzeige der Metadaten bleiben offen.

### DEC-0023 — Konservative Taktteilung und Taktverbindung (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` als Etappe-3-Zwischenstand.
- Kontext: D05-02, MS-087, D04-01; Taktoperationen müssen die Zeitfolge erhalten, dürfen Musik nicht stillschweigend verlieren und müssen Undo/Redo sowie Auswahl/Cursor sauber abbilden.
- Entscheidung:
  - `SplitMeasureCommand` teilt einen Takt an einer streng inneren rationalen Grenze. Die bisherige wirksame Dauer wird in linken und rechten Anteil geteilt; die Summe bleibt exakt erhalten. Beide Takte tragen dieselbe nominelle Taktart. Der linke Takt behält seine übrigen Randdaten; der rechte erhält einen einfachen linken Taktstrich, den bisherigen rechten Taktstrich des Ausgangs, Standard-Nummerierung und keine Auftakt-/Ungemessen-/Verborgen-/Abschnittskennzeichen. Der rechte Taktstrich des linken Takts wird ein einfacher Taktstrich.
  - Ereignisse werden an der Grenze partitionsweise verschoben: Ereignisse mit Beginn vor der Grenze bleiben links, Ereignisse ab der Grenze wandern mit reduziertem Offset nach rechts. Ereignisse, die die Grenze überqueren, lehnt der Befehl vor jeder Mutation mit `InvalidArgument` ab. Eine automatische Zerlegung von Noten/Pausen mit Haltebögen oder Teilungsfragmenten ist damit ausdrücklich noch nicht umgesetzt (D04-01).
  - Zeitanker des Ausgangstakts ab der Grenze werden auf den neuen Takt umgezogen; Ereignis-/Kopfanker bleiben ID-basiert. Das umfasst Zeichen, Teilungen, Formeinträge, Instrumentenwechsel, Schlüssel-/Tonartspuren und lokale Sichtumbrüche. Auswahlbereich und Cursor folgen der Grenze; die diskrete Taktauswahl bleibt beim linken Takt.
  - `JoinMeasureCommand` ist die konservative Umkehrung für unmittelbar aufeinanderfolgende Takte: gleiche nominelle Taktart, einfache Taktstriche an der gemeinsamen Grenze, rechter Takt mit Standard-Nummerierung und ohne Auftakt-/Ungemessen-/Verborgene-Dauer-/Abschnittskennzeichen; am rechten Takt darf kein Abschnitt beginnen. Die wirksame Dauer wird addiert, Ereignisse und Zeitanker des rechten Takts werden um die linke Dauer verschoben, der rechte Taktstrich wandert nach links, der rechte Takt wird entfernt. Sichtbezüge auf die entfernte Takt-ID werden bereinigt; Auswahl und Cursor werden auf den linken Takt abgebildet.
  - Für beide Strukturbefehle sichert der Befehl den vorherigen Satz und die vorherigen Sichten und stellt sie bei Undo wieder her; Redo wendet die Operation erneut an. Das ist eine bewusst konservative Gegenänderung für strukturelle Schritte, keine neue Speicherwahrheit.
- Folgen: MS-087 ist im Befehlskern für den Fall 4/4 bei 1/4 → 1/4 + 3/4 vorhanden und wird als `IN_PROGRESS` geführt; ein UI-Produktfall fehlt. Die vollständige D04-Umverteilung mit überhängenden Noten, Haltebögen, Teilungsfragmenten, Ausgleichstakt und Konfliktvorschau bleibt offen. Taktverbindungen sind absichtlich auf die genannten Voraussetzungen beschränkt.
- Nachweise: 3 neue Integrationstests in `crates/velin-command/tests/commands.rs` (Split/Join samt Anker-, Auswahl-/Cursor- und Undo/Redo-Rundlauf; Ablehnung überquerender Ereignisse und ungültiger Grenzen; Ablehnung nicht benachbarter Takte und abweichender Taktarten); 17 Befehlstests, 112 Workspace-Tests; gezieltes Clippy; Commit `06435d6`.

### DEC-0024 — Konservative „Zeiten erhalten“-Umverteilung (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` als Etappe-3-Zwischenstand.
- Kontext: D04-01, MS-088, MS-091; die Umverteilung muss die Gesamtzeit erhalten, Takt-IDs an gleichen Startzeiten wiederverwenden und darf Musik nicht stillschweigend verlieren.
- Entscheidung:
  - Das Taktmodell erhält das persistierte Kennzeichen `compensation` für verkürzte Ausgleichstakte. Es ist Teil des vorläufigen D01-/X01-Feldstands und wird im Format rundgeführt.
  - `RedistributeMeasuresCommand` verteilt einen geschlossenen Taktbereich auf die neue nominelle Taktart. Die neue Folge besteht aus vollen Takten der Signaturdauer und, falls die Gesamtzeit nicht aufgeht, einem exakten verkürzten Ausgleichstakt am Ende. Die Gesamtzeit bleibt exakt erhalten; alle neuen Takte tragen die neue nominelle Taktart. Die erste linke und die letzte rechte Randlinie werden erhalten, innere Taktstriche sind einfach.
  - Takt-IDs werden an identischen Startzeiten wiederverwendet. Für neue Startzeiten stellt der Aufrufer genau die benötigten IDs; IDs dürfen nicht bereits als Takt-ID existieren. Neue Takte tragen Standard-Nummerierung, keine Auftakt-/Ungemessen-/Verborgene-Dauer-/Abschnittsflags.
  - Die konservative Kernform verlangt einen Bereich aus schlichten Takten: keine abweichenden Randdaten, keine Abschnitte im Bereich, keine Ausgleichsflag-Übernahme, keine inneren Sonderstriche. Formeinträge und Sichtumbrüche sind nur auf neuen Grenzen oder außerhalb des Bereichs zulässig. Teilungen und Ereignisse dürfen nicht von einer neuen Grenze geschnitten werden; überhängende Noten/Pausen werden noch nicht geteilt, sondern vor der Änderung gemeldet. Die Zahl der neu erzeugten Takte ist auf 100.000 begrenzt.
  - Ereignisse, Zeitanker (Zeichen, Teilungen, Formeinträge, Instrumenten-, Schlüssel- und Tonartwechsel), Sichtumbrüche, Sichtbezüge, Auswahl und Cursor werden anhand der absoluten Zeit auf die neue Taktfolge abgebildet. Vorherige Satz- und Sichtzustände werden für Undo gespeichert; Redo baut dieselbe Umverteilung erneut auf. Vorschau und Ausführung verwenden denselben Konfliktplan.
- Folgen: D04-01 bleibt `IN_PROGRESS`; MS-088 und MS-091 sind im Befehlskern teilweise umgesetzt und werden `IN_PROGRESS` geführt. Automatische Noten-/Pausenzerlegung mit Haltebögen, Fragmentierung alter Teilungen, zusätzliche erzwungene Grenzen, „Taktzahl halten“, UI und Produktnachweise fehlen.
- Nachweise: Sechs neue Integrationstests in `crates/velin-command/tests/commands.rs` (4/4+4/4 → 3/4, 3/4, 2/4 mit Ereignis-/Anker-/Auswahl-Cursor- und Undo-Redofolge; exakte Mehrfachfolge mit ID-Wiederverwendung; Ablehnung überquerender Ereignisse/falscher ID-Zahl/Sonderstriche/Sicht-, Form- und Abschnittsgrenzen; kürzere Ist-Dauer 2/4 bei nominal 3/4; Bereichswechsel ab Takt 2); 23 Befehlstests, 10 Formattests, 121 Workspace-Tests; gezieltes Clippy; Commit `3bf7578`.

### DEC-0025 — Konservativer Bereichsmodus „Taktzahl halten“ (Etappe 3)

- Datum: 2026-12-23
- Status: `ACCEPTED` als Etappe-3-Zwischenstand.
- Kontext: D04-01; „Taktzahl halten“ muss Inhalte pro Takt belassen, die Taktzahl erhalten und zu lange Takte sperren, solange klingende Ereignisse oder geschützte Zeichen die neue Grenze überragen.
- Entscheidung:
  - `SetTimeSignatureKeepCountCommand` wendet eine neue nominelle Taktart auf einen geschlossenen Taktbereich an. Taktzahl, Takt-IDs, Ereignisse, Anker, Auswahl, Cursor, Sichten und Randdaten bleiben erhalten; jeder Takt erhält die neue wirksame Signaturdauer, und ein vorheriges Ausgleichstakt-Kennzeichen wird entfernt.
  - Auftakt-, ungemessene und verborgene-Dauer-Takte werden von diesem konservativen Modus abgelehnt, weil ihre Länge nicht stillschweigend umgedeutet werden darf. Abschnitte, Nummerierungsregeln und Taktstriche bleiben unverändert zulässig.
  - Ereignisse, Zeitanker (Zeichen, Teilungen, Formeinträge, Instrumenten-, Schlüssel- und Tonartwechsel) sowie Sichtumbrüche im Bereich müssen vor der neuen Taktgrenze liegen. Ein Überhang wird mit `InvalidArgument` vor jeder Mutation gesperrt; exakt passende Grenzen sind zulässig.
  - Freie Lücken werden nicht durch synthetische Pausenereignisse gefüllt; die Auffüllung bleibt der späteren Notations-/Eingabeschicht. Vorschau und Ausführung nutzen dieselbe Prüfung. Undo stellt den vorherigen Satz wieder her, Redo wendet die Änderung erneut an.
- Folgen: D04-01 bleibt `IN_PROGRESS`; die vollständige Pausenauffüllung und UI stehen aus. Die automatische Teilung überhängender Noten mit Haltebögen ist weiterhin offen.
- Nachweise: Zwei neue Integrationstests in `crates/velin-command/tests/commands.rs` (Bereichswechsel mit erhaltener Taktzahl/IDs/Ereignisse und Undo/Redo; Sperre bei überhängendem Ereignis, überhängendem Anker und Auftakt); 25 Befehlstests, 10 Formattests, 123 Workspace-Tests; gezieltes Clippy; Commit `372e5cb`.

### DEC-0026 — Begrenzte editierbare Klavieransicht

Auf Folgeauftrag vom 23. Dezember 2026 werden die Arbeitspakete 4 bis 6 am ersten durchgehenden Bedienweg bearbeitet. Die Freigabestufen bleiben offen. ABI 2 besitzt ein exklusives Sitzungshandle und übergibt UTF-8-Antworten synchron an einen kopierenden Callback. Musikänderungen erfolgen durch Rust-Befehle. Vor dem Austausch eines Dokuments werden Format und unterstützte Klavierstruktur geprüft. Der Qt-Zeichenweg für die feste Seite ist vorläufig und muss durch die gemeinsame Rust-Satzpipeline ersetzt werden.

### DEC-0027 — ABI 3 für abgelöste Audiopläne

Der Planer liest im Hauptthread die aktuelle Partitur. Das erzeugte Handle gehört anschließend genau einem Abspieler oder einem WAV-Auftrag. Der Renderaufruf greift ausschließlich auf die vorbereitete Warteschlange und feste Stimmenfelder zu. Der macOS-Ausgang verwendet die Systemkomponente AudioToolbox. Die GUI fragt nur die atomare Position ab. WAV erhält eine eigene Kopie des Zeitplans und wird in einem Qt-Arbeitsthread geschrieben. Die Klangquelle ist eine erste harmonische Synthese. SoundFonts, Geräteauswahl, echte Klavierklänge und die vollständige W09-Abnahme bleiben offen.

### DEC-0028 — Taktwechsel und Punktierung

Gemeinsames Achtelraster für Editor, Notensatz und Wiedergabe. Die Taktvorschau deckt „Taktzahl halten“ ab. Unterstützt sind Nenner 2, 4 und 8 bis zwölf Achtel sowie additive Gruppen mit gleichem Nenner. Die Oberfläche blockiert Überhänge und bietet „Zeiten erhalten“ noch nicht an. Punktierte Ganze, Halbe und Viertel sind möglich.

### DEC-0029 — Mehrseitige Klavierpartituren

Neu führt durch Titel, Länge und Taktart. Die Qt-Oberfläche und die Rust-Fassade verarbeiten 1–256 Takte. Mehrere Takte einfügen ist ein einzelner CommandGroup-Schritt. Leere Takte ab dem zweiten sind entfernbar. ScorePage zeichnet vier Systeme pro Seite, hält die Textur auf Fensterhöhe plus Reserve und exportiert alle Seiten als PDF oder ein vertikales SVG. Feste Umbrüche, ein System mit maximal vier Takten, keine P03-Messung. Nächster Schritt ist D05 mit Kopieren und skaliertem Einsetzen.

### DEC-0030 — Noten kopieren und skaliert einsetzen

D05 im Klaviereditor. PianoClip in velin-command übernimmt eine Auswahl einer Hand samt Pausen, Abständen, Tonhöhen und Punktierung in die interne Zwischenablage. Einsetzen skaliert wahlweise 1:2 oder 2:1, prüft freie Zeit und Taktgrenzen und erhält die Zwischenablage auch bei Dokumentwechsel. R wiederholt unabhängig davon. Die Oberfläche unterstützt Umschalt-Klick, Umschalt-Pfeile und den Inspektor. Ausdruck, Beziehungen, mehrere Stimmen und Systemzwischenablage bleiben offen. Keine Leistungsmessung. Nächster Schritt ist Transposition mit Vorschau.

### DEC-0031 — Transposition mit Vorschau

- Ein genaues Intervall bestimmt erst den Buchstaben, dann die Alteration. Die Schreibweise bleibt dadurch relativ zum Ausgangston erhalten. Freie Schreibweise nach N03 gilt nur nach ausdrücklicher Wahl („Einfach“, „Mit ♯“, „Mit ♭“).
- Tonstufen folgen der Vorzeichnung. Eine Abweichung von ihr bleibt erhalten, aus Fis wird in C-Dur Gis. Der Bauplan lässt diesen Fall offen.
- Vorschau und Übernahme verwenden denselben Plan. Die Übernahme verlangt Dokument-ID und Revision der Vorschau, der Befehl prüft zusätzlich Kopf-IDs und Ausgangshöhen.
- Angeschnittene Halteketten, eigene Versetzungszeichen, Griffangaben und in der Ansicht nicht darstellbare Ergebnisse lehnen den gesamten Vorgang ab.
- `velin-command` hängt jetzt von `velin-notation` ab, `velin-notation` von `velin-model` und `velin-time`. Beides war in ARCHITECTURE.md vorgesehen.

### DEC-0032 — Schnellere Arbeitsweise

Der Nutzer hat am 24. Dezember 2026 ausdrücklich erlaubt, von den Arbeitsvorgaben im Projekt abzuweichen, wenn das erheblich schneller zu einem sinnvoll umgesetzten Bauplan führt. Folge: durchgehend nutzbare Funktionen haben Vorrang vor strenger Etappenreihenfolge, der Stand wird nur noch in `SESSION_HANDOFF.md` ausführlich gepflegt. Unverändert gelten Undo/Redo, Dateischutz, exakte Zeit, automatische Tests, ehrliche Statusangaben und die Regeln des Nutzers zu Kosten und Veröffentlichung.

### DEC-0033 — Automatische Sicherung in einem eigenen Thread

Der Editor übergibt nach jeder Änderung nur einen geteilten Schnappschuss. Ein Schreiber fasst schnelle Folgen zusammen und synchronisiert spätestens 0,5 s nach der ersten Änderung einen vollständigen Stand (X01 erlaubt 1 s). Nach 60 s, 200 Einträgen oder 32 MiB ersetzt er die Datei atomar durch einen verdichteten Zwischenstand. Jede Sitzung besitzt eine eigene, gesperrte Datei, sodass eine zweite Instanz laufende Arbeit nicht anbietet. Speichern, Öffnen und ausdrückliches Verwerfen entfernen das Journal, ein normales Programmende mit ungesicherter Musik nicht. Eine Wiederherstellung öffnet immer als Kopie ohne Dateiziel. Ein zusammengefasster Eintrag kann mehrere Änderungen enthalten, gezählt wird deshalb die Revisionsdifferenz. Die Dateisperren der Standardbibliothek heben die Rust-Mindestversion von 1.85 auf 1.89, die gepinnte Toolchain bleibt 1.99.0.

### DEC-0034 — Tonarten in der Klavieransicht

Eine Tonart gilt ab einem Taktanfang für beide Hände. Der Bereich reicht bis zum nächsten Wechsel, bis zum Ende oder über alle Takte, danach gilt wieder die bisherige Tonart. Eine neue Vorzeichnung ändert ohne ausdrücklichen Wunsch keinen Klang. „Noten mitnehmen“ transponiert um das Intervall der Grundtöne, bis zum Tritonus aufwärts, darüber abwärts. Spätere Wechsel im Bereich wandern um dasselbe Intervall mit. Entfallene Vorzeichen werden nach N03 zuerst aufgelöst. Beim Löschen eines Takts bleibt die Tonart rechts der Naht erhalten (D05). Tonarten mit mehr als sieben Vorzeichen lehnt die Ansicht ab, der Kern kennt sie.

### DEC-0035 — Feines Raster, Haltebögen und Triolen

Editor, Satz und Wiedergabe teilen ein Ganzzahlraster mit 192 Schritten je Ganze. Damit sind Vierundsechzigstel, punktierte Zweiunddreißigstel und Triolen exakt. Die Partitur selbst speichert weiter gekürzte Brüche (D02), das Raster ist nur die Sicht der Klavieransicht. Fünfergruppen brauchen später ein feineres Raster oder eine ereignisbasierte Zeitkarte.

Änderungen an einer Stimme laufen über einen Befehl, der ganze Takte samt Haltebögen und Teilungen tauscht. Ein Haltebogen bleibt nur, solange beide Köpfe bestehen, aneinandergrenzen und gleich klingen (N01). Tonhöhe, weitere Akkordtöne und Löschen gelten für die ganze Haltekette. Werte über den Taktstrich werden geteilt und gebunden.

Systeme ohne Werte unter einer Achtel behalten vier Takte und gleichmäßige Abstände, damit bestehende Stücke unverändert aussehen. Sobald ein System feinere Werte enthält, richten sich Spalten und Taktzahl nach dem Platzbedarf der Noten und Vorzeichen.

### DEC-0036 — Nur Änderungen über die Brücke

Bisher ging nach jeder Eingabe die ganze Partitur als JSON an Qt, wurde dort gelesen, neu geschrieben und in QML erneut gelesen. In dichten Stücken kostete das mehr als Befehl, Prüfung und Satz zusammen. Der Rust-Teil merkt sich jetzt den zuletzt gesendeten Stand und liefert einen zusammenhängenden Austausch für Takte und Ereignisse sowie einzelne geänderte Notenbilder. Die Notenbilder gehen direkt an die Seitenzeichnung und nicht mehr durch QML. Kennt der Aufrufer den Stand nicht, erhält er alles. Die Partitur bleibt allein in `DocumentSession`.

### DEC-0037 — Vier Stimmen je Zeile

Stimme 1 zeigt freie Zeit immer als Pause, die Stimmen 2 bis 4 nur in Takten, in denen sie Noten oder Pausen enthalten (D02). Sobald eine weitere Stimme im Takt steht, zeigen die Hälse der Stimmen 1 und 3 nach oben und die der Stimmen 2 und 4 nach unten (N04). Gleiche Köpfe gleicher Dauer teilen sich eine Position, Sekunden, Kreuzungen und verschiedene Kopfformen weichen nach rechts aus. Gleiche Pausen aller Stimmen stehen nur einmal da. Verschiedene Vorzeichen auf derselben Linie erscheinen gemeinsam und gelten danach als offen (NT03).

⌥1 bis ⌥4 folgt der Regel der Dauertasten. Beim Schreiben wählt die Taste den Wert für neue Noten, in der Auswahl ändert sie die gewählten. Steht am selben Einsatz in der Zielstimme schon eine Note, wird sie stattdessen ausgewählt.

### DEC-0038 — Besetzung und klingende Partitur

Zeilen zählen über alle Instrumente von oben nach unten. `Lane.staff` ist diese Nummer, der Kern leitet daraus das Instrument ab. Köpfe speichern wie bisher die geschriebene Höhe ihres Instruments. Die Partitur zeigt und erwartet die klingende Höhe, reine Oktaven wie bei Kontrabass, Gitarre, Tenor und Piccolo bleiben geschrieben. Die gespeicherte Tonart ist die klingende und gilt für alle Zeilen. Kopieren und Verschieben zwischen Instrumenten erhält den Klang.

Mehrfach besetzte Instrumente erhalten arabische Nummern (N02), Streicher römische. MS-002 verlangt „Violine I“ und „Violine II“, das ist für Streicher üblich.

Das Zeilenbild einer Akkolade kommt aus dem Kern (`ensemble::frame`). Zeichnung und Oberfläche rechnen mit denselben Werten. Eine Partitur zeigt höchstens 16 Zeilen, weil sonst der Abstand auf A4 nicht mehr lesbar ist.

### DEC-0039 — Verteilen und Zusammenfassen taktweise

Beide Vorgänge arbeiten mit ganzen Takten der Auswahl. „Akkordtöne“ verteilt jede Quellstimme für sich, gehaltene Köpfe bleiben in ihrer Zeile. Beim Zusammenfassen entstehen Akkorde nur, wenn zwei Zeilen im ganzen Bereich dieselben Einsätze, Dauern und Teilungen haben, sonst wird die Zeile eine eigene Stimme. Zwei gleiche Tonhöhen im selben Akkord werden ein Kopf, weil die Ansicht keine doppelten Köpfe in einem Akkord zeigt. Das weicht von N02-03 ab, wo gleich hohe Köpfe ihre Herkunft behalten.

### DEC-0040 — Auszug und geschriebene Ansicht als Blick

Auszüge entstehen nicht als eigene Dokumente. `Lens` wählt Instrument und Schreibweise, die Musik bleibt dieselbe, und der Wechsel ist kein Bearbeitungsschritt. Anfragen zählen Zeilen und Tonhöhen wie im Fenster, `Editor::translate` rechnet sie in die Partitur um. Ein Auszug öffnet geschrieben, die Partitur klingend.

Hätte ein Instrument mehr als sieben Vorzeichen, steht es enharmonisch verwechselt. Klingend H-Dur wird für das Altsaxofon As-Dur statt Gis-Dur. Ein ausdrücklich gewähltes Vorzeichen, das dabei dreifach würde, erscheint einfach umgeschrieben. Der Tonartdialog nennt immer die klingende Tonart.

### DEC-0041 — Zeichen an Noten

Artikulationen, Verzierungen (neue Art `MarkKind::Ornament`), Tremolo, Atemzeichen, Fingersätze und Legatobögen sind einzelne `Mark`-Objekte mit Anker an Einsatz oder Kopf. Ihre Art steht als Name im Text, damit neue Zeichen das Dateiformat nicht ändern. Jede Notenbearbeitung über `VoiceEdit` entfernt Zeichen verlorener Noten im selben Schritt. Kopieren, Verschieben und Verteilen nehmen sie mit.

Die Wiedergabe folgt W05: ohne Zeichen klingen 92 % der Dauer. Sechs ältere Tests erwarteten 100 % und wurden an den Bauplan angepasst. Dynamik mit `MarkScope::Voice` geht der des Instruments vor.

Die Höhe jeder Beschriftung bestimmt `velin_layout::Sheet` aus den Umrissen der Noten. Dynamik und Gabeln einer Zeile teilen sich je System eine Grundlinie.

### DEC-0042 — Zeilenabstände, Liedtext, Akkorde und Texte

`Sheet::stack` in `velin-layout` verteilt Systeme auf Seiten. Zeilen behalten ihren üblichen Abstand und rücken nur dort auseinander, wo sich Umrisse sonst berührten. Bildschirm, Klickerkennung und Export lesen dieselben Lagen aus `systems`.

Eine Silbe ist ein `Mark` am Einsatz mit `MarkParameters::Lyric`. Akkordsymbole, Texte und Probenmarken hängen an einer Zeit und bestehen auch ohne Note. Akkorde speichern die Eingabe klingend, `velin_notation::ChordSymbol` liest daraus Grundton, Struktur, veränderte Stufen und Bass. `B` meint wie bei der Noteneingabe den Ton B, `H` den Halbton darüber. Marken ohne eigenen Text zählen nach ihrer Lage, daher sind sie nach jedem Einschub wieder geordnet.

Akkorde begleiten die Wiedergabe nur nach ausdrücklichem Einschalten. Textbreiten misst der Kern aus festen Tabellen der mitgelieferten Schrift, damit der Umbruch nicht vom System abhängt. Über gesungenem Text steht die Dynamik über der Zeile.

### DEC-0043 — Wiederholungen, Klammern und Sprünge

Einzige Quelle der Form sind die `form_links` des Satzes, Wiederholungsstriche leitet der Satz daraus ab. Bereiche reichen von Taktanfang zu Taktanfang. Segno und Coda gelten am Anfang ihres Takts, Fine, „Zur Coda“, D.C. und D.S. an dessen Ende. `FormLink::until` nennt den Endpunkt des Rückwegs und fehlt in älteren Dateien. D.S. und „Zur Coda“ dürfen ohne Ziel gespeichert sein, damit ein gelöschtes Ziel den Sprung nicht mitreißt.

`velin_playback::form` berechnet die Besuchsfolge nach W02. Jeder zusammenhängende Abschnitt spielt im geschriebenen Zustand vor seinem Ziel, übersprungene Klammern zählen dabei nicht. Eine Klammer für den letzten Durchlauf darf fehlen, dann geht es hinter den Klammern weiter. Fehlt ein Ziel, startet weder Wiedergabe noch WAV-Ausgabe, bis der Nutzer es setzt oder Wiederholungen ausdrücklich abschaltet.

### DEC-0044 — Transport, Metronom und Swing

Schleife, Klick, Einzähler und Bereichsende sind Hörwünsche (`velin_playback::Options`) und nie Teil der Partitur. Die Anfrage `transport` setzt sie für das nächste Abspielen, eine Ausgabe als Datei ignoriert sie. Ein gewählter Bereich spielt vom enthaltenen Start bis zum ausgeschlossenen Ende im geschriebenen Zustand ohne Sprünge. Ohne Bereich schließt eine Schleife am Taktstrich hinter dem letzten Ton.

Der Spieler hält für Schleifen die ungerundete Länge einer Runde. Jede Runde beginnt am gerundeten Vielfachen, sodass lange Schleifen nicht wandern. Der Einzähler liegt vor `Timeline::lead` und wiederholt sich nicht. Die Pause blendet im Audiothread über 240 Frames aus, danach fordert er keine Töne mehr an, bis fortgesetzt wird.

Swing ist ein Tempozeichen mit Text („swing 8 60“, „swing 16 2/3“, „gerade“) und darf neben einem Tempo stehen. Er verschiebt nur die gemeinsame Grenze zweier gleich langer, ungeteilter Werte innerhalb einer geraden Zählzeit und nie über Tempo- oder Fermatengrenzen.

### DEC-0045 — Mehrtaktpausen

Nur die Ansicht eines Auszugs fasst leere Takte zusammen, die Partitur zeigt immer jeden Takt. `editor/rests.rs` bestimmt die Blöcke aus Taktinhalt, Wechseln, Strichen und Zeichen. Der Satz behandelt einen Block wie einen Takt und teilt dessen Breite danach unter den enthaltenen Takten auf. Klick, Cursor und Wiedergabemarke brauchen deshalb keine Sonderfälle.

Texte, Systemtexte, Ausdruckstexte, freie Linien (auch Abschnittsnamen aus MuseScore wie „INTRO“) und Instrumentwechsel trennen seit dem 25. Dezember 2026 auf Wunsch des Nutzers keinen Block mehr, sie stehen darüber. Tempo, Probenmarken, Formzeichen, Dynamik und Akkordsymbole trennen weiter. Test `words_stay_above_the_block`.

Der manuelle Aufbruch ist ein Zeichen `MarkKind::RestBreak` am Taktanfang mit dem Instrument als Geltungsbereich. Er wird gespeichert, steht nie auf der Seite und wirkt nicht auf andere Auszüge. Beim Schreiben und nach einem Doppelklick zeigt der Auszug die Takte vorübergehend einzeln.

### DEC-0046 — Mischer

Jede Note trägt ihren Kanalzug, dahinter folgen Akkordsymbole, Metronom und Summe. `velin_audio::Desk` hält Verstärkung und Spitzenwerte als atomare Werte, die Oberfläche und Audiothread gemeinsam nutzen. Der Audiothread wartet dabei nie und gleitet über 240 Frames auf neue Werte. Ein Export erhält ein eigenes Pult mit den geschriebenen Werten.

Beim Ziehen ändert sich nur das Pult. Das Loslassen schreibt einen Schritt mit `SetMixerCommand`. Stumm gewinnt gegen Solo, Metronom und Summe nehmen am Solo nicht teil. Fehlende Züge für Akkordsymbole, Metronom und Summe entstehen erst bei ihrer ersten Änderung in der Datei.

Die Summe bleibt bis 0,8 linear, nur Spitzen darüber werden weich begrenzt. Vorher verformte die Begrenzung jeden Pegel, sodass kein Regler exakt gewirkt hätte. Die Anzeige misst vor der Begrenzung.

### DEC-0047 — Schlüsselwechsel

Schlüssel wechseln je Zeile an Taktanfängen. `SetClefCommand` tauscht die Schlüsselspur, Noten behalten Höhe und Klang. `editor/clefs.rs` leitet Mittellinie und Lage der Vorzeichnung aus Schlüsselart, Linie und Oktave ab. Klingt das Instrument ohnehin in der Oktave seines Schlüssels, etwa die Gitarre, verschiebt der Schlüssel die Notation nicht noch einmal.

Wechselt eine gezeigte Zeile, nennt jeder Takt seinen Schlüssel in `Bar::clefs`, sonst bleibt das Feld leer. Das kleine Zeichen steht am Ende des Takts davor, auch am Zeilenende. Wird ein Takt entfernt, wandert sein Schlüssel in den nächsten.

### DEC-0048 — Austausch über MusicXML und MIDI

`velin-format::xml` liest XML mit eigenem kleinen Leser, weil offline keine passende Crate vorliegt. Er löst keine externen Verweise auf und begrenzt Größe (64 MB) und Tiefe (64). `velin-midi` liest Typ 0 und 1 und schreibt Typ 1. Erkannt wird am Inhalt, nicht an der Endung.

Ein Import ergibt immer eine neue, ungespeicherte Partitur, die Quelle bleibt unverändert. Was Vélin nicht darstellen kann, nennt ein Bericht mit Anzahl, etwa Vorschlagsnoten oder Quintolen. MIDI wird gerastert, als MusicXML-Baum aufgebaut und geht dann denselben Weg. Dadurch gelten Aufteilung, Haltebögen und Triolen nur an einer Stelle.

Beim Rastern von MIDI weicht Vélin von X02 ab: Reicht ein Zehntel mehr Länge bis zum nächsten Einsatz oder Achtel, gilt dieser Punkt als Ende. Sonst würden gewöhnlich gespielte Halbe zu gebundenen Resten. Triolen werden nur bei Vierteln und Halben als Zählzeit erkannt.

Der MIDI-Export folgt `Timeline::play`, also Wiederholungen, Verzierungen, Swing und Längen, wie sie klingen. Der Tempoverlauf wird nur an Einsätzen festgelegt, jeder Einsatz liegt höchstens 1 ms daneben. Fremde MusicXML-Dateien wurden nur aus selbst geschriebenen Beispielen geprüft, ein Testkorpus (OPEN-007) und das Schema fehlen offline.

### DEC-0049 — Aufgenommene Klänge aus der Klangbank des Systems

- **Datum:** 24. Dezember 2026
- **Status:** `ACCEPTED`, vorläufig bis zur mitgelieferten Bank nach W07

Vélin liest auf dem Mac die DLS-Bank von macOS (`gs_instruments.dls`) zur Laufzeit. Sie wird weder kopiert noch weitergegeben. Damit klingt jedes der 51 Katalogprofile mit einem eigenen, aufgenommenen Klang, ohne Download. Der Leser steht in `velin-audio/src/bank.rs`. W07 verlangt dagegen eine mitgelieferte FluidR3-Bank. Sie fehlt, weil ihr Download noch nicht freigegeben ist. Ohne Systembank bleibt der bisherige Klavierersatz.

Der Kern schaltet die Aufnahmen nur auf Anfrage ein (`recorded`), die Anwendung tut das beim Start. Ältere Klangtests prüfen dadurch unverändert den berechneten Klang.

### DEC-0050 — Fremde Instrumente als Audio Units im Mischer

- **Datum:** 24. Dezember 2026
- **Status:** `ACCEPTED` für macOS, Hilfsprozess und VST3 bleiben offen (OPEN-005)

Jeder Instrumentenzug und der Zug der Akkordsymbole kann ein installiertes Audio-Unit-Instrument spielen. Die Partitur speichert Kennung, Name und Einstellungen (`Plugin` in `velin-model`), die Zuweisung ist ein Undo-Schritt. Über die ABI 4 ruft der Audiokern je Block eine Funktion des Gastgebers auf und übergibt Tasten mit genauer Position im Block. Ein fehlendes Instrument wird genannt, beim Hören springt der Klang von Vélin ein, ein WAV-Export bricht mit Meldung ab. Der gespeicherte Zustand bleibt erhalten.

Bewusste Abweichungen von W07: Das Instrument läuft im Prozess von Vélin, ein Absturz des Instruments beendet also auch Vélin. Latenzausgleich, Sperrliste und Freigabe vor dem Laden fehlen. Einstellungen im Plugin-Fenster gelangen beim Speichern oder Schließen in die Partitur, nicht in die automatische Sicherung. VST3 braucht Steinbergs SDK, das auf diesem Rechner nicht vorliegt.

### DEC-0051 — Halbtöne mit den Pfeiltasten und Wiedergabe ab der Auswahl

- **Datum:** 24. Dezember 2026
- **Status:** `ACCEPTED`, Wunsch des Nutzers

↑ und ↓ versetzen im Auswahlmodus den gewählten Kopf oder alle Töne eines Bereichs um einen Halbton und spielen sie an. Leitereigene Töne behalten ihre Schreibweise, sonst gilt aufwärts ein Kreuz und abwärts ein Be. Halteketten wandern als Ganzes. Die Zeile wechselt bei gewählter Note mit ⌘↑ und ⌘↓.

Eine andere Stelle zu wählen beendet die Pause, die Leertaste startet dort. Ein Klick beim Spielen setzt die Wiedergabe an dieser Note fort.

Die Wiedergabelinie erhält Position und Geschwindigkeit samt Hostzeit aus dem Audioblock und wird je Bildschirmbild neu gesetzt. Zwischen den Einsätzen verläuft sie stetig, auch über Taktstriche.

### DEC-0052 — Hall als Rückweg im Mischer

- **Datum:** 24. Dezember 2026
- **Status:** `ACCEPTED`, Aux 2 und Inserts bleiben offen

Aux 1 ist ein vollständig nasser Hall nach W08 mit 20 ms Vorverzögerung, 1,4 s Nachhall und Höhenabsenkung ab 6 kHz. Er steht als Zug „Hall“ vor der Summe. Instrumente und Akkordsymbole speisen ihn hinter Regler, Panorama und Stumm mit −18 dB, −60 dB schaltet den Anteil ab. Das Metronom bleibt trocken. Solo lässt den Rückweg offen, stumm gestellt ist die Ausgabe bitgleich zum trockenen Klang.

Rauschen kehrt mit gleicher Leistung zurück. Frühe Reflexionen bleiben auf der Seite der Quelle, der späte Hall ist ausgewogen. Mit Hall klingt ein Stück 1,5 s aus. Wie die Aufnahmen (DEC-0049) schaltet ihn die Anwendung ein, der Kern rechnet ohne Anfrage trocken.

Der Aufbau eines Zugs folgt jetzt den Höhen aus W08. Zahlen zu Panorama und Hall erscheinen beim Zeigen und Ziehen.

### DEC-0053 — Vorschläge und Nachschläge

- **Datum:** 24. Dezember 2026
- **Status:** `ACCEPTED`

Kleine Noten hängen als `GraceGroup` an ihrer Hauptnote und haben keine eigene Zeit. `GraceGroup::slashed` trennt den kurzen vom langen Vorschlag. Eingegeben werden sie über die Zeichenleiste oder als Befehl mit deutschen Tonnamen (`editor/grace.rs`). Jeder Ton liegt in der Oktave, die dem vorigen am nächsten ist. Ohne Tonnamen gilt der obere Nachbarton nach Tonart, derselbe Befehl nimmt ihn wieder weg.

Der Satz steht in `velin-layout/src/grace.rs`: 70 % Größe, eigener Platz vor den Vorzeichen der Hauptnote, Balken ab zwei Noten, waagerechter Bindebogen. Die Wiedergabe folgt W06. Kurze Vorschläge erklingen höchstens 80 ms vor dem Schlag und verkürzen den Vorgänger, lange nehmen die Hälfte oder bei Punktierung zwei Drittel der Hauptnote, Nachschläge das letzte Viertel. Beginnt die Wiedergabe genau bei einer Note, gilt ihr kurzer Vorschlag als ohne Vorgänger.

Kopieren, Verteilen, Transponieren und MusicXML nehmen die Gruppen mit. Beim Export trägt ein Nachschlag `steal-time-previous`. Offen sind Vorlagen, freie Werte, eigene Zeichen an kleinen Noten und das Anklicken einzelner kleiner Noten.

### DEC-0054 — Fortlaufende Ansicht, Trackpad und Einstellungen

Die Ansicht „Fortlaufend“ ist eine Eigenschaft der Ansicht im Kern (`Lens::endless`), kein zweiter Satz: `layout_endless` nutzt dieselben Regeln, setzt aber alle Takte in natürlicher Breite in eine Zeile. Das Dokument ändert sich nicht. Der Export schaltet für die Ausgabe auf Seiten zurück. Die Zeichenfläche bleibt in beiden Achsen auf den sichtbaren Ausschnitt begrenzt.

Fingerbewegungen verschieben das Blatt unmittelbar auf beiden Achsen, weil Qts eigenes Scrollen auf eine Achse einrastet. Einstellungen liegen als eine JSON-Zeile in `Einstellungen.ini`, nur `main.cpp` schaltet sie ein. Tests und Smoke-Test berühren sie nie.

### DEC-0055 — Frei versetzte Teile der Seite

`ViewPositionOverride` benennt Objekte mit eigener Kennung. Titel, Schlüssel, Taktarten und Taktzahlen haben keine. `ScoreView::placements` speichert deshalb den Versatz unter einem Namen aus Art und Kennungen, etwa `clef/<Zeile>/<Takt>` oder `mark/<Zeichen>`, in Hundertsteln eines Linienabstands. Alte Dateien bleiben lesbar, ohne Versatz ändert sich ihr Inhalt nicht. Auszüge führen eigene Lagen. Der Satz weicht versetzten Teilen nicht aus, die Lage gehört der Person am Blatt. Takte, Notenlinien und Klammern bleiben fest, Noten wandern weiterhin in Zeit und Tonhöhe.

Texte entstehen in einem Feld an ihrer Stelle in ihrer Schrift. Der Dialog für Titel und Name entfällt.

### DEC-0056 — Seite, Umbrüche und eigene Ansicht der Auszüge

Die Zeichnung rechnet weiter in Einheiten des Notensystems (ein Linienabstand misst 28/3). Notengröße, Papier und Rand ändern deshalb die Maße des Blatts und nicht die der Zeichen. Umbrüche stehen als `ViewBreak` vor einem Takt. Neu ist die Art `Keep`: Der Takt bleibt beim vorherigen, solange die Zeile höchstens auf 60 % gestaucht wird. „Alle Zeilen festhalten“ schreibt den jetzigen Umbruch als solche Wünsche fest.

Ein Auszug erhält beim ersten eigenen Wunsch eine Ansicht vom Typ `Excerpt` mit Papier und Größe der Partitur. Dort liegen auch seine versetzten Teile, der Vorsatz aus DEC-0055 entfällt. Entfernte Takte und Instrumente nehmen ihre Umbrüche und Ansichten im selben Schritt mit.

### DEC-0057 — Pedal, Oktavlinien und Tempo in Worten

Eine Oktavlinie ist ein Zeichen vom Typ `OctaveLine` mit der Zahl der Oktaven. Die Köpfe speichern weiter, was klingt. Nur Anzeige und Eingabe unter der Linie sind verschoben. So bleibt der Klang beim Setzen und Entfernen gleich (NT15), und MusicXML erhält dieselben Tonhöhen wie bisher. Das Pedal verlängert in der Wiedergabe die losgelassenen Töne bis zur Freigabe oder zum nächsten Anschlag derselben Taste. Das gilt damit für jeden Klangerzeuger, auch für fremde Instrumente ohne eigenes Haltepedal. Neue Linien kürzen vorhandene derselben Art, statt sie abzulehnen.

Tempoworte stehen als Text im Zeichen, etwa `Allegro` oder `Groovig 4=96`. Übliche Wörter haben feste Werte in `velin_playback::tempo`, alle anderen brauchen eine Zahl.

### DEC-0058 — Auftakt, Taktstriche und Suche

Ein Auftakt ist ein eigener erster Takt mit `is_pickup` und kürzerer Dauer. Er behält die letzten Zählgruppen seiner Taktart, zeigt sie und zählt nicht mit. Beim Einfügen und Entfernen ziehen Schlüssel, Tonart und Tempo des Anfangs um, alles andere bleibt bei seinem Takt. Der Einzähler füllt den gedachten Takt bis zum Auftakt auf. MusicXML schreibt `implicit="yes"` und liest einen kürzeren ersten Takt mit dieser Angabe oder der Nummer 0 als Auftakt. Andere kurze erste Takte erhalten weiter Pausen.

Die Form des Taktstrichs steht im Takt links davon. Wiederholungszeichen haben Vorrang. Ohne eigene Form endet das Stück mit einem Schlussstrich.

Die Suche läuft über das Befehlsfeld. Zuletzt geöffnete Stücke liegen in den Fenstereinstellungen und nicht im Dokument.

### DEC-0059 — MIDI-Tastatur

`MidiInput` verbindet sich über CoreMIDI und übergibt nur Anschlag und Loslassen an den Fensterfaden. Tasten innerhalb von 30 ms bilden einen Akkord. Der Kern bestimmt die Schreibweise aus der klingenden Tonart und rechnet für transponierende Instrumente zurück, es klingt also immer, was gespielt wurde. Ein vorhandener Einsatz behält seine Dauer und tauscht die Töne. Ohne Auswahl hört Vélin auf alle Geräte. Die Audioverarbeitung ist nicht beteiligt.

### DEC-0060 — Feines Zeitraster und freie Teilungen

Eine Ganze hat 20160 statt 192 Schritte. Damit sind Teilungen durch 3, 5, 7 und 9 bis zu kurzen Werten ganzzahlig und klingen ohne Rundung im Raster. Andere Teiler wie 11 weist Vélin mit einer Meldung ab, statt sie zu verfälschen. Gespeichert werden weiterhin Brüche, vorhandene Dateien ändern sich nicht. Der Zeitverlauf der Wiedergabe (`clock.rs`) besteht jetzt aus Abschnitten gleichen oder gleichmäßig wachsenden Tempos statt aus einem Eintrag je Schritt. Alle früheren Sollzeiten der Tests blieben unverändert, nur die Positionsangaben der Beispiele sind umgerechnet. Verschachtelte Teilungen (MS-106) zeigt die Ansicht noch nicht.

### DEC-0061 — Schlagwerksets im Instrument

Ein Instrument mit Set trägt seine Schläge selbst (`Instrument.kit`). Jeder Kopf verweist mit `percussion_id` auf seinen Schlag, geschriebener Platz und Klang werden daraus abgeleitet. Deshalb wirken neue Plätze und Klänge sofort auf vorhandene Noten, ohne deren Kennungen zu ändern. Eine Schlagzeugzeile nimmt nur Schläge auf, andere Zeilen nur Töne. Das prüft das Modell beim Speichern und Öffnen. Auf demselben Platz steht je Stimme und Zeitpunkt nur ein Schlag, ein zweiter ersetzt ihn. Bei anderer Dauer dient die erste freie Stimme, nichts wird gekürzt. Schläge klingen frei aus, nur eine gemeinsame Dämpfgruppe beendet sie. Der Klang kommt aus dem ersten Schlagzeug der Klangbank von macOS, ohne Klangbank erklingt der Ersatzton. Set und Pads werden mit der Partitur gespeichert, noch nicht als eigenes Profil.

### DEC-0062 — Effektkette vor dem Regler

Jeder Kanalzug, auch Hall und Summe, trägt bis zu 16 Effekte (`MixerTrack.inserts`). Der Klang läuft von oben nach unten hindurch und danach in Regler, Panorama und Hallanteil. Eigene Effekte sind Equalizer, Kompressor und Echo. Fremde Audio Units bekommen über `velin_editor_effect` (ABI 5) je Block den Klang ihres Zugs und verändern ihn an Ort und Stelle. Der Mischer rechnet seitdem blockweise, höchstens 512 Frames. Reglerwerte und Überbrücken wirken gleitend im laufenden Klang. Hinzufügen, Entfernen und Umordnen setzen die Wiedergabe an derselben Stelle neu an, weil neue Effekte Speicher brauchen und der Audiothread keinen anfordert. Ein unbekannter oder nicht installierter Effekt lässt den Klang unverändert und bleibt in der Datei. Die Verzögerung fremder Effekte wird noch nicht ausgeglichen. Die Zugbreite bleibt 88, das Panel ist mit 290 statt 264 etwas höher, damit Effekte und Hall eigene Zeilen haben.

### DEC-0063 — Phrasenwerkzeuge und Eingabearten

Alle Werkzeuge arbeiten auf der Auswahl einer Stimme und sind je ein Rückgängig-Schritt. Einsätze behalten Kennung, Artikulation, Bögen und Liedtext. Reicht ein Wert über einen Taktstrich, klingt er gebunden weiter. Teilungsgruppen gehen nur als Ganzes mit und bleiben in ihrem Takt. Verdoppeln verdrängt höchstens reine Pausen, nie Noten. Der Krebs dreht auch die Enden der Bögen. Gespiegelt wird am ersten Ton, im Akkord am obersten, mit gleichem Intervall oder leitereigen. Dynamik und Tempo bleiben wie beim Verschieben an ihrer Position. „Nur Tonhöhe“ sucht ab dem Cursor den nächsten Akkord, überspringt Pausen und behandelt gebundene Töne als einen. Die Eingabeart gilt bis zum Beenden der App und wird nicht gespeichert.

### DEC-0064 — Notenbild von Hand

Das Aussehen steht getrennt vom Inhalt in `EventLook` (Hals, Länge, Balken, Schrägstrich, Sichtbarkeit) und `HeadLook` (Form, Vorzeichen, Farbe, Seite). Die Vorgabe schreibt nichts in die Datei, alte Dateien bleiben deshalb unverändert lesbar. Ein Balken über eine Pause oder Zählzeit entsteht nur auf ausdrücklichen Wunsch; der zweite Balken bricht dort ab. Unsichtbare Noten kommen als eigener blasser Teil in den Bildschirmplan, jede Ausgabe lässt sie weg, sie klingen weiter. Schrägstriche behalten ihre Tonhöhen und schweigen. MusicXML überträgt Kopfform, Farbe, Warnvorzeichen, unsichtbare und halslose Noten; Halsrichtungen fremder Dateien gelten nicht als Wunsch, weil sie dort an jeder Note stehen. Von Hand gesetzte Balken stehen noch nicht in MusicXML.

### DEC-0065 — Arpeggio, Glissando, Portamento und Wechseltremolo

Alle vier sind Zeichen zwischen Einsätzen oder Köpfen und verändern keine geschriebene Dauer. Ein Arpeggio ordnet alle beteiligten Töne nach ihrer Höhe und setzt sie in Schritten von höchstens 45 ms, zusammen höchstens die halbe Dauer; sie enden gemeinsam. Ein Glissando füllt die Dauer der ersten Note mit Halbtonschritten. Ein Portamento gleitet im eigenen Klang stufenlos; Audio Units und MIDI-Dateien kennen nur feste Tasten und bekommen dieselben Halbtöne. Ein Wechseltremolo zeigt beide Noten mit der doppelten Dauer und bleibt innerhalb ihrer Zeit. Passt ein Zeichen nach einer Kürzung nicht mehr, ruht es ohne Fehlermeldung. MusicXML überträgt alle vier, ein gemeinsames Arpeggio über mehrere Zeilen kommt dort je Zeile einzeln zurück.

### DEC-0066 — Taktwechsel mit weiterlaufenden Noten, Takte mit Inhalt entfernen, Doppelpunkt

Ein Taktwechsel kennt zwei Arten. Entweder behält jeder Takt seine Noten, oder die Musik läuft über die neuen Taktstriche weiter und Überhänge werden geteilt und gebunden. Das Fenster schlägt die zweite Art vor, sobald die erste nicht passt. Der letzte Takt wird mit Pausen gefüllt, statt einen verkürzten Takt zu erzeugen; endet der Bereich vor dem Schluss, rückt das Folgende entsprechend nach hinten. Die Vorschau führt den Wechsel an einer Kopie aus, weil Befehlsgruppen Hindernisse sonst erst beim Übernehmen melden. Entfernte Takte nehmen ihre Zeichen mit, Tempo und Swing gehen auf den nächsten Takt über. Notenwerte tragen bis zu zwei Punkte; geteilte Werte und Pausen verwenden weiterhin höchstens einen. Beim Verlängern weichen Pausen, ihr Rest bleibt sichtbar.

### DEC-0067 — Zeit einschieben, Zeit entfernen, Zwischenablage tauschen

Einschieben verschiebt die Einsätze einer Stimme bis zum Ende des Stücks. Töne über einem Taktstrich werden geteilt und gebunden. Rücken sie weiter, wird ein nur am Taktstrich geteilter Ton wieder ein Einsatz, sofern das zweite Stück kein eigenes Zeichen trägt. Pausen am Schluss machen Platz, Noten nicht. Eine Teilung, die über einen Taktstrich geriete, verhindert den Schritt mit einem Hinweis. Zeichen an Zeitpunkten gehen mit, wenn sie nur dieser Stimme gehören.

`Zeit entfernen` schneidet alle Zeilen zugleich und schließt nur bis zum nächsten Taktstrich auf, damit spätere Takte ihre Betonung behalten. Lange Töne werden kürzer, Dynamik und Tempo aus der entfernten Zeit gelten ab der Naht. Schlagzeugzeilen nehmen am Entfernen teil, das Einschieben gilt dort noch nicht.

### DEC-0068 — Gabelbild, Nebennoten, offene Bögen und Taktzählung

Eine Gabel speichert Richtung und Bild als kurzen Text, etwa `< niente open=18`. Satz, Klang und MusicXML lesen ihn über `velin_playback::wedge`. Als Wort klingt sie wie als Zeichen. Die verstummende Seite erhält den leisesten Anschlag, eine Dynamik an dieser Stelle entfällt. Beim Verlängern wandert die Zieldynamik mit, außer dort beginnt schon die nächste Gabel. Ein einzelner gehaltener Ton schwillt weiterhin nicht an. MusicXML kennt keine Neigung, sie geht beim Export verloren.

Eine Verzierung speichert den Abstand ihrer Nebennote in Halbtönen statt eines Vorzeichens. So klingt sie in klingender und geschriebener Ansicht gleich, das Vorzeichen folgt der gezeigten Höhe. Laissez vibrer ist ein Zeichen am Einsatz und legt keinen Haltebogen an. Der Ton klingt zwei Sekunden länger, höchstens bis zum nächsten Anschlag derselben Höhe.

Die Zählung steht am Takt (`counted`, `restart`), der Abstand der Taktzahlen und die Vorzeichenregel an der Ansicht. In C-Dur bleiben die Auflösungszeichen auch bei „nur neue“, sonst wäre der Wechsel unsichtbar.

### DEC-0069 — Schweigende Instrumente ausblenden

Ein Instrument weicht je System nur ganz und nur, wenn es dort weder Noten noch Zeichen hat. Das erste System nennt immer die volle Besetzung, mindestens eine Zeile bleibt überall. Auszüge und die fortlaufende Ansicht zeigen alles. Die Wahl gehört zur Ansicht, ein Instrument lässt sich als „immer“ ausnehmen.

Eine ausgeblendete Zeile behält ihre Nummer und nennt die Mittellinie einer Nachbarzeile. Tempo und Probenmarken der obersten Zeile weichen so den Noten der sichtbaren Zeile aus. Die Zahl der Systeme je Seite richtet sich dann allein nach dem Platz.

### DEC-0070 — Werkangaben, Fassungen, Vorlagen und Stimmenpakete

Eigene Felder und der Textdichter ergänzen `Metadata` mit Vorgabewerten, ältere Dateien bleiben lesbar. Untertitel, Textdichter und Rechte sind greifbare Teile der ersten Seite. Neben einem Untertitel erhält der Name eines einzelnen Instruments eine eigene Zeile, dafür rückt das erste System um 26 Einheiten.

Frühere Fassungen kommen aus der vorhandenen Sicherungskette `.bak1` bis `.bak5`. Eine zurückgeholte Fassung gilt als ungespeichert, erst Speichern ersetzt die Datei. Eine Vorlage ist eine gewöhnliche `.velin`-Datei ohne Noten im Ordner `Vorlagen` der Programmdaten. Ein neues Werk übernimmt daraus nie die Kennung.

Ein Stil besteht aus Papier, Notengröße, Rand, Schrift, Linienstärke und Regeln für Zahlen und Vorzeichnung. Er kommt direkt aus einer anderen Partitur, ein eigenes Dateiformat ist nicht nötig. Die Breiten von Inter stammen wie die der Serifenschrift aus der Schriftdatei.

FLAC und AAC schreibt der Encoder von macOS. FLAC erhält dieselben ganzen Zahlen wie WAV, ohne Dither. MP3 und Ogg Vorbis brauchen fremde Bibliotheken und bleiben offen.

### DEC-0071 — Bereiche über mehrere Zeilen

Ein Block hat eine oberste und unterste Zeile, einen Beginn und ein ausgeschlossenes Ende. Beim Einsetzen ersetzt er im Ziel genau das, was der Filter zulässt. Ausgelassene Silben und Zeichen im Ziel hängen danach an den neuen Noten derselben Stelle. Fehlt dort eine Note, wird nichts geändert und der Takt genannt.

Viele gleiche Änderungen laufen über `each`. `DocumentSession::begin`, `finish` und `cancel` machen daraus einen Schritt. Schlägt eine Änderung fehl, bleiben Dokument und Wiederholen-Verlauf wie zuvor. Dynamik eines ganzen Instruments zählt zu dessen oberster Zeile.

### DEC-0072 — Taktwiederholungen

Ein Faulenzer ist ein Zeichen `BarRepeat` am Beginn leerer Takte einer Zeile. Seine Zahl nennt einen, zwei oder vier Takte. Die Takte selbst bleiben leer, eine Änderung am Vorbild gilt deshalb sofort für alle Wiederholungen. Stehen in den Takten eigene Noten, gelten diese und das Zeichen ruht.

Für Wiedergabe, WAV, AAC, FLAC und MIDI schreibt `repeats::resolve` die Vorbilder in eine flüchtige Kopie der Partitur. Artikulationen und Dynamik klingen mit. Steht im Zieltakt eigene Dynamik, bleibt es bei dieser. Ohne Zeichen entsteht keine Kopie.

Das Vorbild muss gleich lang sein. MusicXML verwendet `measure-repeat`. Enthält eine fremde Datei dort ausgeschriebene Noten, bleiben die Noten stehen.

### DEC-0073 — Lange Werte, benannte Ziele, Bindungen in Klammern

Takte fassen bis zu vier Ganze statt zwölf Achtel. Der Satz rechnet Zeiten dafür mit 32 Bit. Brevis und Longa haben die Exponenten 1 und 2.

Ein freies Ziel (`Place`) und sein Sprung (`GoTo`) finden sich über den Namen. Der Sprung gilt einmal je Vortrag, danach geht es an seiner Stelle weiter. Verschwindet das Ziel, bleibt der Sprung offen, die Diagnose nennt ihn und die Wiedergabe beginnt nicht. MusicXML schreibt Text und `sound segno`/`dalsegno` mit dem Namen.

Ein Haltebogen verbindet weiterhin nur benachbarte Töne. Den Anschluss in eine spätere Klammer trägt ein eigenes Zeichen `TieIn` an deren erstem Kopf. Beim Übergang zweier Abschnitte verlängert die Wiedergabe den letzten Ton, sofern beide Seiten zusammenpassen.

### DEC-0074 — Aufträge ohne Fenster

`Batch` nutzt dieselbe Brücke und dieselbe Seitenzeichnung wie das Fenster, nur ohne Einstellungen, Vorlagen und Sicherungen. Die PDFs sind bis auf Zeitangaben und Kennungen gleich. Eine Eingabedatei wird nie überschrieben.

Eine Auftragsliste ist eine JSON-Liste mit `in`, `out`, `parts`, `style`, `key`, `transpose` und `info`. Pfade gelten ab ihrem Ordner. Ein fehlerhafter Auftrag hält die übrigen nicht auf. Der Rückgabewert ist dann 1, bei falschem Aufruf 2.

Der Vergleich nennt Werkangaben, Besetzung, Takte, Töne und Zeichen mit Takt und Zeile. Kennungen und Datumsangaben zählen nicht.

### DEC-0075 — Ansichten, Auszüge und Takte mit eigener Länge

Ein Auszug kann mehrere Instrumente oder eine einzelne Stimme zeigen. Der Kern übersetzt Zeilen und Stimmen. Eine Auswahl, die über verdeckte Zeilen oder Stimmen ginge, lehnt er ab, damit nichts Unsichtbares geändert wird. Jede Zusammenstellung hat ihre eigene gespeicherte Ansicht.

Takte dürfen kürzer oder länger als ihre Taktart sein. Ein kürzerer Takt behält deren erste Zählzeiten, nach einem kurzen Takt, den er ergänzt, die letzten. Diese Regel steht einmal in `TickGrid::beats_of` und gilt für Balken, Metronom und Swing. Der zweite Teil eines geteilten Takts zählt nicht mit. MusicXML übernimmt solche Takte in beide Richtungen.

Die fließende Ansicht nutzt denselben Umbruch mit der Breite des Fensters und ohne Seiten. Ausgaben entstehen immer mit den Seiten.

### DEC-0076 — Bildschirmklavier und Voreinstellungen

Das Bildschirmklavier speist seine Tasten in denselben Weg wie ein MIDI-Klavier. Schreibweise, Eingabearten und Transposition gelten dadurch unverändert. Bei Schlagzeugzeilen stehen an seiner Stelle die Pads.

Die Farben auf dem Blatt richten sich nach dem Papier, nicht nach der Oberfläche. So bleibt weißes Papier im dunklen Fenster lesbar. Der Export kennt nur Druckfarben.

Die Notennamen gelten je Bedienfaden im Kern, damit Vorschauen, Meldungen und Vergleiche dieselbe Sprache sprechen. Partituren enthalten keine Namen und ändern sich nicht. Zurücksetzen betrifft nur die Voreinstellungen. Werke, Vorlagen und Sicherungen liegen in eigenen Ordnern.

### DEC-0077 — Balken über Takte und Zeilen

Ein Balken darf einen Taktstrich überspannen. Beide Takte berechnen dieselbe Gruppe aus denselben Noten. Der erste zeichnet den Balken, jeder seine eigenen Köpfe und Hälse. Der Zwischenspeicher eines Takts kennt die Nachbarn nur, wenn wirklich ein Balken hinüberreichen könnte. Alle anderen Eingaben kosten daher nicht mehr als zuvor.

Noten auf der Nachbarzeile behalten Zeile, Stimme und Klang. Nur ihre Darstellung wechselt. Weil der Balken vom Abstand der Zeilen abhängt und dieser erst nach dem Verteilen feststeht, rechnet die Ansicht bei einer Abweichung ein zweites Mal. Der gefundene Abstand bleibt bis zur nächsten Änderung gemerkt.

Neigung und Fächer gelten für den ganzen Balken, gleich welche seiner Noten gewählt ist. MusicXML nennt jeden Balken ausdrücklich. Beim Lesen merkt sich Vélin nur, was von der Automatik abweicht.

### DEC-0078 — Texte, Linien und Zeichen an Noten

Ausgezeichnete Texte bleiben eine einzige Zeichenkette mit wenigen Marken. Nicht geschlossene Marken bleiben sichtbare Buchstaben. So gehen Kopieren, Suchen, Rückgängig und alte Dateien ohne Sonderweg. Musikzeichen stehen mit Namen im Text, nicht als Code der Schrift.

Symbole, Klammern, Handsatz, Zupfhand und Saitennummer hängen am Einsatz oder Kopf und wandern mit ihm. Stufen und Ziffern hängen an der Zeit, weil sie auch ohne Note stehen dürfen. Beim Verschieben eines Bereichs nimmt Vélin die Ziffern des Generalbasses mit.

Nashville-Zahlen werden erst beim Klingen in Akkorde übersetzt. Ein Tonartwechsel lässt sie deshalb unverändert.

MusicXML kennt keinen Text für die Fortsetzung einer Linie, keinen Kreis als Ende und keine Linie ohne Strich. Auch die Wahl zwischen Text und Diagramm bei Harfenpedalen geht dort verloren. Im eigenen Format bleibt alles erhalten.

### DEC-0079 — Satzspiegel, Abstände und Druckauswahl

Alle Lagen eines Takts gelten für eine ungerade Seite. Im beidseitigen Satz verschiebt erst das Zeichnen gerade Seiten um den Unterschied der Ränder. Treffer, Wiedergabelinie und Eingabefelder nutzen dieselbe Verschiebung. Der Umbruch hängt damit nicht davon ab, auf welcher Seite ein System steht.

Eigener Raum vor Noten, in Takten und über Systemen steht wie andere Versätze in der Ansicht, benannt nach Einsatz oder Takt. Jeder Auszug hat deshalb eigene Abstände, und Zurücksetzen entfernt den Eintrag spurlos. Der Raum über einem System kommt zum nötigen Abstand hinzu und gilt nach jedem Umbruch für die Zeile, in der sein Takt steht.

Eine gefüllte Seite verteilt nur, was nach dem engsten lesbaren Satz übrig bleibt. Die Obergrenze zählt je Lücke.

Gedruckt wird immer über dasselbe PDF wie beim Export. Das Druckfenster stellt das System.

### DEC-0080 — Rahmen, Bilder und Sätze

Ein Rahmen gehört zum Stück und nicht zu einer Ansicht. Er hängt an der Kennung des Takts, vor dem er steht, oder ohne Takt am Ende. Verschwindet sein Takt, geht er auf den nächsten über. So kann keine Änderung an den Noten einen Text löschen oder überschreiben.

Senkrechte Rahmen beginnen immer eine Zeile. Der Umbruch rechnet ihre Höhe zum Abstand der Systeme, gezählt ab dem äußersten Zeichen. Raum nach dem Ende zählt zum letzten System, das mit ihm auf die nächste Seite geht. Eine waagerechte Lücke verkleinert die Breite der Takte, in ihr setzen die Notenlinien aus.

Bilder liegen als eigene Dateien im Ordner `media` des Pakets, ihre Maße liest der Kern am Inhalt. Gespeichert wird nur die Breite, die Höhe folgt aus der Datei. Dieselbe Datei liegt nur einmal im Stück. Zur Seite geht ihr Inhalt einmal je Sitzung. SVG bleibt in PDF und SVG eine Vektorgrafik.

Sätze nutzen die vorhandenen Abschnitte des Modells in einem gemeinsamen Taktverlauf. Der Anfang eines Satzes löst keine alte Vorzeichnung auf und nennt die Taktart neu. Die Pause geht als Unterbrechung vor dem ersten Schlag in Wiedergabe und Audioexport ein.

### DEC-0081 — Mehrere Werke, Seitenübersicht und Zeitachse

Jedes offene Werk hat ein eigenes Fenster mit eigenem Dokumentkern, eigener Oberfläche und eigenem Verlauf (`Works`). Gemeinsam sind nur Einstellungen, Vorlagen und der Sicherungsordner, dessen Dateien je Sitzung gesperrt sind. Dieselbe Datei steht nie in zwei Fenstern, sonst überschriebe eine Fassung die andere. Gespielte MIDI-Tasten gelten bei mehreren Fenstern nur für das aktive. Nur das erste Fenster bietet Wiederherstellungen an.

Die Seitenübersicht zeichnet ihre Bilder mit derselben Seite wie das Blatt (`ScorePage::preview`), nur für sichtbare Einträge und erst 300 ms nach der letzten Änderung. Die Zeitachse rechnet ihre Angaben nur, solange sie offen ist. Ihre Reihenfolge, Breite und Einklappung gehören zum Programm und nicht zum Werk, ausgeblendete Instrumente gelten bis zum Schließen.

Die Leertaste beginnt nach einer Pause weiterhin an der letzten Startstelle, `⌥ Leertaste` spielt an der angehaltenen Stelle weiter. MIDI-Dateien tragen das Haltepedal als Controller 64, die Noten enden dort mit der Taste statt mit dem Pedal. Beim Pedalwechsel hebt es sich vor dem Anschlag und senkt sich danach.

Für Tests spielt die Brücke ohne Gerät genau so viele Samples, wie verlangt werden (`hearSilently`, `advance`).

## DEC-0082 · Ausschnitte, Importumfang, Bereinigen und Zusatzzeilen

Ein Ausschnitt ist ein Rechteck in Seiteneinheiten ab der Papierecke. Er wird mit derselben Seite gezeichnet wie Blatt und PDF, in wahrer Größe und ohne Rand. Gesicherte PNG-Bilder sind durchsichtig, kopierte haben weißen Grund, weil viele Programme Durchsichtiges auf Schwarz zeigen. „Anlegen“ verkleinert den Rahmen bis an das Gedruckte.

Beim Import aus MusicXML kommen in der Voreinstellung Umbrüche mit. Halsrichtungen und verschobene Texte gelten nur auf Wunsch, weil andere Programme sie an jede Note schreiben und sie danach als feste Wünsche stünden. Der Export schreibt die Umbrüche der Partitur, nicht die einer Stimme.

Das Bereinigen kennt vier Klassen: Hälse, Lagen, Abstände, Umbrüche. Jede geht als ein Schritt zurück und lässt die anderen und die Musik unberührt.

Ein Instrument hat höchstens vier Zeilen. Eine neue Zeile übernimmt Schlüssel und Tonarten der untersten. Entfernen nimmt die unterste Zeile mit allem, was an ihren Noten hängt. Beim Ändern des Umfangs bleibt die bequeme Lage des Katalogs, soweit sie hineinpasst.

## DEC-0083 · Tonarten je Zeile, gekoppelte Lagen und gemeinsame Stile

Jede Zeile trägt ihre eigene Tonartspur, die Ansicht verlangt keine gleichen Spuren mehr. Eine Tonart gilt in der Voreinstellung für alle Zeilen. Steht an der Marke schon eine eigene, betrifft die nächste Änderung wieder nur dieses Instrument. Eingabe, Vorzeichen, Umkehrung, Verzierungen und Harfenpedale richten sich nach der Tonart ihrer Zeile. Eine freie Vorzeichnung ist eine geordnete Folge von Stufen mit Vorzeichen. Beim Transponieren wandern alle sieben Stufen mit, die Zeichen folgen danach dem Quintenzirkel. Offene Tonarten zeigen auch in transponierenden Stimmen kein Zeichen. MIDI-Dateien tragen nur die Tonart der ersten Zeile.

Tempo, Systemtexte und Probenmarken bleiben ein Zeichen und werden über gewählten Instrumenten ein zweites Mal gezeichnet. Wo ein Instrument ausgeblendet ist, entfällt die Wiederholung.

Zeichen folgen im Auszug der Lage in der Partitur, bis sie dort eine eigene haben. Das gilt nur für Zeichen, denn Takte und Umbrüche liegen im Auszug anders. In älteren Dateien erscheinen in der Partitur verschobene Zeichen damit auch im Auszug versetzt, sofern er keine eigene Lage hat.

Ein gemeinsamer Stil liegt als `Style` im Dokument, Auszüge verweisen mit `style_base` darauf. Papierformat, sichtbare Instrumente und Umbrüche bleiben bei der Ansicht.

## DEC-0084 · Druckbild der Taktart, Notenkopfsysteme und Bögen über Zeilen

Eine Taktart trägt neben Länge und Zählgruppen einen eigenen gedruckten Text (`TimeSignature::shown_as`). Leer steht für einen freien Takt: er hat eine feste Länge, zeigt aber keine Taktart. Erlaubt sind Zahlen, Pluszeichen und ein Schrägstrich, damit die Zeichen der Notenschrift immer reichen. Zeitlich ändert das Druckbild nichts.

Große Taktarten und Notenkopfsysteme sind Eigenschaften der Ansicht. Formnoten folgen den sieben Formen nach Aikin und der gezeigten Vorzeichnung, bei Moll also der parallelen Durtonart. Buchstaben folgen den deutschen Namen, das erniedrigte H heißt B. Schlagzeug behält seine eigenen Köpfe. Ausgeblendete Taktarten gelten je Instrument und in allen Ansichten.

Bögen dürfen in eine andere Zeile oder Stimme desselben Instruments reichen. `velin-command` verwarf sie bisher bei jeder Notenänderung, weil beide Enden in derselben Stimme liegen mussten. Jetzt zählt nur noch, dass der Anfang vor dem Ende liegt. MusicXML liest und schreibt solche Bögen. Sie weichen Noten aus, Pausen nicht.

Offen bleibt die lokale Taktart (MS-094), bei der eine Zeile 18/16 gegen 3/4 der übrigen zählt.

## DEC-0085 · Ein Verzeichnis aller Befehle für Paletten, Suche, Tasten und Hilfe

`Acts.js` führt jeden Befehl einmal mit Namen, Gruppe, Zeichen und Standardtaste. Paletten, Befehlssuche, Tastendialog und Werkzeugauswahl lesen dieselbe Liste, damit ein ausgeblendetes Werkzeug immer auffindbar bleibt. Ein Palettenzeichen ist entweder ein Befehl oder ein Text für das Befehlsfeld. Dadurch brauchen eigene Zeichen kein zusätzliches Format.

Eigene Paletten, Tasten, Arbeitsbereiche und ausgeblendete Werkzeuge gehören zur App und nicht zur Partitur. „Einstellungen zurücksetzen“ lässt eigene Paletten und Arbeitsbereiche stehen, weil sie Arbeit enthalten. Buchstaben zum Schreiben, Pfeile und Löschen bleiben fest.

Die Größe einzelner Zeichen liegt neben ihrer Verschiebung in `Placement::size`. Sie wirkt um den Ankerpunkt und ändert die Vermeidung von Überschneidungen nicht.

Eine Fermate ließ sich bisher nur auf geschriebene Noten und Pausen setzen. Ein leerer Takt zeigt aber eine Ganztaktpause. Dort gilt sie jetzt dem ganzen Takt, steht über seiner Mitte, hält in der Wiedergabe den Takt und übersteht MusicXML. Mitten in einer Note wird sie weiter abgelehnt, der Test dafür prüft nun genau diese Stelle.

## DEC-0086 · Instrumentenwechsel, Spielweisen und Stimmung

Ein Instrumentenwechsel liegt in `Instrument::change_lane` und beginnt immer an einem Taktanfang. Transposition, Umfang und Klang fragen deshalb je Takt nach (`Score::change_at`, `Score::transposition_at`). Beim Wechsel wird die geschriebene Tonhöhe umgerechnet, die klingende bleibt. Wer einen Takt löscht, an dem ein Wechsel beginnt, verschiebt ihn in den nächsten. Zwei Takte lassen sich nicht verbinden, wenn im zweiten ein Wechsel beginnt.

Spielweisen sind gewöhnliche Texte. Die Wiedergabe erkennt sie am Wortlaut und führt ihren Stand vom Anfang des Stücks mit, deshalb stimmt auch ein Einstieg in der Mitte. Pizzicato nutzt das Programm 45, die gestopfte Trompete 59, sonst senkt ein Dämpfer Pegel und Höhen. Druck und Wirkung sind zwei getrennte Angaben (`Mark::visible`, `Mark::playback`).

Die Stimmung gehört zum Stück und liegt im Mischer des Dokuments. Das eingestrichene A trifft bei jeder Temperatur genau den Kammerton, die übrigen Töne weichen davon ab. Schlagzeug bleibt unberührt.

MusicXML schreibt Wechsel als zusätzliche Instrumente der Stimme mit eigener Transposition, MIDI als Programmwechsel. Verborgene Spielweisen stehen im MusicXML als nicht gedruckte Angabe. MusicXML kennt keine Stimmung, sie steht nur in der Vélin-Datei.

Die Druckprobe zeigt jetzt keine Bildschirmhilfen mehr. Vorher erschienen dort auch die Umrisse von Rahmen und verborgene Taktteile.

Einschränkungen: Spielweisen und Stimmung erreichen fremde Audio Units nicht. Eine geänderte Stimmung gilt ab dem nächsten Start der Wiedergabe. Schlagzeug wechselt sein Instrument nur über die Besetzung.

## DEC-0087 · Notenlinien, gekoppelte Zeilen und Tabulatur

Linienzahl und Abstand gehören zum `StaffType`. Eine Spur `Staff::type_track` nennt die Takte, an denen sich der Typ ändert. Das Raster der Einsätze hängt nicht davon ab, darum bleiben alle Zeilen synchron. Die Geometrie nennt eigene Linien nur, wenn eine Zeile von fünf üblichen Linien abweicht. Gewöhnliche Partituren werden dadurch nicht größer.

Eine gekoppelte Zeile hat keine eigenen Noten. Sie zeigt die Takte ihrer Quelle, und jede Änderung an ihr landet dort. Ein doppelter Klang ist damit ausgeschlossen. Schlüssel und Linien darf sie selbst bestimmen.

Eine Tabulatur ist eine gekoppelte Zeile mit einer Linie je Saite. Gespeichert wird nur, welche Saite gewünscht ist. Der Bund wird immer aus der klingenden Höhe berechnet und kann ihr deshalb nie widersprechen. Ohne Wunsch wählt eine kleine Suche tiefe Bünde mit geringer Spannweite. Ein Ton, der auf keiner Saite liegt, erscheint als Fragezeichen.

Ein Kapodaster verschiebt die Schreibweise und nicht den Klang. Die geschriebene Ansicht zeigt gegriffene Töne, die klingende den Klang. Die Bundzahlen zählen ab dem Kapodaster oder auf Wunsch weiter ab dem Sattel.

MusicXML schreibt Linienzahl, Saite und Bund. Gekoppelte Zeilen lässt es weg, weil andere Programme ihre Noten sonst doppelt spielen. Beim Lesen wird eine Tabulatur als letzte Zeile einer Stimme erkannt und neu aus den Noten gebildet.

Einschränkungen: Bögen, Artikulationen und Vorschläge stehen nur in der Notenzeile. Ein Griffbrett haben Gitarren, E-Bass und Ukulele. Der Abstand der Linien und die Stimmung der Saiten stehen nicht im MusicXML. Kapodaster und Stimmung gelten für das ganze Stück.

## DEC-0088 · Spieltechniken der Gitarre

- Hammer-on und Pull-off sind ein gemeinsames Zeichen zwischen zwei Köpfen. H oder P ergibt sich beim Zeichnen aus der klingenden Richtung und bleibt daher nach jeder Änderung richtig. Beide Töne müssen auf derselben Saite liegen.
- Bendings, Flageoletts und Hebelbewegungen sind eigene Zeichenarten an Kopf oder Einsatz. Sie erscheinen in der Notenzeile und in jeder gekoppelten Zeile aus einer Quelle (`editor/guitar.rs`).
- Der Verlauf eines Bendings steht als Form und Cent im Zeichen. `velin-playback::bend` berechnet daraus die Kurve, die der Klang alle 32 Frames auswertet. Die MIDI-Datei trägt sie als Tonhöhenbeugung mit einem Umfang von zwölf Halbtönen.
- Natürliche Flageoletts gibt es nur an den Bünden 3, 4, 5, 7, 9, 12, 16, 19 und 24. Sie klingen als Teilton der leeren Saite, künstliche eine Oktave über dem Griff.
- Das Griffbrett liegt in `velin-tuning`, damit Klang und Notenbild dieselben Bünde verwenden.
- Glissando, Portamento und Slide verbinden über einen Bereich jetzt jede Note mit der nächsten statt nur die erste mit der letzten.
- Fremde AU-Instrumente erhalten die Kurve noch nicht.

## DEC-0089 · Griffbilder und Übersicht

- Ein Griffbild ist ein Zeichen an einer Stelle des Instruments. Sein Text nennt die Bünde von der tiefsten zur höchsten Saite, dahinter Startbund, Barré und Finger. Daraus entsteht dasselbe Bild nach jedem Öffnen.
- Vorschläge berechnet `velin-notation::grips` aus den Tönen des Akkordsymbols oder aus einem geschriebenen Akkord. Es gibt keine feste Grifftabelle, daher gelten sie auch für eigene Stimmungen, Kapodaster, Bass und Ukulele. Instrumente ohne Griffbrett verwenden die Gitarre.
- Die Übersicht ist ein eigener Rahmen. Ihr Inhalt entsteht aus den Griffbildern und wird nicht gespeichert. Sie zeigt Symbol und Griff zusammen nur einmal.
- Beim Transponieren nach festem Intervall wandern Akkordsymbole und Griffbilder der gewählten Stellen mit, abschaltbar im Dialog. Ein üblicher Griff wird zum üblichen Griff des neuen Akkords, ein eigener verschiebt sich auf dem Griffbrett. Damit nichts doppelt wandert, folgen sie nur der ersten Stimme der obersten Zeile. Tonstufen lassen Symbole unverändert.

## DEC-0090 · Lokale Taktarten und innere Teilungen

- Eine Zeile darf in einem leeren, regulären Takt eine eigene Taktart tragen. Der Takt dauert für alle gleich lang, ihre Werte werden im Verhältnis beider Taktarten gestreckt. Metronom, Swing und Betonung folgen der gemeinsamen Taktart.
- Dieselbe Taktart wie die gemeinsame hebt die eigene auf. Gemeinsame Taktwechsel, Teilen und Verbinden bleiben gesperrt, solange eine eigene besteht.
- Eine Teilung darf genau eine weitere Ebene enthalten. Bedient wird immer die innerste, ihre Zahl steht näher an den Noten.

## DEC-0091 · Auswahl, Ziehen und Bildlauf

- Ein Wert, der über den Taktstrich reicht, wird beim Schreiben, Verlängern und Verschieben in der Zeit geteilt und gebunden. Freie Pausen weichen, fremde Noten bleiben unangetastet.
- Farbe gibt es nur auf dem Blatt und nur für Gewähltes. Der Notensatz nennt zu jedem Kopf, Hals, Fähnchen, Punkt und Vorzeichen den Besitzer, darüber liegt eine eigene kleine Fläche in Hellblau und eine mit weichem Schein. Der Notentext wird dafür nicht neu gezeichnet. Der Schein ändert nur seine Deckkraft, ruht ohne Animationen und bei inaktivem Fenster und erscheint in keinem Export.
- Im Akkord zählt der Ton unter dem Zeiger. Nach oben und unten zieht die Note um Stufen der Tonart. In eine andere Zeile wechselt sie erst zwischen deren Linien. Seitwärts wandert immer der ganze Akkord.
- Beim Zoomen vergrößert die Grafikkarte das fertige Bild, scharf gezeichnet wird 120 ms nach der letzten Änderung. Kommt mitten in der Bewegung neue Fläche ins Bild, entsteht sie zuerst in halber Auflösung.
- Beim Springen beginnt das Bild am rechten Rand neu links, auf Seiten rückt das nächste System nach oben. Wer selbst blättert, behält seinen Ausschnitt anderthalb Sekunden lang.

## DEC-0092 · Abnahmefälle für Notation und Wiedergabe

- Die Fälle NT01 bis NT15 (ohne NT03, NT13 und NT15) und W10.01, .02, .03 und .13 stehen gesammelt in `editor/matrix/acceptance.rs`. Die übrigen haben eigene Tests an ihrer Stelle, NT13 und W10.12 sind offen.
- Zwei Köpfe eines Akkords dürfen auf derselben Höhe stehen, wenn sie auf zwei Saiten liegen. Alle anderen Doppelungen bleiben gesperrt.
- Klingende Akkordsymbole zählen zur Länge des Stücks. Ohne Nachfolger füllt der letzte Akkord seinen Takt, auch wenn sonst keine Note steht.

## DEC-0093 · Zeichen am Rand von Wiederholungen

- Ein Bogen aus dem Stammteil in eine spätere Klammer bleibt ein Zeichen mit einer Kennung. Gezeichnet wird er in zwei Teilen. Führt schon ein Bogen von derselben Note in die erste Klammer, entfällt der doppelte erste Teil. Die Klammer dazwischen klingt ohne diesen Bogen.
- Eine Verlängerungslinie oder ein Trennstrich aus dem Stammteil setzt sich in jeder Klammer fort, bis dort eine Silbe oder Pause steht. Hinter einer zurückführenden Klammer geht kein Wort weiter.
- Ändern sich Schlüssel, Tonart oder Taktart an einem Sprungziel, kündigen sie sich vor dem schließenden Taktstrich an. Am Zeilenende gilt dasselbe für Tonart und Taktart der nächsten Zeile. Warnzeichen zeigen Auflösungszeichen nur, wenn die neue Vorzeichnung leer ist. Sie sind Teil des Satzbilds und nicht der Partitur.

## DEC-0094 · Echtzeitaufnahme und direkte Bearbeitung

- Das Fenster sammelt gespielte Töne mit ihrer Stelle in der Partitur, der Kern rastert sie. Jede Fassung ersetzt die vorige, am Ende steht ein Schritt. Die gespielten Zeiten leben im Fenster, bis etwas anderes geändert wird, und stehen nicht in der Datei.
- Die Zeit einer MIDI-Taste ist ihr Zeitstempel vom Gerät, verrechnet mit dem gerade hörbaren Klang. Ein wartendes Fenster verschiebt sie nicht.
- Mitgespielte Töne laufen über eine wartefreie Schlange vom Fenster in den laufenden Spieler. Die entstehende Stimme schweigt in der Begleitung, Schlagwerk schichtet sich.
- Gewählte Noten färben nur ihren Kopf, nicht Hals, Fähnchen, Vorzeichen oder Punkte. Das ändert die Darstellung aus DEC-0090.
- Beim Ziehen nach oben oder unten wird die Partitur bei jeder Stufe wirklich gesetzt. `live` nimmt die vorige Fassung ohne Spur im Verlauf zurück.
- Der Zeiger rastet beim Schreiben auf jedem Schlag ein, kurze Werte in ihrem eigenen Raster. Eine Pause ersetzt genau ihren Zeitraum, eine Teilung nur als Ganzes. Neue Töne auf einer freien Stelle überschreiben spätere Noten weiterhin nicht.

## DEC-0095 · Gleiche Töne in einem Akkord

- Genau gleiche Töne dürfen in einem Akkord bis zu viermal stehen. Jeder ist ein eigener Kopf, klingt, wandert und verschwindet für sich. Vorzeichen und Punkte stehen nur einmal da.
- Gleiche Höhe mit verschiedenem Vorzeichen, zwei Töne auf derselben Saite und doppelte Schläge bleiben ausgeschlossen. Das ersetzt die frühere Regel, nach der sich zwei Köpfe nie treffen.
- Ein gewöhnlicher Klick auf einen vorhandenen Ton verdoppelt ihn nicht, sondern wählt ihn, damit ein Doppelklick nichts anrichtet.
- Versetzte Köpfe nehmen die nächste freie Spalte. Ganze Noten stehen dabei in voller Kopfbreite nebeneinander.
- Der Platzbedarf unveränderter Takte wird zwischen zwei Bildern gemerkt (`Demands` in `velin-layout`), die Modellprüfung nutzt kürzere Tabellen (`quick.rs`). Beides ändert kein Ergebnis.

## DEC-0096 · Mensuralnotation und Mensurstriche

- Mensurzeichen sind ein eigenes Druckbild der Taktart und ändern weder Zählung noch Klang.
- Mensurstriche stehen zwischen aufeinanderfolgenden Singstimmen. Gibt es keine Gruppe von Singstimmen, gelten sie für alle Zeilen. Anfangs-, Wiederholungs- und Schlussstriche gehen durch.
- Ein gehaltener Ton erscheint dort als ein einziger Wert, wenn einer ohne oder mit einem Punkt genau passt und die Kette im selben System bleibt. Gespeichert und gespielt wird unverändert jeder Teil. Am Systemwechsel bleiben Haltebögen.
- Noch nicht enthalten: Ligaturen, Kolorierung und freie Mensuren je Stimme außerhalb der eigenen Taktart. MusicXML kennt die Köpfe nicht und bekommt gewöhnliche.

## DEC-0097 · Dynamikrädchen und Gabeln ohne Zwang

- Eine Gabel aus Palette oder Befehlsfenster setzt keine Dynamik mehr. Freie Enden schlagen eine Stufe vor, die nicht im Stück steht, nicht gedruckt wird und nicht klingt. Der Beginn übernimmt die geltende Stufe, das Ende liegt zwei Stufen weiter.
- Vorschläge erscheinen beim Wählen, nach dem Setzen und nach dem Ziehen einer Gabel. Sie verschwinden, wenn sich der Zeiger vom Ende entfernt.
- Das Rädchen fängt das Scrollen nur über sich selbst und nahe der Dynamik ab, sonst schiebt es weiter das Blatt. Der Nachlauf der Finger dreht nicht weiter. Ein ganzer Dreh ist ein Schritt für Rückgängig.
- Seitliches Ziehen einer Dynamik am Rand einer Gabel ändert ihren Einsatz, senkrechtes nur ihre Lage. Freie Dynamiken bewegen sich wie bisher frei.
- `live` kennt den Beginn eines neuen Griffs. Vorher nahm ein zweiter Zug an einer Note den ersten zurück.

## DEC-0098 · Tempoverläufe mit Länge und einstellbare Wiedergabe

- `rit.`, `rall.`, `accel.` und verwandte Worte sind ein eigenes Zeichen `TempoLine` mit Beginn und Ende. Ältere Angaben wie „rit 90“ bleiben unverändert gespeichert, klingen gleich und zeigen die Linie bis zum Taktstrich. Erst eine Änderung wandelt sie um.
- Das Tempo am Ende kommt aus dem Zieltempo, dem gewählten Prozentwert, einem folgenden Tempo in derselben Richtung oder dem Wort: langsamer 75 %, schneller 133 %, mit „poco“ schwächer, mit „molto“ stärker.
- Prozent meint das Tempo am Ende im Verhältnis zum Beginn. 100 % ändert nichts.
- „a tempo“ ist am freien Ende nur ein Vorschlag. Festgesetzt wandert es mit dem Ende mit. Nach mehreren Verläufen führt es vor den ersten zurück, vorher nur vor den letzten.
- Zwei Verläufe dürfen sich nicht überlappen. Der Verlauf ist gleichmäßig, eigene Kurven gibt es nicht.
- MusicXML überträgt Worte, Linie und Zieltempo. Aus einem Prozentwert wird dabei das errechnete Tempo.

## DEC-0099 · SoundFonts als Klang eines Kanalzugs

- Ein eigener Leser versteht SF2 und SF3. Beim Öffnen entstehen nur die Verzeichnisse, Aufnahmen kommen erst mit dem gewählten Klang in den Speicher, immer vor dem Start und nie im Audiofaden. Das Entpacken von SF3 übernimmt `lewton` auf allen Kernen.
- Gemessen im Release-Bau auf macOS arm64 mit `MS Basic.sf3` (Klavier und Violine, 51 Millionen Abtastwerte): 0,2 s beim ersten Laden, danach bleibt der Klang gelesen. Eine Messung.
- Umgesetzt sind Bereiche nach Taste und Anschlag, bis zu acht Schichten je Note, Schleifen, Hüllkurve, Tiefpass, Vibrato, Lage im Raum und Stimmung. Modulatoren, die Hüllkurve des Filters und Chorus oder Hall der Datei wirken nicht.
- Der Zug merkt sich Satz, Programm und Datei als `sf:Satz:Programm:Pfad`, den eigenen Ordner als Tilde. Fehlt die Datei am alten Platz, gilt eine gleichnamige neben der Partitur.
- „pizz.“ und gestopftes Blech holen den passenden Klang derselben Datei, zuerst nach Programmnummer, dann nach Namen. Gibt es keinen, bleibt der gewählte.
- Fehlt die Datei ganz, spielt der Klang von Vélin mit denselben Noten, Lautstärken und Spieltechniken. Ein Export bricht in diesem Fall mit dem Hinweis ab, damit keine Datei mit falschem Klang entsteht.
- Statt 96 klingen jetzt bis zu 256 Stimmen zugleich, weil Schichten mehrere brauchen.

## DEC-0100 · Austausch mit MuseScore und große Besetzungen

- `velin-format/src/muse.rs` liest und schreibt Archiv, einzelne Datei und entpackten Ordner. `editor/muse.rs` macht daraus MusicXML im Speicher und nimmt den vorhandenen Import, `editor/muse/write.rs` geht denselben Weg zurück. So gelten alle Regeln und Berichte des MusicXML-Wegs auch hier.
- Gelesen werden Fassungen ab 3. Ältere nennt eine Meldung. Bei 3.x beginnt der Bericht mit dem, was Vélin neu setzt. Die Quelldatei wird nie beschrieben, das Stück hat nach dem Öffnen noch keinen Speicherort.
- `scripts/check-musescore.sh` schickt Dateien durch ein installiertes MuseScore und vergleicht. Mit 4.7.8 kamen beide Bezugstücke, 247 Takte mit Zufallsrhythmen und eine Orchesterpartitur mit 22.464 Noten ohne Unterschied zurück. Bei Trommellinien ändert sich nur die Reihenfolge der Schläge, weil MuseScore sie nach Tasten sortiert.
- Gegenprobe ohne den eigenen Schreiber: MuseScores MusicXML derselben Dateien ergibt dieselben Töne, Dauern, Stimmen und Haltebögen. Abweichend bleiben Taktwiederholungen, die Vélin als Zeichen behält, und der Platz von Schlägen, die im Set der Datei fehlen.
- Balken folgen beim Lesen MuseScores eigener Gruppierung, gemessen an Zufallsrhythmen in 28 Taktarten (`muse/group.rs`). Beim Schreiben entsteht nur dort eine Angabe, wo Vélin anders gruppiert.
- Trommellinien zählen Tasten nicht nach General MIDI. Vélin ordnet sie nach ihrem Namen zu und nennt jeden Schlag, der nur ähnlich oder gar nicht klingt. Klingen zwei Schläge eines Sets gleich, bekommt der zweite in der MuseScore-Datei eine freie Taste.
- Behoben: Auf Zeilen mit weniger als fünf Linien saßen Schläge aus MusicXML zu hoch oder zu tief. Das Format zählt von der untersten Linie, Vélin von der Mitte.
- Eine Partitur hat jetzt bis zu 64 statt 16 Zeilen. Ab 17 Zeilen sinkt die übliche Notengröße im selben Verhältnis bis auf 50 %. Eine eigene Angabe geht vor.
- Nicht übernommen und im Bericht genannt werden Griffbilder, eigene Auszüge, Texte und Bilder in Rahmen, kleine Noten und eigene Lagen einzelner Noten.

## DEC-0101 · Klang beim Anklicken, ein Kopf unter gleichen, 1000 Takte, Name und Symbol

- Ein Druck auf eine Note spielt sie sofort. In der laufenden Wiedergabe bleibt der Klick ein Sprung dorthin, in der Pause endet diese zuerst. Während einer Aufnahme bleibt es still.
- Die Auswahl merkt sich im Akkord neben der Höhe den Platz des Kopfs (`headAt`). Die Befehle `nudge` und `erase` nehmen ihn als `head` an. Passt er nicht zur Höhe, gilt wie bisher der nächste Kopf. Vorher leuchteten auf gleicher Stufe beide, und beim Weiterschieben entschied der Zufall, welcher ging.
- Ein Stück hat bis zu 1000 statt 256 Takte. Eine Eingabe bis zum fertigen Bild braucht dort im Klavierstück im Median 19 ms, im voll besetzten Quartett 41 ms (`PERFORMANCE.md`).
- Zum Weitergeben entsteht `build/dist/Vélin.app` samt ZIP mit eingebautem Qt (`scripts/package-macos.sh`). Die App im Bauordner lädt Qt aus `.tools` und startet auf anderen Macs nicht. In der eigenständigen App heißt die Programmdatei `velin`, weil `codesign` eine mit „é“ falsch versiegelt.
- Die Anwendung heißt `Vélin.app`. Kennung und Ordner der Einstellungen bleiben, damit nichts verloren geht. Das Symbol entsteht mit `scripts/build-icon.sh` aus `resources/icon/velin.svg`.

## DEC-0102 · Ruhiges Bild, Griffe an allen Linien, Zeichen kopieren, Video

- Die Wiedergabe bewegt das Bild senkrecht nur noch, wenn das gespielte System nicht oder kaum zu sehen ist. Vorher galt die Mitte des Systems als Ziel. War es höher als das Fenster, sprang das Bild bei jedem Start weg. Beim Wechsel zu einem hohen System bleibt der Abstand zu dessen Oberkante gleich. Steht der Cursor beim Schreiben hinter der letzten Note, beginnt die Wiedergabe mit dem Takt dieser Note statt am Anfang.
- Pedal, Oktavlinie und freie Linie nennen dem Fenster ihre beiden Enden (`edges`) und lassen sich mit `ends` verlängern und kürzen. Der ganze Zug ist ein Schritt.
- `lift` merkt sich Zeichen samt ihrer Lage, `stick` setzt sie ab einer Note ein (`loan.rs`). Zeichen an Noten suchen dort ihren neuen Einsatz, Zeichen an Zeitstellen behalten ihre Länge. Ein einzelnes Zeichen füllt einen gewählten Bereich, mehrere behalten ihren Abstand. Wo nur eine Linie ihrer Art gelten darf, verkürzt die neue die alte. Haltebögen, Wechseltremolo, Taktwiederholungen, Klammern und Sprünge gehören zu ihren Tönen oder Takten und bleiben davon ausgenommen.
- Der Notensatz nennt zu Artikulation, Verzierung, Tremolo und Fingersatz den Einsatz. Dadurch sind auch sie einzeln wählbar. Verschieben lassen sie sich nicht, ihren Platz bestimmt der Satz.
- ⌘↑ und ⌘↓ versetzen gewählte Noten um eine Oktave. Die Zeile wechseln jetzt ⇧⌘↑ und ⇧⌘↓, ohne gewählte Note auch weiterhin ⌘↑ und ⌘↓.
- Das Video entsteht ohne Bildschirmaufnahme aus demselben Satz und Klang wie PDF und WAV, mit AVFoundation als H.264 und AAC. Jedes Bild kennt die genaue Stelle im Klang, auch über Wiederholungen hinweg. Ein abgebrochener Export hinterlässt keine Datei.

## DEC-0103 · Zeilenanfang am Rand, Dauer überschreibt, Töne wählen wie Dateien

- `Lead` ist eine eigene Fläche über dem Blatt. Sie zeichnet nur neu, wenn sich Takt, System oder Maß am linken Rand ändern. Beim Nachführen von Cursor und Wiedergabe zählt ihre Breite als verdeckt.
- Ein längerer Wert verdrängt, was in seinem Zeitraum beginnt (`sweep` in `notes.rs`). Bisher kam eine Fehlermeldung. Ragt Verdrängtes über das neue Ende hinaus, bleibt dort eine Pause. Eine Teilung im Weg weicht ganz.
- Der erste Ton einer Teilung löst sie auf, wenn sein neuer Wert nicht hineinpasst. Ein späterer Ton wächst höchstens bis zu ihrem Ende, danach kommt weiter eine Meldung. Am Ende des Stücks müssen vorher Takte angehängt werden.
- Bei mehreren gewählten Noten gewinnt die frühere. Alles zusammen ist ein Schritt.
- Die Auswahl überlebt den Wechsel zwischen Auswahl und Schreiben (`keepChoice`). Beim Schreiben wirken Pfeile, Zeichen und Löschen auf sie, Buchstaben schreiben ab dem Cursor und lösen sie. Nach dem Schreiben ist die letzte Note gewählt. Deshalb versetzen ↑ und ↓ dann diese Note, die Zeile wechseln ⇧⌘↑ und ⇧⌘↓.
- ⇧-Klick im selben Akkord wählt einen Bereich von Tönen, ⌥-Klick einzelne. Der Anker ist der zuletzt einzeln geklickte Ton. Neben Akkordtönen schaltet ⌥-Klick wie bisher durch übereinanderliegende Zeichen.

## DEC-0104 · Gesangstext aus MIDI und KAR

- `velin-midi` liest Textereignisse und gewinnt daraus Silben (`karaoke.rs`). Liedtextereignisse gehen vor. Freier Text zählt nur, wenn die Datei die Kopfzeilen des Karaokeformats (`@…`) trägt, sonst wären Bemerkungen plötzlich Gesang.
- Leerraum, Schrägstrich und Zeilenwechsel trennen Wörter. Fehlt all das in der Datei, trennt nur der Strich die Silben eines Worts.
- Der Text gehört zu der Stimme, deren Einsätze am besten zu ihm passen, gemessen an gemeinsamen Einsätzen im Verhältnis zu allen Silben und Tönen. Steht er in der Spur eines Instruments, bleibt er dort. Eine Silbe darf höchstens eine Sechzehntel neben ihrem Ton liegen, andere nennt der Bericht.
- Die Kopfzeilen `@T` werden Titel und Urheber. Zeilen und Strophen der Karaokeanzeige bleiben nicht erhalten.

## DEC-0105 · Die bearbeitete Zeile bleibt stehen

- Beim Wechsel in ein anderes System behält die Zeile ihre Höhe im Fenster (`lookedAt`, `seat`). Vorher rückte sie an den unteren Rand.
- „Fokus“ stellt ein System nur noch in die Mitte, wenn es ganz ins Fenster passt. Sonst verschob jede Eingabe das Bild zur Mitte, und eine tiefe Zeile verschwand.
- In der umbrechenden Ansicht merkt sich das Fenster die Zeile vor dem neuen Umbruch und stellt sie danach an dieselbe Stelle.

## DEC-0106 · Bereiche mit allem darin, Duplizieren und Faulenzer

- Eine Auswahl mit ⇧ umfasst auch die Zeichen dazwischen: Dynamik, Gabeln, Texte, Silben, Artikulation und Faulenzer. Kopieren, Ausschneiden, Löschen und Duplizieren nehmen sie mit. Tempo, Taktstriche und Klammern gelten der ganzen Partitur und bleiben außen vor.
- Klingen im Bereich mehrere Stimmen, entsteht ein Block über alle Stimmen der Zeile.
- `⌘D` (und wie bisher `R`) schreibt die Auswahl direkt dahinter noch einmal und wählt die Kopie. Anders als vorher bei `R` wird ersetzt, was dort steht. Am Ende des Stücks kommen Takte dazu, alles in einem Schritt.
- Ein Faulenzer aus Palette oder Zeichenliste ist immer die Wiederholung selbst, nie ein bloßes Bild. Er füllt den Takt unter dem Zeiger. Passt er dort nicht, sagt ein Hinweis, warum.
- Beim Kopieren kommt ein Faulenzer nur mit, wenn er am Ziel auf einem Taktbeginn landet und davor genug Takte stehen.

## DEC-0107 · Liedtext in der Schreibweise von LilyPond

- Als LilyPond gilt ein Text mit ` -- `, ` __ `, `\skip` oder einem Block wie `\lyricmode`. Alles andere liest das Feld wie bisher.
- Unter einem Bogen trägt wie bei LilyPond nur der erste Ton eine Silbe, außer der Text setzt `ignoreMelismata`. Die Ausgabe setzt es selbst, wenn auch innere Töne eigene Silben haben.
- Übernommen werden Silben, Trennung, Haltelinien, ausgelassene Noten, `\repeat unfold` und Text aus `\markup`. Schriftbefehle und Notenwerte an Silben entfallen, die Silben folgen den Noten.

## DEC-0108 · Mischer im eigenen Fenster und hoher Kontrast

- Der Mischer ist derselbe wie im Hauptfenster und wechselt nur den Ort. Platz und Zustand merkt sich das Programm. Reicht der sichtbare Teil nicht zum Greifen, rückt das Fenster auf den Bildschirm der Partitur. Auswahlfenster des Mischers öffnen sich weiterhin im Hauptfenster.
- Nur der Mischer lässt sich ablösen. Paletten, Eigenschaften und Zeitleiste gehören zur gewählten Stelle und bleiben bei der Partitur.
- Hoher Kontrast unterscheidet Zustände durch Form: Umriss, Füllung mit fetter Schrift, Strich hindurch, Rahmen im Notenbild. Schrift erreicht mindestens 7:1, Ränder und Auswahl mindestens 4,5:1. Vorgabe ist der Wunsch des Systems, gelesen beim Start und wenn das Fenster nach vorn kommt.

## DEC-0109 · Musikbraille

- Maßgeblich ist der Music Braille Code 2015 der BANA. Die Übertragung steht in `velin-accessibility` und liest, was das Fenster zeigt. Ansicht, BRF und Hilfstechnik bekommen dieselben Zellen.
- In Bassschlüsseln zählen Intervalle von unten, sonst von oben. Texte stehen in Basisschrift ohne Kürzungen. Liedtext, Akkordsymbole und Zeichen ohne Entsprechung bleiben weg und werden nach dem Export genannt.
- Das Feld ist ein gewöhnliches Textfeld mit Unicode-Zellen. So kommt der Inhalt über die Bedienungshilfen des Mac auf eine Braillezeile, ein eigener Treiber ist nicht nötig.
- Die Eingabe entziffert `Braille.js`. Eine Zelle steht für zwei Werte: Vorrang hat der große. Passt er nicht oder folgt im selben Takt eine weitere Note, wird die Ganze zur Sechzehntel. Alle anderen kleinen Werte brauchen das Zeichen für kleine Werte. Fingersätze, Gabeln, Vorschläge und Wiederholungen lassen sich so nicht eingeben.
- MuseScore 4.7.8 schreibt über die Kommandozeile kein BRF (Rückgabewert 30). Verglichen wurde deshalb nur mit den Tabellen des Regelwerks.

## DEC-0110 · Melodie aus Audio und Video

- Das Abhören läuft vollständig auf diesem Rechner. Die Dateien liest das System (AVFoundation), Tonhöhe und Einsätze findet ein eigenes YIN-Verfahren in `velin-audio::listen`. Es arbeitet außerhalb des Tonfadens.
- Ergebnis und Vorschau sind dieselben wie bei der MIDI-Aufnahme: ein Schritt im Verlauf, Raster und Tempo bleiben danach änderbar.
- Gedacht ist es für eine Stimme zwischen etwa 55 Hz und 2 kHz, höchstens zehn Minuten. Mehrklang wird nicht zerlegt. Ist weniger als die Hälfte der lauten Zeit klar, sagt Vélin das.
- Die C-Schnittstelle bekommt dafür `velin_listen` und zählt jetzt als Version 6.

## DEC-0111 · Erweiterungen als JavaScript statt WebAssembly

- Der Bauplan nennt WebAssembly. Dafür wäre eine weitere Laufzeit nötig. Qt bringt eine JavaScript-Umgebung mit, die ohne Zusätze weder Dateien noch Netz noch Oberfläche kennt. Erweiterungen sind dadurch eine lesbare Datei.
- Eine Erweiterung bekommt einen eingefrorenen Stand des Stücks ohne Dateinamen und nennt Änderungen. Erlaubt sind nur aufgezählte Befehle, und nur die, die das Manifest anmeldet. Ausgeführt werden sie als ein Schritt.
- Neue Erweiterungen sind aus. Die Zustimmung gilt für genau diesen Dateiinhalt. Eine neue Fassung bleibt nur an, wenn sie nicht mehr darf als die alte.
- Zeitgrenzen: zwei Sekunden am Bildschirm, 30 Sekunden im Auftrag. Eine Speichergrenze wie im Bauplan (64 MiB) bietet Qt nicht, sie fehlt.

## DEC-0112 · Freigabekopie und Maschinensteuerung

- Eine Kopie anzulegen und sie zu senden sind zwei getrennte Schritte. Vélin überträgt selbst nichts und kennt keine Konten. Das Ziel wählt man im Teilen-Fenster des Systems, bestätigt wird dort.
- Die Kopie liegt immer in einem neuen Ordner. Der Ton trägt Titel, Komponist und Rechte.
- MMC ist zunächst aus. Verstanden werden Stopp, Start, Pause und Ortswechsel mit Bildrate. Beginnt das andere Programm bei einer Stunde, wird sie abgezogen. Der Cursor rastet auf Zweiunddreißigstel, bei Wiederholungen zählt die gespielte Zeit, weiter geht es dann vom ersten Durchgang.

## DEC-0113 · MEI Basic läuft über MusicXML

- Beide Richtungen gehen über den Baum von MusicXML. So gelten dieselben Regeln, und jede spätere Verbesserung dort wirkt auch hier. Im Baum merkt sich der Leser jetzt die Folge von Text und Elementen.
- Nach dem Schreiben liest Vélin die Datei wieder und vergleicht die Zeichen. Was fehlt, nennt die Meldung, ohne dass eine eigene Liste gepflegt werden muss. Mit fehlen können Griffbilder, Generalbass, Harfenpedale, Techniklinien und freie Symbole. Freie Vorzeichnungen und Kopfformen gehen ebenfalls nicht mit, sie stehen nicht in der Meldung.
- Unter einer Oktavierung steht die geschriebene Lage in `oct` und die klingende in `oct.ges`.
- Rücksicht auf MuseScore 4.7.8, das bei gültigem MEI sonst hängt oder ablehnt: kein `rend` in `dir` und `dynam` (der Schnitt steht im Typ, gemischte Auszeichnung wird einheitlich), Sprungziele wie „al Coda“ nur im Text, mehrtaktige Faulenzer ausgeschrieben, Tremoli mit Kennung.
- Gelesen werden auch übliche Kurzformen des vollen MEI: `tie`, `slur`, `accid` und `artic` als Attribut, `key.sig`, Lesarten und Mehrtaktpausen.
- Nebenbei: Tempoworte wie „Allegro“ bleiben beim MusicXML-Import ein Zeichen und werden nicht mehr zu Zahl und Wort.

## DEC-0114 · Deutsch und Englisch aus einer Wortliste

- Deutsch bleibt die Sprache der Quellen. `qml/english.tsv` ordnet jedem deutschen Text einen englischen zu. `Tongue` liest die Liste und übersetzt alles, was durch `qsTr` läuft.
- Meldungen aus dem Kern kommen fertig ausgefüllt an. Einträge mit `%1` gelten deshalb auch als Muster, der Eintrag mit dem meisten festen Text gewinnt. Der Kern braucht so keine eigene Übersetzung.
- Gleiche Wörter mit zwei Bedeutungen tragen in der Liste einen Zusatz nach einem Strich, zum Beispiel `Abstand|Effekt`.
- Die gemeinsamen Befehle bleiben intern deutsch. `Acts.german` setzt englische Eingaben vorher um. Damit gelten auch gespeicherte Paletten und Tastenkürzel in beiden Sprachen.
- Beim Wechsel stellen sich die Notennamen mit um (H und B, B und B♭). Danach lassen sie sich einzeln wählen.
- Beim allerersten Start entscheidet das System, danach die Einstellung.
- Die Partitur gehört nicht zur Oberfläche. Titel, Texte, Liedtext und vorhandene Instrumentnamen ändern sich nie von selbst.
- Neue Texte brauchen einen Eintrag, sonst schlägt `namesEveryTextInEnglish` fehl. `speaksEnglish` öffnet die Fenster und sucht deutsche Reste.

## DEC-0115 · Fremde Formate über ein gemeinsames Zwischenstück

- `velin-format/src/foreign` liest jedes Format in dasselbe einfache Modell (`song.rs`). Daraus entsteht MusicXML im Speicher, das der vorhandene Import liest. So gibt es nur eine Stelle, die Takte, Stimmen und Zeichen in ein Dokument verwandelt.
- Das Format folgt aus dem Inhalt, nicht aus der Endung. Nur Band-in-a-Box hat keine Kennung und braucht die Endung. Ein `.md` ohne MuseData-Kopfzeile lehnt Vélin ab.
- Kein fremder Code: MuseScore, TuxGuitar und Power Tab Editor stehen unter der GPL und dienten nur dazu, den Aufbau der Dateien zu verstehen.
- Was Vélin nicht darstellt, zählt der Bericht. Beschädigte Dateien melden einen Fehler und stürzen nicht ab.
- Die festen Prüfungen bauen ihre Dateien selbst (`editor/foreign_files.rs`). Fremde Beispiele gehören nicht ins Projekt. Der Probelauf `reads_a_folder` liest einen beliebigen Ordner.
- Score Writer (`.scw`) fehlt: Dafür liegt weder eine Beschreibung noch eine Beispieldatei vor.
- Nebenbei behoben: `<offset>` bei Akkordsymbolen in MusicXML, die Zahl der Durchgänge bei Klammern mit hohen Nummern und ein Absturz bei beschädigtem XML.

## DEC-0116 · Alle Instrumente in einer Tabelle

- `crates/velin-instruments/catalog.tsv` enthält je Zeile ein Instrument mit Namen, Schlüssel, Transposition, Umfang, Klangprogramm, Saiten oder Schlägen. Das ersetzt die verstreuten Listen im Quelltext. 31 gleiche Varianten teilen sich eine Zeile und behalten ihre Kennung.
- `proof.tsv` nennt je Kennung die Angaben der im Bauplan festgelegten Referenzdatei und jeden Unterschied. Ein Test rechnet die Unterschiede nach. 542 von 646 Einträgen stimmen in allen Feldern überein. Übernommen sind nur Tatsachen, die deutschen Namen sind eigene Arbeit.
- Die Transposition schließt die Oktave des Schlüssels ein, wie schon bei Gitarre und Tenor.
- Neu sind C-Schlüssel auf jeder Linie, Schlagwerk auf einer Linie und Tabulaturen ohne Notenzeile.
- MusicXML nennt jetzt für jede Stimme Instrument, Klangkennung und Programm. So bleibt das Instrument auch unter einem eigenen Namen erhalten. Eine einzelne Tabulatur steht dort als solche mit Stimmung und Griffen, ein leeres Schlagwerk bleibt Schlagwerk.

## DEC-0117 · Neues Stück, Vorlagen und Stimmungen als Tabellen

- `crates/velin-instruments/templates.tsv` enthält die 41 Vorlagen der Referenz und eine eigene. Jede Zeile nennt die Besetzung der Referenz und den bewussten Unterschied. Übernommen ist nur die Besetzung, keine Datei.
- „Neu“ beginnt mit der Suche. Eingabe legt sofort an, statt durch die Felder zu springen: Wer nur ein Klavierstück will, drückt ⌘N und Eingabe. Eine Vorlage ändert die Taktart nur, solange sie niemand von Hand geändert hat.
- Ein neues Stück hat keine Schritte zum Widerrufen, auch wenn Auftakt und Tempo intern eigene Befehle sind.
- Eine Vorlage mit Musik trägt ein Merkmal in ihren Angaben, das nicht ins neue Werk gelangt.
- `crates/velin-tuning/tunings.tsv` enthält die 71 Stimmungen im Quintenzirkel, wie die Referenz sie nennt. Gespeichert werden die zwölf Werte, nicht der Name. So klingt ein Stück auch dann gleich, wenn sich die Tabelle ändert.
- Der Versatz wirkt nach dem Abgleich auf a′. Eigene Tabellen gehören zu den Einstellungen des Programms.

## DEC-0118 · Rhythmus unter der Tabulatur

- Hälse und Balken stehen unter der tiefsten Saite, frei von den Linien und immer waagerecht. Eine Halbe hat einen kurzen Hals, eine Ganze keinen. Bei zwei Stimmen steht die erste darüber.
- Mit Rhythmus verbindet ein Haltebogen die Zahlen. Ohne Rhythmus steht der gehaltene Ton wie bisher in Klammern.
- Artikulationen stehen über den Saiten. Gehört die Tabulatur zu einer Notenzeile, bleiben sie dort.
- Neue Instrumente nur mit Tabulatur zeigen den Rhythmus. Bestehende Stücke behalten ihre Einstellung und wechseln mit einem Klick.
- Zahlen zweier Stimmen weichen nur auf derselben Saite aus.

## DEC-0119 · Umkehren mit X und Wege für alle Referenzaktionen

- X geht vom gezeigten Notenbild aus: Was gerade nach oben zeigt, zeigt danach nach unten, auch wenn die Richtung bisher automatisch war. Mehrere Töne desselben Balkens drehen ihn nur einmal.
- In einem gewählten Bereich drehen sich nur Hälse. Gabeln und Bögen kehrt um, wer sie selbst auswählt, damit ein Crescendo nicht nebenbei zum Diminuendo wird. Automatische Bögen folgen den Hälsen.
- Die Seite eines Bogens steht als `above` oder `below` am Zeichen und geht über MusicXML und MuseScore-Dateien mit.
- Text liegt auf ⌘T. Wer X selbst belegt hat, behält die eigene Taste.
- `crates/velin-command/reference.tsv` nennt zu jeder der 274 Referenzaktionen den Befehl, die Taste oder die Begründung. Offen ist nur das Hundertachtundzwanzigstel, weil das Raster beim Vierundsechzigstel endet.
- Dynamik einer einzelnen Zeile oder Stimme geht mit ihrer Zeile nach MusicXML, gilt nach dem Einlesen aber für das ganze Instrument.

## DEC-0120 · Eine gezeichnete Oberfläche

- **Entscheidung:** Alle Werkzeuge außerhalb der Partitur tragen eigene Zeichnungen aus einer Quelle, `Signs.js`. `Sketch` malt sie mit Strichen, Flächen, Bravura und Source Serif. Palettenzellen zeigen das spätere Notenbild.
- **Vereinfacht:** Neu, Öffnen, Speichern, Export und die Schritte zurück stehen links, der Ton in der Mitte, die Leisten rechts. Vorhören liegt im Menü des Metronoms, Animationen im Menü der Ansicht. Kein Befehl entfällt.
- **Warum:** Wörter kosteten Breite und ließen die Leisten unruhig wirken. Namen bleiben im Hinweis, für die Sprachausgabe und in der Suche.
- **Geprüft:** `drawsItsSigns` misst jede Zeichnung, `stampsEveryPaletteItem` löst jeden Paletteneintrag aus. Sieben Einträge brauchen einen Akkord, ein Pedal, eine Tabulatur oder Ähnliches und nennen den Grund.
- **Zeichnungen:** Eigene Arbeit, keine übernommenen Symbole.

## DEC-0121: Systeme werden nie über ihre Zeichen hinweg gestaucht

Ein System, das höher ist als seine Seite, wurde bisher gleichmäßig zusammengeschoben. Ab etwa zwölf Zeilen ragten dadurch Dynamik, Gabeln und Fermaten in die Nachbarzeile. Jetzt schwindet zuerst nur leerer Raum bis auf den Platz, den die Zeichen brauchen. Reicht das nicht, sinkt die Notengröße der Ansicht in festen Stufen, bis das höchste System passt. Die gewünschte Größe bleibt gespeichert, der Dialog Seite nennt die tatsächliche. Fortlaufende und fließende Ansicht behalten die Wunschgröße.

Raum an einer Notenzeile ist eine Lage der Sicht (`under`, `over`, `exact` je Takt und Zeile) wie der Raum über einem System. Ein genauer Raum darf enger sein als üblich und Zeichen berühren lassen, weil er ausdrücklich gewünscht ist. Er wird beim Verteilen auf der Seite nicht verändert.

Layoutangaben aus MuseScore 3 und 4 werden übernommen und wieder geschrieben: Umbrüche, Abschnitte, Zeilensperren, Abstandhalter, Taktbreite, Rahmen, Zeilenabstand und Wechsel der Notenlinien. Eigene Papiermaße bleiben erhalten.

Systemtext wird in MusicXML mit `system="only-top"` und in MuseScore als `SystemText` geschrieben und bleibt beim Lesen Systemtext.

## DEC-0122: Alle Paletteneinträge von MuseScore 4 haben eine Entsprechung

Verglichen wurden die Paletten der Grundeinstellung mit den eigenen Gruppen. Fehlende Zeichen kamen im Kern hinzu, nicht als bloßes Bild: Sie klingen, stehen im Satz und kommen durch MusicXML und MuseScore unverändert zurück. Der Rundweg mit dem installierten MuseScore 4.7.8 zeigt keinen Unterschied.

Ein einzelner Wiederholungsstrich ändert weiterhin einen Bereich. Ein Anfang allein reicht bis zur nächsten Wiederholung oder zum Schluss, ein Ende allein beginnt nach der vorigen. So bleibt die Form immer eindeutig. Kommt die erste Klammer dazu, endet der Bereich mit ihr.

Eine Klammer schließt ohne Angabe von selbst, außer der letzten ihrer Reihe. Nur eine abweichende Wahl wird gespeichert.

MusicXML kennt keine schrägen Pedalenden und keine einseitigen Akkordklammern. Ihre Form steht in der freien Kennung des Elements (`id="velin-…"`), andere Programme lesen dort die gewöhnliche Form. MEI kennt keinen umgekehrten Schlussstrich und schreibt einen Doppelstrich.

Zwei aneinanderstoßende Pedale erscheinen als Wechsel, sofern keines mit Stern oder geraden Haken endet. Ein Marcato steht immer über der Note und nimmt Punkt und Strich mit.

## DEC-0123: Geklickt wird, was gezeichnet ist

Die Auswahl fragte bisher nach der nächsten Spalte und endete kurz über und unter den Linien. Hohe, tiefe und in Clustern versetzte Köpfe gingen dabei verloren. Jetzt entscheidet der gezeichnete Kopf unter dem Zeiger und geht vor allem, was ihn nur umgibt. Erst ohne Kopf gilt die nächste Spalte.

Jeder Taktstrich ist ein eigener Teil und heißt nach dem Takt davor (`bar/…`). Verschieben ändert die Breite der beiden Takte daneben gegenläufig, damit alle übrigen Striche stehen bleiben. Gespeichert wird die Taktbreite, die es schon gab. Der letzte Strich einer Zeile schließt am Rand ab und bleibt.

Eine neue Wiederholung aus dem Fenster löst eine andere ab, die sie nur teilweise deckt (`replace`). Ohne diesen Wunsch meldet der Kern die Überschneidung weiterhin. Verschachtelte Wiederholungen bleiben.

Die Vorschau beim Ziehen nutzt die Zeichnungen der Palette im Maßstab der Partitur. Sie zeigt den Platz, noch nicht den endgültigen Umbruch.

## DEC-0124: Eigene Streicher aus freien Aufnahmen

Vélin spielt Streicher aus einer eigenen Bibliothek statt aus der Bank des Systems. Quellen sind VSCO 2 Community Edition (CC0) und die Musical Instrument Samples der University of Iowa (frei für jede Verwendung). `scripts/strings/fetch.py` lädt sie, `scripts/strings/build.py` stimmt, gleicht an, legt Schleifen und packt verlustfrei. Quellen und Ergebnis liegen in `.tools/klang` und nicht in Git, der Release-Bau legt die Datei samt Lizenztext in die App. Fehlt sie, klingt wie bisher die Bank des Systems.

Aufgenommen sind die Gruppen der Violinen, Violen und Celli sowie Solovioline und Solokontrabass mit eigenem Raum. Solobratsche, Solocello und die zweite Solovioline stammen aus trockenen Einzeltönen und bekommen einen kleinen Raum, ihr Vibrato entsteht beim Spielen. Die Kontrabassgruppe ist aus bis zu fünf einzeln verstimmten und versetzten Spielern gemischt. Springbogen und Tremolo dieser drei Solosätze sind aus gestrichenen Tönen geschnitten. Die Bratsche aus Iowa liegt mit 96 kHz vor, obwohl ihr Kopf 44,1 kHz nennt.

Unter einem Bogen beginnt der neue Ton in der Mitte seiner Aufnahme, die Höhe springt wie unter einem fallenden Finger, und der alte Ton klingt leise im Raum nach. Ein kurzes Gleiten klang beim Hören nach ständigem Glissando und ist entfallen. Jeder Ton blendet mit einer weichen Kurve ein, je nach Länge, Stärke und Besetzung in etwa 50 bis 250 ms, und beginnt dafür etwas vor dem Schlag. Nur Akzente zeigen den harten Ansatz der Aufnahme. Zwei bis drei Lautstärken blenden ineinander, leises Spiel wird dunkler. Ein zweites Pult mit demselben Satz nimmt benachbarte Aufnahmen, damit Einklänge nicht hohl klingen. Kurze Töne wechseln zwischen Fassungen. Die Wiedergabe gibt dafür jedem Ton Bogen, Verlauf und Strich mit (`Note::bow`), alle anderen Klänge übergehen das.

Gelesen wird je Instrument beim Öffnen im Hintergrund, der Audiothread greift nur auf fertige Werte zu. Ein Klang aus einer Datei oder ein fremdes Instrument im Mischer geht vor. Nach einem Instrumentenwechsel mitten im Stück klingt vorerst die Bank des Systems.

## DEC-0125: Eigene Bläser und Gruppen aus einzelnen Spielern

Die Bläser folgen demselben Weg wie die Streicher und liegen in einer zweiten Datei, `velin-winds.bank`. Quellen sind VSCO 2 Community Edition und Versilian Community Sample Library (CC0), die Musical Instrument Samples der University of Iowa (frei) und MTG Solo Saxophones (CC BY 4.0, Nennung im beigelegten Lizenztext). `scripts/strings/fetch_winds.py` lädt sie, `scripts/strings/build_winds.py` baut die Datei.

Aufnahmen gibt es für Flöte, Piccolo, Alt- und Bassflöte, Oboe, Klarinette in B, Es- und Bassklarinette, Fagott, vier Saxophone, Horn, Trompete, Posaune, Bassposaune und Tuba. Verwandte Bauformen teilen sich einen Satz, die Klangkennung aus MusicXML ordnet sie zu. Englischhorn, Blockflöten, barocke und volkstümliche Bläser behalten die Bank des Systems. Trockene Aufnahmen bekommen denselben kleinen Raum wie die Solostreicher, ihre kurzen Töne sind aus dem Beginn langer Töne geschnitten.

Eine Bläsergruppe ist keine eigene Aufnahme. Drei oder vier Spieler erklingen zugleich, mit Aufnahmen zweier Instrumente und benachbarter Stufen, etwas verstimmt, versetzt und nebeneinander im Raum. Das braucht keinen weiteren Speicher. Neu in der Instrumentenwahl sind dafür Flöten, Klarinetten, Hörner, Trompeten und Posaunen als Gruppe. Sie gehen über `Inventar.tsv` hinaus, das unverändert bleibt.

Bläser setzen mit dem aufgenommenen Zungenstoß ein und binden in 55 ms ohne Gleiten. Horn und Trompete haben eigene Aufnahmen mit Dämpfer, bei den übrigen bleibt es beim Filter. `VELIN_STRINGS` nennt jetzt den Ordner beider Dateien.

## DEC-0126: Schrägstriche spielen das geltende Akkordsymbol

Bisher waren Schrägstriche immer stumm. Auf Wunsch greifen sie nun den Akkord, dessen Symbol gerade gilt. Vor der Wiedergabeplanung werden sie in einer Kopie des Satzes zu gewöhnlichen Akkorden, die Datei bleibt unberührt. MS-180 gilt weiter: Ohne Symbol bleiben sie stumm, und eine Melodie entsteht nie. Bläser, Streicher, Gesang und Schlagwerk spielen keine Schrägstriche mit.

## DEC-0127: Ein Stück schreibt gleiche Akkorde gleich

Die Schreibweise der Akkordsymbole gehört zum Stil der Partitur und gilt auch in Auszügen. Gespeichert bleibt immer die Eingabe. Die zuletzt gewählte Schreibweise merkt sich die App für neue Stücke und für Stücke, die ihr erstes Symbol bekommen. Zeichen wie das Dreieck stammen aus Bravura.

## DEC-0128: Das Fenster wartet nie auf den Ton

Jeder angeklickte Ton hielt bisher das Audiogerät an, las Klänge, bereitete Noten vor und startete das Gerät neu, alles im Fenster. Jetzt stellt das Fenster nur einen Auftrag (`velin_order_new`), ein eigener Thread führt ihn aus, und der neueste Auftrag gilt. Das Gerät bleibt nach dem letzten Ton acht Sekunden offen, Spieler lösen sich mit einer Blende von 5 ms ab. Nur wenn fremde AU-Instrumente geladen sind, wartet das Fenster weiter auf das Ende der Wiedergabe, bevor es sie ändert. Vorhören beantwortet der Kern ohne Partitur. Die Notenseite malt nur Geändertes und verteilt es auf mehrere Threads, der Fenstertest `repaintsOnlyChanges` vergleicht jedes Teilbild mit einem ganz neuen.

## DEC-0129: Gitarren klingen Saite für Saite

Vélin bekommt eine dritte eigene Klangbibliothek, `velin-guitars.bank` (86 MB), mit Westerngitarre, cleaner E-Gitarre und Konzertgitarre. Aufgenommen sind einzelne Saiten, nie Akkorde: Ein Akkord entsteht im Spieler aus dem Griff, tiefe Saite zuerst beim Abschlag und hohe zuerst beim Aufschlag, 6,5 ms je Saite. Jede Saite trägt nur einen Ton zugleich, ein neuer Anschlag löst den alten ab. Wird über mehrere Saiten gestrichen, verteilt sich die Kraft, sonst übersteuerten volle Griffe. Kreuze spielen eigens aufgenommene gedämpfte Anschläge der jeweiligen Saite. Die E-Gitarre ist am Tonabnehmer aufgenommen und beim Bau durch einen nachgebildeten cleanen Verstärker geführt.

Ein Griff gehört zum Akkordsymbol und ist weiter ein `Fretboard`-Zeichen. Ist es unsichtbar, spielt der Griff trotzdem. So ändert sich am Dateiformat nichts. In MusicXML steht ein verborgener Griff mit `print-frame="no"`. Schrägstriche tragen dort den SMuFL-Namen ihres Kopfs, damit sie beim Einlesen Schrägstriche bleiben. Bisher wurden sie zu gewöhnlichen Noten.

Zu jedem Akkord entstehen bis zu 48 Griffe aus einer Liste gebräuchlicher Formen und einer Suche, die Spannweite, Finger und Barré prüft. Eine zwölfsaitige Gitarre klingt vorerst wie die Westerngitarre, ohne ihre doppelten Saiten. Banjo, Ukulele und E-Bass behalten den Klang des Systems.

### DEC-0129b · Limiter auf der Summe · 26. Dezember 2026

W08 bleibt maßgeblich. Als wählbarer Insert mit der Kennung `limiter` arbeitet der eigene Limiter vor dem Summenregler. Die drei Werte sind Schwelle und Obergrenze in Zehntel-dB sowie die Zeitskalierung in Prozent. Bestehende Dokumente behalten ihren Klang. Ist der letzte aktive Summeneffekt der Limiter, entfällt die bisherige weiche Begrenzung oberhalb 0,8. Nach dem Fader bleibt eine absolute Schutzgrenze bei ±1. Den Übergang beim Überbrücken glättet der Mischer.

`velin-audio/src/effect/limiter.rs` verknüpft die Kanäle bei Spitzen und Rücklauf. Die Schwelle steuert die Vorverstärkung, die Obergrenze den maximalen Samplebetrag. Anhaltende Überlastung baut eine langsame Absenkung auf. Für kurze Spitzen hält der Detektor das Maximum über sieben Frames und mittelt zweimal über neun Frames. Die zentrierte Vorschau erfordert elf Frames je aktivem Limiter. Das Pult meldet die größte Reduktion atomar. Der Export verwirft den Vorlauf und gibt die verzögerten letzten Frames mit aus. Die Messung am lokal installierten L4 Modern dient als Klangreferenz. Es werden weder Code noch Zustände des Plug-ins mitgeliefert. Grenzen und Tests unter VT-W08-01 in TESTING.md.

### DEC-0129a · Anschläge, Saitenpaare und Strichwechsel · 26. Dezember 2026

Die vierte Bank `velin-keys.bank` enthält aufbereitete CC0-Einzeltöne von VSCO 2 CE. Sie ergänzt vorhandene Katalogprofile. Klavier und Pianino teilen das aufgenommene Pianino. Harfe, Marimba, Xylofon und Glockenspiel haben jeweils einen eigenen Satz. Die Anschlagsstärke wählt am Klavier eine von drei Schichten. Bei Wiederholungen wechseln die Fassungen je Tonhöhe, auch in Akkorden. Stabspiele und Harfe haben eine aufgenommene Stärke je Ton. Die Klingdauer folgt der Aufnahme und der instrumentabhängigen Dämpfung. Fehlende Banken lassen den bisherigen Ersatzweg offen.

`Attack` kennzeichnet die Spielweise im Sampler. Die Zwölfsaitige ergänzt im Spieler zu jedem gespielten Chor eine leicht versetzte zweite Stahlsaite. Das ändert keine Noten, MIDI-Ereignisse oder Griffe. Es gibt keine eigene Aufnahme einer Zwölfsaitigen. Die Konzertgitarre erhält einen neuen Schnitt nach Entfernung von Rumpeln aus den Iowa-Tonreihen. Beim Blasen und Streichen variiert der Ansatz reproduzierbar, kurze abgesetzte Striche haben weniger Nachklang. Der gemeinsame Spieler berechnet die Varianten für Ausgabe und Vorschau. Die vom Benutzer gewählte externe Bank hat weiterhin Vorrang.

Nachweise in `strings::tests`, `strings::picked::tests` und `editor::sounds::tests`. Bei einem Bau aus älteren Banken die Gitarren erneut erzeugen und die vierte Bank hinzufügen. Lizenz und Herkunft stehen in `resources/klang/LICENSE.txt`.

## DEC-0130: Tremolos ab Zweiunddreißigsteln sind frei

Ergeben Notenwert und Striche zusammen Zweiunddreißigstel oder kürzer, zählt der Spieler nicht aus. Das Tempo des Stücks bestimmt die Anschläge dann nicht mehr, sondern die Hand: am Klavier 12,5 in der Sekunde für einen Ton, 15 im Wechsel zweier Gruppen, Stabspiele 14 und 15, Schlagzeug 18, Bläser 11. Die Abstände schwanken um etwa ein Zehntel und treiben langsam, jeder Anschlag hat eine eigene Stärke und folgt einer Gabel. Ein Akkord teilt sich dort, wo beide Hälften am engsten greifen, die oberen Töne beginnen. Der Zufall hängt an der Stelle im Stück, dieselbe Stelle klingt also immer gleich, auch im Export. Streicher mit eigener Tremolo-Aufnahme spielen diese als einen Klang.

Wechseltremolos folgen derselben Grenze. Gemessene Tremolos (MS-156, MS-157) ändern sich nicht. Die Geschwindigkeiten sind gewählte Werte, nicht an einem Spieler gemessen.

## DEC-0131: Einsetzen überschreibt, das Rechteck wählt genau das Berührte

Einsetzen lehnte belegte Stellen bisher ab. Es räumt sie jetzt frei: Hineinragende Noten werden kürzer, Teilungen gehen als Ganzes. Nur halbes und doppeltes Einsetzen von Bereichen über mehrere Zeilen bleibt gesperrt. `⇧⌘V` vereint, der Tausch liegt deshalb auf `⌥⌘V`.

Was das Auswahlrechteck trifft, ist einzeln gewählt. Kopieren, Duplizieren und Löschen gelten nur dafür und nicht für alles dazwischen.

Gezeichnete Pausen ohne eigenen Einsatz lassen sich wählen. Sie werden erst dann zu echten Einsätzen, wenn sie versetzt werden. `S` setzt den Bogen beim Loslassen der Taste, damit gehaltenes `S` das Solo aufziehen kann. Das Solo gehört zum Fenster und wird nicht gespeichert.

Griffbilder stehen über ihrem Akkordsymbol, nicht mehr darunter.

In der Tabulatur wechselt senkrechtes Ziehen die Saite, vorher tat es nichts. Der Klang bleibt immer gleich.

## DEC-0132: Der Griff gehört zu seinem Akkordsymbol

Der Griff ist in der Datei ein eigenes Zeichen an derselben Stelle. Kopieren, Ausschneiden, Duplizieren und Löschen behandeln beide jetzt als eins, im Bereichsfilter zählt er zu den Akkordsymbolen. Ein Symbol, das einen anderen Akkord nennt, verliert den verborgenen Griff des alten. Ein gedrucktes Griffbild bleibt dabei stehen, weil es sichtbar ist.

## DEC-0133: Bewegung liegt in einer eigenen Schicht über dem Blatt

Das Notenblatt zeichnet sofort den fertigen Stand und lässt nur die Teile weg, die sich gerade bewegen. Eine Schicht darüber (`Motion`) zeigt diese Teile als kleine fertige Bilder, die die Grafikkarte nur noch verschiebt, dreht und skaliert. Am Ende wechseln Blatt und Schicht im selben Bild. Dokument, Ausgabe und Druck wissen davon nichts. Über 900 Teilen, beim Zoomen und bei ausgeschalteten Animationen entfällt die Bewegung.

Fenster öffnen und schließen sofort, nur ihr Bild federt nach. Sonst ginge getippter Text verloren.

Alle Bewegungen laufen mit 175 % ihres Grundtempos (`kPace` in `Motion.cpp`, `swift()` in `Main.qml`). Beim Abspielen bleiben die Noten ruhig, nur der Abspielstreifen pulsiert.

## DEC-0134: Ein Akkordsymbol klingt mit seinem Instrument

Das Vorhören nimmt dieselben Töne wie die Begleitung (`chords::tones`), also auch den gewählten Griff mit seinen Saiten. Den Klang gibt aber das Instrument der Zeile mit der Spielweise an dieser Stelle, nicht das E-Piano der Akkordspur. Nur Schlagzeugzeilen, die keine Akkorde spielen können, nehmen die Akkordspur. Es klingt 1,4 Sekunden statt der 420 ms einer einzelnen Note.

## DEC-0135: Vorschläge reisen wie Zeichen

Einzeln gewählte Vorschläge liegen in derselben Zwischenablage wie Zeichen (`loan.rs`). Am Ziel ersetzen sie die kleinen Noten auf derselben Seite der Note. Der Klang bleibt gleich, auch auf transponierenden Instrumenten. Im Schlagwerk wiederholt der Vorschlag den Schlag seiner neuen Note, zwischen Schlagwerk und anderen Instrumenten geht er nicht.

## DEC-0136: Fensterknöpfe in der Werkzeugleiste

Qt 6.8 kann den Inhalt nicht selbst unter die Titelzeile legen. `Top.mm` stellt deshalb das Fenster auf Inhalt in voller Größe und gibt ihm eine leere Werkzeugleiste. macOS macht die Titelzeile damit so hoch wie unsere Leiste und setzt die Knöpfe von selbst in deren Mitte. Im Vollbild läge diese Leiste über dem Inhalt, dort fehlt sie und unsere Werkzeuge rücken an den Rand. Auf anderen Systemen bleibt die gewohnte Titelzeile.

## DEC-0137: Enge Haltebögen reichen von Mitte zu Mitte

Zwischen zwei nahen Köpfen bleibt weniger als ein Linienabstand Platz. Ist die Lücke kleiner als 1,8 Linienabstände, setzt der äußere Bogen über oder unter den Köpfen an statt dazwischen. Die Abstände der Noten ändern sich nicht, damit bestehende Stücke ihren Umbruch behalten. Innere Bögen im Akkord bleiben zwischen den Köpfen, weil sie sonst die Nachbartöne träfen. Ein Schrägstrich zeigt für alle gehaltenen Töne einen Bogen. Bisher fiel er ganz weg, obwohl er zu hören war.

## DEC-0138: Das Menü auf „/“ lernt mit

Der erste Treffer gilt sofort. Genau Getipptes steht immer vorn, danach hebt jede Benutzung einen Eintrag, ältere verblassen um 4 % je Wahl. Eingaben mit Zahlen, Rechenzeichen oder eigenen Worten (`rit 90`, `3/4`, `akkord Am7`) stehen selbst an erster Stelle, damit kein ähnlicher Eintrag sie abfängt. Das frühere Feld voller Knöpfe entfiel, alles darin ist über die Suche und die Paletten erreichbar.

## DEC-0139: Saitenlinien bewegen sich nur mit ihren Zahlen

Die Linien einer Tabulatur enden an den Zahlen. Bei einer Änderung folgt jedes Ende seiner Zahl oder dem Taktstrich, um eine neue Zahl öffnet sich die Lücke von ihrer Mitte aus. Hälse, Balken, Fähnchen, Punkte und Zeichen bleiben stehen, solange ihr Einsatz besteht, auch wenn ein anderer Ton des Akkords ihnen am nächsten steht.

## DEC-0140: Änderungen im laufenden Spiel

Jede Änderung baut die Musik auf dem Tonthread neu auf. Der neue Spieler sucht die Stelle des laufenden, rechnet die letzten vier Sekunden davor lautlos nach, damit auch gehaltene Töne schon klingen, und läuft 50 ms voraus. Der Audiothread übergibt genau dort mit einer Blende von 5 ms. Kommen Takte davor hinzu, wandert die Stelle mit ihrem Takt. Fehlt der gespielte Takt, stoppt die Wiedergabe. Geladene AU-Instrumente spielen nur für einen Spieler, mit ihnen beginnt es an derselben Stelle neu und hat eine kurze Lücke. Während die Musik läuft, klingen angeklickte Noten und Akkorde nicht zusätzlich.

## DEC-0141: Überblick ordnet die Seiten selbst

„Ganze Partitur“ sucht die Zahl der Seiten nebeneinander, mit der alles am größten ins Fenster passt. Die Anordnung gilt nur für den Überblick, jede andere Zoomstufe aus der Liste stellt die vorige wieder her, und nur diese wird in den Einstellungen gesichert. Unter 30 % sind die Zoomstufen 5 % statt 10 %.

## DEC-0142: Faulenzer je Instrument ausschreiben

Zum Hören schreibt Vélin Taktwiederholungen in eine flüchtige Kopie. Jeder Schritt durchlief dabei die ganze Partitur, bei 163 Zeichen und zwölf Instrumenten 2,1 s vor jedem Start. Jetzt rechnet jedes Instrument in einem eigenen Auszug, mehrere nebeneinander, und die Invarianten werden einmal am Ende geprüft. Geht ein Auszug nicht für sich, gilt der alte Weg. Das Ergebnis bleibt liegen, bis sich das Dokument ändert, und entsteht nach dem Öffnen schon im Hintergrund. Vorhören schreibt nur aus, was die angeklickte Stelle braucht.

## DEC-0143: Mehr Raum zwischen dichten Noten

Köpfe stehen mindestens 15 statt 13 Einheiten auseinander, eine Achtel nimmt sich 25 statt 19. Zur Seite gerückte Köpfe enger Akkorde, Fähnchen, Haltebögen, Punkte und mehrstellige Bundzahlen zählen jetzt auf der Seite mit, auf der sie stehen. Die Halsrichtung kommt dafür aus denselben Balkengruppen wie beim Zeichnen. Zu volle Zeilen geben Takte an die nächste ab, auch wenn sie nur Achtel enthalten. Stücke können dadurch mehr Seiten bekommen.

## DEC-0144: ⌘D ohne Geschriebenes, ⇧⌘D mit allem

⌘D dupliziert Noten mit Artikulationen, Bögen und Akkordsymbolen, aber ohne Texte, Liedtext, Dynamik und Gabeln. ⇧⌘D nimmt alles mit, auch Übemarken, Tempi und Systemtexte, die für alle Instrumente gelten und vorher nie mitkamen. Was im Ziel schon geschrieben steht, bleibt bei ⌘D erhalten.

## DEC-0145: Ganzer Takt oder nichts ausgewählt

Ein Klick auf die Notenlinien neben den Noten wählt den ganzen Takt dieser Zeile (`takeBar`). Ein Klick außerhalb der Linien, neben das Blatt oder ein Rechteck um nichts löst die Auswahl ganz (`idle`, `nothing`). Die angeklickte Stelle bleibt für Schreiben, Einsetzen und Wiedergabe gemerkt und steht in der Statuszeile. Änderungen an Noten weist `send` ohne Auswahl ab, damit nie eine unsichtbar gewählte Note betroffen ist. Knapp neben einem Kopf gilt weiter als getroffen.

## DEC-0146: Änderungen gelten allem Gewählten

Bisher verwarf eine einzige unpassende Stelle die ganze Änderung, und viele Befehle trafen nur die Note am Cursor. `spread` wendet jede Stelle für sich an, als ein Schritt: Was passt, geschieht, der Rest wird mit Grund gemeldet. Erst wenn nichts passt, ist es ein Fehler. Gabeln, Linien und Bögen spannen sich einmal über die Auswahl, Dynamik steht je Instrument und Stelle einmal, ein Tempo nur an der ersten. Verschieben und Transponieren bleiben ganz oder gar nicht (`each`), damit Akkorde nicht auseinanderfallen. Gründe erscheinen zusätzlich als kleine Meldung unten rechts.

## DEC-0147: Kopieren zwischen Fenstern und Programmen

Die Zwischenablage lag bisher im Kern jedes Fensters. Jetzt schreibt jedes Kopieren, Ausschneiden und Tauschen seinen Inhalt zusätzlich als `application/x-velin-notes` in die Zwischenablage des Systems, und andere Fenster wie andere laufende Vélins übernehmen ihn von dort (`Held` in `editor/held.rs`, `lendClip` und `takeClip`). Die erste Zeile trägt Fassung und Kennung, so genügt zum Vergleich ein Blick. Die Auswahl im Zielfenster bleibt stehen. Bilder an Noten reisen mit und kommen im selben Schritt ins Stück, Stilverweise entfallen. Fremder Text gilt nur, wenn alles darin zusammenpasst, eine andere Fassung wird gemeldet. Text aus anderen Programmen verdrängt die zuletzt kopierten Noten nicht. Einsetzen braucht seither nur eine Stelle und keine Auswahl, auch für Bereiche über mehrere Zeilen. In der Zwischenablage des Systems ersetzen kopierte Noten, was dort vorher lag. Unter Windows und Linux ist der Weg derselbe, aber ungeprüft.

## DEC-0148: Taschenlampe, das Solo wirkt sofort

Bisher ließ das Solo die Noten der übrigen Zeilen aus dem Zeitplan weg, jeder Wechsel baute den Spieler neu. Zum Überstreichen der Zeilen ist das zu träge, und mit fremden Instrumenten begann die Musik jedes Mal neu. Jetzt kennt jede Note ihre Zeile (`Note::staff`), der Spieler führt immer alle Stimmen mit und blendet die dunklen Zeilen in 15 ms aus (`velin-audio/src/light.rs`). Die Zeilen stehen als Bits im `Desk`, der Audiothread liest sie ohne Sperre. So klingt ein gehaltener Ton sofort, wenn das Licht seine Zeile erreicht. Akkordsymbole schweigen im Solo wie bisher, der Klick bleibt.

Eine Audio Unit rechnet ein Instrument als Ganzes. Hat es mehrere Zeilen, bekommt sie nur die Tasten der hellen, und eine dunkel werdende Hand lässt los. Ein dort schon gehaltener Ton kommt erst mit dem nächsten Anschlag.

Im Fenster gilt: Was hell ist, klingt (`sheet.loud`, Anfrage `hear`). Vorrang hat das rote Rechteck, dann die Taschenlampe, dann das feste Solo. Die Lampe geht 180 ms nach dem Drücken von `S` an und nur beim Spielen, damit ein kurzer Druck weiter den Bogen setzt oder das Solo aufhebt. Tests `the_light_moves_between_staves_at_once`, `a_guest_with_two_staves_drops_the_dark_keys`, `solo_plays_single_staves`, `lightsStavesWhilePlaying`.

## DEC-0149: Layout je Ansicht, Seiten sparen, ein Layout für alle Stimmen

Partitur und Auszüge hatten bisher nur Größe, Ränder und Seitenfüllung. Jetzt speichert jede Ansicht zusätzlich Notenabstand, engsten Abstand, Takte je Zeile, gleichmäßige Verteilung, Länge der letzten Zeile, Einzug, Abstände von Systemen, Instrumenten und Zeilen, Systeme je Seite, unteren Rand und Kopfraum. Die Werte stehen wie die alten als Stilwerte in der Ansicht (`note.density`, `row.balance`, …), das Dateiformat ändert sich nicht. Ohne Angabe gilt das bisherige Bild.

Das gleichmäßige Verteilen behält die Zeilenzahl und sucht unter allen Umbrüchen den mit den ähnlichsten Zeilen (`balanced` in `velin-layout`). Gewünschte Umbrüche bleiben.

Seiten sparen (`editor/squeeze.rs`) misst Zwischenstufen vom jetzigen zum engsten Aussehen, ohne das Dokument zu berühren (`Lens::trial`), und nimmt durch Halbieren eine, deren lockerere Nachbarstufe nicht passt. Zuerst schwindet Luft, erst ab der Hälfte werden die Noten kleiner, höchstens auf 70 % ihrer Größe und nicht unter 60 %. Reicht das nicht, bleibt alles stehen und Vélin sagt es.

„Für alle Stimmen“ (`outfit`, `paging` mit `all`) schreibt in die Auszüge aller Instrumente, als ein Schritt für ⌘Z. `outfit` nimmt auch Papier, Schrift und Linien mit. Umbrüche, Lagen und eigene Kolumnentitel einer Stimme bleiben, die Partitur auch.

Die Obergrenze von acht Zeilen oder vier Systemen je Seite wächst jetzt mit kleineren Noten, größerem Papier und engeren Systemen. Bei A4 und 100 % ändert sich nichts, bestehende Ansichten mit kleineren Noten können weniger Seiten brauchen.

Ein Rechtsklick auf freien Raum der Seite öffnet deren Menü statt die nächste Note zu wählen. In einem gewählten Bereich bleibt das Menü der Auswahl. Tests in `squeeze.rs` und `laysOutEveryPart`.

## DEC-0150: Jeden Layoutwert eintippen, das ganze Blatt nutzen

**Datum:** 2026-12-26. **Status:** umgesetzt.

Alle Größen, Abstände und Ränder nehmen Zahlen mit bis zu zwei Nachkommastellen, im Layout-Fenster, unter „Seite einrichten“ und als Befehl (`/notengröße 87,5`). Gespeichert werden sie als gekürzter Bruch in denselben Stilwerten, das Dateiformat ändert sich nicht. Ältere Fassungen lesen einen krummen Wert als den üblichen. Nur Takte je Zeile und Zeilen je Seite bleiben ganz.

Die Grenzen sind weit: Notengröße 20 bis 400 %, Ränder ab 0 mm, Notenabstand 20 bis 1000 %, Zeilenabstand ab 5 %. Außerhalb endet der Wert an der Grenze und Vélin nennt sie. Zeilen und Zeichen weichen einander weiter aus, die oberste Zeile bleibt auf dem Blatt, und neben Rand, Namen und Einzug bleibt immer Platz für Musik.

Neu sind freie Blattmaße von 90 bis 1200 mm und „Unter der letzten Zeile“ (`page.tail`): Bisher blieben dort fest 84 Einheiten frei. Zeichen, die tiefer reichen, bekommen ihren Raum trotzdem. Ohne Angabe gilt das bisherige Bild.

Anhalten mit der Leertaste und Stoppen mit Esc lassen den Ausschnitt stehen, erst der Start sucht die Stelle. Tests `typed_values_keep_their_decimals`, `the_whole_sheet_can_be_used`, `laysOutEveryPart`, `pausesFollowsAndRestarts`.

## DEC-0151: Export für viele Dateien und Übefassungen je Musiker

**Datum:** 2026-12-26. **Status:** umgesetzt.

`exportPanel` ersetzt das Dateifenster als ersten Schritt. Mehrere Dateien liegen immer in einem neuen Ordner, vorhandene werden nie ersetzt. Noten entstehen im Fenster, Ton nacheinander im Hintergrund (`VelinBridge::record`), weil fremde Instrumente nur an einer Stelle spielen können. Ein Abbruch lässt fertige Dateien liegen und keine halben. Was ein Format nicht kennt, steht am Ende im Bericht.

Die Übefassung (`editor/practice.rs`, `velin-audio/src/front.rs`) hebt eine Stimme nicht nur über die Lautstärke hervor. Sie steht in der Mitte und näher (weniger Hall), die anderen sitzen links und rechts, etwas ferner und dunkler. 250 ms vor jedem Einsatz treten sie um 4,5 dB zurück und geben die Lage frei, in der man das Instrument erkennt. In Pausen ab einer Sekunde kommen sie wieder, damit man hört, was vor dem Einsatz geschieht. Ein Einzähler erklingt vor dem Stück und vor Einsätzen nach mindestens zwei Takten Pause. Panorama, das im Mischer schon gesetzt ist, bleibt. Der Wunsch gilt für genau eine Ausgabe (`practice`) und ändert weder Partitur noch Mischer.

Gemessen an einem Stück mit neun Instrumenten und 188 s: Die gewählte Stimme gewinnt im Median 10,8 dB Abstand zu den anderen, in ihren Pausen bleiben diese 2,2 dB unter dem Gesamtklang. Eine Datei entsteht in 2 bis 3 s (M1 Pro, Release). Mit dem Ohr ist das noch nicht beurteilt.

Der Ladebalken ist eine Notenzeile mit dem Anfang des Stücks. Er bewegt sich nur während des Exports und kurz danach, bei reduzierter Bewegung ohne Hüpfen. Tests `everybody_gets_an_own_mix`, `entries_are_counted_in`, `others_step_back_only_while_it_plays`, `exportsManyThingsAtOnce`.

## DEC-0152: Der Export läuft in einem eigenen Prozess

**Datum:** 2026-12-26. **Status:** umgesetzt. Ergänzt DEC-0151.

Bisher entstanden Seiten im Fenster, und während einer Tondatei war das Instrumentenfach belegt. Jetzt schreibt der Kern beim Start eine Kopie des Stands (`twin`, Klänge neben der Partitur mit vollem Ort), und Vélin startet sich selbst ohne Fenster mit `--pack` (`Pack.h`). Dieser Prozess hat eigene Instrumente, weniger Vorrang und keinen Eintrag im Dock. Er meldet Fortschritt zeilenweise als JSON und bricht ab, sobald seine Eingabe endet, also auch, wenn Vélin abstürzt. `exportCard` zeigt den Verlauf. Einzelne Ton-, Bild-, PDF- und Videodateien nehmen denselben Weg. Der Weg des Strichs im Video entsteht deshalb in `filmRows` statt in QML.

Gemessen an einem Stück mit neun Instrumenten (M1 Pro, Release, ohne Bildschirm): 20 Dateien in 35 s, größte Pause im Fenster dabei 13,6 ms, in Ruhe 13,2 ms. Der Start kostet einmal 34 ms. Der Exportprozess belegt rund 0,5 GB. Mit laufender Tonausgabe ist das noch nicht gemessen, hier stand kein Gerät bereit.

Verworfen: Ein zweiter Kern auf einem Faden desselben Prozesses, weil Fremdinstrumente dort den Hauptfaden brauchen und ein Absturz das Fenster mitnähme.

Tests `exportsManyThingsAtOnce`, `brushesOverBoxes`, `filmsTheScore`.

## DEC-0153: Pausen ändern ihre Länge wie Noten

**Datum:** 2026-12-26. **Status:** umgesetzt.

Ein Notenwert gilt der gewählten Pause. Füllt sie nur eine Lücke, bekommt sie dabei einen eigenen Einsatz (`resize` mit `rest`). Verlängert verdrängt sie, was im Weg steht, und ein Taktstrich teilt sie. Die Pause eines leeren Takts ist jetzt anklickbar und folgt dem Wert nur nach einem Klick auf sie selbst, sonst meint er wie bisher die nächste Note. In einer Auswahl mit Noten gilt der Wert nur den Noten. Tests `rests_change_their_length_like_notes`, `resizesRests`.

## DEC-0154: Satz und PDF nach dem Vorbild von MuseScore

**Datum:** 2026-12-26. **Status:** umgesetzt. Weicht auf Wunsch des Nutzers von L02, L03 und L04 ab.

Der Nutzer hat dieselbe Stimme aus MuseScore und Vélin verglichen: Vélin setzte zu weit, Köpfe wirkten krumm, Mehrtaktpausen endeten mitten im Takt. Die Sollwerte stammen jetzt aus zwei PDFs von MuseScore, nachgemessen in Linienabständen (sp).

- **Abstände:** Die Breite eines Takts folgt immer seinen Noten. Die Grenze von vier Takten je Zeile und die gleichmäßige Teilung ruhiger Zeilen entfallen (`page.bars` begrenzt weiter). Vom Taktstrich zur ersten Note 1,25 sp, hinter der letzten 1,5 sp, nach Vorzeichen 2,5 sp, nach der Taktart 2 sp. Ein leerer Takt ist so breit, dass sechs in eine Zeile passen. Neben Hilfslinien bleibt ein Vorzeichen frei.
- **Seite:** 117 statt 142 Einheiten zwischen zwei Systemen, höchstens 12 (eine Zeile) oder 6 (mehrere) je Seite. Ohne eigenen Wert füllt sich eine Seite, wenn unten höchstens 30 % frei sind (L04 nennt dieselbe Schwelle).
- **Hälse und Balken:** Hals 0,1 sp, am Ansatzpunkt des Kopfs statt daneben, Länge 3,5 bis 2,5 sp. Balken fallen um einen Viertelabstand je Tonschritt, enden senkrecht und bündig mit den Hälsen und nie mitten in einem Zwischenraum.
- **Bögen:** Haltebögen gehen über oder unter den Köpfen von Mitte zu Mitte und werden zur Mitte hin dicker. Akzente weichen ihnen aus. Kurze Bindebögen sind flacher.
- **Mehrtaktpausen:** Der Balken reicht bis 1,25 sp vor beide Taktstriche und ist 0,7 sp dick (L03: 6 sp breit). Dynamik und Gabeln teilen den Block nicht mehr.
- **Dynamik** steht 2 sp höher, also näher an ihrer Zeile.
- **Vorschläge** bekommen keinen Bogen mehr von selbst. MuseScore setzt ihn auch nicht, ein eigener bleibt möglich.
- **PDF:** `Plate` erkennt Notenzeichen und gerade Linien in den gezeichneten Umrissen. Zeichen werden Text der eingebetteten Bravura, Linien werden Striche, der Rest bleibt Fläche. Alles ist rein schwarz statt dunkelgrau, denn Grau rastert ein Drucker. Dieselbe Stimme braucht 77 statt 250 KB.

Ergebnis an der Stimme des Nutzers: eine Seite mit denselben Zeilenanfängen wie MuseScore (1, 11, 17, 25, 31, 36, 58, 63, 68). Bravura bleibt die Notenschrift (L02), MuseScore nimmt Leland.

Folge: Bestehende Partituren brechen neu um und brauchen meist weniger Seiten. Eigene Umbrüche und eigene Werte im Layoutfenster gelten weiter.

Tests `stems_shorten_outside_the_staff`, `beams_follow_the_notes_and_sit_on_the_lines`, `a_gathered_rest_fills_its_bar`, `accidentals_stay_clear_of_ledger_lines`, `changes_and_signs_keep_blocks_apart`, `printsSharpNotes`.

### DEC-0155 · Ansichten und Stimmen mit einer Taste wechseln

- Datum: 2026-12-26. Auf Wunsch des Nutzers.
- `F` wechselt zwischen Seite und Fortlaufend, `P` schaltet die Druckprobe, `Tab` und `⇧Tab` gehen von der Partitur durch die Stimmen. Tab durchläuft dafür keine Akkordköpfe mehr.
- Schreiben Buchstaben Noten, bleibt `F` der Ton. Der Knopf `lettersButton` schaltet das Tippen von Noten ab, die Einstellung überdauert das Beenden.
- Beim Wechsel bleibt die gesehene Stelle stehen, die Auswahl beim Wechsel der Ansicht auch. Eine Aufnahme sperrt die Tasten.
- Die Bewegung zeigt ein Standbild der alten Ansicht über der neuen, höchstens 0,3 Sekunden. Ohne Animationen entfällt sie. Die nächste Taste zieht einen wartenden Wechsel vor.
- Die Probenmarke heißt Übemarke wie in MuseScore und steht in der Palette „Text“ vorn. Die alten Namen finden sie weiterhin.
- Fehler behoben: Atempausen mit eigener Länge brachen das Einlesen von MuseScore-Dateien ab.
- Tests: `switchesViewsByKey`, `breaths_keep_their_length`.

### DEC-0156 · Bläser stoßen sauber, Gezogenes bleibt liegen

- Datum: 2026-12-26. Auf Wunsch des Nutzers, zuerst an der Trompete aufgefallen.
- Schnelle Töne ohne Punkt spielten bei Bläsern unter 0,13 s die Staccato-Aufnahme, heller und mit 0,3 s Ausklang. Sie spielen jetzt dieselbe Aufnahme wie lange Töne. Staccato gibt es nur noch auf Wunsch, etwas leiser und weicher.
- Ein gestoßener Ton endet, bevor der nächste anspricht. Der Nachhall wächst mit der Dauer des Tons. Bögen und Streicher bleiben unverändert.
- Gemessen an Trompeten-Sechzehnteln: Der vorige Ton lag 2 bis 4 dB unter dem laufenden, jetzt 17 bis 21 dB. Das Urteil nach Gehör steht aus.
- Nach dem Ziehen erscheint der neue Stand ohne Bewegung (`hush`, `still`). Vorher glitt das Objekt von seinem alten Platz noch einmal ans Ziel.
- Tests: `fast_winds_do_not_run_into_each_other`, `dropsWithoutJumping`.

### DEC-0157 · „Vorn“ im Mischer, Leisten in freier Größe

- Datum: 2026-12-26. Auf Wunsch des Nutzers.
- Jedes Instrument hat neben Stumm und Solo den Knopf „Vorn“. Er nutzt dieselbe Bühne wie die Übefassung, hörbar auch mitten im Spielen: `Stage` hält Einsätze und Lagen aller Züge bereit und blendet beim Wechsel 60 ms. Rechtsklick wählt dezent, deutlich oder stark (50, 100, 160 %) und schaltet zugleich ein.
- Vorn steht immer nur ein Instrument, denn alle anderen treten für es zurück. Stumm und Solo gehen vor.
- In der Einzelstimme steht ihr Instrument von selbst vorn. Das gehört zur Ansicht: Abschalten gilt, bis die Stimme gewechselt wird, die Partitur und jede Audioausgabe behalten den geschriebenen Mischer. Auszüge aus mehreren Instrumenten folgen dem Mischer der Partitur.
- In der Datei stehen `front` und `front_depth` am Mischerzug, beide nur bei Abweichung von der Vorgabe.
- Paletten, Eigenschaften und Mischer lassen sich am Rand ziehen (`Edge`). Das bisherige Maß ist das kleinste. Neben den Leisten bleiben dem Blatt mindestens 280 Punkte, der Wunsch überlebt ein zu kleines Fenster.
- `⌘E` öffnet das Exportfenster.
- Tests: `it_steps_up_and_back_while_playing`, `one_instrument_stands_in_front`, `a_part_stands_in_front_of_itself`, `putsOneInstrumentInFront`, `resizesPanels`.

### DEC-0158 · Beim Abspielen in die Zeile klicken und springen

- Datum: 2026-12-26. Auf Wunsch des Nutzers.
- Läuft die Musik, folgt eine blassgraue Scheibe mit Abspielzeichen dem Zeiger über freie Stellen einer Notenzeile (`HopDisc`). Über Noten, Pausen, Zeichen und Text weicht sie, dort wählt ein Klick wie bisher. Mit Zusatztaste, beim Schreiben, Ziehen und beim Solo mit `S` erscheint sie nicht.
- Ein Klick springt zum nächsten Einsatz. Er wählt an dieser Stelle nicht mehr den ganzen Takt; in der Pause und nach dem Stopp bleibt das so.
- Zwei Arten im Tempomenü und als `/sprung sofort` oder `/sprung im takt`, Vorgabe sofort. „Im Takt“ heißt: Die Musik läuft weiter, bis sie im Takt an derselben Stelle ist wie das Ziel, also höchstens etwa einen Takt lang. Ist der laufende Takt dafür zu kurz, zählt der nächste.
- Der neue Spieler wird vorher bereitgelegt und löst den alten auf den Frame genau ab (`PianoOutput::leap`). Gezählt werden gespielte Ticks (`velin_player_travelled`), daher stimmt der Zeitpunkt auch über Wiederholungen und Schleifen hinweg. Der Audiothread rechnet nur und reserviert nichts.
- Eine Änderung an den Noten, Stopp oder ein neuer Klick heben einen wartenden Sprung auf. Fremde Klangerzeuger gehören nur einem Spieler, mit ihnen beginnt die Musik am Ziel neu und nicht auf den Frame genau.
- Das Tempomenü lässt sich beim Abspielen öffnen. Was erst ab dem nächsten Start gilt, ist dort so lange grau.
- Tests: `a_loop_goes_on_counting_over_its_seam`, `hopsWhilePlaying`, `leapsInTime`, am Gerät und lautlos `VELIN_DEVICE=1 … leapsOnTheDevice`. Gemessen auf dem M1 Pro: im Takt unter 0,1 ms Abweichung, sofort nach rund 22 ms.

### DEC-0159 · Selbst blättern löst das Bild vom Strich

- Datum: 2026-12-26. Auf Wunsch des Nutzers, ersetzt die Schonfrist von 1,5 Sekunden.
- Wer beim Abspielen scrollt, zoomt, blättert oder etwas bearbeitet, behält seinen Ausschnitt (`roaming`), ohne Zeitgrenze und auch über eine Pause hinweg. Ein neuer Start zeigt den Strich wieder.
- Ruht das Bild seit einer Viertelsekunde, folgt es wieder, sobald sich der Strich von allein hineinbewegt, es verlässt oder in ein nicht ganz sichtbares System wechselt. Beim Mitlaufen in der langen Zeile zählt statt des Hineinlaufens sein üblicher Platz (35 % der Breite) oder die Mitte. Bis zu diesem Platz gleitet das Bild weich (`drift`), ebenso nach einem Sprung per Klick.
- Die Scheibe am Zeiger aus DEC-0158 ist jetzt ein kleiner Strich in der Notenzeile. Wartet ein Sprung „im Takt“, wird er zum Kreis mit Ring und danach wieder zum Strich. Beim sofortigen Sprung gibt es nichts zu warten, also auch keinen Kreis.
- Tests: `letsTheViewRoam`, `hopsWhilePlaying`.

### DEC-0160 · Stichnoten, Vorzeichen von Hand und Klammern mit Griffen

- Datum: 2026-12-26. Auf Wunsch des Nutzers, ausgelöst durch eine Datei aus MuseScore.
- Stichnoten sind ein Merkmal des Notenbilds (`small` am Einsatz oder am einzelnen Kopf), 70 % groß wie in MuseScore. Sind alle Köpfe klein, gilt der ganze Einsatz, mit Hals, Balken, Fähnchen und Punkten. Sie klingen, bis `silent` sie stumm schaltet. Format, MusicXML, MEI und MuseScore tragen beides.
- „Kreuz“, „Be“ und „Auflösungszeichen“ in Suche und Palette setzen den Ton und zeigen das Zeichen vor der Note immer. Die Symbole gleichen Namens über der Note stehen nur noch im Fenster „Symbol …“. Tasten und Werkzeugleiste ändern wie bisher nur den Ton. An einer gewählten Verzierung mit Nebennote gilt das Vorzeichen dieser.
- Klammern enden an Taktstrichen, deshalb rasten ihre Griffe dort ein. Was am selben Strich beginnt oder endet, geht mit, spätere Klammern weichen aus. Ein Aufbau, der sich nicht spielen lässt, wird abgelehnt.
- „a tempo“ aus MuseScore ist die Rückkehr, nicht die 120, die dort in der Datei steht. Es führt auch ohne laufenden Tempoverlauf vor die letzte Änderung.
- Instrumentenwechsel kommen aus MuseScore mit eigener Aufschrift, Klang und Transposition und gehen dorthin zurück. Vélin wechselt am Taktanfang. Ein Wechsel mitten im Takt, vor dem schon etwas klingt, gilt ab dem nächsten Takt und steht im Bericht.
- Tests: `small_notes_changes_and_a_tempo_come_and_go`, `cue_notes_shrink_whole_chords_or_one_head`, `endings_are_dragged_from_bar_to_bar`, `setsSignsCuesAndEndings`.

### DEC-0161 · Ansichten auf Vorrat

- Datum: 2026-12-26. Auf Wunsch des Nutzers: Der Wechsel zwischen Partitur und Stimmen soll nicht stocken, vor allem nicht beim Abspielen.
- Kurz nach einem Wechsel oder einer Änderung setzt der Kern die nächsten beiden Stimmen, die vorige und die andere Darstellung (`F`) auf einem eigenen Thread aus einer Kopie des Stücks. Das Blatt zeichnet sie auf einem zweiten Thread. Gezeigtes bleibt ebenfalls liegen. Der Wechsel selbst nennt nur noch eine Nummer.
- Der Vorrat ist begrenzt (16 Ansichten im Kern, 12 im Fenster) und gilt nur für denselben Stand des Stücks. Jede Änderung verwirft ihn. Fehlt eine Ansicht, entsteht sie wie bisher beim Wechsel. Ist alles gesetzt und abgeholt, läuft nichts weiter.
- Der Weg des Abspielstrichs entsteht nur noch für die Takte um ihn herum, nicht für die ganze Endloszeile.
- Tests: `views_kept_or_foreseen_equal_fresh_ones`, `a_view_the_window_still_holds_is_only_named`, `readiesViewsAhead` (Bild und Zustand gleichen einer frischen Zeichnung), `keepsThePlayheadMoving`.

### DEC-0162 · Einstellen beim Abspielen, Speichern nebenher, ruhiger Stimmwechsel

- Datum: 2026-12-26. Auf Wunsch des Nutzers.
- Übetempo, Metronom und Wiederholungen wirken sofort. Ein neuer Spieler löst den laufenden wie nach einer Änderung der Noten an derselben Stelle ab. Damit er im selben Durchgang bleibt, zählt `Player::elapsed` in der Zeit des normalen Tempos. In der Pause gilt die Änderung beim Weiterspielen. Fremde Instrumente beginnen an der Stelle neu. Schleife und Vorzähler gelten weiter erst ab dem nächsten Start.
- Das Metronom hat acht Klänge. Alle werden vor dem Abspielen berechnet, es gibt keine Aufnahmen und keine neuen Lizenzen. Die Wahl ist eine Einstellung des Programms und gehört nicht zum Stück. Sie gilt auch für Übefassungen.
- Gespeichert wird auf einem eigenen Thread aus dem Stand vom Beginn (`writing`, `written`). Was währenddessen geändert wird, gilt weiter als ungesichert und bleibt im Journal. Schließen oder Öffnen wartet auf das Ende. Der grüne Punkt erscheint erst, wenn die Datei steht, bei einem Fehler nie. `save` speichert weiter in einem Zug.
- Am Fensterrand lugen geschlossene Paletten und Eigenschaften 44 px hervor, ein Klick öffnet sie. Das Blatt weicht erst der offenen Leiste. Zuerst gleitet nur ein leichter Streifen, die Leiste selbst entsteht dahinter, wenn er steht. Solange er zu sehen ist, zählt auf dem Mac auch ein Klick auf dem Fensterrand für ihn, Ziehen ändert dort weiter die Fenstergröße (`Top::brink`).
- Zwischen Partitur und Stimmen bleiben Notengröße und Stelle: Der Strich, sonst die gewählte Stelle, sonst die Mitte des Fensters steht danach an derselben Stelle im Fenster, auch wenn das Blatt dafür seitlich versetzt liegt. Das neue Blatt ist sofort da und rastet in etwa 150 ms um diese Stelle ein, ohne Überblendung (auf Wunsch des Nutzers statt des zuerst gebauten Verblassens). Wer nicht selbst blättert, findet die Partitur nach einer Runde wieder, wie er sie verlassen hat. Druck- und Endlosansicht wechseln wie bisher. Eine Pause übersteht den Wechsel.
- Tests: `a_new_tempo_goes_on_in_the_same_round`, `the_metronome_has_several_sounds`, `every_sound_is_short_and_clean`, `edits_during_saving_stay_unsaved`, `a_failed_save_says_so_once`, `staysInPlaceBetweenParts`, `retunesWhilePlaying`, `savesAside`, `peeksPanels`.

## 2. Offene Entscheidungen

Diese Liste führt offene, teilweise gelöste und abgeschlossene Punkte. Gelöste Punkte bleiben zur Nachvollziehbarkeit stehen. Eine Umsetzung darf offene Punkte nicht durch eine stille Annahme vorwegnehmen.

| ID | Thema | Betroffene Bereiche | Status | Begründung / Nächster Prüfschritt |
|---|---|---|---|---|
| OPEN-001 | Crate-/Target-Struktur und Build-Werkzeuge | P01, P0.4 | `RESOLVED` | Durch DEC-0010 (Crates/Ownership) und DEC-0011 (Toolchain/Build) entschieden. |
| OPEN-002 | C-ABI-Vertrag und Versionierung | P01, P02 | `PARTIAL` | ABI v1 für Metadaten durch DEC-0012 festgelegt. Handle-, Puffer-, Fehler- und Threadvertrag für veränderliche Sitzungen bleiben P0.7. |
| OPEN-003 | Qt-Quick-Rendererintegration und Textshaping | P01, P02, L01–L04 | `OPEN` | Die Spezifikation nennt Szenengraph, Glyphenatlas und Pfade, nicht die konkrete Einbindung. Vergleich mit C-ABI-Grenzen, Renderthread-Regeln und CPU-Referenzweg steht aus. |
| OPEN-004 | Konkrete Audio-Backends und Gerätemodell | W08, W09, P03 | `OPEN` | Zielplattformen sind benannt, konkrete Backends/Lizenzen noch nicht. Plattform-Backends, Latenz- und Geräteausfallkonzept in P0.5/E10 prüfen. |
| OPEN-005 | VST3-SDK, Hilfsprozessmodell und Zustandssicherung | W07, W09, P01 | `PARTIAL` | Audio-Unit-Instrumente samt gespeichertem Zustand laufen seit DEC-0050 im eigenen Prozess. Verortung in `velin-audio` (W07) ist durch DEC-0010 geklärt; SDK-Lizenz, Scans, Latenzausgleich und Ersatzverhalten sind zu entwerfen. |
| OPEN-006 | Fontdateien, Lizenzen und Packaging | U01, V04, A01 | `RESOLVED` | Durch DEC-0014: Dateien, SHA-256 und OFL-Texte im Projekt; Registrierung in Qt. Qt-/Bundle-Packaging bleibt OPEN-012. |
| OPEN-007 | Referenz- und Altformat-Testkorpora | X02, MS-282–MS-301, MS-314–MS-316 | `OPEN` | Die Spezifikation nennt Formate und Beispielinhalte, nicht die konkreten Dateien. Lizenzierte Dateien mit Erwartungswerten und Prüfsummen in P0.5/P0.8 anlegen. |
| OPEN-008 | Feld- und Befehlsregister: Schema und Codegenerierung | X01, P01, P0.7 | `OPEN` | Die Pflichtinhalte sind beschrieben; Darstellung und Werkzeuge sind offen. Schema, Beispiele und Roundtrip-/Validierungstests in P0.7 festlegen. |
| OPEN-009 | Testorchestrierung und Nachweisablage | R03, P0.9, P7 | `PARTIAL` | CTest, Skripte und Registervalidierung existieren (DEC-0011/0015). Vollständige Testfall→Datei→Kommando→Nachweis→Verantwortlichkeit-Zuordnung, Plattformkopplung und Produktnachweise fehlen. |
| OPEN-010 | Triage auffälliger Inventarkennungen | A03, R04 | `OPEN` | Das Inventar enthält z. B. die Kennung `a-bass-clarinet-bass-clef)` mit schließender Klammer sowie interne Aktionen und Informationsseiten. Gegen den festgelegten Referenzstand prüfen, nicht raten. |
| OPEN-011 | Sitzungs-/Einstellungsablage pro Plattform und Gerät | X01, B05, U03 | `OPEN` | Lokale Speicherung ist gefordert; Ort und Format sind zu bestimmen. Konzept ohne Musikduplizierung und ohne Dokumentengeheimnisse in P0.7. |
| OPEN-012 | Paketierung und Update-Rückhaltung | A01, P8 | `OPEN` | Offline-Installation ist gefordert; Update-Mechanismus und Distributionsform sind nicht spezifiziert. Nichts implementieren, was Anmeldung, Netzwerkstart oder automatische Updates vorwegnimmt. |
| OPEN-013 | QML-Cachegen und Laufzeitperformance bei Reproduzierbarkeit | P01, P03, E14 | `OPEN` | DEC-0013 deaktiviert Cachegen für bitgleiche Builds. Eine spätere Aktivierung muss den Reproduzierbarkeitsnachweis und die Laufzeittests erneut bestehen. |
| OPEN-014 | Windows-/Ubuntu-Toolchains und Testsysteme | P04, P07, E16 | `OPEN` | Etappe 1 wurde unter macOS 27 ausgeführt. Windows 11 x64 und Ubuntu 24.04 x64 (Wayland/X11) sind nicht verfügbar. |
| OPEN-015 | Nativer P03-/`.velin`-Writer und Fixture-Konvertierung | P03, X01, E02/E03 | `PARTIAL` | Der Generator schreibt weiterhin das Testkit-Format. Ein vorläufiger `.velin`-Writer/Reader existiert seit Etappe 3 (DEC-0020, Commit `d6feaa7`); endgültiger Feldvertrag, read-only Öffnen, Migrationen, Asset-/Fremdblöcke und eine native P03-Fixturesuite fehlen. |
| OPEN-016 | D01-Modellfelder für Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren und Sicht-Layout | D01, N02/N03, L01–L04, W02/W03/W08 | `RESOLVED` | Durch DEC-0019 in Etappe 2 nachimplementiert: Stil-/Ressourcen-/Mixermodelle, Zeit-/Formspuren, Instrumentenwechsel- und Zeilenspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte sind vorhanden und getestet. Die fachliche Auswertung in L/W bleibt spätere Etappenarbeit. |
| OPEN-017 | Automatische Sitzungssicherung, Journalanbindung und Wiederherstellungsoberfläche | X01-03, D05-03, P01 | `PARTIAL` | Durch DEC-0033 weitgehend gelöst: Hintergrundsicherung, Kadenz, Abbruchtests und Auswahl im Desktop. Offen sind „Vergleichen“, Lesemodus für einen zweiten Schreiber, Ordneraktualisierung sowie Windows und Ubuntu. |

## 3. Umgang mit Widersprüchen

1. Widerspruch an der engsten zuständigen Spezifikationsstelle feststellen.
2. Betroffene IDs und kleinste reproduzierbare Handlung notieren.
3. Keine stillschweigende Auslegung; betroffene Freigabe sperren.
4. Wenn eine Fortsetzung ohne Entscheidung zulässig ist, unabhängige Bereiche weiterführen.
5. Beschluss hier mit Datum, Status, Folgen und neuem Test erfassen.
6. Erst danach Implementierung und Testfall anpassen.

Ein Beschluss darf keine Spezifikationsregel verstecken. Er muss die Abweichung ausdrücklich benennen und begründen.
