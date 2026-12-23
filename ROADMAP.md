# ROADMAP.md — Baufolge und Arbeitspakete

Stand: 2026-12-23  
Aktuelle Stufe: **P0 · Vertrag in Arbeit**. Kein Anwendungscode, keine Produktmessung, keine Produktabnahme.

Die Reihenfolge ist durch P04 verbindlich. Eine Stufe beginnt erst, wenn die vorherige ihre Austrittsbedingung nachweislich erfüllt hat. Jede Stufe muss die Tests aller früheren Stufen weiter bestehen. Ein Zwischenstand wird ausdrücklich als Prototyp oder Teilversion bezeichnet.

## 1. Stufenübersicht

| Stufe | Ziel | Status | Austrittsbedingung (Kurzfassung) |
|---|---|---|---|
| P0 · Vertrag | Verbindliche Bau- und Prüfbasis | IN_PROGRESS | Versionen, Schriften, Quellinventar, Befehls-/Feldregister eingefroren; alle MS-Fälle Modul/Test/Verantwortung zugeordnet; doppeldeutige Fälle gelöst; Prüfdaten und Designmaße unabhängig reviewt. |
| P1 · Kern | Belastbarer musikalischer Kern | OPEN | Brüche, Zeitbaum, IDs, Stimmen, Halteketten, Verlauf, Paket und Journal; 100.000 reproduzierbare Änderungen mit vollständigem Undo/Redo und Validierung nach jedem Schritt; jede Speicherunterbrechung getestet. |
| P2 · Erster spielbarer Ausschnitt | Vertikaler Durchstich A01 | OPEN | Startfenster, Eingabe/Navigation, Klavier, ein Bogen, eine Gabel, eine Taktänderung, Basiston und PDF; A01 per Tastatur und Maus identisch; erste S/M/L-Messung mit behobenen Abweichungen. |
| P3 · Satz und Sichten | Vollständiger Satz und verknüpfte Sichten | OPEN | L vollständig; Auszüge, Texte, Druck, Timeline, Barrierefreiheitsbaum; inkrementeller und kompletter Umbruch identisch; Sichtwechsel ohne Verlust von Cursor, Klang und Verknüpfung. |
| P4 · Musikalische Breite | Notation und Spezialwerkzeuge | OPEN | N vollständig; alle Profile, Stimmungen, D03/D04, Spezialzeichen, Teilungen und Werkzeuge; NT01–NT15 und zugehörige Matrixfälle durchgeführt. |
| P5 · Klang | Wiedergabe, Mischer, Geräte | OPEN | W vollständig; Formgraph, Aufnahme, Mischer, Kanäle, Geräte, Offlineexport und Ausfalltests; W10.01–W10.14, 30-Minuten-Lauf und erzwungener Hilfsprozessausfall. |
| P6 · Austausch | Dateien, CLI, Erweiterungen | OPEN | X vollständig; CLI, Erweiterungen, Datei-/Medientests, lokale Ersatzwege; Referenzdateien und Fremdprogramme zum Rücklesen; keine ungemeldeten Verluste. |
| P7 · Bedienqualität | Visuelle, assistive und Plattformqualität | OPEN | Alle Layoutgrößen/Bewegungszustände; drei Plattformen; Screenreader, Braille, Tastatur, Maus, Stift und MIDI; Nutzertests mit Wiederholung nach Korrekturen. |
| P8 · Freigabe | Freigabereife Auslieferung | OPEN | Alle Kern-/Ersatzfälle auf geeigneten Systemen bestanden; Referenzinventur geschlossen; P03 bestanden; keine offenen Datenverlust-, Absturz- oder Barrierefreiheitsblocker; Installation/Offline auf sauberem System. |

Die detaillierten verbindlichen Fassungen stehen in P04 und in `REQUIREMENTS.tsv` unter `STAGE-P0` bis `STAGE-P8`.

## 2. P0 · Vertrag — Arbeitspakete

**Ziel:** Die Spezifikation wird in prüfbare Technik, Daten und Nachweise übersetzt. P0 ist keine Anwendungsimplementierung.

| Paket | Inhalt | Status | Nachweis / Abhängigkeit |
|---|---|---|---|
| P0.1 · Spezifikation und Prüfbarkeit | Gesamten Bauplan, Startdatei, Matrix, Inventar und Einzelkapitel lesen; Struktur, IDs, Zählungen und Konsistenz prüfen; visuelle Referenzen sichten. | abgeschlossen | `TESTING.md`, Abschnitt 4; `DEVELOPMENT_STATUS.md`. |
| P0.2 · Projektgedächtnis | `AGENTS.md`, `ARCHITECTURE.md`, `DEVELOPMENT_STATUS.md`, `ROADMAP.md`, `DECISIONS.md`, `KNOWN_ISSUES.md`, `PERFORMANCE.md`, `TESTING.md`, `REQUIREMENTS.tsv`, `SESSION_HANDOFF.md` anlegen und aufeinander abstimmen. | abgeschlossen | Vorliegende Dateien; Register mit 1.699 Zeilen. |
| P0.3 · Lokale Versionsbaseline | Quellpaket unverändert versionieren; Projektgedächtnis als Baseline sichern; kein Remote. | abgeschlossen | Lokaler Git-Commit; `git status` und `git log`. |
| P0.4 · Toolchain- und Schriftfixierung | Rust-2024-Toolchain, Qt 6.8, C++20-Compiler, CMake und Plattform-SDKs versionieren; Inter 4.001, Source Serif 4.004 und Bravura 1.482 mit SHA-256 feststellen, fehlende Dateien als Fehler melden. | offen | Host hat Rust 1.99, CMake 4.4.3, Apple Clang 21; Qt 6.8 nicht gefunden; Fontdateien nicht im Projekt. |
| P0.5 · Referenzartefakte und Lizenzen | MuseScore-Studiostand 4.7.8/f40e076, Handbuch-/Inventarquellen, FluidR3 GM 3.1-5.2, VST3-Testträger, FFmpeg und Testkorpora lokal archivieren; Herkunft, Prüfsummen und Lizenzen dokumentieren. | offen | Keine stillschweigende Netzabhängigkeit; Rechteprüfung vor Übernahme. |
| P0.6 · Inventar-Triage | 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten und 71 Stimmungen klassifizieren, mit Tests verbinden und Abdeckung ausweisen. | offen | `REQUIREMENTS.tsv` enthält 1.185 Einzeleinträge; Klassifikation und Nachweise fehlen. |
| P0.7 · Befehls- und Feldregister | Einheitliche Befehls-IDs, Namen, Aliase, Zieltypen, Parameter, Vorschauen, Kürzel und Suchbegriffe; vollständiges Feldverzeichnis aus D/N/W mit Typ, Einheit, Standard, Grenzen, Abhängigkeiten und Minimal-/Vollbeispielen; ABI- und Formatvertrag. | offen | Noch kein Schema, keine Codegenerierung, keine Signatur. |
| P0.8 · Prüfdaten und Designmaße | S/M/L-Nativedateien, „Faden“, Erkennungsmelodie, NT-/W10-Eingaben, Importkorpora, V01–V04-Maße und Referenzrenderer-Bedingungen unabhängig festlegen und archivieren. | offen | Keine Testdateien im Projekt; keine Referenzhardware. |
| P0.9 · Vollständige Zuordnung | Jeder MS-Fall, NT-Fall, W10-Fall und Inventareintrag erhält endgültig Modul, Testdatei/Testfall, Verantwortlichkeit und Status; Abhängigkeiten zu P1–P8 werden sichtbar. | offen | Aktuelle Modulzuordnung ist vorläufig und nur auf Bereichsebene. |
| P0.10 · Unabhängiger Review und Gate | Prüfdaten und Designmaße gegen Spezifikation reviewen; offene Entscheidungen schließen oder Freigaben gezielt sperren; `GATE-P0` tatsächlich durchführen. | offen | Erst nach P0.4–P0.9 möglich. |

**Aktueller P0-Fortschritt:** P0.1–P0.3 sind als Grundlage abgeschlossen; die P0-Gesamtstufe bleibt **IN_PROGRESS**, bis P0.4–P0.10 nachweislich abgeschlossen sind. `STAGE-P0` und `REQUIREMENTS.tsv` dokumentieren diesen Unterschied.

## 3. P1–P8 — Grobe Arbeitsfolge

### P1 · Kern

- Exakte rationale Zeit, Zeitbaum, IDs, Stimmen, Halteketten, Lücken und synthetische Pausen.
- Befehls-/Transaktionsmodell, Undo/Redo, Zwischenablage, Journal, `.velin`-Paket und atomare Sicherung.
- 100.000 reproduzierbare Änderungen, danach vollständiges Undo/Redo, Validierung nach jedem Schritt.
- Abbruch nach jedem einzelnen Schreibschritt; mindestens die letzte erfolgreiche Fassung bleibt lesbar.
- Voraussetzung für P1: P0-Gate abgeschlossen.

### P2 · Erster spielbarer Ausschnitt

- Startfenster, Eingabe und Navigation, Klavier, ein Bogen, eine Gabel, eine Taktänderung, Basiston und PDF (Bezeichnung gemäß P04).
- A01 über Tastatur und Maus identisch; Vorschau und Escape; ein Undo je Drag.
- Erste S/M/L-Messung; Abweichungen vor Ausbau beheben.
- Latenz- und Speichermessungen werden nicht durch Funktionsbeschneidung „bestanden“.

### P3 · Satz und Sichten

- L vollständig: Buchprofil, Umbruch, Linien, Kollisionen, Seiten, Auszüge, Rahmen, Rich Text, Druck.
- Timeline, Accessibility-Baum, zwei Sichten, verknüpfte Auswahl, unabhängige Umbruch-/Zoomzustände.
- Inkrementelle Umbrüche müssen mit vollständigem Neusatz übereinstimmen.
- Druck-/PDF-Referenzen und V04-Vorbereitung.

### P4 · Musikalische Breite

- N vollständig, alle 646 Instrumentprofile, 71 Stimmungen, D03/D04, Schlagwerk, TAB, Gitarrentechniken, Akkord-/Generalbass, Spezialnotation, Texte.
- NT01–NT15 und die zugehörigen MS-Fälle.
- Inventarabweichungen werden geschlossen oder ausdrücklich als offene Lücke mit Freigabesperre geführt.

### P5 · Klang

- W vollständig: Formgraph, Wiederholungen/Sprünge, Tempo, Dynamik, Artikulation, Pedale, Soundflags, Transport, Aufnahme, Mischer, Geräte, MIDI, Offlineexport.
- W10.01–W10.14, 30-Minuten-Audiolauf, Callback-Messung, Geräteverlust und VST3-Hilfsprozessausfall.
- Wiedergabe, Vorschau und Export nutzen dieselbe Realisierung.

### P6 · Austausch

- X vollständig: `.velin`, MusicXML/MXL, MSCZ/MSCX, MEI, MIDI, Altformate, native Paket-/Ordnerform, Journal und Migration.
- CLI `velin`, Stapelverarbeitung, Erweiterungen, lokale Ersatzwege für externe Arbeitsweisen.
- Referenzdateien mit MuseScore 4.7.8 zurücklesen, soweit verfügbar; Abweichungen klassifizieren und sichtbar machen.
- Keine ungemeldeten Verluste.

### P7 · Bedienqualität

- V01–V04, U01–U05 und B01–B05 auf 760×520, 1024×768, 1440×900 und 1920×1080.
- Hell/Dunkel, 100 %/200 % UI-Skalierung, Standard und reduzierte Bewegung.
- macOS 14+, Windows 11 x64, Ubuntu 24.04 x64 mit Wayland und X11.
- VoiceOver, NVDA, Orca, Braille, Tastatur, Maus, Stift und MIDI.
- Nutzertests gemäß P05 mit frischen Gruppen nach Korrekturen.

### P8 · Freigabe

- Alle Kernfälle und verbindlichen Ersatzfälle auf geeigneten Systemen bestanden.
- Referenzinventur geschlossen; Abdeckung nach Bereich, Plattform und Typ ausgewiesen.
- P03 bestanden; keine offenen Datenverlust-, Absturz- oder Barrierefreiheitsblocker.
- Installation und Offlinebetrieb auf sauberem System.
- Jede Abweichung von der Spezifikation ist versioniert beschlossen und getestet.

## 4. P0-Abhängigkeiten und Risikopunkte

| Abhängigkeit | Betroffene Pakete | Fehlt aktuell | Auswirkung |
|---|---|---|---|
| Qt 6.8 | P0.4, P2, P3, P7 | Auf dem Host nicht gefunden. | Kein Oberflächenbuild möglich. |
| Referenzschriften mit Prüfsumme | P0.4, P3, P7 | Nicht im Projekt nachgewiesen. | Metrik- und V04-Abnahme nicht möglich. |
| MuseScore-Referenzstand und -handbuch | P0.5, P3–P6, P7 | Nicht lokal archiviert. | Vergleich und Inventarabdeckung nicht belegbar. |
| FluidR3 GM und VST3-Testträger | P0.5, P5 | Nicht gesichert. | Kein authentischer Basisklang-/VST3-Nachweis. |
| Referenzdateien und Testkorpora | P0.8, P4–P6 | Nicht vorhanden. | Import-, Roundtrip- und Erkennungstests nicht durchführbar. |
| Windows-/Ubuntu-Systeme | P7, P8 | Auf macOS-Host nicht verfügbar. | Plattformabnahme offen. |
| Referenzhardware | P0.8, P2, P8 | Host ist M1 Pro/16 GB, nicht die P03-Referenz. | P03-Messwerte nicht als Abnahme verwendbar. |

## 5. Verbindliche Fortsetzung

Der nächste konkrete Schritt ist **P0.4**: die vorhandenen und fehlenden Toolchain-/Plattformkomponenten und die drei Referenzschriften mit Prüfsummen festzuhalten, ohne die Anwendung zu beginnen. Danach folgen Referenzbeschaffung/Lizenzinventar und die Inventar-Triage.

Vor P0.4 wird keine Anwendungsdatei, kein Crate, kein Qt-Projekt und kein Testharnisch für Produktfunktionen angelegt. Die weitere Beauftragung entscheidet, ob P0 fortgesetzt oder eine andere zulässige Phase ausdrücklich freigegeben wird.
