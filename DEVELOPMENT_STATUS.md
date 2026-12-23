# DEVELOPMENT_STATUS.md — Tatsächlicher Projektstand

Stand: 2026-12-23  
Phase: **P0 · Vertrag in Arbeit**  
Softwarestand: **keine Anwendung, kein Quellcode, kein Build, kein Produkttest**

## 1. Kurzstatus

| Frage | Antwort |
|---|---|
| Wurde die vollständige Spezifikation gelesen? | Ja: `00-Start.md`, `Velin-Bauplan.md` einschließlich aller Fachkapitel, Matrix, Inventar und der Einzelkapitel; V01–V03 wurden gesichtet. |
| Ist das dauerhafte Projektgedächtnis eingerichtet? | Ja: zehn Pflichtdateien angelegt, dazu das Anforderungsregister. |
| Gibt es Anwendungscode? | Nein. |
| Wurde kompiliert oder die Anwendung gestartet? | Nein; es existiert nichts zu kompilieren oder zu starten. |
| Wurden Produkttests ausgeführt? | Nein. Ausgeführt wurden ausschließlich Spezifikations- und Umgebungsvorprüfungen (TESTING.md, Abschnitt 4). |
| Wurden Leistungsmessungen durchgeführt? | Nein; PERFORMANCE.md enthält nur Zielwerte. |
| Ist P0 abgeschlossen? | Nein. P0.1–P0.3 sind erledigt; P0.4–P0.10 sind offen. |
| Ist P1 begonnen? | Nein. |
| Gibt es ein lokales Git-Repository? | Ja; Baseline aus unveränderter Spezifikation und Projektgedächtnis lokal, kein Remote. |

## 2. Erledigtes Arbeitspaket dieser Sitzung

Arbeitspaket: **P0.1–P0.3 · Bestandsaufnahme, Projektgedächtnis, lokale Baseline**

- Vollständige Lektüre und Strukturprüfung der Spezifikation.
- Prüfung der Matrix: 360 fortlaufende, eindeutige Fälle; 353 Kern, 7 Extern; 25 Bereiche; 138 Quellen.
- Prüfung des Inventars: 1.185 eindeutige Einträge; 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen.
- Abgleich von Matrix, M-Kapitel, den 12 Matrix-Einzeldateien, Inventar und Inventarabschnitt des Bauplans.
- Abgleich der 11 Einzelkapitel mit den entsprechenden Abschnitten des Haupttexts.
- Sichtung der drei visuellen Referenzen; Maße 1440 × 900, RGB.
- Anlage des Anforderungsregisters mit **1.699 Zeilen**.
- Anlage der dauerhaften Projektdateien.
- Lokale Git-Baseline ohne Remote.

**Nicht erledigt und ausdrücklich nicht behauptet:** Toolchain-/Schriftfixierung, Referenzbeschaffung, Inventar-Triage, Befehls-/Feldregister, Testdaten, vollständige Verantwortungszuordnung, unabhängiger Review und P0-Gate.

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
| `OPEN` | 1.698 |
| `IN_PROGRESS` | 1 |
| `IMPLEMENTED` | 0 |
| `VERIFIED` | 0 |
| `BLOCKED` | 0 |

Die eine `IN_PROGRESS`-Zeile ist `STAGE-P0`. Alle Produktanforderungen sind `OPEN`; es gibt keine Produktimplementierung und keinen Produkttest. `test_result` ist für alle Produktzeilen `nicht ausgeführt`.

Die Modulzuordnung ist ein vorläufiger Erststand. Die vollständige Zuordnung zu Oberfläche, Kernoperation, Testdatei/Testfall und Verantwortlichkeit bleibt P0-Arbeit.

## 4. P0-Checkliste

- [x] P0.1 Spezifikation, Matrix, Inventar und visuelle Referenzen gesichtet und auf Konsistenz geprüft.
- [x] P0.2 Projektgedächtnisdateien und Anforderungsregister angelegt.
- [x] P0.3 Lokale Git-Baseline ohne Remote angelegt.
- [ ] P0.4 Toolchain und Referenzschriften mit Prüfsummen fixiert; fehlende Dateien als Fehler gemeldet.
- [ ] P0.5 Referenzartefakte und Lizenzen beschafft und archiviert.
- [ ] P0.6 Inventar-Triage für 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen.
- [ ] P0.7 Befehls- und Feldregister sowie ABI-/Formatvertrag.
- [ ] P0.8 Testdaten, S/M/L-Dateien, Designmaße und Referenzrenderer-Bedingungen.
- [ ] P0.9 Vollständige Zuordnung von Anforderungen zu Modul, Test und Verantwortlichkeit.
- [ ] P0.10 Unabhängiger Review und bestandenes `GATE-P0`.

P0 bleibt `IN_PROGRESS`, bis P0.4–P0.10 nachweislich abgeschlossen sind.

## 5. Test- und Messstatus

Ausgeführte Vorprüfungen (keine Produktabnahme):

- Matrix: 360/360 IDs vorhanden, eindeutig und lückenlos; 25 Bereiche; 353 Kern / 7 Extern; keine leeren Felder.
- M-Kapitel und 12 Einzeldateien: exakte Übereinstimmung mit der Matrix.
- Inventar: 1.185/1.185 eindeutige Einträge, Klassenverteilung 646/41/274/153/71; Übereinstimmung mit dem Inventarabschnitt des Bauplans.
- Einzelkapitel: 11/11 byteinhaltlich gleich mit den Hauptabschnitten.
- Bilddateien: drei lesbare RGB-PNGs mit 1440 × 900; Sichtprüfung bestanden. Das ist keine Pixel- oder V04-Abnahme.
- Umgebungsprüfung: macOS 27.0.1 arm64, Rust 1.99.0, CMake 4.4.3, Apple Clang 21.0.0; Qt 6.8 nicht gefunden; Referenzschriften nicht belegt.

Detaillierte Nachweise: `TESTING.md`.

- Produkttests: **0 ausgeführt**.
- Leistungsmessungen: **0 durchgeführt**.
- Build: **nicht vorhanden**.
- Anwendungsstart: **nicht möglich/nicht durchgeführt**.

## 6. Umgebung und bekannte Lücken

- Host: macOS 27.0.1 arm64, Apple M1 Pro, 16 GB RAM. Das ist nicht die P03-Referenz (MacBook Air M1, 8 GB).
- Qt 6.8/Qt Quick nicht gefunden; Windows-11- und Ubuntu-24.04-Prüfsysteme fehlen.
- MuseScore-Referenzstand, Fontdateien, FluidR3 GM, VST3-Testträger, FFmpeg, Testkorpora und Inventarnachweise fehlen bzw. sind nicht lokal belegt.
- Genauere Risiken und Blockaden: `KNOWN_ISSUES.md`.
- Offene Entscheidungen: `DECISIONS.md`, Abschnitt 2.

## 7. Nächster konkreter Arbeitsschritt

**P0.4 · Toolchain- und Schriftfixierung:** vorhandene/fehlende Plattform-SDKs, Qt 6.8, C++20-Werkzeuge und die drei Referenzschriften mit SHA-256 dokumentieren; fehlende Dateien als Fehler führen. Keine Anwendungsimplementierung.

Danach: P0.5 Referenzbeschaffung/Lizenzinventar und P0.6 Inventar-Triage. Der Einstieg ist in `SESSION_HANDOFF.md` und `ROADMAP.md` beschrieben.

## 8. Änderungshistorie

| Datum | Paket | Änderung |
|---|---|---|
| 2026-12-23 | P0.1–P0.3 | Bestandsaufnahme, Projektgedächtnis, Anforderungsregister, lokale Baseline. Keine Anwendung. |
