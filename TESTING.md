# TESTING.md — Prüfstrategie, Nachweise und tatsächlich ausgeführte Prüfungen

Stand: 2026-12-23  
Produktstatus: **keine Anwendung, kein Quellcode, keine Produkttests ausgeführt.**  
Ausgeführt wurden ausschließlich Spezifikations- und Umgebungsvorprüfungen, die unten als solche gekennzeichnet sind. Sie begründen **keine** Zeile mit Status `VERIFIED` oder `IMPLEMENTED` im Anforderungsregister.

## 1. Grundregeln

- Ein Test gilt nur als bestanden, wenn er tatsächlich ausgeführt wurde und das Ergebnis nachweisbar ist.
- `REQUIREMENTS.tsv` enthält keine erfundenen Testergebnisse. Geplante Testfälle sind `VT-*` oder `GATE-P*` und derzeit ausdrücklich nicht implementiert.
- Ein Test oder Sollwert wird niemals verändert, weil eine Implementierung ihn nicht besteht.
- Tests prüfen generische Regeln; es gibt keine fest einprogrammierten Ergebnisse für Testpartituren.
- Jede musikalische Änderung wird mit Vorzustand, Operation, Rückgängig, Wiederholen, Speichern, Schließen und Wiederöffnen geprüft, soweit die gleichzeitige Prüfung zulässig ist.
- Getestet wird auf mehreren Ebenen: Modell, Befehl, Satz, Anzeige, Klang, Datei, Export, Barrierefreiheit, Plattform und Leistung. Eine dieser Ebenen allein genügt nicht.
- Testläufe werden mit Prüf-ID, Unterfall, Zielsystem, Build, Eingabestand, Befehlspfad, Ergebnis, Nachweisdatei und Verantwortlichkeit protokolliert (R03).
- Fehlende Fremdtreiber/Geräte blockieren nur den betroffenen Lauf und werden als Blockade dokumentiert. Sie werden nicht als bestanden gezählt.
- Tests dürfen nicht durch eine Abschwächung der Spezifikation, durch stilles Weglassen von Stimmen oder durch deaktivierte Prüfungen „grün“ werden.

## 2. Test-IDs und Ebenen

| Testfamilie | Bedeutung | Status |
|---|---|---|
| `MS-001`–`MS-360` | Verbindliche Fälle aus `Velin-Pruefmatrix.tsv`; 353 Kern, 7 Extern. | definiert, nicht ausgeführt |
| `NT01`–`NT15` | Zusätzliche Übernahme-/Rückweg-/Persistenzfälle aus N11. | definiert, nicht ausgeführt |
| `W10.01`–`W10.14` | Exakte Wiedergabe-Abnahmefälle aus W10. | definiert, nicht ausgeführt |
| `VT-<Kapitel>-<nr>` | Aus abgeleiteten Anforderungen geplante Verifikationen. | geplant, nicht implementiert |
| `VT-INST-###`, `VT-TMPL-###`, `VT-ACT-###`, `VT-DOC-###`, `VT-TUNE-###` | Geplante Einzelnachweise der 1.185 Inventareinträge. | geplant, nicht implementiert |
| `GATE-P0`–`GATE-P8` | Austrittsprüfungen der Baufolge. | geplant; P0 in Arbeit, P1–P8 offen |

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
- Jede Plattform, Speicher- und Energieklasse getrennt; keine Übertragung eines Ergebnisses auf eine andere Plattform.

## 4. Tatsächlich ausgeführte Spezifikationsvorprüfungen

Diese Prüfungen wurden am 2026-12-23 auf dem Host ausgeführt. Sie prüfen die **Übergabedaten**, nicht die Anwendung. Sie sind keine Produktabnahmen.

| ID | Prüfung | Ergebnis | Nachweis |
|---|---|---|---|
| SPEC-001 | Vollständiges Lesen von `00-Start.md`, `Velin-Bauplan.md` (2.581 Zeilen) einschließlich aller Kapitel, Matrix, Inventar und der 11 Einzelkapitel; Sichtung von V01–V03. | abgeschlossen | Sitzungsprotokoll; diese Datei. |
| SPEC-002 | Matrixstruktur und -inhalt: 360 Zeilen, 360 eindeutige IDs, exakt fortlaufend `MS-001`–`MS-360`, keine leeren Felder, 25 Bereiche, 138 Quellen, 353 Kern / 7 Extern. | bestanden | Python-Prüflauf, unten dokumentiert. |
| SPEC-003 | Abgleich der Matrix mit dem M-Kapitel des Bauplans: 360 Einträge, ID, Bereich, Funktion, Soll-Test, Quelle und Typ stimmen überein. | bestanden | Python-Prüflauf. |
| SPEC-004 | Abgleich der 12 Matrix-Kapiteldateien (je 30 Fälle) mit der Gesamtmatrix: alle 360 Zeilen identisch. | bestanden | Python-Prüflauf. |
| SPEC-005 | Inventar: 1.185 Zeilen, 1.185 eindeutige Paare aus Klasse und Kennung; Klassen 646 Instrumente, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten, 71 Stimmungen; exakte Übereinstimmung mit dem Inventarabschnitt des Bauplans. | bestanden | Python-Prüflauf. |
| SPEC-006 | Einzelkapitel `01-A.md` bis `11-R.md`: alle 11 Dateien sind byteinhaltlich mit den entsprechenden Abschnitten des Bauplans identisch (jeweils nach Entfernen des abschließenden Zeilenumbruchs). | bestanden | Python-Prüflauf. |
| SPEC-007 | Visuelle Referenzen: V01, V02 und V03 sind lesbare PNG-Dateien, jeweils 1440 × 900, RGB. Inhaltliche Sichtung: V01 Schreibzustand „Faden“; V02 Dynamikeditor am p; V03 Taktartdialog mit 7/8-Vorschau 2+2+3. | bestanden (Sichtprüfung, keine Pixelabnahme) | Bilddateien; SHA-256 in DEC-0001. |
| SPEC-008 | SHA-256-Baseline der Übergabedateien erfasst. | bestanden | DEC-0001. |
| ENV-001 | Host- und Werkzeugprüfung: macOS 27.0.1 arm64 (Apple M1 Pro, 16 GB), Rust 1.99.0, Cargo 1.99.0, CMake 4.4.3, Apple Clang 21.0.0, Git 2.54.0, Python 3.14.3; `qmake6`/`qtpaths6` nicht gefunden; keine Qt-6.8-Standardinstallation gefunden. | erfasst; Toolchainlücke dokumentiert | KNOWN_ISSUES ISSUE-003, ISSUE-007. |

Zusätzliche manuelle Feststellungen:

- Im Benutzerfontordner liegt `InterVariable.ttf`; die in U01/V04 geforderten statischen Inter-4.001-, Source-Serif-4.004- und Bravura-1.482-Dateien wurden damit nicht als vorhanden belegt. Es handelt sich nicht um einen vollständigen Systemfont-Audit.
- Die PDF-Lesefassung wurde als Datei mit Prüfsumme archiviert; der inhaltliche Abgleich erfolgte maßgeblich gegen die führende Markdown-Fassung und die Einzelkapitel.
- Die Startbeschreibung „Ordner `specification`“ entspricht nicht der Ablage; alle Dateien liegen in der Projektwurzel. Dies ist in DEC-0001 aufgelöst.
- Es wurden **keine** Produkt-, Build-, Audio-, UI- oder Akzeptanztests ausgeführt.

Reproduzierbare Prüflogik der oben genannten Datenprüfungen (inoffiziell, nicht als Testharnisch des Produkts):

```text
- Matrix: reader mit Tab als Trennzeichen
- IDs gegen [MS-001 … MS-360] vergleichen
- leere Felder zählen; Typen und Bereiche zählen
- M-Abschnitt des Bauplans mit Regex auslesen und feldweise vergleichen
- Inventar- und Matrix-Einzeldateien mit der Gesamtdatei vergleichen
- Kapiteldateien gegen die entsprechenden Textabschnitte des Bauplans vergleichen
```

## 5. Matrixumfang nach Bereich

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

## 6. Noch fehlende Testgrundlagen

- 360 konkrete Eingabedateien/Szenarien mit Erwartungswerten, Prüfsummen und Vorbedingungen.
- S/M/L-Nativedateien, „Faden“, Erkennungsmelodie, W10-Partituren und NT-Eingaben.
- Referenz- und Altformatkorpora, inklusive Rücklesefähigkeit durch MuseScore 4.7.8.
- Fontdateien mit Prüfsummen, Referenzrenderer und Bildschirmaufnahme für V04.
- Buildsystem/Testharnisch, Ergebnisformat und Nachweisablage.
- Zielsysteme Windows 11, Ubuntu 24.04 (Wayland/X11) und macOS-14+-Prüfprofile.
- Audiohardware, MIDI-Geräte, VST3-Testinstrument, Hardware-Loopback, Screenreader und Braillezeilen.
- Referenzhardware für P03 (MacBook Air M1 8 GB, Ryzen 5 5600U).

## 7. Nachweisformat für spätere Läufe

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

Ein Testfall mit mehreren Varianten wird je Variante geführt. Eine Abdeckungsquote zählt nur tatsächlich bestandene Varianten; offene, blockierte und nur dokumentierte Fälle zählen nicht als bestanden.

## 8. Statuswechsel im Anforderungsregister

1. Implementierung vorhanden, Nachweis fehlt → `IMPLEMENTED`.
2. Zugehöriger Test tatsächlich ausgeführt und bestanden, Nachweis dokumentiert → `VERIFIED`.
3. Test ausgeführt und fehlgeschlagen, Nachweis vorhanden → Status bleibt `OPEN`/`IN_PROGRESS` oder wird gemäß Ursache auf `BLOCKED` gesetzt, sofern die Blockade dauerhaft ist; das Fehlerbild steht in `limitations`.
4. Fehlende Hardware/Treiber blockiert den Lauf → `BLOCKED`, nur für den betroffenen Bereich; andere Arbeiten laufen weiter.
5. Ein Statuswechsel ohne Test oder mit unklarem Nachweis ist unzulässig.

Der aktuelle Registerstand ist bewusst konservativ: 1.698 Zeilen `OPEN`, `STAGE-P0` `IN_PROGRESS`, keine Zeile `VERIFIED`.

## 9. Prüfprotokoll

| Lauf-ID | Datum | Prüf-ID | Build | Zielsystem | Ergebnis | Nachweis | Verantwortlich |
|---|---|---|---|---|---|---|---|
| — | — | — | — | — | keine Produktläufe | — | — |
