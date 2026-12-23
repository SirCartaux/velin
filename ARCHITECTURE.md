# ARCHITECTURE.md — Architekturbasis Vélin

Stand: 2026-12-23  
Status: **vertragliche Architekturbasis; kein Quellcode vorhanden.** Die hier beschriebenen Module sind logische Verantwortlichkeiten. Crate-Namen, Verzeichnisstruktur, ABI-Signaturen und konkrete Backend-Bibliotheken werden erst in P0 beziehungsweise mit dem ersten Code-Arbeitspaket festgelegt.

## 1. Architekturprinzipien

Verbindlich sind P01, D, N, L, W und X des Bauplans. Daraus folgen:

1. **Eine musikalische Wahrheit.** Musik wird nur im Dokumentmodell gespeichert. Partitur, Auszüge, Ansichten, Satz und Klangplanung sind Ableitungen; sie enthalten keine zweite Kopie der Musik.
2. **Rust-Kern, dünne native Oberfläche.** Modell, Befehle, Satz, Klangplanung, Renderer-Daten und Austausch liegen in Rust 2024. Qt 6.8/Qt Quick zeigt an, nimmt Geräteereignisse an und verwaltet Fokus, Accessibility und sichtbare Bedienelemente. Die C++20-Brücke ist eine kleine, versionierte C-Schnittstelle.
3. **Der Kern läuft ohne Oberfläche.** Jede musikalische Operation ist ein registrierter Befehl und über UI, Befehlssuche, Tastatur, CLI und Erweiterungsschnittstelle mit demselben Ergebnis ausführbar.
4. **Unveränderliche Revisionen.** Ein Befehl arbeitet gegen eine Revision und veröffentlicht atomar die nächste. Fehler hinterlassen Revision, Auswahl und Wiedergabe unberührt.
5. **Explizite Vorschau.** Satz- und Klangvorschauen sind von der gespeicherten Musik getrennt. Escape bricht ohne Mutation ab; bestätigte Änderungen sind genau eine Undo-Einheit, sofern die Spezifikation nichts anderes verlangt.
6. **Getrennte Verantwortlichkeiten.** Satz verändert keine Musik. Klangplanung hängt nicht von Seiten oder Panels ab. Austauschadapter verändern kein offenes Werk. Ein Notenkopf ist kein eigenes UI-Widget.
7. **Determinismus und Nachvollziehbarkeit.** Exakte rationale Zeit, stabile IDs, deterministischer Satz und ein verlustfreies Ereignisprotokoll machen Ergebnisse prüfbar.
8. **Lokale Sicherheit.** Keine Netzwerkabhängigkeit beim Start, keine Telemetrie, isolierte Importe und Erweiterungen, atomare Speicherung mit Journal.

## 2. Systemübersicht

```text
┌──────────────────────────────────────────────────────────────────────┐
│ Qt Quick (native Oberfläche)                                         │
│ Fenster · Kopf/Werkzeuge/Status · Panels · Editoren · Fokus · A11y  │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ versionierte C-Schnittstelle
┌───────────────────────────────┴──────────────────────────────────────┐
│ C++20-Brücke: Qt-Ereignisse, Threadgrenzen, Sichtdaten, Rückrufe     │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ Rust 2024
┌──────────────────────────────────────────────────────────────────────┐
│ command-core                                                         │
│ Befehlskatalog · Vorschau · Transaktionen · Undo/Redo · Auswahl      │
├───────────────┬──────────────────────┬───────────────────────────────┤
│ document-core │ notation / instruments│ layout                         │
│ Zeit · IDs    │ Semantik · Kataloge   │ Zeilen · Seiten · Treffer      │
│ Revisionen    │ Stimmung · Bearbeitung│ Renderer-Daten · Sichten       │
├───────────────┼──────────────────────┼───────────────────────────────┤
│ playback      │ audio                 │ persistence / exchange         │
│ Form · Zeit   │ Echtzeit · Mixer      │ .velin · Import · Export       │
│ Realisierung  │ Geräte · MIDI · VST3  │ Journal · CLI · Erweiterungen  │
└───────────────┴──────────────────────┴───────────────────────────────┘
```

Querschnittlich: `accessibility`, `session`, `help`, `external`, `qa`, `release`.

## 3. Logische Module

Die 22 Modulkennungen entsprechen dem derzeitigen `REQUIREMENTS.tsv`. Die Zuordnung ist vorläufig und noch keine Crate-Aufteilung.

| Modul | Kernverantwortung | Harte Ausschlüsse |
|---|---|---|
| `document-core` | Dokument-, Satz-, Instrument-, Zeilen-, Takt-, Ereignis-, Kopf-, Teilungs-, Sicht- und Ressourcenmodell; rationale Zeit; UUIDs; Anker; Revisionen. | Keine Zeichnung, keine Audiogeräte, keine Dateidialoge. |
| `command-core` | Einheitlicher Befehlskatalog; Vorschau, Parameter, Voraussetzungen, Mutation, Gegenänderung; Auswahl; Transaktionen; Undo/Redo; Zwischenablage. | Keine zweite Musikspeicherung; keine Layoutentscheidung. |
| `notation` | Semantik der Zeichen aus N, Ankerregeln, Tonhöhen/Schreibweisen, Akkorde, Verzierungen, Bindungen, Texte, Harmonik, Schlagwerk-/TAB-Semantik. | Keine gerätespezifische Audiosteuerung; kein Seitensatz. |
| `instruments` | 646 Instrumentprofile, Familien, Varianten, Schlüssel, Transposition, Tonumfang, Percussion-Sets, Katalogsuchen, Vorlagenzuordnung. | Kein Familienersatz; kein stilles Ersetzen von Varianten. |
| `tuning` | 71 Stimmungsvorlagen, eigene Tabellen, Grundtonverschiebung, Centversatz, Bezugsfrequenz, enharmonische und mikrotonale Berechnung. | Keine Vermischung von Anzeigeordnung und Klangwert. |
| `layout` | Satzprofil, Sammeln/Breite/Umbruch/Verteilen, Linien, Kollisionen, Seiten, Sichten, Auszüge, Umbrüche, Sperren. | Keine Änderung musikalischer Daten. |
| `renderer` | Qt-Szenengraph, Glyphenatlas, Pfade, Trefferindex, Kacheln, Zoom/Pan, CPU-Referenzweg. | Keine Textmessung oder Satzentscheidung im Renderthread. |
| `playback` | Formgraph, Besuche, Zeitabbildung, Dynamik, Artikulation, Verzierungen, Pedale, Soundflags, Transportmodell, Aufnahme, Metronom, Vorhören. | Keine Abhängigkeit von Seiten oder geöffneten Panels. |
| `audio` | Echtzeit-Engine, Sample- und Synthesewiedergabe, SoundFonts, VST3-Instanzen, Mischer, Aux, Geräte, MIDI. | Keine Datei-, Sperr-, Allokations- oder GUI-Arbeit im Audiocallback. |
| `persistence` | `.velin`-Paket und offener Ordner, Manifest, Feldvertrag, Journal, atomares Speichern, Rotation, Recovery, Migration. | Keine Prozess- oder Gerätezustände im Dokument; kein Überschreiben von Fremdfassungen. |
| `exchange` | MusicXML, MXL, MSCZ/MSCX, MEI, MIDI und Altformate; Importberichte, Verlustklassen, Roundtrip. | Keine unbemerkte Annäherung; kein Netz im Parser. |
| `export` | PDF/Druck, SVG/PNG, BRF, Audio-/Videoexport, Seitenserien, Namensbildung, Stapelexport. | Kein Beschnitt, keine heimliche Kompression, kein Pegelausgleich. |
| `ui` | Qt-Quick-Oberfläche, Leisten, Panels, Popover, Editoren, Befehlssuche, Fokus, Themes, Bewegung, Touch und Fenstergeometrie. | Keine Speicherung musikalischer Wahrheit; keine dekorativen Scheinbefehle. |
| `bridge` | Versionierte C-Schnittstelle, C++20-Adapter, Ereignis- und Ergebnistransport, Threadgrenzen, Sichtdaten. | Keine Fachlogik in C++; keine ABI-Brüche ohne Versionswechsel. |
| `accessibility` | Native Accessibility-APIs, Fokusführung, Ansagen, Braille-Ein-/Ausgabe, Kontrast, virtualisierte Notenzugriffe. | Keine rein farbige Information; kein Fokusverlust. |
| `session` | Fenster, Ansichten, Profile, Arbeitsbereiche, Kürzel, zuletzt geöffnete Dateien, Sitzungszustand, lokale Einstellungen. | Keine Musik im Sitzungsprofil; keine Gerätezugangsdaten im Dokument. |
| `help` | Lokale Handbuch- und Kurzhilfeartikel, Befehlskontexthilfe, Suche, Kürzestationen. | Kein Netzbedarf beim Start. |
| `cli` | `velin`-Kommandozeile, Auftragslisten, Stapelverarbeitung, Compare, Diagnose, Exit-Codes. | Keine Rückfragen, keine Fenster, kein stilles Überschreiben. |
| `extensions` | Lokale WebAssembly-Erweiterungen, Manifest, Berechtigungen, Transaktionsschnittstelle, Erweiterungsverwaltung. | Kein pauschaler Datei- oder Netzzugriff; keine Teiländerung bei Abbruch. |
| `external` | Explizit ausgewählte Adapter für Scan-, Audio-/Videoerkennung, geteilte Freigabekopien und lokale Ersatzwege. | Keine Übertragung ohne Freigabe; keine Providerpflicht. |
| `qa` | Testharnische, Referenzkorpus, Eigenschafts-/Golden-/UI-/Audio-/Lasttests, Berichte, Benchmarks. | Keine abgeschwächten Sollwerte; keine Testläufe nur auf Papier. |
| `release` | Paketierung, Offline-Installation, Plattformprüfung, Lizenz-/Drittanbieterinventar, Versionsangaben. | Keine ungeprüfte Veröffentlichung, kein Remote ohne Auftrag. |

## 4. Datenmodell und Invarianten

### 4.1 Dokument und Projektionen

- Ein Dokument enthält mindestens einen Satz. Jeder Satz beginnt bei Zeit null.
- Takte sind globale Synchronisationsbereiche; eine Zeile ist eine Notenzeile eines Instruments; eine Akkolade ist die Gesamtheit gleichzeitig gedruckter Zeilen; eine Stimme ist eine rhythmische Ebene 1–4; ein Auszug ist eine verknüpfte Sicht.
- Seitennummern, Taktbeschriftungen und Akkoladen sind Druckresultate, keine Identitäten.
- Sichten und Auszüge referenzieren Quellobjekte per ID und tragen lokale Masken, Umbrüche, Stile, Sichtbarkeiten und Overrides. Musik wird nicht kopiert.
- Eine Text- oder Stilabweichung in einem Auszug ist eine lokale Ausnahme mit Rückverweis auf die Quelle, nicht ein neues Musikobjekt.

### 4.2 Identitäten und Zeit

- Alle Identitäten sind unveränderliche UUIDv4. Listenreihenfolge trägt strukturelle Bedeutung; musikalische Reihenfolge wird aus Satz, Taktordinal, Offset, Zeile, Stimme, Vorschlagsindex und Kopfhöhe gebildet, bei Gleichstand aus der gespeicherten Erstellungsreihenfolge.
- Zeit ist ein vollständig gekürzter Bruch ganzer Noten mit positivem Nenner. Zähler und Nenner sind vorzeichenbehaftete 64-Bit-Werte; Zwischenschritte nutzen erweiterte Ganzzahlarithmetik. Überlauf bricht die Änderung sichtbar ab.
- Zeitanker sind Takt-ID plus rationaler Offset und Grenzbindung. Der rechte Taktabschluss wird bei Folgetakt als Offset null des Folgetakts gespeichert; der letzte rechte Rand ist ein eigenes Satzende.
- Keine MIDI-Ticks und keine Gleitkommazahlen in der Partiturzeit. Frame-Rundung findet erst in der Wiedergabeplanung statt.

### 4.3 Fakten, Beziehungen und Verlauf

- Ein Ereignis trägt Offset, Stimme, Akkord-/Pausencharakter, Basiswert, Punktzahl, Teilungs-IDs, gebundene Zeichen und Ausführungswerte.
- Köpfe innerhalb eines Akkords teilen Einsatz und notierte Dauer. Unabhängige Dauern erfordern getrennte Stimmen.
- Zeichen speichern fachlichen Typ, typgerechten Anker, Geltung, Parameter, Drucksichtbarkeit, Wiedergabe, Stilreferenz und lokale Abweichungen.
- Beziehungen zwischen Köpfen, Ereignissen und Zeitpositionen werden nach N01 aufgelöst; Löschen und Rückgängig erhalten bzw. restaurieren IDs.
- Jede Schreiboperation erzeugt eine normalisierte Änderung mit Gegenänderung, validiert die Musik und veröffentlicht atomar eine neue Revision. Puffer für Undo/Redo enthalten keine zweite Partiturwahrheit, sondern die zum Rückweg nötigen Änderungen.

### 4.4 Synthetische Pausen

Leere Bereiche sind Lücken. Die Projektion füllt Stimme 1 lückenlos, Stimmen 2–4 bei Taktaktivität ebenfalls, sonst unsichtbar. Synthetische Pausen sind adressierbar, werden aber erst beim Ändern materialisiert. Diese Projektion ist keine gespeicherte Musik und darf nicht als solche exportiert oder dupliziert werden.

## 5. Befehls- und Revisionsmodell

Jeder Befehl im `command-core` besitzt mindestens:

- stabile ID,
- deutschen und englischen Namen, Aliase, Kategorie, Suchbegriffe,
- zulässige Zieltypen und Parameter mit Typ, Standard und Grenzen,
- Voraussetzungen und konkreten Sperrgrund,
- Vorschauoperation und Vorschaubeschreibung,
- Mutation, betroffene Bereiche und Gegenänderung,
- Verdrahtung zu Undo/Redo, Diagnose und optionalem Kürzel.

Eine UI-Eingabe trägt Gerätezeit, Fenster, Ansicht, angezeigte Revision, Ziel, Eingabemodus und Parameter. Das Ergebnis enthält Auftrags-ID, neue Revision oder Ablehnungsgrund, Dirty-Bereiche für Klang/Satz/Anzeige, Cursor und Ansagetext.

- Eingaben werden in Reihenfolge bearbeitet.
- Nur Bewegungs- und Vorschauereignisse derselben Quelle werden zusammengefasst; Anschläge, Freigaben und Bestätigungen nie.
- Hintergrundarbeit läuft auf einem separaten Stand. Trifft sie auf eine veränderte Basisrevision, wird sie nicht über jüngere Arbeit gelegt; die Oberfläche bietet „Neu berechnen“ oder „Verwerfen“.
- Der gleiche Befehlssatz ist über Befehlssuche, Tastatur, Kontextmenüs, CLI und Erweiterungsschnittstelle erreichbar. Die sichtbare Oberfläche darf keine zusätzliche Semantik erfinden.

## 6. Threading und Echtzeit

| Bereich | Zuständigkeit | Verbote / Grenzen |
|---|---|---|
| Hauptthread | Qt-Ereignisse, sichtbare Interaktion, kleine sequenzielle Befehle, Fokus und Accessibility. | Keine langen Satz-/Import-/Stapelaufgaben; keine unbemerkte Übernahme veralteter Ergebnisse. |
| Hintergrundarbeiter | Umbrüche, vollständige Sätze, Importe, nicht sichtbare Auszüge, Vorberechnung. | Maximal vier Arbeiter; auf Geräten mit weniger als sechs logischen Kernen höchstens Kernzahl minus zwei, mindestens einer. Audio und Eingabe haben Vorrang. |
| Satz-/Render-Vorbereitung | pages, vectors, räumlicher Index; Ergebnis wird als Ganzes veröffentlicht. | Keine Musikänderung; keine Textmessung im Renderthread. |
| Audio-Thread je Ausgabegerät | zeitplangesteuerte Wiedergabe, Pegel, Effekte, MIDI-Ausgabe. | Keine Reservierung, Freigabe, Dateioperation, Protokollierung, Sperre oder GUI-Nachricht. Vorreservierte Warteschlangen; Planer bereitet 2 s voraus. |
| Hilfsprozesse | VST3 je Instanz, Importparser, Erweiterungs-/Prüfprozesse. | Absturz/Timeout wird isoliert; kein hängender Ton; Zustand und Original bleiben erhalten. |

Änderungen während eines laufenden Renderings lassen die eingefrorene Revision unberührt. Der neue Plan beginnt an der nächsten sicheren Blockgrenze. Identische aktive Toninstanzen bleiben erhalten; gelöschte Töne werden 5 ms ausgeblendet.

## 7. Satz und Darstellung

Der Satzdienst erhält Dokument, Sicht und Stil und liefert Seitenplan, Vektorlisten, räumlichen Trefferindex und Objektzuordnung. Er verändert keine Musik.

Merkregeln:

- Satzprofil „Buch“ (L02) ist Standard; UI-Zoom, Sprache und Fensterbreite ändern den Seitenumbruch nicht.
- Umbruchoptimierung ist deterministisch. Inkrementelle und vollständige Neuberechnung müssen nach jeder Befehlsfolge dasselbe Ergebnis liefern.
- Ansichten `Seite`, `Zeilen`, `Umbruch am Fenster`, `Fluss`, `Band`, `Fokus` und `Druckprobe` sind unterschiedliche Projektionen desselben Dokuments. Auszüge sind orthogonal zu allen Ansichten.
- Die Darstellung nutzt Qt-Szenengraph mit gruppierten Linien, Glyphenatlas und Pfaden. Ein CPU-Referenzweg nutzt dieselbe Zeichenliste.
- Glyphen werden nach Fontprüfsumme, Glyphenindex, Skalierungsstufe und Geräteskala gepuffert. Druck nutzt Pfade.
- Trefferreihenfolge: aktive Griffe, Kopf, Vorzeichen, Pause, Text, Linie, Takt; bei Gleichstand kleinste Distanz, dann Zeichenreihenfolge von vorn. Alt-Klick wechselt zyklisch durch überlagerte Kandidaten.
- Die Detailregeln für Sammeln, Breite, Umbruchkosten, Linien, Kollisionen und Seiten stehen ausschließlich in L03 und werden hier nicht durch Näherungen ersetzt.

## 8. Klang und Wiedergabe

Die hörbare Partitur durchläuft sechs Schritte: Form auflösen, musikalischen Zustand je Besuch herstellen, Zeitabbildung erzeugen, Noten realisieren, Klänge zuweisen, terminierte Ereignisse an den Mischer liefern. Vorschau, Wiedergabe, Schleife, Einzelstimmen und Export verwenden dieselbe Realisierung.

- Der Formplan arbeitet auf Sätzen, Takten, Volten, Sprüngen und Besuchen. Er erkennt Endlosschleifen und unerreichbare Pflichtziele vor der Ausgabe.
- Die Zeitabbildung integriert Tempo, Fermaten, Atemzeichen und Swing mit rationalen Notenzeiten und adaptiver numerischer Integration gemäß W03. Erst die absoluten Sekunden werden auf Frames gerundet.
- Die Notenrealisierung arbeitet auf klingenden Höhen, nicht auf transponierten Schreibweisen. Sie erzeugt Toninstanzen mit Ursprung, Besuch und Ableitung, Lautheits-/Tonhöhenverlauf und Spieltechnik.
- Der Klangdienst verwendet das Grundprofil FluidR3 GM und optional validierte SF2/SF3-Banken, lokale Spezialklänge und VST3 in getrennten Hilfsprozessen. Fehlende genaue Klänge werden sichtbar angenähert und nicht als authentisch ausgegeben.
- Der Mischer folgt W08: Quelle → Inserts → Fader → Panorama → Mute/Solo → direkte Summe und parallele Post-Fader-Sends. Aux-Rückwege haben keine weiteren Sends. Kein automatischer Pegelausgleich.
- Das Echtzeitprofil ist 48 kHz, 128 Frames, Stereo, 32-Bit-Fließkomma; der Sparmodus nutzt 256 Frames. Weitere Gerätetakte und Puffer nur auf ausdrückliche Wahl.
- Externe Gesangs-/Phrasenanbieter sind optional und austauschbar. Übertragungen sind explizit, Phrasen werden lokal gecacht und versioniert; veraltete Ergebnisse werden nicht unbemerkt exportiert.

## 9. Speicherung und Austausch

### 9.1 Natives Format

Das `.velin`-Format ist ein ZIP64-Paket (UTF-8-Namen, Deflate Stufe 3) oder ein offener Ordner mit gleicher Struktur. Nutzdaten sind UTF-8-JSON; musikalische Zeiten haben keine impliziten Standardwerte. UUIDs, Brüche, NFC-Texte, LF-Zeilenenden und explizite Booleans folgen X01. Musikdateien werden je Satz in Blöcke zu 32 Takten geteilt; übergreifende Objekte liegen im Startblock.

Vor dem ersten Schreiber werden Feld- und Formatvertrag eingefroren: Typen, Einheiten, Standard, Grenzen, Abhängigkeiten, Minimal- und Vollbeispiele. Unbekannte Hauptversionen/Pflichtmerkmale öffnen schreibgeschützt; Migrationen laufen schrittweise auf einer Kopie und werden erst nach validierter Wiederöffnung aktiv.

### 9.2 Journal und atomares Speichern

- Fortlaufendes Journal mit Sequenz, Basis-Prüfsumme, Länge und Prüfsumme, spätestens nach einer Sekunde synchronisiert.
- Zwischenstand alle 60 s oder 200 Änderungen.
- Manuelles Speichern in temporäre Datei im Zielordner, Synchronisierung, erneutes Lesen von Inhaltsverzeichnis und Prüfsummen, danach atomarer Ersatz. Bei Ordnerformat wird der Manifestwechsel zuletzt vorgenommen.
- Letzte fünf gültige Stände lokal rotieren. Fremdfassungen mit abweichender Prüfsumme werden niemals überschrieben.
- Absturzrecovery wendet nur vollständige Journalblöcke ab letztem passenden Stand an. Original und wiederhergestellte Kopie bleiben wählbar.

### 9.3 Importe und Erweiterungen

- Importe laufen in isolierten Prozessen ohne Netz und ohne Schreibzugriff auf Eingaben; Container-/Inhaltserkennung, harte Grenzen und der dreistufige Bericht „Lesen – Zuordnen – Prüfen“ folgen X02.
- Fremddaten werden nur bei gültigem Anker und passendem Ausgabeformat zurückgeschrieben.
- Erweiterungen sind lokale WebAssembly-Module mit Manifest, Berechtigungen, schreibgeschütztem Snapshot und validierter Befehlsliste. Änderungen erfolgen als eine Transaktion; Abbruch hinterlässt keine Teiländerung.
- VST3- und Importadapter werden in Hilfsprozessen gekapselt. Kein Scan beim regulären Start.

## 10. Zugänglichkeit und Session

- `accessibility` bildet Rolle, Name, Wert, Auswahl, deaktivierten Grund und Kürzel auf native Accessibility-APIs ab. Virtuell werden nur sichtbare Systeme und Nachbarn erzeugt; beliebige Takte sind auf Anfrage erreichbar.
- F6/Umschalt+F6 wechseln zwischen Kopf, Werkzeugen, linkem Panel, Notenfläche, zweiter Sicht, rechtem Panel, unterem Panel und Status; fehlende Ziele werden übersprungen. Escape bringt den Fokus zum Aufrufer.
- Arbeitsbereiche speichern Geräteprofil, Panelzustand und Werkzeuganordnung, nicht den Score. Benutzerdefinierte Kürzel werden versioniert und auf Kontextkonflikte geprüft.
- Sitzungszustand (Fensterpositionen, Zoom, Panelzustand, Ansichtssitzung) wird lokal je Dokument-ID und Gerät gespeichert; er ist nicht Teil der Projektdatei.

## 11. Querschnittliche Qualitätsattribute

| Attribut | Architekturmittel | Nachweis |
|---|---|---|
| Musikalische Korrektheit | Rationale Zeit, IDs, Ankerregeln, unveränderliche Revisionen, Projektionsverbot für Sichten. | Modellvergleich, NT-/W10-Fälle, Eigenschaftstests, Roundtrip. |
| Geringe Eingabelatenz | Keine Satzarbeit im Klickpfad, inkrementelle Satzboxen, begrenzte Hintergrundarbeiter, Rendercache. | P03-Messungen, S/M/L, Hochgeschwindigkeitsaufnahme. |
| Ressourcenschonung | Kachel- und Glyphencaches mit Obergrenzen, keine Leerlaufuhr, Sparprofil, Sampling-Cache 64 MiB. | Speicher-/CPU-/Audiomessungen. |
| Satzqualität | Buchprofil, deterministische Optimierung, Kontur-/Kollisionsprüfung, identische Metriken in Fenster und PDF. | L03-Golden, visuelle Abnahme V04. |
| Barrierefreiheit | Native APIs, Fokuskette, Ansageformat, Braille, Kontrast, reduzierte Bewegung. | VoiceOver/NVDA/Orca, Braille-Geräte, Tastaturläufe. |
| Datenintegrität | Atomares Speichern, Journal, Prüfsummen, Migration auf Kopie, keine stillen Verluste. | Schreibabbruch-, Crash-, Import- und Roundtrip-Tests. |
| Erweiterbarkeit | Ein Befehlskatalog, versionierte C-Schnittstelle, versionierte Erweiterungs-API, Adapter in Hilfsprozessen. | Kompatibilitäts- und Erweiterungstests. |
| Offline-Fähigkeit | Keine Startnetzwerke, lokale Ressourcen, lokale Hilfen, optionale externe Adapter. | Netzwerkfreier Start und Offline-Installation. |

Die konkreten Zahlen stehen in P03 und werden in `PERFORMANCE.md` geführt. Eine Architektur, die diese Grenzen nur durch stilles Weglassen von Musik erreicht, ist unzulässig.

## 12. Bewusste Ausschlüsse

- Keine Electron-, Browser- oder Weblaufzeit.
- Keine doppelte Speicherung von Musik in Auszügen, Sichten, Renderern oder der Wiedergabe.
- Keine Zeichnung, Dateidialoge oder Audiogeräte im Dokumentdienst.
- Keine Musikänderung im Satz- oder Austauschdienst.
- Keine Textmessung, Satzentscheidung oder lange Arbeit im Renderthread.
- Keine Allokation, Datei- oder GUI-Arbeit im Audiocallback.
- Keine automatische Startseite, kein dauerhaftes Symbolraster, keine dekorativen Scheinbefehle.
- Keine Cloud-Anmeldung, Telemetrie, Hintergrund-Updates oder Netzabfragen beim Start.
- Keine generative Komposition, keine mobile App, keine Mehrbenutzer-Livebearbeitung im ersten Bauauftrag.

## 13. Offene Architekturentscheidungen (P0)

Diese Punkte sind noch nicht entschieden und dürfen nicht als bereits beschlossen gelten:

1. endgültige Crate-/Target-Struktur, Modul-zu-Crate-Zuordnung und Build-Werkzeuge,
2. genaue C-ABI-Signaturen, Versionierungs- und Fehlerübertragung zwischen Rust, C++20 und Qt,
3. Aufteilung der Qt-Quick-Szenengraph-Integration (Glyphen, Pfade, Textshaping, Trefferindex, Renderthread),
4. konkrete Audio-Backends und Gerätemodell für macOS, Windows, Wayland/X11,
5. VST3-SDK-Anbindung, Hilfsprozess-Supervision und Zustandsübertragung,
6. Format des Befehlsregisters und des Feldvertrags (Schema, Codegenerierung, Versionierung),
7. Testorchestrierung und lokale Nachweisablage für die drei Zielplattformen,
8. Packaging und Lizenzinventar der mitgelieferten Grundklänge, Schriften und Vorlagen.

Diese Entscheidungen werden in `DECISIONS.md` versioniert geführt. Bis dahin gilt die logische Modulgrenze, nicht eine bestimmte Bibliotheks- oder Crate-Wahl.
