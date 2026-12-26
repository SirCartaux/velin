# KNOWN_ISSUES.md — Bekannte Fehler, Risiken und offene Voraussetzungen

Stand: 2026-12-25. Je Anforderung steht der genaue Stand in `REQUIREMENTS.tsv`, Spalte „Einschränkung“.

**Klangbibliothek und Summe (26.12.2026).** Klavier und Pianino verwenden dasselbe Pianino. Ein separat aufgenommener Flügel und weitere Dynamikschichten bei Harfe und Stabspielen fehlen. Die Limitergrenze gilt für Samples am Ausgang des Inserts. Spätere Effekte, ein angehobener Summenregler und rekonstruierte Zwischenwerte können darüber liegen. Der Vergleich mit L4 Modern umfasst einen dichten Ausschnitt. Bei hoher Verstärkung unterscheiden sich vor allem kurze Spitzen. Keine plattformübergreifende Geräteprüfung.

**Instrumente und Klang.** Der Katalog enthält alle 646 Kennungen des Inventars in 615 Profilen. Abweichungen von der Referenz stehen in `crates/velin-instruments/proof.tsv`. Seltene Instrumente klingen mit dem ähnlichsten Klang von General MIDI. Die deutschen Namen hat niemand vom Fach gegengelesen.

**Bearbeiten.** Wiederholungen, Klammern, Sprünge und Haltebögen lassen sich nicht als einzelnes Zeichen kopieren. Artikulationen lassen sich wählen, kopieren und löschen, aber nicht verschieben.

**Austausch.** Schlüsselwechsel mitten im Takt gelten erst ab dem nächsten Takt. 11er- und 13er-Gruppen aus Capella gehen verloren. `.scw` fehlt. Benachbarte gleiche Gabeln verschmelzen, gemischte Auszeichnung in MEI-Texten wird vereinfacht. Einzelne Noten ohne Balken auf der anderen Zeile kommen als eigene Stimme zurück.

**Nicht geprüft.** Windows und Ubuntu, echte MIDI-Geräte, Bildschirmleser und Braillezeile, fremde Plugin-Fenster, Beglaubigung durch Apple, Start auf einem zweiten Mac, englische Texte durch Muttersprachler.

**Ältere Beobachtungen, nicht erneut geprüft.** Triolenklammern können mit Dynamik zwischen den Zeilen kollidieren. An einem Systemwechsel kann die zweite Hälfte eines Haltebogens zur anderen Seite zeigen. Bei drei oder vier Stimmen können Pausen fremde Hälse berühren. Ein einzelner Takt, der auch allein zu dicht ist, wird ohne Hinweis gestaucht.

## Ältere Befunde vor dem Klaviereditor

Dieser Teil hält den Stand vom 2026-12-23 fest und ist in weiten Teilen überholt: Oberfläche, Satz, Wiedergabe, Zwischenablage, Mixer und das App-Paket mit Qt sind inzwischen vorhanden. Die Kennungen bleiben für Verweise erhalten.

Stand: 2026-12-23  
Status: Etappe 1 (technische Basis, Diagnoseanwendung) und Etappe 2 (vollständiges D01-Datenmodell, D02-Modellkern) sind abgeschlossen. Etappe 3 (Bearbeitung, Undo und Speicherung) ist als Zwischenstand begonnen: Revisions-/Befehlssitzung, erste Befehle mit Undo/Redo, einfache Taktteilung/-verbindung, konservative Zeiterhalt-Umverteilung mit Ausgleichstakt, konservatives „Taktzahl halten“, vorläufiges natives `.velin`-Format, atomare Sicherung, Journal, automatische Sitzungsjournalisierung, exklusive Neuanlage, Kopien, Speichern wiederhergestellter Kopien und Recovery-Metadaten sind vorhanden. Es gibt **keine bekannten Fehler in den ausgeführten Unit-/Integrationsprüfungen**; die vollständige Etappenprüfung nach Etappe 3 steht jedoch aus. Die sichtbare Anwendung ist weiterhin die Diagnosehülle; Musik-Bedienfunktionen, UI-Anbindung und eine vollständige Produktkorrektheit im Sinne der Matrix fehlen.

Legende: `OPEN` = ungelöst/offen, `IN_PROGRESS` = in Bearbeitung/teilweise vorhanden, `RESOLVED` = belegt behoben.

## 1. Übersicht

| ID | Schwere | Status | Bereich | Kurzbeschreibung | Blockiert |
|---|---|---|---|---|---|
| ISSUE-001 | Hinweis | IN_PROGRESS | Projekt | Technische Basis, Diagnoseanwendung, D01/D02-Modell, Befehlssitzung, vorläufiges `.velin`-Format, Sicherung und Journal sind vorhanden; Musik-Bedienfunktionen, UI-Anbindung und Etappe-3-Vollständigkeit fehlen noch. | Kein Produktnachweis. |
| ISSUE-002 | Hoch | IN_PROGRESS | P0 | P0-Vertrag ist teilweise vorbereitet; Gate nicht abgeschlossen. | P1, P0.10. |
| ISSUE-003 | Hoch | RESOLVED | Toolchain | Qt 6.8.3 ist projektlokal installiert und wird verwendet. | Erledigt; AGL-Linkpunkt separat ISSUE-013. |
| ISSUE-004 | Hoch | RESOLVED | Schriften | Inter 4.001, Source Serif 4.004 und Bravura 1.482 sind mit den geforderten SHA-256-Werten gebündelt und registriert. | Erledigt; produktive Typografieintegration folgt mit dem Satz. |
| ISSUE-005 | Hoch | OPEN | Referenz | MuseScore-Studiostand 4.7.8/f40e076 und Referenzinventarquellen sind nicht lokal archiviert. | Inventar-, Vergleichs- und Importabnahme. |
| ISSUE-006 | Hoch | OPEN | Klang | FluidR3 GM, VST3-SDK/Testträger und FFmpeg-Komponente sind nicht gesichert. | P5, Audiooptionaltests, Videoexport. |
| ISSUE-007 | Hoch | OPEN | Plattformen | Windows-11-, Ubuntu-24.04- und macOS-14-Geräte/Profile fehlen; Host ist nicht die P03-Referenz. | P7, P8, P03-Abnahme. |
| ISSUE-008 | Hoch | IN_PROGRESS | Testdaten | S/M/L-Testkit-Generator, Modellbenchmark und Determinismusnachweis vorhanden; native S/M/L-Dateien, „Faden“, Erkennungsmelodie, NT-/W10-Eingaben und Altformatkorpora fehlen. | P0.8, P4–P6, P03. |
| ISSUE-009 | Mittel | IN_PROGRESS | Traceability | 360 Matrixfälle sind Modulen zugeordnet; Testdateien, Oberflächenpfade, Kommandos und Verantwortlichkeiten fehlen. | P0.9. |
| ISSUE-010 | Mittel | OPEN | Inventar | Inventartriage und mögliche Quellauffälligkeiten fehlen. | Inventarabdeckung, P0.6. |
| ISSUE-011 | Mittel | OPEN | Tests | Die 360 MS-, 15 NT- und 14 W10-Produktfälle sind nicht ausgeführt. Infrastruktur-, Unit- und Modelltests existieren. | Produktverifikation, P1–P8. |
| ISSUE-012 | Mittel | IN_PROGRESS | Prozess | CTest und Skripte sind eingerichtet; vollständige Testfall→Datei→Kommando→Nachweis→Verantwortlichkeit-Zuordnung und Plattformkopplung fehlen. | Reproduzierbare Produktnachweise, P0.9/P7. |
| ISSUE-013 | Mittel | OPEN | Qt/macOS | Qt 6.8.3 deklariert `AGL.framework`; macOS 27 hat keinen Link-Stub. CMake entfernt den Link-Eintrag, QtGui lädt AGL zur Laufzeit aus dem Systemcache. | Zukünftige Qt-/macOS-Builds; kein akuter Fehler. |
| ISSUE-014 | Niedrig | OPEN | Performance | QML-Buildcache ist für die Reproduzierbarkeit deaktiviert (DEC-0013). | Laufzeitoptimierung; OPEN-013. |
| ISSUE-015 | Hoch | OPEN | Auslieferung | Qt-Frameworks werden nicht gebündelt, die App ist nicht signiert/installierbar aufbereitet; Qt-/Drittlizenzhinweise für ein Bundle stehen aus. | P8, Veröffentlichung. |
| ISSUE-016 | Niedrig | OPEN | Analyse | `clang-tidy` ist auf dem Host nicht installiert; Clippy und Clang-Static-Analyzer laufen. | Vollständigkeit der optionalen Analyse. |
| ISSUE-017 | Hoch | IN_PROGRESS | Format | Ein vorläufiger nativer `.velin`-Writer/Reader ist vorhanden; der P03-Generator schreibt weiterhin Testkit-Dateien. Endgültiger Feldvertrag, native P03-Fixturesuite, Migrationen und read-only Öffnen fehlen. | P0.8, X01, Etappe 3. |
| ISSUE-018 | Mittel | RESOLVED | Modell | Die früher fehlenden D01-Pflichtfelder (Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen) wurden nachgeführt; `Mark::style_ref` und `Instrument::sound_channel` werden aufgelöst. | Erledigt; fachliche Auswertung in L/W und Feldregister P0.7 bleiben Folgearbeit. |
| ISSUE-019 | Hoch | IN_PROGRESS | Etappe 3 | Etappe 3 ist unvollständig: Taktartdialog/Gültigkeitsmodi, automatische Noten-/Pausenteilung mit Haltebögen, Fragmentierung alter Teilungen, die Pausenauffüllung/UI für „Taktzahl halten“, Überschreiben/Bindungen, Zwischenablage/Transposition/Skalierung und Zeitabschnittsregeln fehlen; Takt einfügen/löschen, eine erste Taktart-/Taktlängenänderung, einfache Taktteilung/-verbindung, eine konservative Zeiterhalt-Umverteilung sowie ein konservatives „Taktzahl halten“ sind vorhanden. | Etappenabschluss, D03–D05. |
| ISSUE-020 | Mittel | IN_PROGRESS | Format/X01 | Der vorläufige `.velin`-Writer hat offene X01-Abweichungen: Ressourcen in `score.json` statt `assets/`/`foreign/`, kein `preview.png`, optionale Feld-/Vererbungssemantik, Feldregister, Migrationen und read-only Öffnen fehlen. | P0.7, X01-Vertrag, langfristige Dateikompatibilität. |
| ISSUE-021 | Mittel | OPEN | Verifikation | Nach den Etappe-3-Änderungen wurden `./scripts/check.sh`, `./scripts/build-release.sh` und `./scripts/reproducibility-check.sh` nicht erneut ausgeführt; neue Kernschnittstellen sind nicht in C-ABI/Qt eingebunden. | Etappenabschluss, Plattform-/Produktnachweis. |
| ISSUE-022 | Mittel | IN_PROGRESS | Sicherung | Automatische Sicherung und Wiederherstellung sind im Desktop angebunden. Offen bleiben „Vergleichen“, Lesemodus, Ordneraktualisierung und Prüfungen auf Windows und Ubuntu. | X01-03, Wiederherstellungsverhalten. |
| RESOLVED-001 | — | RESOLVED | Übergabe | Ein Ordner `specification` ist nicht vorhanden; die Dateien liegen in der Projektwurzel. | Erledigt durch DEC-0001; keine Umbenennung. |

## 2. Einzelbeschreibungen

### ISSUE-001 · Technische Basis, Modell, Befehlssitzung und vorläufige Speicherung vorhanden

- Status: `IN_PROGRESS`.
- Befund: Cargo-Workspace mit 21 Paketen, Qt-6.8.3/C++20-Diagnoseanwendung, C-ABI v1, automatisierte Tests und Reproduzierbarkeitsnachweis sind implementiert. Etappe 2 ergänzt das vollständige D01-Datenmodell und den D02-Modellkern; Etappe 3 hat `velin-document`, `velin-command` (erste Befehle, Undo/Redo), `velin-format` (vorläufiges `.velin`, Sicherung, Journal) und `velin-session` (automatische Sitzungsjournalisierung) hinzugefügt. Es gibt weiterhin keine Produktoberfläche, keine Anbindung der neuen Kernschnittstellen an C-ABI/Qt, keinen Satz, keine Wiedergabe, kein Audio und kein MIDI.
- Auswirkung: Die Anwendung startet und die Rust-Qt-Verbindung ist nachgewiesen; die 360 Produktanforderungen und die vollständige Etappe 3 bleiben offen. Grüne Infrastruktur-, Modell-, Befehls- und Formattests ersetzen keine musikfachliche Produktabnahme.
- Nächster Schritt: Etappe 3 fortsetzen (Taktartdialog/Gültigkeitsmodi, vollständige Umverteilung, Zwischenablage/Transposition, Formatassets, automatische Sicherung) und die vollständigen Prüfläufe nachführen; unabhängig davon P0 fortsetzen.

### ISSUE-002 · P0 nicht abgeschlossen

- Status: `IN_PROGRESS`.
- Befund: P0.1–P0.3 sind erledigt. P0.4 ist teilweise erledigt (Rust 1.99.0, Qt 6.8.3, C++20, CMake, Schriften; Windows-/Ubuntu-SDKs fehlen). P0.5–P0.7, P0.10 und die vollständige Fassung von P0.8/P0.9 sind offen.
- Auswirkung: `STAGE-P0` bleibt `IN_PROGRESS`. Etappe 1 wurde als ausdrücklich beauftragtes Arbeitspaket vor dem P0-Gate umgesetzt (DEC-0009). P1 und die Freigabestufen bleiben in der Reihenfolge des Bauplans.
- Nächster Schritt: P0.5–P0.10 gemäß `ROADMAP.md`.

### ISSUE-003 · Qt 6.8.3

- Status: `RESOLVED`.
- Befund: Ursprünglich war Qt 6.8 auf dem Host nicht vorhanden. Es wurde mit `aqtinstall==3.3.0` projektlokal unter `.tools/Qt/6.8.3/macos` installiert; die Anwendung baut und startet damit.
- Auswirkung: Die Toolchainlücke ist geschlossen. Die lokale Installation ist nicht versioniert und wird über den Bootstrap reproduzierbar eingerichtet.
- Nächster Schritt: Keine Aktion für Etappe 1; Qt-Paketierung bleibt ISSUE-015.

### ISSUE-004 · Referenzschriften

- Status: `RESOLVED`.
- Befund: Inter 4.001, Source Serif 4.004 und Bravura 1.482 liegen unter `resources/fonts/` mit den in V04 geforderten SHA-256-Werten, OFL-1.1-Texten und Qt-Ressourcenregistrierung vor. `velin.fonts.manifest` und `scripts/validate-fonts.py` prüfen Hash, Familie, Version und Lizenz. Die Anwendung registriert die Schriften beim Start.
- Auswirkung: Die Schriftlücke ist geschlossen. Die eigentliche Typografie-, Satz- und Glyphennutzung von Source Serif 4 und Bravura ist noch nicht implementiert.
- Nächster Schritt: Verwendung im Satz/Renderer ab den zuständigen Etappen.

### ISSUE-005 · Referenzstand nicht lokal archiviert

- Status: `OPEN`.
- Befund: Die Spezifikation nennt MuseScore Studio 4.7.8, Git-Stand f40e076, die Instrumentendatei mit SHA-256 `24a64a2d44e541403283ca6a53aac03d0d6a26ac5359e626a7ce7b94766a4940`, 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten und 71 Stimmungen. Diese Referenzartefakte liegen nicht im Projekt.
- Auswirkung: Der Vergleichsmaßstab kann nicht reproduziert geprüft werden. Die im Register erfassten Inventareinträge sind noch nicht gegen die festgelegte Referenz abgeglichen.
- Nächster Schritt: P0.5: lizenzierte Referenzquellen mit Prüfsummen archivieren; P0.6: Inventar-Triage.

### ISSUE-006 · Klang- und Medienkomponenten fehlen

- Status: `OPEN`.
- Befund: FluidR3 GM 3.1-5.2 mit Lizenzhinweisen, ein freies VST3-Testinstrument, gegebenenfalls ein VST3-SDK, eine lokale FFmpeg-Komponente und Encoder/Decoder für FLAC, MP3, Ogg Vorbis und AAC sind nicht gesichert. Für SoundFonts/SFZ sowie externe Gesangsanbieter existieren keine Testträger.
- Auswirkung: P5 sowie MS-269 bis MS-279, MS-307 bis MS-313 und externe Ersatzfälle können nicht nachgewiesen werden. Ein lokal klingender Ersatz ist nicht automatisch ein Nachweis für authentische Spezialklänge oder Anbieterkompatibilität.
- Nächster Schritt: P0.5: Lizenzen, Quellen und Prüfsummen klären; später Testträger und Ausfalltests.

### ISSUE-007 · Plattformen und Referenzhardware fehlen

- Status: `OPEN`.
- Befund: Der Host ist ein Apple M1 Pro mit 16 GB RAM, macOS 27.0.1 arm64. P03 verlangt für die Referenzmessung MacBook Air M1 mit 8 GB und Ryzen-5-5600U-Systeme für Windows 11 und Ubuntu 24.04. macOS-14+, Windows-11- und Ubuntu-Systeme stehen für die Abnahme nicht bereit. Wayland und X11 sind nicht prüfbar.
- Auswirkung: P03-Ergebnisse des Hosts sind keine Freigabemessungen. P7/P8-Plattformabdeckung und die geforderten Hardware-/Treiberläufe sind offen.
- Nächster Schritt: P0.7/P0.8: Zielsysteme und Verantwortlichkeiten festlegen; Tests lokal vorbereiten, aber nicht als Plattformabnahme ausgeben.

### ISSUE-008 · Native Testdaten und Testkorpora fehlen

- Status: `IN_PROGRESS`.
- Befund: Die deterministischen S/M/L-Testkit-Dateien werden erzeugt und geprüft. Der Modellbenchmark erzeugt und validiert die P03-Notenlast S/M/L in `velin-model`. Es fehlen native S/M/L-Dateien, „Faden“, Erkennungsmelodie, 360 produktspezifische Eingangsdateien, W10-Szenarien, NT-Eingaben und Altformatdateien (z. B. KAR, GTP/GP3–GPX, PTB, CAP/CAPX, OVE/SCW, BWW, MGU/SGU, MuseData), Braille-/PDF-/Audionachweise und ein Referenzrenderer.
- Auswirkung: P0.8 und die Abnahme P2–P7 sind offen. Die im Register geplanten Produkttests können nicht ausgeführt werden.
- Nächster Schritt: P0.8: native Testdaten mit Erwartungswerten und Prüfsummen unabhängig erstellen und archivieren.

### ISSUE-009 · Traceability noch nicht abgeschlossen

- Status: `IN_PROGRESS`.
- Befund: Alle 360 Matrixfälle sind final einem Modul zugeordnet und das Register enthält finale Modulbezeichner. Konkrete Oberflächenpfade, Kernoperationen, Testdateien, Testkommandos und Verantwortlichkeiten fehlen; die weitergehende P0.9-Zuordnung ist offen.
- Auswirkung: Eine Modulzuordnung ist keine Aussage, dass ein Testfall automatisiert oder bestanden ist.
- Nächster Schritt: P0.9: vollständige Zuordnung mit R03-Feldern ergänzen und reviewen.

### ISSUE-010 · Inventar bedarf der Klassifikation

- Status: `OPEN`.
- Befund:
  - Die 274 Aktionen enthalten laut Spezifikation auch interne Entwicklungsaktionen; sie sind nicht automatisch Benutzerbefehle.
  - Die 153 Handbuch-URLs enthalten Informationsseiten; sie sind nicht automatisch lokale Hilfefunktionen.
  - Die Kennung `a-bass-clarinet-bass-clef)` enthält eine schließende Klammer. Ob dies ein Quellartefakt oder eine gültige Kennung ist, ist nicht gegen den festgelegten Referenzstand geprüft.
  - Weitere Varianten/Aliase können nur gegen die Referenzdatei mit dem festgelegten SHA-256 beurteilt werden.
- Auswirkung: Eine undifferenzierte Abdeckungszahl wäre irreführend. A03 erlaubt das Entfernen von Entwicklungsaktionen mit Begründung; N02 verlangt aber vollständige Auflösung aller Instrumentkennungen.
- Nächster Schritt: P0.6: Quellvergleich, Triage, Dokumentation jeder Abweichung; keine eigenmächtige Bereinigung der Spezifikation.

### ISSUE-011 · Produktabnahmen sind nicht ausgeführt

- Status: `OPEN`.
- Befund: 360 MS-, 15 NT- und 14 W10-Fälle sind verbindliche Soll-Tests, aber nicht ausgeführt. Aus den Etappen 1 und 2 existieren Infrastruktur-, Unit-, Eigenschafts- und Modelltests (siehe `TESTING.md`), aber keine Produktfallläufe.
- Auswirkung: Keine musikalische Produktanforderung ist `VERIFIED`. Die `VERIFIED`-Zeile `REQ-P00-01` betrifft ausschließlich ein Prozessaudit.
- Nächster Schritt: Produktimplementierung und -tests ab Etappe 3; Nachweise in `TESTING.md` und einem noch einzurichtenden vollständigen Evidence-Archiv.

### ISSUE-012 · Testorchestrierung und Produkt-Evidence

- Status: `IN_PROGRESS`.
- Befund: CMake/CTest, sechs CTest-Einträge, Skripte, Lizenz-/Schrift-/Registerprüfung und Reproduzierbarkeitslauf sind eingerichtet. Es fehlen die vollständige Zuordnung Testfall→Datei→Kommando→Nachweis→Verantwortlichkeit, die 360 produktspezifischen Szenarien, plattformübergreifende Läufe und ein dauerhaftes Evidence-Archiv der Produktabnahmen.
- Auswirkung: Infrastrukturtests sind reproduzierbar; die musikfachliche Abnahme ist es noch nicht.
- Nächster Schritt: P0.9: Test-IDs, Dateien, Kommandos, Build-Fingerprints, Geräte und Nachweisorte verbindlich festlegen.

### ISSUE-013 · Qt-AGL-Linkstub fehlt im macOS-27-SDK

- Status: `OPEN` (mit Entschärfung).
- Befund: Qt 6.8.3 deklariert `AGL.framework` als Linkabhängigkeit. Das macOS-27-SDK liefert keinen Link-Stub; `WrapOpenGL::WrapOpenGL` verweist darauf. CMake entfernt diesen veralteten Link-Eintrag nur für das WrapOpenGL-Interface. QtGui lädt AGL zur Laufzeit aus dem Systemcache; die Anwendung startet.
- Auswirkung: Kein aktueller Fehler. Eine künftige macOS-Version könnte AGL vollständig entfernen; dann wäre eine Qt-Aktualisierung oder eine andere Lösung nötig.
- Nächster Schritt: Bei Qt-/macOS-Updates erneut prüfen und CMake-Workaround testen; in `DECISIONS.md`/Build-Kommentar dokumentiert.

### ISSUE-014 · QML-Buildcache zugunsten der Reproduzierbarkeit deaktiviert

- Status: `OPEN` (bewusste Einschränkung).
- Befund: QML-Cachegen und generierte `qmldir`-Hilfsressourcen sind deaktiviert (DEC-0013). Dadurch sind Release-Builds bitgleich, aber der QML-Start kann langsamer sein.
- Auswirkung: Kein funktionaler Fehler; Performancepotenzial bleibt offen. Die aktuelle Diagnosehülle ist winzig, eine P03-Messung der Anwendung ist noch nicht möglich.
- Nächster Schritt: OPEN-013: Cachegen mit reproduzierbaren QML-Metadaten evaluieren und die Reproduzierbarkeits- sowie Laufzeittests erneut ausführen.

### ISSUE-015 · Paketierung und Qt-Distribution fehlen

- Status: `OPEN`.
- Befund: Der Release-Build erzeugt ein lokales `.app`-Bundle, bindet Qt aber aus `.tools` ein; Qt-Frameworks werden nicht gebündelt, die App ist nicht signiert, kein DMG/Installer vorhanden. Die Qt-Lizenzhinweise und das Sourceangebot für eine Auslieferung sind noch nicht aufbereitet. Font-OFL-Texte sind eingebettet und im Repository; die vollständige Distributionsprüfung steht aus.
- Auswirkung: Das Bundle ist nur als lokaler Entwicklungsbuild nutzbar, nicht als verteilbares Produkt.
- Nächster Schritt: P8: Offline-Paketierung, Framework-Bundle, Signierung soweit verlangt, Lizenz-/SBOM-Beilegen, sauberer Systemtest.

### ISSUE-016 · clang-tidy nicht installiert

- Status: `OPEN` (nicht blockierend).
- Befund: `clang-tidy` ist auf dem Host nicht verfügbar. Die CMake-Option `VELIN_ENABLE_CLANG_TIDY` und `.clang-tidy` sind vorbereitet; in Etappe 1 laufen Clippy und der Clang-Static-Analyzer erfolgreich.
- Auswirkung: Eine zusätzliche Analyseklasse fehlt; die geforderte statische Analyse ist durch die vorhandenen Werkzeuge belegt.
- Nächster Schritt: Bei Bedarf `clang-tidy` installieren und die optionalen Prüfungen in `check.sh` aufnehmen; keine verpflichtende Abhängigkeit für die Builds.

### ISSUE-017 · Nativer `.velin`-/P03-Writer ist vorläufig vorhanden

- Status: `IN_PROGRESS`.
- Befund: Ein nativer `.velin`-Writer/Reader mit Ordner-/ZIP64-Paket, Manifest und Prüfsummen ist seit Etappe 3 vorhanden (DEC-0020, Commit `d6feaa7`). Der P03-Generator schreibt weiterhin `velin.p03-fixture/1` (TSV/JSON), nicht das native `.velin`-Format. Der X01-Feldvertrag ist nicht eingefroren; native P03-Fixtures fehlen.
- Auswirkung: Native P03-Dateien und der native P03-Test können noch nicht erzeugt werden. Die Testkit-Dateien sind kein Produktformat. Vor der Feldeinfrierung erzeugte `.velin`-Dateien sind keine zugesicherte Langzeitkompatibilität.
- Nächster Schritt: Mit dem X01-Feldvertrag den vorläufigen Writer finalized und die Konvertierung der Testkit-Szenarien bauen; P0.8/P0.7 nachführen.

### ISSUE-018 · D01-Pflichtfelder wurden in Etappe 2 nachgeführt

- Status: `RESOLVED`.
- Befund: Der ursprüngliche Etappe-2-Umfang nach DEC-0017 umfasste nur das musikalische Kerndatenmodell. D01-Felder für Stil, Mixer, Ressourcenverzeichnis, globale Zeit-/Formspuren, Schlüssel-/Tonartspuren, Papier/Umbruch/Positionsangaben der Sichten und lokale Stilabweichungen fehlten zunächst.
- Lösung: Auf den Folgebefehl hin wurden die Felder nach DEC-0019 als eigene Module `style`, `resource`, `mixer`, `form`, `attributes` und `layout` sowie durch Ergänzungen an Dokument, Satz, Instrument, Zeile, Sicht, Zeichen, Ausführung und Validierung implementiert. `Mark::style_ref` und `Instrument::sound_channel` werden gegen das Stil- beziehungsweise Mixermodell geprüft. Die vollständigen W06-Ausführungswerte sind Bestandteil von `EventExecution`.
- Auswirkung: `REQ-D01-01` ist `VERIFIED`; `OPEN-016` ist `RESOLVED`. Die fachliche Auswertung der Form-/Zeitspuren, Mixer- und Stilfelder sowie der X01-Feldvertrag bleiben spätere, ausdrücklich benannte Arbeit.
- Nachweise: 16 Unit-, 47 Integrations- und ein Dokumentationstest in `velin-model`; 79 Workspace-Tests; Debug-, Release- und Reproduzierbarkeitslauf bestanden (Details `TESTING.md`).

### ISSUE-019 · Etappe 3 ist unvollständig

- Status: `IN_PROGRESS`.
- Befund: Umgesetzt sind Dokumentrevision, Befehlssitzung, Undo/Redo, erste Ereignis-/Kopf-/Wert-/Taktbefehle, vorläufiges `.velin`-Format, atomare Dateisicherung mit Rotation, Journal/Recovery und Sitzungskoordination mit automatischer Journalisierung. Taktart-/Gültigkeitsdaten, lokale/unabhängige Achsen, automatische Noten-/Pausenteilung mit Haltebögen, Fragmentierung alter Teilungen, die Pausenauffüllung/UI für „Taktzahl halten“, Überschreiben/Bindungen, Zwischenablage, Verschieben/Skalieren/Transponieren und Zeitabschnittsregeln fehlen; Takt einfügen/löschen, eine erste Taktart-/Taktlängenänderung, einfache Taktteilung/-verbindung, eine konservative Zeiterhalt-Umverteilung sowie ein konservatives „Taktzahl halten“ sind vorhanden. Taktteilung und Umverteilung verarbeiten keine überquerenden Ereignisse; Taktverbindung verlangt kompatible Randdaten; „Taktzahl halten“ lehnt Überhänge und Randdaten-Sonderfälle ab (DEC-0023 bis DEC-0025).
- Auswirkung: Die Etappe-3-Acceptance ist nicht vollständig. Die vorhandenen Befehle decken nur einen Teil von D04/D05 ab; die 100.000-Änderungen-Prüfung belegt Transaktions-/Undo-Fähigkeit, nicht die vollständige Befehlssemantik.
- Nächster Schritt: D04-01-Rest (automatische Noten-/Pausenteilung mit Haltebögen, Teilungsfragmente, Zusatzgrenzen), danach Pausenauffüllung/UI für „Taktzahl halten“ sowie D03- und D05-Pakete bauen; jeden Schritt mit eigenen Tests, Registereintrag und Handoff belegen.

### ISSUE-020 · Vorläufiges Format hat offene X01-Abweichungen

- Status: `IN_PROGRESS`.
- Befund: Das Paket enthält `manifest.json`, `score.json`, `music/`-Blöcke zu 32 Takten, `styles/`, `views/` und `mixer.json`. Ressourcen stehen derzeit in `score.json`; `assets/` und `foreign/` mit Prüfsummenobjekten sowie `preview.png` fehlen. Ganzzahlen über 2^53 sind inzwischen 53-Bit-sicher als Zeichenketten implementiert; fehlende optionale Felder und Null-Semantik sind noch nicht serdegerecht getrennt; Feldregister/Minimal-/Vollbeispiele, Migrationen und read-only Öffnen stehen aus.
- Auswirkung: X01-01/X01-02 sind `IN_PROGRESS`, nicht `VERIFIED`. Ein Formatvertrag und die Langzeitkompatibilität sind noch nicht zugesichert. Das Ablehnen abweichender Manifestversionen/Pflichtmerkmale ist vorhanden, aber unbekannte Hauptversionen werden nicht schreibgeschützt geöffnet.
- Nächster Schritt: Feldregister mit Typen/Einheiten/Standard/Grenzen/Abhängigkeit/Beispielen (Minimal-/Vollbeispiel) in P0.7 einfrieren, `assets/`/`foreign/` und optionale Felder implementieren, Migrationen/read-only-Route mit Tests belegen.

### ISSUE-021 · Vollständige Etappenprüfung nach Etappe 3 steht aus

- Status: `OPEN`.
- Befund: Nach dem Etappe-3-Zwischenstand wurden `cargo test --workspace` (123 Tests), gezieltes Clippy und die Lizenzprüfung (37 externe Pakete) ausgeführt. `./scripts/check.sh`, `./scripts/build-release.sh` und `./scripts/reproducibility-check.sh` wurden seitdem nicht erneut ausgeführt. `velin-command`, `velin-format` und `velin-session` sind nicht in C-ABI/Qt eingebunden.
- Auswirkung: Die vertraglich vorgesehene vollständige Qualitäts- und Reproduzierbarkeitsprüfung ist für den aktuellen HEAD nicht belegt. Die sichtbare Anwendung enthält weiterhin keine Befehlssitzung und kein Speichern.
- Nächster Schritt: Vor einem Etappenabschluss Format, Clippy, Lizenz/Register, CMake/CTest, Release und Reproduzierbarkeit vollständig laufen lassen und die Logs/Nachweise in `TESTING.md`/`SESSION_HANDOFF.md` nachführen; C-ABI-Anbindung separat planen.

### ISSUE-022 · Sicherung: Restpunkte aus X01-03

- Status: `IN_PROGRESS`.
- Befund: Automatische Sicherung, Wiederherstellungsauswahl, Warnleiste und Abbruchtests sind im Desktop vorhanden (DEC-0033). Offen sind „Vergleichen“ bei einer Fremdfassung, Lesemodus für einen zweiten Schreiber und die Aktualisierung des Ordnerformats.
- Auswirkung: Ein harter Abbruch kann die letzte halbe Sekunde Eingabe kosten. Der volle Datenträger ist nur als simulierter Schreibfehler geprüft, das Verhalten auf Windows und Ubuntu gar nicht.
- Nächster Schritt: Dialog für Fremdfassungen beim Speichern.

### RESOLVED-001 · Abweichung beim Spezifikationspfad

- Status: `RESOLVED`.
- Befund: Der Auftrag nennt einen Ordner `specification`; tatsächlich liegen alle Übergabedateien direkt im Projektwurzelverzeichnis.
- Lösung: DEC-0001 hält die tatsächlichen Pfade fest. Die Spezifikationsdateien werden nicht umbenannt oder verschoben. Alle Projektdateien verweisen auf die tatsächlichen Pfade.
- Keine Auswirkung auf den Produktumfang.

## 3. Umgang mit neuen Befunden

- Jeder neue Fehler oder jedes Risiko erhält eine fortlaufende ID `ISSUE-019`, `ISSUE-020` usw.
- Ein Befund nennt Schwere, Status, betroffene IDs, Reproduktion/Nachweis, Auswirkung und nächsten Schritt.
- Ein behobener Punkt wandert mit Nachweis auf `RESOLVED`; die Begründung bleibt sichtbar.
- Ein blockierender Befund sperrt nur die betroffene Freigabe, nicht unabhängige Bereiche.
- Fehlende externe Treiber oder Geräte werden als Blockade des betroffenen Laufs geführt, nicht als bestandener Test.
- Produktfehler dürfen niemals durch eine Änderung des Sollwerts „gelöst“ werden.

## Nachprüfung Etappen 1 und 2 · 473e58a

Der lokale D04-Entwurf in redistribute_measures.rs enthält unbenutzte Importe, mut und noch ungenutzte Fragmentdaten. Vier Clippy-Befunde mit -D warnings. Bei Fortsetzung von D04 die Fragmentplanung fertig einbinden und ./scripts/check.sh erneut ausführen. Die Änderungen an dieser Datei gehören nicht zu den Review-Commits.

## Code-Review `crates/velin-format` · 2026-12-26

Stand `5ac2bee`, 21 Funde, alle offen und auf Wunsch des Nutzers zurückgestellt. „Gelesen“ heißt: im Code bestätigt, aber nicht nachgestellt. „Ungeprüft“ heißt: nur gemeldet. Pfade ab `crates/velin-format/src/`. Vor dem Beheben je einen Test schreiben, der den Fehler zeigt.

| Nr. | Stelle | Fund | Behebung | Stand |
|---|---|---|---|---|
| R1 | `package.rs:227` | `create_velin` veröffentlicht nur über `hard_link`. Auf exFAT, FAT und manchen Netzlaufwerken scheitert jedes erste Speichern und „Speichern unter“. | Ohne Hardlinks exklusiv anlegen (`create_new`, Kopie, Sync) | gelesen |
| R2 | `muse.rs:149` | Export als `.mscx` legt Bilder in `Pictures` daneben und ersetzt gleichnamige ohne Nachfrage. Im Benutzerordner ist das der echte Bilder-Ordner. | Abweichende Dateien nicht ersetzen, sonst anderer Name oder eigener Ordner | gelesen |
| R3 | `package.rs:347` | `backup_existing` rotiert vor dem letzten `rename`. Fünf gescheiterte Versuche verdrängen alle älteren Sicherungen. | Erst nach dem Austausch rotieren oder gleiche Prüfsumme überspringen | gelesen |
| R4 | `package.rs:172` | Speichern über einen Symlink ersetzt den Link, das Original bleibt alt. | Ziel zuvor mit `canonicalize` auflösen | gelesen |
| R5 | `lib.rs:51` | `replace_file` benennt ohne `sync_all` um. Nach Stromausfall kann ein Export leer sein. | Über `File` schreiben und vor dem Umbenennen synchronisieren | gelesen |
| R6 | `package.rs:232` | Scheitert `sync_parent_directory` nach dem Hardlink, meldet das erste Speichern einen Fehler, obwohl die Datei steht. | Fehler wie in `save_velin` übergehen | gelesen |
| R7 | `package.rs:421` | `read_velin` entpackt unbegrenzt. Eine präparierte Datei füllt den Speicher. | Grenzen je Eintrag und insgesamt, Längen aus dem Manifest | gelesen |
| R8 | `package.rs:409` | Ordnereinträge wie `music/` gelten als unsicherer Pfad, neu gezippte Pakete öffnen nicht. | `is_dir` vor der Pfadprüfung | gelesen |
| R9 | `journal.rs:148` | Unter Linux findet die Wiederherstellung Dateinamen mit zerlegten Umlauten nicht, `source` wird nach NFC gewandelt. | Pfad unverändert ablegen | ungeprüft |
| R10 | `xml.rs:178` | Ein `>` in einem Attributwert beendet das Element, gültige Dateien werden abgelehnt. Betrifft auch MusicXML. | Anführungszeichen beim Suchen überspringen | gelesen |
| R11 | `foreign/musedata.rs:481` | Stichnoten rücken die Zeit vor, ohne den Takt zu öffnen. Noten oder ganze Takte verrutschen. | `self.open()` im Zweig `c` | gelesen |
| R12 | `foreign/musedata.rs:428` | Akkordtöne einer geteilten Dauer kommen nur zum letzten Teilstück. | An alle Teile, ab dem zweiten gehalten | ungeprüft |
| R13 | `foreign/bww.rs:206` | Auflösungszeichen vor der ersten Note eines Takts gehen verloren, die Note klingt einen Halbton zu hoch. | Takt vor dem Merken öffnen | ungeprüft |
| R14 | `foreign/capella.rs:1364` | Weitere Stimmen beginnen mit der letzten Tonart der ersten Stimme. | Tonart wie den Schlüssel vor der Schleife merken | ungeprüft |
| R15 | `foreign/song.rs:1280` | Leere Instrumente machen aus einem Auftakt einen vollen Takt. | Länge einmal über alle Stimmen bestimmen | gelesen |
| R16 | `foreign/song.rs:570` | Haltebögen über den Taktstrich entfallen, wenn die Zahl der Stimmen wechselt. | Nach Zeile und Stimme darin verbinden | ungeprüft |
| R17 | `foreign/song.rs:1291` | Nicht gefüllte Takte werden kürzer. | Mit `forward` oder Pause auffüllen | ungeprüft |
| R18 | `foreign/song.rs:900` | Verschachtelte Bögen mit gemeinsamem Ende verlieren den äußeren. | Nummer am Anfang vergeben und bis zum Ende halten | ungeprüft |
| R19 | `foreign/song.rs:745` | Gleiche Dynamik hintereinander entfällt ohne Meldung, auch `sf` und über Zeilen hinweg. | Je Zeile merken, Akzente immer schreiben | ungeprüft |
| R20 | `foreign/song.rs:575` | Rutscher und Bindungen an Vorschlägen entfallen ohne Meldung. | `beat.grace` in `link` und `reach` einbeziehen | ungeprüft |
| R21 | `foreign/song.rs:1419` | Beschriftungen wie „N.C.“ zwischen Noten verschwinden. | Als Text schreiben oder melden | ungeprüft |
