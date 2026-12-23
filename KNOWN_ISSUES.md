# KNOWN_ISSUES.md — Bekannte Fehler, Risiken und offene Voraussetzungen

Stand: 2026-12-23  
Status: Es existiert noch kein Produktcode. Daher gibt es **keine bekannten Anwendungsfehler**; die folgenden Punkte sind fehlende Voraussetzungen, Risiken und offene P0-Arbeiten. Sie dürfen nicht als erledigt behandelt werden, solange der Nachweis fehlt.

Legende: `OPEN` = ungelöst/offen, `IN_PROGRESS` = in Bearbeitung, `RESOLVED` = belegt behoben.

## 1. Übersicht

| ID | Schwere | Status | Bereich | Kurzbeschreibung | Blockiert |
|---|---|---|---|---|---|
| ISSUE-001 | Hinweis | OPEN | Projekt | Anwendung und Quellcode sind noch nicht beauftragt/implementiert. | Alle Produktanforderungen, Build, Laufzeit. |
| ISSUE-002 | Hoch | IN_PROGRESS | P0 | P0-Vertrag ist nur teilweise vorbereitet; Gate nicht abgeschlossen. | P1 und jede Codebasis. |
| ISSUE-003 | Hoch | OPEN | Toolchain | Qt 6.8/Qt Quick wurde auf dem Host nicht gefunden. | Oberflächenbuild, P2, P3, P7. |
| ISSUE-004 | Hoch | OPEN | Schriften | Die drei Referenzschriften sind nicht mit den geforderten SHA-256-Werten im Projekt belegt. | Typografie, V04, Satzmetriken P3/P7. |
| ISSUE-005 | Hoch | OPEN | Referenz | MuseScore-Studiostand 4.7.8/f40e076 und Referenzinventarquellen sind nicht lokal archiviert. | Inventar-, Vergleichs- und Importabnahme. |
| ISSUE-006 | Hoch | OPEN | Klang | FluidR3 GM, VST3-SDK/Testträger und FFmpeg-Komponente sind nicht gesichert. | P5, Audiooptionaltests, Videoexport. |
| ISSUE-007 | Hoch | OPEN | Plattformen | Windows-11-, Ubuntu-24.04- und macOS-14-Geräte/Profile fehlen; Host ist nicht die P03-Referenz. | P7, P8, P03-Abnahme. |
| ISSUE-008 | Hoch | OPEN | Testdaten | S/M/L-Dateien, „Faden“, Erkennungsmelodie, NT-/W10-Eingaben und Altformatkorpora fehlen. | P0.8, P4–P6, P03. |
| ISSUE-009 | Mittel | OPEN | Traceability | Modulzuordnungen im Register sind vorläufig; Testdateien, Oberflächenpfade und Verantwortlichkeiten fehlen noch. | P0.9. |
| ISSUE-010 | Mittel | OPEN | Inventar | Mögliche Quellauffälligkeiten und Klassifikationsbedarf im Inventar. | Inventarabdeckung, P0.6. |
| ISSUE-011 | Mittel | OPEN | Tests | `VT-*`/`GATE-P*` sind geplante IDs; Testharnisch und Nachweisablage existieren nicht. | Jede Statusänderung zu `IMPLEMENTED`/`VERIFIED`. |
| ISSUE-012 | Mittel | OPEN | Prozess | Lokale Testorchestrierung, CI-Ersatz und Evidence-Archiv sind nicht eingerichtet. | Reproduzierbare Läufe P0.9/P7. |
| RESOLVED-001 | — | RESOLVED | Übergabe | Ein Ordner `specification` ist nicht vorhanden; die Dateien liegen in der Projektwurzel. | Erledigt durch DEC-0001; keine Umbenennung. |

## 2. Einzelbeschreibungen

### ISSUE-001 · Keine Anwendung, kein Quellcode

- Status: `OPEN`, aber für diese Sitzung erwartungsgemäß.
- Befund: Im Projekt liegen nur Spezifikation, Referenzbilder und Projektgedächtnis.
- Auswirkung: Kein Build, keine Tests, keine Messung und keine Anwendungsausführung möglich. Alle Produktanforderungen sind `OPEN`.
- Nächster Schritt: Erst nach ausdrücklicher Beauftragung gemäß P04 mit dem dafür vorgesehenen Arbeitspaket beginnen. Bis dahin keine Scheinimplementierung.

### ISSUE-002 · P0 nicht abgeschlossen

- Status: `IN_PROGRESS`.
- Befund: Spezifikation und Inventar wurden vollständig gesichtet und konsistent geprüft; Projektgedächtnis und Register bestehen. Toolchain-/Schriftfixierung, Referenzbeschaffung, Befehls-/Feldregister, Testdaten und Review fehlen.
- Auswirkung: P1 darf nicht beginnen. `STAGE-P0` steht bewusst auf `IN_PROGRESS`.
- Nächster Schritt: P0.4–P0.10 gemäß `ROADMAP.md`.

### ISSUE-003 · Qt 6.8 nicht gefunden

- Status: `OPEN`.
- Befund (Hostprüfung 2026-12-23): `qmake6` und `qtpaths6` sind nicht vorhanden; in den geprüften Standardpfaden wurde keine Qt-6.8-Installation gefunden. macOS 27.0.1 arm64, Rust 1.99.0, Cargo 1.99.0, CMake 4.4.3, Apple Clang 21.0.0, Git 2.54.0 und Python 3.14.3 sind vorhanden.
- Auswirkung: Kein Qt-Quick-Build und keine Oberflächenprüfung möglich. Die Spezifikation verlangt Qt 6.8, nicht eine ältere oder beliebige Version.
- Nächster Schritt: In P0.4 eine Qt-6.8-Installation mit passender Plattform-SDK beschaffen und versionieren; die genaue Installationsquelle wird dokumentiert. Keine Technologieabweichung ohne Beschluss.

### ISSUE-004 · Referenzschriften nicht belegt

- Status: `OPEN`.
- Befund: Im Projekt liegen keine Inter-4.001-, Source-Serif-4.004- oder Bravura-1.482-Dateien mit den in U01/U04 geforderten SHA-256-Werten. Eine gezielte Hostprüfung des Benutzerfontordners fand `InterVariable.ttf`, aber nicht die geforderten statischen Dateien; Source Serif und Bravura wurden dort nicht gefunden. Das ist kein vollständiger Systemfont-Audit.
- Auswirkung: Typografie, Fontmetriken, Glyphenausgabe und visuelle Abnahme sind nicht belegbar. Fehlende Dateien sind gemäß U01 als Fehler zu melden.
- Nächster Schritt: In P0.4 die exakten Fontdateien beschaffen, SHA-256 prüfen, Lizenzen archivieren und die Paketierung festlegen. Keine Ersatzschrift ohne versionierten Beschluss.

### ISSUE-005 · Referenzstand nicht lokal archiviert

- Status: `OPEN`.
- Befund: Die Spezifikation nennt MuseScore Studio 4.7.8, Git-Stand f40e076, die Instrumentendatei mit SHA-256 `24a64a2d44e541403283ca6a53aac03d0d6a26ac5359e626a7ce7b94766a4940`, 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten und 71 Stimmungen. Diese Referenzartefakte liegen nicht im Projekt.
- Auswirkung: Der Vergleichsmaßstab kann nicht reproduziert geprüft werden. Die im Register erfassten Inventareinträge sind noch nicht gegen die festgelegte Referenz abgeglichen.
- Nächster Schritt: P0.5: lizenzierte Referenzquellen mit Prüfsummen archivieren; P0.6: Inventar-Triage.

### ISSUE-006 · Klang- und Medienkomponenten fehlen

- Status: `OPEN`.
- Befund: FluidR3 GM 3.1-5.2 mit Lizenzhinweisen, ein freies VST3-Testinstrument, gegebenenfalls ein VST3-SDK, eine lokale FFmpeg-Komponente und Encoder/Decoder für FLAC, MP3, Ogg Vorbis und AAC sind nicht gesichert. Für SoundFonts/SFZ sowie externe Gesangsanbieter existieren keine Testträger.
- Auswirkung: P5 sowie MS-269 bis MS-279, MS-307 bis MS-313 und externe Ersatzfälle können nicht nachgewiesen werden. Ein lokal klingender Ersatz ist nicht automatisch ein Nachweis für authentische Spezialklänge oder Anbieterkompatibilität.
- Nächster Schritt: P0.5: Lizenzen, Quellen und Prüfsummen klären; P5: Testträger und Ausfalltests.

### ISSUE-007 · Plattform- und Referenzhardware fehlt

- Status: `OPEN`.
- Befund: Der Host ist ein Apple M1 Pro mit 16 GB RAM, macOS 27.0.1 arm64. P03 verlangt für die Referenzmessung MacBook Air M1 mit 8 GB und Ryzen-5-5600U-Systeme für Windows 11 und Ubuntu 24.04. macOS-14+, Windows-11- und Ubuntu-Systeme stehen für die Abnahme nicht bereit. Wayland und X11 sind nicht prüfbar.
- Auswirkung: P03-Ergebnisse des Hosts sind keine Freigabemessungen. P7/P8-Plattformabdeckung und die geforderten Hardware-/Treiberläufe sind offen.
- Nächster Schritt: In P0.7/P0.8 die Zielsysteme und Verantwortlichkeiten festlegen; Tests zunächst lokal vorbereiten, aber nicht als Plattformabnahme ausgeben.

### ISSUE-008 · Testkorpora und Prüfdateien fehlen

- Status: `OPEN`.
- Befund: Es liegen keine nativen S/M/L-Dateien, keine „Faden“-Datei, keine 360 Eingangsdateien, keine W10-Szenarien, keine Erkennungsmelodie, keine Altformatdateien (z. B. KAR, GTP/GP3–GPX, PTB, CAP/CAPX, OVE/SCW, BWW, MGU/SGU, MuseData) und keine Braille-/PDF-/Audionachweise vor.
- Auswirkung: P0.8 und die Abnahme P2–P7 sind blockiert. Die im Register geplanten Tests können nicht ausgeführt werden.
- Nächster Schritt: P0.8: Testdaten mit Erwartungswerten und Prüfsummen unabhängig erstellen und archivieren.

### ISSUE-009 · Traceability noch nicht abgeschlossen

- Status: `OPEN`.
- Befund: Das Register ordnet Anforderungen 22 logischen Modulen zu. Die Zuordnung der Matrixfälle erfolgt überwiegend bereichsweit und ist ausdrücklich vorläufig. Konkrete Oberflächenpfade, Kernoperationen, Testdateien, Testkommandos und Verantwortlichkeiten fehlen.
- Auswirkung: P0.9 und das P0-Gate sind offen. Eine Modulzeile ist kein Nachweis, dass ein Testfall tatsächlich automatisiert ist.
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

### ISSUE-011 · Geplante Tests sind keine ausgeführten Tests

- Status: `OPEN`.
- Befund: `VT-*`- und `GATE-P*`-IDs sind Testabsichten. Es existieren keine Testdateien, Testkommandos, automatisierten Läufe oder Nachweise. Die 360 Matrixfälle sind verbindliche Soll-Tests, aber nicht ausgeführt.
- Auswirkung: Keine Anforderung kann derzeit `VERIFIED` sein. Die 1.698 `OPEN`-Zeilen sind korrekt; `STAGE-P0` ist nur wegen der Vorarbeiten `IN_PROGRESS`.
- Nächster Schritt: Mit dem ersten freigegebenen Code-Arbeitspaket den Testharnisch anlegen, Tests ausführen und Nachweise in `TESTING.md` bzw. einem künftigen Prüfprotokoll ablegen.

### ISSUE-012 · Testorchestrierung und Nachweisablage fehlen

- Status: `OPEN`.
- Befund: Es gibt kein Buildsystem, keine lokale CI, kein standardisiertes Ergebnisformat, keine Testdatenablage und keine Verantwortungszuordnung. R03 verlangt maschinenlesbare Laufberichte und eine menschenlesbare Lückenliste.
- Auswirkung: Tests wären nicht reproduzierbar und nicht prüfbar archiviert.
- Nächster Schritt: P0.9: Test IDs, Dateien, Kommandos, Build-Fingerprints, Geräte und Nachweisorte verbindlich festlegen. Keine externen Dienste ohne ausdrückliche Freigabe; lokal bevorzugt.

### RESOLVED-001 · Abweichung beim Spezifikationspfad

- Status: `RESOLVED`.
- Befund: Der Auftrag nennt einen Ordner `specification`; tatsächlich liegen alle Übergabedateien direkt im Projektwurzelverzeichnis.
- Lösung: DEC-0001 hält die tatsächlichen Pfade fest. Die Spezifikationsdateien werden nicht umbenannt oder verschoben. Alle Projektdateien verweisen auf die tatsächlichen Pfade.
- Keine Auswirkung auf den Produktumfang.

## 3. Umgang mit neuen Befunden

- Jeder neue Fehler oder jedes Risiko erhält eine fortlaufende ID `ISSUE-013`, `ISSUE-014` usw.
- Ein Befund nennt Schwere, Status, betroffene IDs, Reproduktion/Nachweis, Auswirkung und nächsten Schritt.
- Ein behobener Punkt wandert mit Nachweis auf `RESOLVED`; die Begründung bleibt sichtbar.
- Ein blockierender Befund sperrt nur die betroffene Freigabe, nicht unabhängige Bereiche.
- Fehlende externe Treiber oder Geräte werden als Blockade des betroffenen Laufs geführt, nicht als bestandener Test.
- Produktfehler dürfen niemals durch eine Änderung des Sollwerts „gelöst“ werden.
