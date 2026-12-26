# DEVELOPMENT_STATUS.md — Tatsächlicher Projektstand

## Klangbibliothek und Summen-Limiter · 26. Dezember 2026

Die vierte Bank, neue Artikulationen und die korrigierte Konzertgitarre sind mit dem wählbaren Summen-Limiter unter macOS geprüft. Details zu den Teilumfängen von REQ-W04-01, REQ-W07-01 und REQ-W08-01 stehen bei DEC-0129a und DEC-0129b und in TESTING.md. Die Freigabestufen bleiben unverändert.

## Aktueller Stand · 24. Dezember 2026

Transponieren mit Vorschau ist im Klaviereditor umgesetzt. Umfang, Lücken und nächster Schritt stehen nur noch im ersten Abschnitt von `SESSION_HANDOFF.md`.

## Noten kopieren und skaliert einsetzen · 24. Dezember 2026

D05 im Klaviereditor. PianoClip in velin-command übernimmt eine Auswahl einer Hand samt Pausen, Abständen, Tonhöhen und Punktierung in die interne Zwischenablage. Einsetzen skaliert wahlweise 1:2 oder 2:1, prüft freie Zeit und Taktgrenzen und erhält die Zwischenablage auch bei Dokumentwechsel. R wiederholt unabhängig davon. Die Oberfläche unterstützt Umschalt-Klick, Umschalt-Pfeile und den Inspektor. Ausdruck, Beziehungen, mehrere Stimmen und Systemzwischenablage bleiben offen. Keine Leistungsmessung. Nächster Schritt ist Transposition mit Vorschau.

## Mehrseitige Klavierpartituren · 24. Dezember 2026

Neu führt durch Titel, Länge und Taktart. Die Qt-Oberfläche und die Rust-Fassade verarbeiten 1–256 Takte. Mehrere Takte einfügen ist ein einzelner CommandGroup-Schritt. Leere Takte ab dem zweiten sind entfernbar. ScorePage zeichnet vier Systeme pro Seite, hält die Textur auf Fensterhöhe plus Reserve und exportiert alle Seiten als PDF oder ein vertikales SVG. Feste Umbrüche, ein System mit maximal vier Takten, keine P03-Messung. Nächster Schritt ist D05 mit Kopieren und skaliertem Einsetzen.

## Taktwechsel und Punktierung · 24. Dezember 2026

Gemeinsames Achtelraster für Editor, Notensatz und Wiedergabe. Die Taktvorschau deckt „Taktzahl halten“ ab. Unterstützt sind Nenner 2, 4 und 8 bis zwölf Achtel sowie additive Gruppen mit gleichem Nenner. Die Oberfläche blockiert Überhänge und bietet „Zeiten erhalten“ noch nicht an. Punktierte Ganze, Halbe und Viertel sind möglich.

## Arbeitsstand vom 23. Dezember 2026

Etappen 3 bis 7 in Arbeit. Erste Teilfunktionen aus 9, 10 und 12 für den Klaviereditor integriert. Ausdruckszeichen sind im Editor über / erreichbar. Dynamik gilt für beide Hände, Tempo global und Fermaten je Zeile. P0 bleibt offen. Der Qt-Editor arbeitet über ABI 3 mit derselben Rust-Befehlssitzung wie die Kerntests. Auf macOS gibt es eine synthetische Vorschau, Wiedergabe mit Zeitplan, Pausieren und WAV-Ausgabe. Die erste bearbeitbare Ansicht zeigt Klavier mit 16 Takten in 4/4. Bedienung siehe README. D04 teilt überhängende Akkorde und Pausen bei darstellbaren Grenzen und bindet jeden Kopf. Angeschnittene Teilungsgruppen bleiben gesperrt.

Titel und Komponist lassen sich unabhängig vom Dateinamen bearbeiten. Die Ansichten Seite, Fokus und Druckprobe greifen auf dieselbe Sitzung zu. Das Beispiel `build/Beispiele/Morgenlicht.velin` entstand im Qt-Integrationstest. Es lässt sich über Öffnen laden. Die Beispielausgaben gehören zu den lokalen Build-Artefakten. Hinweise zur Reproduktion stehen in TESTING.md.

Nächste Schritte sind variable Taktbreiten, vollständige Eingabe nach B02 und die Wiederherstellung im Fenster. Die erste Ansicht verwendet noch ein festes Achtelraster, synchrone Dateizugriffe und einen gemeinsamen Vektorzeichenweg für Bildschirm, PDF und SVG. velin-layout plant pro Zeilentakt Köpfe, Vorzeichen, Hälse, Balken und sichtbare Pausen. Qt puffert die Glyphenpfade. Reine Zeigerbewegung aktualisiert nur die Vorschau. Die Bildschirmtests ersetzen keine Abnahme nach V04.

## Historische Zwischenstände vor dem Klaviereditor

## Nachprüfung · 473e58a

Etappe 1 und Modellkern von Etappe 2 nachgeprüft und verbessert. Umgebungsauflösung, Fixturevergleich, Validierung beim Einlesen und Berechnung verschachtelter N-tolen korrigiert. 9/9 CTest-Gruppen bestanden. Vollständiger Prüflauf in separater Kopie erfolgreich, im Arbeitsbaum vier Clippy-Befunde im angefangenen D04-Paket. Siehe TESTING.md. P0 bleibt offen. Nächster Arbeitsschritt bleibt Etappe 3, D04-01 im vorhandenen Entwurf fortsetzen.

## 1. Kurzstatus

| Frage | Antwort |
|---|---|
| Wurde die vollständige Spezifikation gelesen? | Ja: `00-Start.md`, `Velin-Bauplan.md` einschließlich aller Fachkapitel, Matrix, Inventar und Einzelkapitel; V01–V03 wurden gesichtet. |
| Ist das dauerhafte Projektgedächtnis eingerichtet? | Ja; es wurde für Etappe 1, Etappe 2 und den Etappe-3-Zwischenstand aktualisiert. |
| Gibt es Anwendungscode? | Ja: Rust-Workspace mit 21 Crates, D01/D02-Modellkern, Revisions- und Befehlssitzung (`velin-document`, `velin-command`), nativer Persistenz (`velin-format`) und Sitzungskoordination (`velin-session`); Qt-6.8.3/C++20-Fassade, minimale Qt-Quick-Diagnoseanwendung, C-ABI v1. Keine Musik-Bedienoberfläche und keine Anbindung der neuen Kernschnittstellen an die Qt-Anwendung. |
| Wurde kompiliert und gestartet? | Ja: Debug-/Release-Builds und CTest aus Etappe 1/2, native/Offscreen-Starts der Diagnoseanwendung und Qt-Rust-Integrationstest. Nach den Etappe-3-Änderungen: `cargo test --workspace` und gezieltes Clippy bestanden; vollständige `check.sh`-, Release- und Reproduzierbarkeitsläufe stehen noch aus. |
| Wurden Produkttests ausgeführt? | Nein. Ausgeführt wurden Infrastruktur-, Unit-, Integrations-, Eigenschafts- und Fixturetests, neu auch Befehls-, Format- und Sitzungsreihen. Kein MS-, NT- oder W10-Produktfall wurde ausgeführt. |
| Wurden Leistungsmessungen durchgeführt? | Ja: Entwicklungsmikrobenchmarks aus Etappe 1 sowie Modellaufbau/-validierung S/M/L mit Peak-RSS aus Etappe 2. Der 100.000-Änderungen-Test ist ein Korrektheitsnachweis, kein Leistungsbenchmark. Keine P03-, UI-, Layout-, Audio- oder Produktspeichermessung. |
| Ist P0 abgeschlossen? | Nein. P0.1–P0.3 sind erledigt; P0.4, P0.8 und P0.9 sind teilweise erledigt; P0.5–P0.7, P0.10 und die vollständige Fassung offen. |
| Ist P1 begonnen? | Als Freigabestufe nein; das P0-Gate ist offen. Die ausdrücklich beauftragte Etappe 3 enthält Teilkomponenten des P1-Kerns (Befehle, Undo/Redo, Journal), aber keine P1-Abnahme. |
| Ist Etappe 2 umgesetzt? | Ja: D01 vollständig und D02-Modellkern nach DEC-0017 und DEC-0019. Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte sind Teil des Modells; ihre fachliche Auswertung folgt in L/W. |
| Ist Etappe 3 begonnen? | Ja, ausdrücklich beauftragt und **in Bearbeitung**. Vorhanden sind Revisions-/Befehlssitzung, Undo/Redo, erste Befehle, einfache Taktteilung/-verbindung, konservative Zeiterhalt-Umverteilung mit Ausgleichstakt, konservatives „Taktzahl halten“, natives `.velin`-Format, atomare Sicherung mit Rotation, Journal/Recovery, automatische Sitzungsjournalisierung, exklusive Neuanlage, Kopien, Speichern wiederhergestellter Kopien und Recovery-Metadaten. D03–D05 und X01 sind nicht vollständig; die Qt-Anwendung bindet die Schichten noch nicht an. |
| Gibt es ein lokales Git-Repository? | Ja, Branch `main`, kein Remote. |

## 2. In dieser Sitzung tatsächlich umgesetzt

Arbeitspaket: **Etappe 3 · Bearbeitung, Undo und Speicherung** (ausdrücklich beauftragt; Zwischenstand, nicht abgeschlossen).

- `velin-document`: monotone `Revision` mit Überlaufschutz, `DocumentSnapshot` mit unveränderlichem `Arc<Document>`.
- `velin-command`: `DocumentSession` als einziger Schreiber je Dokument; Revisionsprüfung, Validierung vor Veröffentlichung, atomarer Rollback bei Fehlern, Vergiftungszustand bei fehlgeschlagenem Rollback.
- Undo/Redo über inverse Befehle mit Wiederherstellung von Auswahl und Cursor; neue Änderung verwirft den Wiederholungszweig; Dirty-Zustand aus Inhaltsgleichheit. `from_saved` übernimmt geladene Revisionen.
- Erste Befehle: Ereignis einfügen/löschen, Notenwert/Punkte ändern, Kopfhöhe ändern, Akkordkopf hinzufügen/entfernen sowie Takt einfügen/löschen (mit letzter-Takt-Regel, Auswahl-/Cursorbereinigung und Validierungsschutz). Die vollständigen D04-/D05-Befehle (Überschreiben, Taktart/Umverteilung, Zeitabschnitt, Zwischenablage, Transposition) fehlen.
- `ChangeMeasureSignatureCommand`: ändert die nominelle Taktart allein („Nur Aussehen“ auf Taktebene) oder setzt nominale Taktart und wirksame Länge gemeinsam; Validierung verhindert Kürzungen mit überhängenden Ereignissen. Die eigentliche „Zeiten erhalten“-Umverteilung, Mengenoperationen, Gültigkeitsmodi und Vorschau fehlen.
- `SplitMeasureCommand`/`JoinMeasureCommand`: teilen einen Takt an einer expliziten inneren Grenze in 1/4 + 3/4 (MS-087-Fall) und verbinden kompatible Folgetakte zurück. Ereignisse, Zeitanker, Sichtumbrüche, Auswahl und Cursor werden umgezogen; überquerende Ereignisse und inkompatible Randdaten werden vor der Änderung abgelehnt. Die automatische Zerlegung überhängender Noten/Teilungen mit Haltebögen fehlt (DEC-0023).
- `RedistributeMeasuresCommand`: konservative Kernform von „Zeiten erhalten“ (DEC-0024) mit exakter neuer Taktfolge, Ausgleichstakt (`Measure.compensation`), Takt-ID-Wiederverwendung, Ereignis-/Anker-/Auswahl-/Cursorumzug, Vorschau und Undo/Redo. 4/4+4/4 → 3/4, 3/4, 2/4 sowie 4/4 ab Takt 2 → 3/4 sind getestet; überquerende Ereignisse, geschnittene Teilungen, Abschnitte und Sondergrenzen werden abgelehnt. Automatische Noten-/Pausenteilung mit Haltebögen und Fragmentierung alter Teilungen fehlen; „Taktzahl halten“ ist als konservativer Bereichsbefehl vorhanden (DEC-0025).
- `SetTimeSignatureKeepCountCommand`: konservativer Bereichsbefehl für „Taktzahl halten“ (DEC-0025). Taktzahl, IDs, Inhalte und Randdaten bleiben; die neue Signaturlänge wird gesetzt und Ausgleichsflags werden entfernt. Überhängende Ereignisse, Anker oder Sichtumbrüche sowie Auftakt-/Ungemessen-/Verborgene-Dauer-Takte sperren vor der Änderung. Pausenauffüllung und UI fehlen.
- 25 Integrationstests in `velin-command`, darunter Verifikation ungültiger Befehle, Revisionskonflikte, Dirty-Nachführung, Takt-Einfügen/-Löschen, Taktart-/Taktlängenänderung, Taktteilung/-verbindung, Zeiterhalt-Umverteilung, „Taktzahl halten“ mit Undo/Redo sowie **100.000 Änderungen mit vollständigem Undo/Redo**.
- Serde für `Rational64`, `ObjectId` und die Modelltypen; Formatrundlauf rekonstruiert das vollständige Dokument.
- `velin-format`: kanonisches JSON/NFC/LF, Manifest mit Version/Dokument-ID/Revision/Satzreihenfolge/Pfaden/Längen/SHA-256, ZIP64 und Ordner auf demselben Aufbau, 32-Takt-Musikblöcke, getrennte Stil-/Sichtdateien und Mixer.
- `save_velin`: temporäre Datei, erneutes Lesen/Validieren, atomarer Austausch, Prüfung der erwarteten Vorfassung, fünf rotierende Sicherungen; Ordner werden nur als neue Ziele geschrieben.
- Journal: kanonische Dokumentstände mit Sequenz, Basis-Prüfsumme, Länge und Prüfsumme; Synchronisierung je Eintrag; Recovery liefert den letzten vollständigen gültigen Stand bis zum ersten ungültigen/unvollständigen Block.
- Neue Lizenzen: `flate2`, `unicode-normalization`, `zip` und ihre Transitivität geprüft; 37 externe Cargo-Pakete zulässig.
- 53-Bit-sichere JSON-Ganzzahlen: Große u64-Werte (Revisionen, Journal-Längen/Sequenzen, Ressourcenbytezahl, Erstellungsreihenfolgen) werden als Dezimalzeichenketten serialisiert und wieder gelesen; kleine Werte bleiben Zahlen.
- `velin-format::create_velin` legt neue Pakete exklusiv an; `DocumentWorkspace::new`, `from_recovered` und `save_as_new` erlauben Neuanlage und das Speichern eines wiederhergestellten Journalstands als Kopie, ohne das Original zu verändern.
- `velin-session::DocumentWorkspace`: automatische Journalisierung nach jeder erfolgreichen Änderung, Undo und Redo; geprüftes Speichern mit Fremdfassungsschutz, ausdrückliches Journal-Verwerfen, Kopie ohne Zielwechsel (`save_copy`) und Recovery-Daten (`inspect_recovery`: Dateiname, Änderungszeit, gültige Einträge, erster ungültiger Block); 6 Integrationstests.
- 1 Unit- und 9 Integrationstests in `velin-format`; insgesamt **123 bestandene Rust-Tests** im Workspace.
- Projektgedächtnis, Architektur, Entscheidungen, Register und Tests auf den Zwischenstand nachgeführt.

**Nicht umgesetzt (Etappe 3):** D03 Taktartdialog/Gültigkeitsmodi/lokale Achsen, D04 automatische Noten-/Pausenteilung mit Haltebögen, Fragmentierung alter Teilungen, Pausenauffüllung/UI für „Taktzahl halten“, Überschreiben/Bindungen, D05 Zwischenablage/Verschieben/Skalieren/Transponieren/Zeitabschnitt, X01 `assets/`/`foreign/`, Feldregister, optionale Felder, Migrationen, read-only Öffnen, Wiederherstellungs-UI, Schreibabbruchsimulationen und UI-Anbindung. Satz, Wiedergabe, Audio, MIDI, Produkt-UI und Plattformpaketierung bleiben offen.

### Abgeschlossen und weiterhin gültig: Etappe 2

- Das D01/D02-Modell in `velin-model` mit exakter Zeit, Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokalen Stilabweichungen und W06-Ausführungswerten ist vollständig vorhanden und validiert.
- 65 Modelltests (17 Unit, 47 Integration, 1 Dokumentationstest) und P03-Modellbenchmark S/M/L; die fachliche Auswertung der Felder in Satz, Wiedergabe, Mischung und Stil folgt den Fach-Etappen.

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
| `OPEN` | 1.682 |
| `IN_PROGRESS` | 15 |
| `IMPLEMENTED` | 0 |
| `VERIFIED` | 2 |
| `BLOCKED` | 0 |

- `IN_PROGRESS`: `STAGE-P0` (P0-Gate), `MS-087` (Taktteilung/-verbindung im Befehlskern; UI-Produktfall offen), `MS-088` (3/4 nominal mit realer 2/4-Länge im Befehlskern; UI-Produktfall offen), `MS-091` (Taktartwechsel ab Takt 2 mit Zeiterhalt im Befehlskern; Notenteilung/UI offen), `REQ-P01-01` (Produktionsaufbau), `REQ-D01-02` (IDs/Zeitanker; D05-Löschregeln offen), `REQ-D02-01` (Zeit/Notenwerte/Teilungen; Projektion/UI offen), `REQ-D02-02` (Stimmen-/Lückenmodell; Projektion/Zerlegung offen), `REQ-D04-01` (Taktart-/Taktlängenänderung, konservative Zeiterhalt-Umverteilung und konservatives „Taktzahl halten“; Notenteilung/Teilungsfragmente/Pausenauffüllung offen), `REQ-D04-02` (erste Schreibbefehle, Überschreiben/Bindungen fehlen), `REQ-D05-02` (erste Taktbefehle inklusive einfacher Taktteilung/-verbindung; Zeitabschnitt/Kopier-IDs/Kaskaden fehlen), `REQ-D05-03` (Transaktion/Undo/Redo; Persistenz-/Verlaufsintegration offen), `REQ-X01-01` (Paket/JSON; Assets/Feldregeln offen), `REQ-X01-02` (Versionsprüfung; Migration/read-only/optionale Felder offen), `REQ-X01-03` (Speichern/Journal; Automatik/Abbruchsimulationen offen).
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
- [ ] P0.8 Native Prüfdaten, Designmaße und Referenzrenderer — **teilweise**: S/M/L-Testkit-Generator, Determinismus, Modellbenchmark und ein vorläufiger `.velin`-Schreiber vorhanden; eingefrorene native Prüfdaten, „Faden“, NT-/W10-Eingaben, Korpora und Designmaße fehlen.
- [ ] P0.9 Vollständige Zuordnung — **teilweise**: 360 Modulzuordnungen final; Testdatei, Oberflächenpfad, Kernoperation und Verantwortlichkeit fehlen.
- [ ] P0.10 Unabhängiger Review und bestandenes `GATE-P0`.

P0 bleibt `IN_PROGRESS`, bis P0.4–P0.10 vollständig nachgewiesen sind. Die Etappen 1 und 2 wurden vor diesem Gate beauftragt; ein Gate-Abschluss wird nicht behauptet.

## 5. Test- und Messstatus

Ausgeführte Prüfungen (Details: `TESTING.md`):

- Letzter vollständiger `./scripts/check.sh` (Etappe 2): bestanden; CTest Debug **6/6**; 79 Rust-Tests. Nach den Etappe-3-Änderungen **nicht erneut ausgeführt**.
- Letzter `./scripts/build-release.sh` (Etappe 2): bestanden; CTest **6/6**.
- Letzter `./scripts/reproducibility-check.sh` (Etappe 2): bestanden; zwei Cargo-Targets, zwei Release-Builds und zwei P03-Generatorläufe byteidentisch; App-Hashes unverändert.
- Nach Etappe 3 ausgeführt: `cargo test --workspace --locked` mit **123 bestandenen Tests**, 0 fehlgeschlagen (8 `velin-time`-Unit + 1 Dokumentationstest, 17 `velin-model`-Unit + 47 `velin-model`-Integration + 1 Dokumentationstest, 1 `velin-document`-Unit, 25 `velin-command`-Integration, 1 `velin-format`-Unit + 9 `velin-format`-Integration, 6 `velin-session`-Integration, 6 `velin-testkit`-Unit + 1 Fixture-Integrationstest).
- Davon `velin-model`: **17 Unit-Tests, 47 Integrationstests, 1 Dokumentationstest**. Neu hinzugekommen sind Prüfungen für Stil, Ressourcen, Mixer, Spielbereich, Instrumentenwechsel, Schlüssel-/Tonartspuren, Zeit-/Formspuren, Sicht-Layout und W06-Ausführungswerte. Dazu gehören weiterhin rationale Dauer-/Teilungsberechnung, komplexe Taktarten, verschachtelte Triolen/Quintolen, Halteketten über Taktgrenzen, vier Stimmen, Vorschläge, enharmonische/mikrotonale Köpfe, Zeichen, Sichten, Fehler- und Überlauffälle, Determinismus und die P03-M-Notenlast.
- Gezieltes Clippy für die geänderten Crates mit `--all-targets --all-features --locked -- -D warnings`: bestanden.
- Qt/C++: 4 QtTest-Funktionen aus Etappe 1/2 bestanden; keine neuen Qt-Änderungen in Etappe 3. C++-Static-Analyzer, `clang-format` und `qmllint` wurden nach den Etappe-3-Änderungen nicht erneut ausgeführt.
- Lizenzprüfung nach Etappe 3: 21 Workspace-Pakete, 37 externe Cargo-Pakete, zulässige Lizenzen.
- Schriften: 3/3 mit Hash, Familie, Version und OFL 1.1 geprüft (Etappe 1/2).
- Register: 1.699 Zeilen, 360/360 Matrix-IDs, je genau ein Modul; **1.682 `OPEN`, 15 `IN_PROGRESS`, 2 `VERIFIED`**; `scripts/validate-requirements.py` nach der Änderung bestanden.
- Reproduzierbarkeit: letzter Nachweis Etappe 2; Etappe-3-Neulauf steht aus.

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
- Build/Start: für Etappe 1/2 nachgewiesen; die Etappe-3-Änderungen berühren die Qt-Anwendung nicht, vollständige Neuläufe stehen aus.

## 6. Umgebung und bekannte Lücken

- Host: macOS 27.0.1 arm64, Apple M1 Pro, 16 GB RAM; nicht die P03-Referenz.
- Qt 6.8.3 projektlokal unter `.tools`; Rust 1.99.0, C++20/AppleClang 21, CMake 4.4.3; Windows-11- und Ubuntu-24.04-Systeme fehlen.
- MuseScore-Referenzstand, FluidR3 GM, VST3-Testträger, FFmpeg, Testkorpora und zusätzliche Prüfdateien fehlen.
- Inventar-Triage, Befehls-/Feldregister, native Prüfdaten und unabhängiger P0-Review offen.
- Die D01-Pflichtfelder sind strukturell umgesetzt und validiert (DEC-0019); ihre fachliche Auswertung in Satz, Wiedergabe, Mischung und Stil bleibt Etappenarbeit. `Mark::style_ref` und `Instrument::sound_channel` werden gegen Stil- beziehungsweise Mixermodelle aufgelöst. Feldregister und X01-Typkontrakt stehen noch aus (P0.7, OPEN-008).
- Etappe 3 ist nicht abgeschlossen: Taktartdialog/Gültigkeitsmodi, automatische Noten-/Pausenteilung mit Haltebögen, Fragmentierung alter Teilungen, Pausenauffüllung/UI für „Taktzahl halten“, Zwischenablage/Transposition, Formatassets, optionale Felder, Migrationen, read-only Öffnen, Wiederherstellungs-UI und Schreibabbruch-/Datenträgervollpfade fehlen; eine einfache Taktteilung/-verbindung, eine konservative Zeiterhalt-Umverteilung mit Ausgleichstakt und ein konservatives „Taktzahl halten“ sind vorhanden.
- Das native Format ist ein Zwischenstand: Ressourcen liegen in `score.json`, `assets/`/`foreign/` und `preview.png` fehlen; optionale Feld-/Vererbungssemantik und Feldregister fehlen. Ein Schreibabbruch-/Voll-Datenträger-Pfad und die Ordneraktualisierung stehen aus.
- `velin-command`, `velin-format` und `velin-session` sind nicht an C-ABI/Qt angebunden. Die vollständigen `check.sh`-, Release- und Reproduzierbarkeitsläufe nach Etappe 3 stehen aus.
- QML-Buildcache ist für die Reproduzierbarkeit deaktiviert (OPEN-013); Qt-6.8.3/AGL-Linkstub benötigt den dokumentierten CMake-Arbeitseingriff; `clang-tidy` ist nicht installiert.
- keine Paketierung/Signierung, keine Qt-Framework-Bündelung, keine Plattformabnahme.
- Details und IDs: `KNOWN_ISSUES.md`; offene Entscheidungen: `DECISIONS.md`, Abschnitt 2.

## 7. Nächster konkreter Arbeitsschritt

Der aktive Entwicklungsstrang ist **Etappe 3 · Bearbeitung, Undo und Speicherung** (D03–D05, X01); Etappe 2 ist abgeschlossen. Die konservative Zeiterhalt-Kernumverteilung und das konservative „Taktzahl halten“ sind vorhanden. Nächstes konkretes Paket ist der **D04-01-Rest: automatische Teilung überhängender Noten/Pausen mit Haltebögen, Fragmentierung alter Teilungen und erzwungene Zusatzgrenzen**; danach Pausenauffüllung/UI für „Taktzahl halten“, dann Taktartdialog/Gültigkeitsmodi, Zwischenablage/Transposition, Formatassets/Feldregister und die Wiederherstellungs-UI/schreibabbruchfeste Sitzungssicherung. Nach den Etappe-3-Änderungen müssen `check.sh`, Release-Build und Reproduzierbarkeit erneut belegt werden.

Unabhängig davon ist die Freigabestufe P0 weiterzuführen: Referenzartefakte (P0.5), Inventar-Triage (P0.6), Befehls-/Feldregister (P0.7), native Testdaten (P0.8), vollständige Zuordnung (P0.9), unabhängiger Review (P0.10) und plattformübergreifende Toolchains.

Vor einer P1-Freigabe müssen P0 und ein ausdrücklicher P1-Auftrag vorliegen. Ein Etappenabschluss schließt kein P-Gate ab. Die fachliche Auswertung der D01-Felder und die D02-Zerlegung/Projektion bleiben den Fach-Etappen vorbehalten; der X01-Feldvertrag folgt in P0.7/Etappe 3.

## 8. Änderungshistorie

| Datum | Paket | Änderung |
|---|---|---|
| 2026-12-23 | P0.1–P0.3 | Bestandsaufnahme, Projektgedächtnis, Anforderungsregister, lokale Baseline. Keine Anwendung. |
| 2026-12-23 | Etappe 1 | Architektur, Toolchain, Qt/Rust/C++-Basis, C-ABI v1, Diagnoseanwendung, Tests, P03-Generator, Schriften, reproduzierbare Builds; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 2 (Zwischenstand) | D01/D02-Kerndatenmodell, Validierung, 52 Modelltests, Eigenschafts-/Determinismustests, P03-M-Modelllast, Modellbenchmark S/M/L, `getrandom`-Abhängigkeit, Dokumentation; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 2 · D01-Abschluss | D01-Pflichtfelder (Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen, W06-Ausführungswerte) implementiert und validiert; 64 Modelltests/79 Workspace-Tests; Benchmark, Release und Reproduzierbarkeit erneut belegt; Etappe 2 vollständig; P0-Gate weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 1 | `velin-document` mit Revision/Snapshot, `velin-command` mit einem Schreiber, Validierung, atomarem Rollback, Undo/Redo, Dirty-Zustand; erste Ereignis-/Kopf-/Wertbefehle; 8 Befehlstests inkl. 100.000 Änderungen; Commit `bd8fce4`. |
| 2026-12-23 | Etappe 3 · Zwischenstand 2 | Serde für Zeit/Modell, natives Ordner-/ZIP64-Format mit Manifest/Prüfsummen und 32-Takt-Blöcken, atomare Dateisicherung mit fünf rotierenden Sicherungen/Fremdfassungsschutz, Journal/Recovery; 6 Formattests; 95 Workspace-Tests; Lizenzprüfung mit 37 externen Paketen; Commit `d6feaa7`. Vollständige Etappenprüfung (check/release/repro) noch offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 3 | `InsertMeasureCommand`/`DeleteMeasureCommand` mit Auswahl-/Cursorbereinigung, letzter-Takt-Regel und Validierungsschutz; 4 neue Befehlstests; 12 Befehlstests/99 Workspace-Tests; `REQ-D05-02` auf `IN_PROGRESS`; Commit `7534433`. Vollständige Etappenprüfung (check/release/repro) weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 4 | 53-Bit-sichere JSON-Ganzzahlen in Modell, Manifest und Journal; 3 neue Tests (1 Modell-, 2 Formatintegrations); 102 Workspace-Tests; Commit `eaa0c43`. `REQ-X01-01`-Limitation zu großen Ganzzahlen entfernt; vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 5 | `velin-session::DocumentWorkspace` mit automatischer Journalisierung nach Execute/Undo/Redo, geprüftem Speichern, Fremdfassungsschutz, Journal-Verwerfen und Recovery-Inspektion; 2 Sitzungstests; 104 Workspace-Tests; Commit `8bc0577`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 6 | `ChangeMeasureSignatureCommand` mit Nominal-/Wirkdauer und Validierungsschutz; 2 Befehlstests; 14 Befehlstests/106 Workspace-Tests; `REQ-D04-01` auf `IN_PROGRESS`; Commit `c85de29`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 7 | `velin_format::create_velin` für exklusive Neuanlage; `DocumentWorkspace::new`, `from_recovered`, `save_as_new`; 1 Format- und 2 Sitzungstests; 9 Formattests/4 Sitzungstests/109 Workspace-Tests; Commit `0e9f0bc`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 8 | `SplitMeasureCommand`/`JoinMeasureCommand` mit Zeit- und Ankerumzug, Auswahl-/Cursorfolge und Undo/Redo; 3 Befehlstests; 17 Befehlstests/112 Workspace-Tests; `MS-087` auf `IN_PROGRESS`; Commit `06435d6`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 9 | `save_copy` ohne Zielwechsel; `inspect_recovery` mit Dateiname, Änderungszeit, gültigen Einträgen und erstem ungültigen Block; 2 Sitzungstests; 6 Sitzungstests/114 Workspace-Tests; Commit `9cc3a46`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 10 | `RedistributeMeasuresCommand` („Zeiten erhalten“, konservativ), `Measure.compensation`, Vorschau/ID-Wiederverwendung/Ankerumzug; 6 Befehlstests und 1 Formattest; 23 Befehlstests/10 Formattests/121 Workspace-Tests; `MS-088` und `MS-091` auf `IN_PROGRESS`; Commit `3bf7578`. Vollständige Etappenprüfung weiter offen. |
| 2026-12-23 | Etappe 3 · Zwischenstand 11 | `SetTimeSignatureKeepCountCommand` („Taktzahl halten“) mit Sperre für Überhänge/Anker/Auftakte; 2 Befehlstests; 25 Befehlstests/123 Workspace-Tests; Commit `372e5cb`. Vollständige Etappenprüfung weiter offen. |
