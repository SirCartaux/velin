# SESSION_HANDOFF.md — Wiedereinstieg in die nächste Sitzung

Stand: 2026-12-23  
Übergebenes Arbeitspaket: **P0.1–P0.3 · Spezifikation verstehen, Projektgedächtnis einrichten, lokale Baseline**  
Nächster Schritt: **P0.4 · Toolchain- und Schriftfixierung**  
Anwendungsimplementierung: **nicht begonnen, nicht beauftragt**

## 1. Wichtigste Aussage

Vélin ist noch keine Anwendung. Es existiert kein Quellcode, kein Build, kein Testharnisch und keine Produktmessung. Der erste Auftrag wurde als reine Vertrags- und Projektgedächtnisaufgabe ausgeführt. Jede spätere Sitzung muss dies als Ausgangspunkt nehmen und darf keine nicht vorhandene Implementierung voraussetzen.

P0 ist **nicht** abgeschlossen. Die Stufe bleibt `IN_PROGRESS`; P1–P8 sind `OPEN`.

## 2. In dieser Sitzung tatsächlich umgesetzt

- Den verbindlichen Bauplan einschließlich A, U, V, B, D, N, L, W, X, P, R, sämtlicher 360 Matrixfälle, des Inventars und der Einzelkapitel vollständig gelesen.
- Die Spezifikationsmatrix auf 360 eindeutige, lückenlose IDs, 25 Bereiche, 353 Kern-/7 Extern-Fälle und 138 Quellen geprüft.
- Matrix, M-Kapitel und die 12 Matrix-Einzeldateien auf exakte Übereinstimmung abgeglichen.
- Das Inventar auf 1.185 eindeutige Einträge und die geforderte Klassenverteilung 646/41/274/153/71 geprüft und mit dem Inventarabschnitt des Bauplans abgeglichen.
- Die 11 Einzelkapitel auf Übereinstimmung mit den Hauptabschnitten geprüft.
- V01, V02 und V03 gesichtet: jeweils 1440 × 900 RGB; V01 Schreibzustand, V02 Dynamikeditor, V03 Taktartdialog.
- Das Anforderungsregister mit 1.699 Zeilen angelegt.
- Die zehn geforderten Projektgedächtnisdateien angelegt und aufeinander bezogen.
- Lokale Git-Baseline mit unveränderter Spezifikation und Projektgedächtnis als Commit `f42cf0b` angelegt; kein Remote.

## 3. Geänderte/neu angelegte Dateien

| Datei | Zweck |
|---|---|
| `AGENTS.md` | Dauerhafte Arbeitsanweisung für alle weiteren Arbeiten. |
| `ARCHITECTURE.md` | Logische Architektur, Schichten, Datenmodell-Invarianten, Threading, offene Architekturentscheidungen. |
| `DEVELOPMENT_STATUS.md` | Tatsächlicher Stand, Statuszahlen, P0-Checkliste, nächster Schritt. |
| `ROADMAP.md` | Verbindliche P0–P8-Folge, P0-Arbeitspakete, Abhängigkeiten, Risiken. |
| `DECISIONS.md` | Getroffene Beschlüsse und offene Entscheidungen. |
| `KNOWN_ISSUES.md` | Fehlende Voraussetzungen, Risiken, Blockaden; keine Produktfehler behauptet. |
| `PERFORMANCE.md` | Zielwerte, Messverfahren, ausdrücklich keine Messwerte vorhanden. |
| `TESTING.md` | Prüfstrategie, Matrixumfang, tatsächlich ausgeführte Spezifikationsvorprüfungen, Nachweisformat. |
| `REQUIREMENTS.tsv` | 1.699 Anforderungszeilen einschließlich aller 360 MS-Fälle und 1.185 Inventareinträge. |
| `SESSION_HANDOFF.md` | Diese Übergabe. |
| `.gitignore` | Schutz vor späteren Build-/Betriebsartefakten; noch keine Builddaten vorhanden. |
| `.gitattributes` | LF-Normalisierung für Text und Binärkennzeichnung für Referenzmedien. |

Die Spezifikationsdateien `Velin-Bauplan.md`, `Velin-Bauplan.pdf`, `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, `00-Start.md`, `V01.png`, `V02.png`, `V03.png` und `Kapitel/*` wurden nicht verändert.

## 4. Tatsächlich ausgeführte Tests

**Produkttests:** keine. Kein Build, keine Anwendung, kein Testharnisch.

**Ausgeführte Spezifikationsvorprüfungen:**

| Prüfung | Ergebnis |
|---|---|
| Matrix: 360 Zeilen, eindeutige IDs, exakte Sequenz MS-001–MS-360, keine leeren Felder, 25 Bereiche, 138 Quellen, 353 Kern / 7 Extern. | bestanden |
| Matrix gegen M-Kapitel: alle 360 Fälle in ID, Bereich, Funktion, Soll-Test, Quelle, Typ gleich. | bestanden |
| 12 Matrix-Einzeldateien gegen Gesamtmatrix: 360 Zeilen identisch. | bestanden |
| Inventar: 1.185 Zeilen, 1.185 eindeutige Paare, Klassen 646/41/274/153/71; exakt gleich mit dem Bauplan-Inventar. | bestanden |
| 11 Einzelkapitel: byteinhaltlich gleich mit den Hauptabschnitten. | bestanden |
| Visuelle Referenzen: drei PNGs, 1440 × 900, RGB; manuelle Sichtung. | bestanden als Sichtprüfung, nicht als V04-Abnahme |
| Host/Werkzeuge: macOS 27.0.1 arm64, M1 Pro, 16 GB; Rust 1.99.0, Cargo 1.99.0, CMake 4.4.3, Apple Clang 21.0.0, Git 2.54.0, Python 3.14.3; Qt 6.8 nicht gefunden. | erfasst; Lücke dokumentiert |
| Register selbst: 1.699 Zeilen, 11 Spalten, keine leeren Pflichtfelder; Status ausschließlich `OPEN` (1.698) und `IN_PROGRESS` (1). | bestanden |

Diese Vorprüfungen begründen **keine** `VERIFIED`-Zeile. Die offiziellen 360 MS-Fälle, NT- und W10-Fälle sind nicht ausgeführt.

## 5. Gemessene Leistungswerte

**Keine.** Es gibt keine Anwendung und keinen Release-Build. Die in `PERFORMANCE.md` dokumentierten Zahlen sind ausschließlich P03-Zielwerte. Der Host ist nicht die P03-Referenzhardware (M1 Pro/16 GB statt MacBook Air M1/8 GB).

## 6. Bekannte Fehler und Blockaden

Es gibt keine bekannten Produktfehler, weil kein Produktcode existiert. Offen sind:

- P0 nicht abgeschlossen; insbesondere Toolchain-/Schriftfixierung, Referenzbeschaffung, Befehls-/Feldregister, Testdaten und Review.
- Qt 6.8/Qt Quick fehlt auf dem Host.
- Inter 4.001, Source Serif 4.004 und Bravura 1.482 sind nicht mit den geforderten SHA-256-Werten im Projekt belegt.
- MuseScore-Referenzstand 4.7.8/f40e076, FluidR3 GM, VST3-Testträger, FFmpeg und Testkorpora fehlen.
- Windows-11-, Ubuntu-24.04-/Wayland-/X11- und macOS-14-Prüfsysteme fehlen.
- 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten und 71 Stimmungen sind erfasst, aber noch nicht gegen die Referenz klassifiziert und geprüft.
- Testkorpora und Referenzhardware fehlen.
- Modulzuordnungen im Register sind vorläufig; Verantwortlichkeiten, Testdateien und Oberflächenpfade fehlen.
- Geplante Tests (`VT-*`, `GATE-P*`) sind nicht implementiert; Testorchestrierung/Nachweisablage fehlen.

Details: `KNOWN_ISSUES.md`.

## 7. Offene Anforderungen

- 1.699 Registerzeilen: 1.698 `OPEN`, 1 `IN_PROGRESS` (`STAGE-P0`), 0 `IMPLEMENTED`, 0 `VERIFIED`, 0 `BLOCKED`.
- P0-Gate offen; P1–P8 offen.
- Keine der 360 MS-Abnahmen, keine NT- und keine W10-Prüfung wurde ausgeführt.
- Keine P03-Messung wurde durchgeführt.
- Keine Plattform-, Screenreader-, Braille- oder Nutzerabnahme wurde durchgeführt.

## 8. Verbindliche nächste Schritte

1. Zu Sitzungsbeginn `AGENTS.md`, `DEVELOPMENT_STATUS.md`, `SESSION_HANDOFF.md` und A02/P04 lesen.
2. `git status` und `git log` prüfen. Baseline muss unverändert sein; keine Spezifikationsdateien editieren.
3. **P0.4** beginnen: vorhandene und fehlende Toolchain-/Plattformkomponenten sowie die drei Referenzschriften mit SHA-256 dokumentieren. Fehlende Dateien als Fehler melden, nicht als „später“ verdecken.
4. Danach P0.5 (Referenzartefakte/Lizenzen), P0.6 (Inventar-Triage), P0.7 (Befehls-/Feldregister), P0.8 (Testdaten/Designmaße), P0.9 (vollständige Zuordnung), P0.10 (Review/Gate).
5. Erst nach abgeschlossenem P0 und ausdrücklicher späterer Beauftragung mit P1 beginnen.

**Nicht als Nächstes tun:** Anwendungscode schreiben, Qt-Projekt anlegen, produktive Tests vortäuschen, Spezifikationswerte abschwächen, Inventar bereinigen, Referenzen still ersetzen, Messwerte erfinden, veröffentlichen oder ein Remote anlegen.

## 9. Offene Entscheidungen mit höchster Priorität

- `OPEN-001`: Crate-/Target-Struktur und Build-Werkzeuge.
- `OPEN-002`: C-ABI-Vertrag und Versionierung.
- `OPEN-003`: Qt-Quick-Rendererintegration und Textshaping.
- `OPEN-004`: Audio-Backends und Gerätemodell.
- `OPEN-005`: VST3-Host und Zustandssicherung.
- `OPEN-006`: Fontdateien/Lizenzen/Packaging.
- `OPEN-007`: Referenz- und Altformat-Testkorpora.
- `OPEN-008`: Feld-/Befehlsregister-Schema.
- `OPEN-010`: Triage auffälliger Inventarkennungen, z. B. `a-bass-clarinet-bass-clef)`.

Die vollständige Liste steht in `DECISIONS.md`.

## 10. Git-Zustand

- Lokales Repository, Branch `main`, **kein Remote**.
- Initialer Baseline-Commit: `f42cf0b` (unveränderte Spezifikation, Referenzbilder und Projektgedächtnis). Nach redaktioneller Nachführung dieses Handoffs kann `HEAD` um einen reinen Dokumentations-Commit weitergezogen sein; maßgeblich ist `git log`.
- Spezifikationsdateien sind nicht verändert.
- Bei Wiedereinstieg `git log -1 --stat` prüfen. Es wurde nichts veröffentlicht oder gepusht.

## 11. Freigabestatus

**P0:** nicht bestanden/abgeschlossen (in Arbeit).  
**P1–P8:** nicht begonnen.  
**Anwendung:** nicht vorhanden.  
**Produktabnahme:** nicht begonnen.  
**Nächster konkreter Schritt:** P0.4 Toolchain- und Schriftfixierung.
