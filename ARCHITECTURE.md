# ARCHITECTURE.md — Verbindliche technische Architektur

- Stand: 2026-12-23
- Status: **Entwicklungsetappe 2 abgeschlossen** (D01-Datenmodell und D02-Modellkern); **Entwicklungsetappe 3 in Bearbeitung** (Dokumentrevisionen, Befehlssitzung/Undo, Taktteilung/-verbindung, konservative Zeiterhalt-Umverteilung, konservatives „Taktzahl halten“, erstes natives `.velin`-Format, Sicherung und Journal) auf der technischen Basis aus Etappe 1.
- Fachlicher Umfang: musikalische Kerndaten, D01-Pflichtfelder und Modellvalidierung sind vorhanden; die ersten Befehle, Undo/Redo, atomare Speicherung und Journal sind als Bibliotheken vorhanden. Satz, Wiedergabe, Audio, MIDI, vollständige D03–D05-/X01-Funktionen und die Produktoberfläche fehlen weiterhin. Die fachliche Auswertung der D01-Felder in Satz, Wiedergabe, Mischung und Stil folgt in den zuständigen Fach-Etappen (DEC-0019). P0 bleibt in den noch offenen Punkten (u. a. Referenzartefakte, Feld-/Befehlsregister, vollständige Inventarprüfung und plattformübergreifende Toolchains) in Arbeit.

Diese Architektur ist für alle Folgeetappen bindend. Änderungen an Modulgrenzen, Ownership, Threading, ABI oder Technologiewahl benötigen einen versionierten Beschluss in [DECISIONS.md](DECISIONS.md) und einen neuen Test. Die fachlichen Regeln aus D, N, L, W, X, P und U/B bleiben unabhängig von dieser Datei verbindlich; wo diese Architektur zusammenfasst, gilt der Bauplan im Detail.

### Aktueller Klaviereditor

Die Vorschau verwendet ein aus den exakten Taktlängen abgeleitetes Achtelraster. Die C++-Fassade hält pro Seite Vektorpfade. Die Zeichenfläche deckt nur das sichtbare Rechteck mit bis zu 192 logischen Pixeln Reserve je Seite in Scrollrichtung ab. PDF und SVG greifen seitenweise auf dieselben Pfade zu. Eine einzelne Mehrfachänderung im Editor läuft über `velin-command::CommandGroup`. Diese prüft die Teilbefehle auf einer temporären Kopie vor Übergabe an die Sitzung und macht sie in umgekehrter Reihenfolge rückgängig.

## 1. Architekturprinzipien

Verbindlich sind P01, P02, D, N, L, W und X des Bauplans. Daraus folgen:

1. **Eine musikalische Wahrheit.** Musik wird nur im Dokumentmodell gespeichert. Partitur, Auszüge, Ansichten, Satz, Renderer-Daten und Klangplanung sind Ableitungen; sie enthalten keine zweite Kopie der Musik.
2. **Rust-Kern, dünne native Oberfläche.** Modell, Befehle, Satz, Klangplanung, Renderer-Daten und Austausch liegen in Rust 2024. Qt 6.8/Qt Quick zeigt an, nimmt Geräteereignisse an und verwaltet Fokus, Accessibility und sichtbare Bedienelemente. Die C++20-Brücke ist eine kleine, versionierte C-Schnittstelle.
3. **Der Kern läuft ohne Oberfläche.** Jede musikalische Operation ist ein registrierter Befehl und über UI, Befehlssuche, Tastatur, CLI und Erweiterungsschnittstelle mit demselben Ergebnis ausführbar.
4. **Unveränderliche Revisionen.** Ein Befehl arbeitet gegen eine Revision und veröffentlicht atomar die nächste. Fehler hinterlassen Revision, Auswahl und Wiedergabe unberührt.
5. **Explizite Vorschau.** Satz- und Klangvorschauen sind von der gespeicherten Musik getrennt. Escape bricht ohne Mutation ab; bestätigte Änderungen sind genau eine Undo-Einheit, sofern die Spezifikation nichts anderes verlangt.
6. **Getrennte Verantwortlichkeiten.** Satz verändert keine Musik. Klangplanung hängt nicht von Seiten oder Panels ab. Austauschadapter verändern kein offenes Werk. Ein Notenkopf ist kein eigenes UI-Widget.
7. **Determinismus und Nachvollziehbarkeit.** Exakte rationale Zeit, stabile IDs, deterministischer Satz, reproduzierbare Builds und ein verlustfreies Ereignisprotokoll machen Ergebnisse prüfbar.
8. **Lokale Sicherheit.** Keine Netzwerkabhängigkeit beim Start, keine Telemetrie, isolierte Importe und Erweiterungen, atomare Speicherung mit Journal.

## 2. Systemübersicht

```text
┌──────────────────────────────────────────────────────────────────────┐
│ Qt Quick (apps/velin-desktop)                                       │
│ native Fenster · QML-Diagnosehülle · Fokus · Accessibility           │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ QObject/QML, UI-Hauptthread
┌───────────────────────────────┴──────────────────────────────────────┐
│ VelinBridge (C++20)                                                 │
│ Qt-Fassade · kopiert Werte · kein Musikmodell · kein Satz            │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ versionierte C-ABI, ABI v3
┌───────────────────────────────┴──────────────────────────────────────┐
│ velin-ui-bridge (Rust 2024, staticlib + rlib)                        │
│ opake Handles, Pufferregeln, Fehler, Threadgrenzen                   │
└───────────────────────────────┬──────────────────────────────────────┘
                                │ Rust
┌──────────────────────────────────────────────────────────────────────┐
│  Domain- und Anwendungs-Crates (Zielstruktur, siehe Abschnitt 3)     │
│  time · model · document · command · instruments · tuning           │
│  notation · layout · render · playback · audio · midi               │
│  format · extensions · session · accessibility · external           │
└──────────────────────────────────────────────────────────────────────┘
```

Etappe 1 implementiert den Pfad

```text
QML-Diagnosehülle → VelinBridge → C-ABI → Rust-Metadaten (Version, ABI, Name)
```

und die dafür notwendige Build-, Test- und Fixture-Infrastruktur. Etappe 2 ergänzt das musikalische Kerndatenmodell einschließlich der D01-Pflichtfelder in `velin-model`; die Qt-Anwendung bindet diese Modellcrate noch nicht ein. Etappe 3 ergänzt in der Rust-Bibliothek eine revisionsbasierte Befehlssitzung, Undo/Redo, Taktteilung/-verbindung, eine konservative Zeiterhalt-Umverteilung, ein konservatives „Taktzahl halten“ sowie ein erstes natives `.velin`-Format mit atomarer Sicherung, Journal und einem Sitzungskoordinator für die automatische Journalisierung; die Qt-Anwendung bindet auch diese Schichten noch nicht ein. Satz, Wiedergabe und Audio fehlen weiterhin. Der spätere UI-Befehlspfad wird über dieselbe C-ABI, aber mit opaken Sitzungs-/Dokumenthandles, Revisionsprüfung und geordneter Befehlsliste laufen.

## 3. Endgültige Modul- und Crate-Grenzen

Der Cargo-Workspace enthält 21 Rust-Pakete; dazu kommen die C++/QML-Anwendung und das Werkzeugmodul `release-tooling` (CMake, Bootstrap- und Prüfskripte). Die Grenzen sind in den `lib.rs`-Dokumentationen der Crates zusätzlich beschrieben.

### 3.1 Kerncrates

| Crate | Owned Data / Verantwortung | Erlaubte Zielabhängigkeiten | Ausschlüsse |
|---|---|---|---|
| `velin-time` | `Rational64`: exakte, gekürzte Bruchzeit (D02), Überlauf- und Nennerregeln. | keine internen Abhängigkeiten | Keine UI, kein Format, keine MIDI-Ticks, keine Gleitkommazahlen in der Partiturzeit. |
| `velin-model` | D01-Datenmodell und D02-Modellkern: Identitäten (UUIDv4), Dokumente, Sätze, Takte, Instrumente, Zeilen, Stimmen, Ereignisse, Köpfe, Teilungen, Zeitanker, Zeichen, Sichten, Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout und Modellvalidierung (DEC-0017, DEC-0019). | `velin-time`; extern `getrandom` für UUIDv4-Entropie | Kein Dateizugriff, keine UI, kein Audio, kein Satz. |
| `velin-document` | Dokumentverwaltung, Revisionen, unveränderliche Snapshots, Single-Writer-Regel. | `velin-model`, `velin-time` | Keine Zeichnung, keine Geräte, zuerst keine Format-/Dialoglogik. |
| `velin-command` | Befehlsregister, Voraussetzungen, Parameter, Vorschau, Mutation, Gegenänderung, Transaktionen, Auswahl, Undo/Redo, Zwischenablage. | `velin-document`, `velin-model`, `velin-time` und die benötigten Domain-APIs | Keine zweite Musikwahrheit, keine UI-Semantik, keine C++-Typen. |
| `velin-instruments` | 646 Instrumentprofile, Familien, Varianten, Suchnamen, Schlüssel, Transposition, Tonumfang, Schlagwerkbelegungen. | keine UI-, Audio- oder Layoutabhängigkeit | Kein Familienersatz, kein stilles Ersetzen von Varianten. |
| `velin-tuning` | 71 Referenzstimmungen, eigene Tabellen, Grundtonverschiebung, Cent-/Verhältnisrechnung, Bezugsfrequenz. | keine Geräte- oder Darstellungsabhängigkeit | Anzeigeordnung verändert nie den Klangwert. |
| `velin-notation` | Semantik der Zeichen aus N: Ereignisse, Köpfe, Teilungen, Anker, Tonhöhen, Bindungen, Verzierungen, Texte, Harmonik, TAB-/Schlagwerksemantik. | `velin-model`, `velin-time`, `velin-instruments`, `velin-tuning` | Keine Satzentscheidung, keine Wiedergabegeräte, keine UI. |
| `velin-layout` | Satzprofil Buch, Breiten, Umbrüche, Linien, Kollisionen, Seiten, Sichten, Auszüge, Sperren und lokale Layoutausnahmen. | `velin-model`, `velin-time`, `velin-notation`, `velin-instruments` | Keine Musikänderung, keine Textmessung im Renderthread. |
| `velin-render` | Seiten-/Vektorplan, Glyphenmetriken, Trefferindex, Kachel-/Cachegrenzen, CPU-Referenzweg; künftige Qt-Szenengraph-Anbindung über die Brücke. | `velin-layout`, `velin-model`, `velin-time` | Keine Satzentscheidung, keine Musikänderung. |

### 3.2 Klang- und Kommunikationscrates

| Crate | Owned Data / Verantwortung | Erlaubte Zielabhängigkeiten | Ausschlüsse |
|---|---|---|---|
| `velin-playback` | Formgraph, Besuche, Zeitabbildung, Tempo, Dynamik, Artikulation, Spieltechniken, Pedale, Soundflags, Transportmodell. | `velin-model`, `velin-time`, `velin-notation`, `velin-instruments`, `velin-tuning` | Keine Geräte-E/A, keine Abhängigkeit von Seiten oder Panels. |
| `velin-audio` | Echtzeit-Engine, Sampler, SoundFonts, **VST3-Instrumente und -Effekte in Hilfsprozessen**, Mischer, Aux, Geräte, Latenzkompensation. | `velin-playback`; VST3-Prozessgrenzen innerhalb des Audiomoduls | Keine Datei-, Sperr-, Reservierungs- oder GUI-Arbeit im Audiocallback; keine Layoutabhängigkeit. |
| `velin-midi` | MIDI-Geräte, Nachrichten, Kanalzuteilung, Biegebereich, Eingabegruppierung; MIDI-Dateischnittstellen in Abstimmung mit `velin-format`. | `velin-model`, `velin-time`, `velin-playback` | Kein Audiomixer; kein direkter Zugriff auf UI oder Dokumentwahrheit. |
| `velin-format` | Natives `.velin`-Format, Journal, atomares Speichern, Rotation, Recovery, Migrationen, MusicXML/MXL, MSCZ/MSCX, MEI, Altimporte, PDF/SVG/PNG/BRF/Audio-/Videoexport. | `velin-document` (Revision/Snapshot), `velin-model`, `velin-time`, `velin-notation`, `velin-instruments`, `velin-tuning`, `velin-layout`, `velin-render`, `velin-playback`, `velin-audio`, `velin-midi`; keine Rückabhängigkeit von diesen Crates | Keine Mutation eines offenen Werks während der Konvertierung; kein stiller Verlust; kein Netz im Parser. |
| `velin-extensions` | Lokale WebAssembly-Erweiterungen mit Manifest, Berechtigungen, schreibgeschütztem Snapshot, validierter Befehlsliste und Transaktionsgrenze. | `velin-command`, `velin-document`, `velin-model` | Kein pauschaler Datei-/Netzzugriff; keine binäre Fremdkompatibilitätsbehauptung. VST3 gehört zu `velin-audio` (W07). |
| `velin-session` | Lokale Einstellungen, Profile, Arbeitsbereiche, Kürzel, zuletzt geöffnete Dateien, Fenster-/Sichtzustand; `DocumentWorkspace` koordiniert genau eine Befehlssitzung mit Dateiziel und optionalem Journal. | `velin-command`, `velin-document`, `velin-format`, `velin-model`; optionale Serialisierung lokaler Einstellungen | Keine eigene Musikkopie, keine Zugangsdaten im Dokument; Musikänderungen nur über die Befehlssitzung. |
| `velin-accessibility` | Plattformunabhängige Ansagen, Auswahlbeschreibungen, Notenlesezeile, virtuelle Zugriffe, Braille-Transkription und BRF. | `velin-model`, `velin-time`, `velin-notation`, `velin-layout` | Native Qt-/OS-Accessibility-APIs und Fensterfokus liegen in `apps/velin-desktop`. |
| `velin-external` | Explizit gewählte Adapter für Scan-, Audio-/Videoerkennung, Freigabekopien und lokale Ersatzwege; Prozessisolation. | `velin-format`, `velin-model`; keine Kernrückabhängigkeit | Kein implizites Netz, keine Providerpflicht, keine stille Übertragung. |

### 3.3 Anwendungs-, Prüf- und Werkzeugcrates

| Crate/Ziel | Owned Data / Verantwortung | Erlaubte Zielabhängigkeiten | Ausschlüsse |
|---|---|---|---|
| `velin-testkit` | Deterministische P03-Fixtures S/M/L, Fixture-Manifeste, Testdaten-Hilfen. | `velin-time`; bei Bedarf Datenmodell-/Notations-Crates | Testkit-Format ist nicht das native `.velin`-Produktformat. |
| `velin-bench` | Entwicklungsbenchmarks; P03-Ereignisiteration und Modellaufbau/Validierung für S/M/L. | `velin-testkit`, `velin-model`, `velin-time`, später freigegebene Hot-Path-Module | Keine Produktmessung ohne reale App-Läufe; keine Leistungsbehauptung durch Mikroläufe. |
| `velin-ui-bridge` | Versionierte C-ABI, opake HANDLES, Puffer-/Lebensdauerregeln, Fehlerübertragung, Threadgrenzen. | Domänen-/Anwendungs-APIs, die über die C-ABI exponiert werden | Keine Fachlogik in C++; keine ABI-Brüche ohne Versionswechsel. |
| `velin-cli` | Kommandozeilenmodul; Etappe 1 nur `--help`/`--version`-Gerüst. | `velin-command`, `velin-document`, `velin-format`, `velin-session` (Ziel) | Keine Rückfragen, keine Fenster, kein stilles Überschreiben. Produktaufträge folgen mit X03. |
| `apps/velin-desktop` | Qt-Quick-Fenster, QML, eingebettete Schriftressourcen, C++20-Fassade `VelinBridge`, native Accessibility, Fokus, Eingabe, sichtbare Diagnosehülle. | `Qt6::Core/Gui/Qml/Quick`, `velin-ui-bridge` | Keine Speicherung der Musikwahrheit; keine C++-Fachlogik; keine dekorativen Scheinbefehle. |
| `release-tooling` | CMake/Presets, Cargo-Buildanbindung, Bootstrap, Qualitätsgate, Release- und Reproduzierbarkeitsskripte. | Werkzeuge außerhalb des Produkts | Kein ungeprüfter Push/Remote, keine scheinbare Reproduzierbarkeit. |

Die Tabelle beschreibt die **erlaubten Zielabhängigkeiten**. Cargo-Abhängigkeiten werden jeweils erst dann aktiviert, wenn ihr Nutzen im Code nachweisbar ist; alle nicht genannten Richtungen sind unzulässig. Ein Zyklus zwischen zwei Crates ist ausgeschlossen. `velin-command` ist die Anwendungsschicht für Befehle und darf Domain-APIs aufrufen, aber keine Domain-Crate darf umgekehrt von Befehlen oder UI abhängen.

**Aktivierte Abhängigkeiten im Etappe-3-Zwischenstand:** `velin-document` → `velin-model`/`velin-time`; `velin-command` → `velin-document`/`velin-model`/`velin-time`; `velin-format` → `velin-document`/`velin-model`/`velin-time`; `velin-session` → `velin-command`/`velin-document`/`velin-format`/`velin-model`. Die Kanten `velin-format` → `velin-document` und `velin-session` → `velin-command`/`velin-format` sind für Revisionen, Snapshots und die automatische Sitzungssicherung erforderlich und als DEC-0020/DEC-0022 beschlossen. `velin-time` und `velin-model` nutzen extern `serde`; `velin-format` nutzt `serde_json`, `sha2`, `zip`, `flate2` (Rust-Backend) und `unicode-normalization`. `velin-command`, `velin-format` und `velin-session` sind derzeit nicht über die C-ABI exponiert.

## 4. Datenmodell und Invarianten

### 4.1 Dokument und Projektionen

- Ein Dokument enthält mindestens einen Satz. Jeder Satz beginnt bei Zeit null.
- Takte sind globale Synchronisationsbereiche; eine Zeile ist eine Notenzeile eines Instruments; eine Akkolade ist die Gesamtheit gleichzeitig gedruckter Zeilen; eine Stimme ist eine rhythmische Ebene 1–4; ein Auszug ist eine verknüpfte Sicht.
- Seitennummern, Taktbeschriftungen und Akkoladen sind Druckresultate, keine Identitäten.
- Sichten und Auszüge referenzieren Quellobjekte per ID und tragen lokale Masken, Umbrüche, Stile, Sichtbarkeiten und Overrides. Musik wird nicht kopiert.
- Eine Text- oder Stilabweichung in einem Auszug ist eine lokale Ausnahme mit Rückverweis auf die Quelle, nicht ein neues Musikobjekt.

### 4.2 Identitäten und Zeit

- Alle Identitäten sind unveränderliche UUIDv4. `velin_model::ObjectId` ist als geschlossener 16-Byte-Wert mit Prüfung von Version und RFC-4122-Variante implementiert; `ObjectId::new_v4` bezieht die Zufallsbytes über `getrandom` aus der Betriebssystemquelle. Fixture- und Benchmark-IDs sind ausdrücklich Testdaten und werden deterministisch gebildet.
- Listenreihenfolge trägt strukturelle Bedeutung; musikalische Reihenfolge wird aus Satz, Taktordinal, Offset, Zeile, Stimme, Vorschlagsindex und Kopfhöhe gebildet, bei Gleichstand aus der gespeicherten Erstellungsreihenfolge.
- Zeit ist ein vollständig gekürzter Bruch ganzer Noten mit positivem Nenner. `velin_time::Rational64` implementiert Zähler/Nenner als `i64`, die Kürzung nach erweiterter `i128`-Zwischenrechnung, kanonische Null `0/1`, geprüfte Addition/Subtraktion/Multiplikation/Division und einen sichtbaren Fehler bei Überlauf.
- Zeitanker sind Takt-ID plus rationaler Offset und Grenzbindung. Der rechte Taktabschluss wird bei Folgetakt als Offset null des Folgetakts gespeichert; der letzte rechte Rand ist ein eigenes Satzende.
- Keine MIDI-Ticks und keine Gleitkommazahlen in der Partiturzeit. Frame-Rundung findet ausschließlich in der Wiedergabeplanung statt.

### 4.3 Fakten, Beziehungen und Verlauf

- Ein Ereignis trägt Offset, Stimme, Akkord-/Pausencharakter, Basiswert, Punktzahl, Teilungs-IDs, gebundene Zeichen und Ausführungswerte.
- Köpfe innerhalb eines Akkords teilen Einsatz und notierte Dauer. Unabhängige Dauern erfordern getrennte Stimmen.
- Zeichen speichern fachlichen Typ, typgerechten Anker, Geltung, Parameter, Drucksichtbarkeit, Wiedergabe, Stilreferenz und lokale Abweichungen.
- Beziehungen zwischen Köpfen, Ereignissen und Zeitpositionen werden nach N01 aufgelöst; Löschen und Rückgängig erhalten bzw. restaurieren IDs.
- Jede Schreiboperation erzeugt eine normalisierte Änderung mit Gegenänderung, validiert die Musik und veröffentlicht atomar eine neue Revision. Verlaufspuffer enthalten keine zweite Partiturwahrheit, sondern die zum Rückweg nötigen Änderungen.

### 4.4 Synthetische Pausen

Leere Bereiche sind Lücken. Die Projektion füllt Stimme 1 lückenlos, Stimmen 2–4 bei Taktaktivität ebenfalls, sonst unsichtbar. Synthetische Pausen sind adressierbar, werden aber erst beim Ändern materialisiert. Diese Projektion ist keine gespeicherte Musik und darf nicht als solche exportiert oder dupliziert werden.

### 4.5 D01-Pflichtfelder

- `style`: Stildefinitionen mit optionaler Basis und typisierten Schlüssel/Wert-Feldern; lokale Abweichungen an Zeichen und Sichten. Ein Default-Stil des Dokuments ist Pflicht. Die Auflösung fachlicher Stilfelder erfolgt in L/U.
- `resource`: Ressourcenverzeichnis mit Prüfsumme, Art, Herkunft, Bytezahl, Einbettungsrecht, Ersatz und Vorschau. Das Modell liest keine externen Pfade.
- `mixer`: Mischerstreifen mit Ziel, Fader, Panorama, Mute und Solo. Jedes Instrument besitzt einen Klangkanal, der auf einen Streifen mit passendem Instrumentziel zeigt; alternative Streifen können Instrumentenwechsel bedienen.
- `form`: globale Zeitspuren verweisen geordnet auf vorhandene Positionszeichen und duplizieren deren Daten nicht. Formeinträge tragen stabile IDs, Zeitanker, Ziele, Wiederholungszahlen und Voltennummern. Die W02-Formanalyse ist noch nicht implementiert.
- `attributes`: Notenschlüssel- und Tonartspuren je Zeile mit geprüften Wechseln; Instrumentenwechsel sind eigenständige Einträge der Instrumentenwechselspur. Die frühere Zeichenart `InstrumentChange` entfällt dadurch als doppelte Wahrheit.
- `layout`: Papier, Stilbasis, lokale Umbrüche und Positionsabweichungen einer Sicht; Umbruchanker müssen zu den Quellen der Sicht gehören.
- `content`: `EventExecution` hält Anschlag absolut/relativ sowie Zeitversatz, klingende Dauer und Feinabstimmung der Wiedergabe als exakte Brüche in ihren jeweiligen Einheiten. Diese Werte ändern die musikalische Zeit nicht.
- Validierung: `Document::validate` prüft zusätzlich Stilbasen und Zyklen, Stilreferenzen, Ressourcen, Mixerziele und Klangkanäle, Formziele, Sicht-Stilbasen, Papier, Umbrüche und Positionsziele. `Score::validate` prüft Spielbereiche, Wechselspuren, Schlüssel-/Tonartspuren, Zeit- und Formspuren, Stilabweichungen an Zeichen und die W06-Grenzen.

## 5. Ownership, Speicher und ABI

### 5.1 Rust-Eigentum

- Fachliche Daten werden von ihrem zuständigen Modul **owned**; andere Module erhalten unveränderliche Referenzen oder `Arc`-Snapshots.
- Ein Dokumentzustand wird als unveränderlicher Snapshot veröffentlicht. `Arc` ist für gemeinsame, unveränderliche Nutzung durch UI, Satz, Wiedergabe und Diagnose vorgesehen; veränderliche Aliasierung ist ausgeschlossen.
- IDs sind Werte, keine Zeiger. Kein Modul leitet Identität aus Adresse, Anzeigeindex oder Zufallsreihenfolge ab.
- Es gibt keine globalen veränderlichen Dokument-Singletons. Zustand wird explizit übergeben; ein zukünftiger Klang-Thread erhält nur unveränderliche Pläne und vorreservierte Kommunikationsmittel.
- Cache- und Speicherbudgets aus P02 werden in den besitzenden Modulen durchgesetzt: Rasterkacheln 48 MiB, Glyphen 16 MiB, Zeichenlisten 32 MiB, Samples 64 MiB, heißer Verlauf 64 MiB. Obergrenzen sind keine Vorreservierungen.

### 5.2 C-ABI-Regeln

Die aktuelle Header-Datei ist `crates/velin-ui-bridge/include/velin/ui_bridge.h`. ABI 3 ergänzt die Editor-Sitzung aus ABI 2 um einen abgelösten Player. Ownership und Threadgrenzen stehen in DEC-0026 und DEC-0027 sowie im Header. Die ersten vier Funktionen liefern weiterhin unveränderliche Metadaten.

- `velin_abi_version() -> uint32_t`
- `velin_core_version() -> const char *`
- `velin_application_name() -> const char *`
- `velin_is_debug_build() -> uint32_t`

Regeln:

- Die ABI-Version ist unabhängig von der Paketversion. Inkompatible Signatur-, Layout- oder Ownership-Änderungen erhöhen sie.
- Statische Zeichenketten besitzen Programmlebensdauer. Der Aufrufer kopiert sie und gibt sie nie frei.
- Panics dürfen eine `extern "C"`-Grenze nicht überschreiten. Fehlbare Operationen werden künftig über Statuscodes und klar definierte Fehlerobjekte abgebildet.
- Für veränderliche Operationen folgen opake Handles mit expliziten Erzeugen-/Freigabe-Funktionen. Rust gibt keinen Speicher frei, den C++ besitzt, und C++ gibt keinen Speicher frei, den Rust besitzt.
- Größere Datenmengen werden künftig über eine dokumentierte Zwei-Aufruf-Pufferregel oder kopierte, versionierte Nachrichten übertragen; Zeiger auf Rust-interne Daten werden nicht als dauerhafte C++-Objekte gespeichert.
- Alle Calls aus Qt erfolgen im UI-Hauptthread, sofern die spätere ABI nicht ausdrücklich eine andere Threadregel dokumentiert. Rückrufe aus Hintergrundjobs werden in die Qt-Ereignisschleife eingereiht.

### 5.3 Qt-/C++-Eigentum

- `VelinBridge` ist ein QObject mit Parent; es besitzt das opake Editorhandle und verwaltet abgelöste Player. Die jeweiligen Rust-Freigabefunktionen übernehmen den Abbau.
- Der `QQmlApplicationEngine` wird nach der Bridge deklariert und vor ihr zerstört, damit Kontextbindungen nicht auf bereits zerstörte Objekte zugreifen.
- QML-Objekte sind Darstellungsobjekte, keine Musikwahrheit. QML speichert keine Dokumentdaten in eigenen Strukturen.
- Die C++-Fassade enthält keine Musiklogik. Sie prüft die ABI-Version, kopiert Werte und wird später Aufträge/Ergebnisse transportieren.
- Die Anwendung lädt ihre QML-Datei in Etappe 1 direkt aus einer festen Qt-Resource (`qrc:/qt/qml/Velin/Desktop/qml/Main.qml`) und verwendet keine generierten `qmldir`-Hilfsressourcen. Damit bleiben Release-Binaries unabhängig vom Buildverzeichnis. Eine spätere QML-Modul-/Cachegen-Nutzung muss die Reproduzierbarkeit nachweisen.

## 6. Befehle, Revisionen und Kommunikationswege

Jeder Befehl in `velin-command` besitzt mindestens:

- stabile ID,
- deutschen und englischen Namen, Aliase, Kategorie, Suchbegriffe,
- zulässige Zieltypen und Parameter mit Typ, Standard und Grenzen,
- Voraussetzungen und konkreten Sperrgrund,
- Vorschauoperation und Vorschaubeschreibung,
- Mutation, betroffene Bereiche und Gegenänderung,
- Verdrahtung zu Undo/Redo, Diagnose und optionalem Kürzel.

Der spätere UI-Eingabevertrag aus P01 wird beibehalten: Eingabe mit Gerätezeit, Fenster, Ansicht, angezeigter Revision, Ziel, Eingabemodus und Parametern; Ergebnis mit Auftrags-ID, neuer Revision oder Ablehnungsgrund, Dirty-Bereichen für Klang/Satz/Anzeige, Cursor und Ansagetext.

- Eingaben werden in Reihenfolge bearbeitet. Nur Bewegungs- und Vorschauereignisse derselben Quelle werden zusammengefasst; Anschläge, Freigaben und Bestätigungen nie.
- Primitive Änderungen dürfen im UI-Thread nur erfolgen, wenn sie auf betroffene Blöcke begrenzt sind. Umverteilung, Stapelarbeit und Importe laufen auf einem separaten Stand.
- Hintergrundarbeit erhält einen unveränderlichen Snapshot und eine Basisrevision. Ein Ergebnis wird nur bei passender Revision oder nachgewiesener Unverändertheit übernommen; andernfalls gibt es „Neu berechnen“ oder „Verwerfen“.
- Der Dokumentdienst bleibt einziger Schreiber. Der Befehlskern orchestriert die Änderung; Domain-Crates liefern Semantik und Validierung, nicht die Veröffentlichung.
- Satz-, Klang- und Anzeigebereiche werden über explizite Dirty-Mengen informiert. Kein Modul schreibt direkt in den Zustand eines anderen.
- Ein Befehlskatalog ist für UI, Befehlssuche, Tastatur, CLI und Erweiterungen derselbe. Die sichtbare Oberfläche erfindet keine zusätzliche Semantik.

C ABI und C++-Fassade transportieren diese Nachrichten künftig, ohne sie zu duplizieren. Die derzeit implementierte Metadatenabfrage ist der erste, unveränderliche Fall dieses Kommunikationswegs.

Im Etappe-3-Zwischenstand ist der Befehlskern als Rust-API vorhanden: `DocumentSession` prüft Revision und Validierung, veröffentlicht atomar die nächste Revision und hält Undo-/Redo-Stapel mit Auswahl und Cursor. `DocumentWorkspace` in `velin-session` koordiniert diese eine Sitzung mit einer `.velin`-Datei und einem optionalen Journal; nach jeder veröffentlichten Änderung, jedem Undo und jedem Redo wird der Stand journalisiert. Die Befehle decken erste Ereignis-, Wert-, Kopf-, Akkord- und Taktoperationen ab. Vorschau, vollständige Parameter-/Katalogmetadaten, Zwischenablage, Hintergrundrevisionen und die C-ABI-Anbindung sind noch offen.

## 7. Threading und Echtzeit

| Bereich | Zuständigkeit | Verbote / Grenzen |
|---|---|---|
| UI-Hauptthread | Qt-Ereignisse, sichtbare Interaktion, kleine sequenzielle Befehle, Fokus und native Accessibility. | Keine langen Satz-/Import-/Stapelaufgaben; keine unbemerkte Übernahme veralteter Ergebnisse. |
| Dokument-/Befehlsserialisierung | Geordnete Befehlsannahme, Revisionsprüfung, atomare Veröffentlichung neuer Snapshots. | Nur ein logischer Schreiber je Dokument; keine parallele Mutation desselben Stands. |
| Hintergrundarbeiter | Umbrüche, vollständige Sätze, Importe, nicht sichtbare Auszüge, Vorberechnung. | Maximal vier Arbeiter; auf Geräten mit weniger als sechs logischen Kernen höchstens Kernzahl minus zwei, mindestens einer. Audio und Eingabe haben Vorrang. |
| Satz-/Render-Vorbereitung | Seitenplan, Vektorlisten, räumlicher Index; Ergebnis wird als Ganzes veröffentlicht. | Keine Musikänderung; keine Textmessung oder Satzentscheidung im Renderthread. |
| Audio-Thread je Ausgabegerät | zeitplangesteuerte Wiedergabe, Pegel, Effekte, MIDI-Ausgabe. | Keine Reservierung, Freigabe, Dateioperation, Protokollierung, Sperre oder GUI-Nachricht. Vorreservierte Warteschlangen; Planer bereitet 2 s voraus. |
| Hilfsprozesse | VST3-Instanzen, Importparser, Erweiterungs-/Prüfprozesse. | Absturz/Timeout wird isoliert; kein hängender Ton; Zustand und Original bleiben erhalten. |

Im Etappe-2-Stand gab es neben dem UI-Hauptthread nur synchrone Metadatenabfragen und die in Tests und Benchmarks ausgeführte Modellvalidierung. Im Etappe-3-Zwischenstand kommen synchrone Befehlssitzung, Validierung, Dateispeicherung und Journal hinzu; sie sind noch nicht über die Oberfläche exponiert. Eigenständige Audio-, Hintergrund- und Hilfsprozess-Threads existieren noch nicht. Die Tabelle ist die verbindliche Zielgrenze für die späteren Etappen.

Änderungen während laufender Wiedergabe lassen die eingefrorene Revision unberührt. Ein neuer Plan beginnt an der nächsten sicheren Blockgrenze. Identische aktive Toninstanzen bleiben erhalten; gelöschte Töne werden 5 ms ausgeblendet.

## 8. Qt-Quick-Oberfläche

- Die sichtbare Oberfläche ist Qt Quick. `apps/velin-desktop` enthält die C++20-Fassade, die QML-Datei und die native App-Konfiguration.
- `VelinBridge` exponiert in Etappe 1 nur unveränderliche Rust-Metadaten als `Q_PROPERTY`. Er ist die erste dünne Qt-Fassade über der C-ABI; Musikdaten kommen noch nicht durch die Brücke.
- QML lädt die Diagnosehülle aus einer festen Resource. QML-Cachegen und die Generierung von `qmldir`-Hilfsressourcen sind in Etappe 1 deaktiviert, weil Qt sonst buildverzeichnisabhängige Metadaten in das Binary schreibt. Die von Qt erzeugte leere Modulregistrierung wird nicht zur Laufzeit importiert. Diese Entscheidung sichert die bitgleiche Reproduzierbarkeit; eine spätere Optimierung muss sie nachweisen.
- Die drei Referenzschriften Inter 4.001, Source Serif 4.004 und Bravura 1.482 sind als Qt-Ressourcen eingebettet und werden beim Start registriert. Inter ist die UI-Grundschrift; Source Serif 4 und Bravura werden in den späteren Satz-/UI-Etappen verwendet. Die Prüfsummen und OFL-Texte sind versioniert (DEC-0014).
- Panels, Fokus, Eingabe, Accessibility und sichtbare Bedienelemente gehören in die native Schicht. Die QML-Datei ist in Etappe 1 bewusst kein Produkt-UI-Entwurf. V01–V03 und U/B werden erst in den späteren UI-Etappen umgesetzt.
- Der spätere Renderer erhält unveränderliche Renderer-Daten. Qt-Quick-Szenengraph, Glyphenatlas, Textshaping und Trefferindex werden so getrennt, dass keine Textmessung und keine Satzentscheidung im Renderthread stattfindet.
- Die native Accessibility-Schicht stellt Qt-/OS-Rollen, Fokus und Ereignisse bereit; `velin-accessibility` liefert die plattformunabhängige Semantik, Ansagen und Braille.
- Die Build-Konfiguration ist Qt-6.8.x-strikt. Qt 6.8.3 ist der gepinnte Entwicklungsstand. Eine Abweichung ist nur mit Beschluss und Tests zulässig.
- Auf macOS 27 fehlt der SDK-Linkstub für das von Qt 6.8.3 deklarierte, veraltete `AGL.framework`. CMake entfernt diesen unnötigen Link-Eintrag nur für `WrapOpenGL`; QtGui lädt AGL zur Laufzeit aus dem Systemcache. Die Maßnahme ist in `KNOWN_ISSUES.md` dokumentiert.

## 9. Satz und Darstellung

Der Satzdienst erhält Dokument, Sicht und Stil und liefert Seitenplan, Vektorlisten, räumlichen Trefferindex und Objektzuordnung. Er verändert keine Musik.

- Satzprofil „Buch“ (L02) ist Standard; UI-Zoom, Sprache und Fensterbreite ändern den Seitenumbruch nicht.
- Umbruchoptimierung ist deterministisch. Inkrementelle und vollständige Neuberechnung müssen nach jeder Befehlsfolge dasselbe Ergebnis liefern.
- Ansichten `Seite`, `Zeilen`, `Umbruch am Fenster`, `Fluss`, `Band`, `Fokus` und `Druckprobe` sind unterschiedliche Projektionen desselben Dokuments. Auszüge sind orthogonal zu allen Ansichten.
- Die Darstellung nutzt Qt-Szenengraph mit gruppierten Linien, Glyphenatlas und Pfaden; der CPU-Referenzweg nutzt dieselbe Zeichenliste.
- Glyphen werden nach Fontprüfsumme, Glyphenindex, Skalierungsstufe und Geräteskala gepuffert. Druck nutzt Pfade.
- Trefferreihenfolge: aktive Griffe, Kopf, Vorzeichen, Pause, Text, Linie, Takt; bei Gleichstand kleinste Distanz, dann Zeichenreihenfolge von vorn. Alt-Klick wechselt zyklisch durch überlagerte Kandidaten.
- Die Detailregeln für Sammeln, Breite, Umbruchkosten, Linien, Kollisionen und Seiten stehen ausschließlich in L03.

Auch im Etappe-3-Zwischenstand sind diese Satzfunktionen nicht implementiert. Die Crate-Grenzen und die unveränderliche Renderer-Schnittstelle sind festgelegt; die Satzimplementierung folgt in den zuständigen Satz-Etappen.

## 10. Wiedergabe, Audio und MIDI

Die hörbare Partitur durchläuft sechs Schritte: Form auflösen, musikalischen Zustand je Besuch herstellen, Zeitabbildung erzeugen, Noten realisieren, Klänge zuweisen, terminierte Ereignisse an den Mischer liefern. Vorschau, Wiedergabe, Schleife, Einzelstimmen und Export verwenden dieselbe Realisierung.

- `velin-playback` erzeugt Form- und Besuchspläne, integriert Tempo, Fermaten, Atemzeichen und Swing mit rationalen Notenzeiten und adaptiver numerischer Integration gemäß W03 und erzeugt Toninstanzen mit Ursprung, Besuch, Ableitung, Lautheits-/Tonhöhenverlauf und Spieltechnik.
- `velin-audio` besitzt Echtzeit-Engine, Sampler, SoundFonts, Mischer, Aux-Rückwege, Geräte und Latenzkompensation. Das Grundprofil ist FluidR3 GM; weitere SF2/SF3-Banken, lokale Spezialklänge und VST3 folgen W07.
- **VST3-Instrumente und -Effekte gehören gemäß W07 zum Audiomodul**, nicht zum WebAssembly-Erweiterungsmodul. Die Instanzen laufen in getrennten Hilfsprozessen; Latenzausgleich und Zustandsübertragung folgen W07.
- `velin-midi` kapselt Geräte, Kanäle, Biegebereich, Eingabegruppierung und MIDI-Maschinensteuerung. MIDI-Dateien werden zusätzlich über die Austauschgrenze verarbeitet.
- Der Mischer folgt W08: Quelle → Inserts → Fader → Panorama → Mute/Solo → direkte Summe und parallele Post-Fader-Sends. Aux-Rückwege haben keine weiteren Sends. Kein automatischer Pegelausgleich.
- Das Echtzeitprofil ist 48 kHz, 128 Frames, Stereo, 32-Bit-Fließkomma; der Sparmodus nutzt 256 Frames. Weitere Gerätetakte und Puffer nur auf ausdrückliche Wahl.
- Externe Gesangs-/Phrasenanbieter sind optional und austauschbar. Übertragungen sind explizit, Phrasen werden lokal gecacht und versioniert; veraltete Ergebnisse werden nicht unbemerkt exportiert.

Auch im Etappe-3-Zwischenstand existieren weiterhin weder Audio- noch MIDI- oder Playback-Implementierungen. Die Crates sind verbindliche Grenzen; die Algorithmen und Geräteadapter folgen in den zuständigen Etappen.

## 11. Speicherung, Austausch, Erweiterungen, Sitzung und Barrierefreiheit

### 11.1 Natives Format und Sicherung

Das `.velin`-Format ist ein ZIP64-Paket (UTF-8-Namen, Deflate Stufe 3) oder ein offener Ordner mit gleicher Struktur. Nutzdaten sind UTF-8-JSON; musikalische Zeiten haben keine impliziten Standardwerte. UUIDs, Brüche, NFC-Texte, LF-Zeilenenden und explizite Booleans folgen X01. Musikdateien werden je Satz in Blöcke zu 32 Takten geteilt; übergreifende Objekte liegen im Startblock.

Vor dem ersten Schreiber werden Feld- und Formatvertrag eingefroren: Typen, Einheiten, Standard, Grenzen, Abhängigkeiten, Minimal- und Vollbeispiele. Unbekannte Hauptversionen/Pflichtmerkmale öffnen schreibgeschützt; Migrationen laufen schrittweise auf einer Kopie und werden erst nach validierter Wiederöffnung aktiv.

Die Sicherung folgt X01: Journal mit Sequenz, Basis-Prüfsumme, Länge und Prüfsumme, Synchronisierung spätestens nach einer Sekunde, Zwischenstand alle 60 s oder 200 Änderungen, atomarer Ersatz der Datei, Manifestwechsel zuletzt bei Ordnerformat, Rotation der letzten fünf gültigen Stände, keine Überschreibung abweichender Fremdfassungen. Absturzrecovery wendet nur vollständige Journalblöcke an.

### 11.2 Importe und Exporte

Importe laufen in isolierten Prozessen ohne Netz und ohne Schreibzugriff auf Eingaben; Container-/Inhaltserkennung, harte Grenzen und der dreistufige Bericht „Lesen – Zuordnen – Prüfen“ folgen X02. Fremddaten werden nur bei gültigem Anker und passendem Ausgabeformat zurückgeschrieben. Exporte folgen X03 (PDF/Druck, SVG/PNG, BRF, Audio/Video, Namensbildung, revisionsstabile Serien, Abbruch, keine stillen Verluste).

### 11.3 Erweiterungen

`velin-extensions` ist die Grenze für lokale WebAssembly-Module. Manifest, Berechtigungen, schreibgeschützter Snapshot, validierte Befehlsliste und Transaktionsgrenze folgen X03. Es gibt keinen pauschalen Datei- oder Netzzugriff; ein Abbruch hinterlässt keine Teiländerung. VST3 wird gemäß W07 in `velin-audio` gehostet.

### 11.4 Sitzung, Barrierefreiheit und Hilfe

- Sitzungseinstellungen, Arbeitsbereiche, Kürzel, zuletzt geöffnete Dateien und Fenster-/Sichtzustände werden lokal gespeichert und enthalten nie die Musikwahrheit.
- Arbeitsbereiche speichern Geräteprofil, Panelzustand und Werkzeuganordnung, nicht den Score.
- Lokale Hilfe, Handbuchseiten und Suche sind offline verfügbar. Die 153 Referenzhandbuchseiten werden erst in P0.6 klassifiziert.
- `velin-accessibility` liefert plattformunabhängige Ansagen, Auswahlbeschreibungen, Notenlesezeile, virtuelle Zugriffe, Braille-Transkription und BRF. Native Screenreader-/Fokus-APIs liegen in `apps/velin-desktop`. Die vollständige Prüfung mit VoiceOver, NVDA, Orca und Braille-Hardware bleibt P7.

Auch im Etappe-3-Zwischenstand sind diese Satzfunktionen weiterhin nicht implementiert. Die P03-Fixtures sind ausdrücklich **nicht** das native `.velin`-Format; sie sind Testkit-Dateien (`velin.p03-fixture/1`). Der vorläufige `.velin`-Writer ist davon getrennt.

## 12. Buildsystem, Werkzeuge und Reproduzierbarkeit

- **Rust:** Cargo-Workspace mit 21 Paketen, Edition 2024, Rust-Version 1.99.0 in `rust-toolchain.toml`, `Cargo.lock` versioniert. Direkte externe Cargo-Abhängigkeiten sind `getrandom`, `serde`, `serde_json`, `sha2`, `zip`, `flate2` und `unicode-normalization`; die direkte und transitive Lizenzprüfung ist automatisiert.
- **C++/Qt:** CMake ≥ 3.28, C++20, Qt 6.8.3. `qt_standard_project_setup` setzt die Qt-Vorgaben. Die C++-Fassade `velin_qt_bridge` wird als statische Bibliothek gebaut und von Anwendung und Integrationstest gemeinsam verwendet.
- **Rust/C++-Anbindung:** `cmake/VelinRust.cmake` baut `velin-ui-bridge` via `cargo build --locked --package velin-ui-bridge --profile ...`; die statische Rust-Bibliothek wird in die C++-Fassade gelinkt. Es gibt kein Corrosion oder sonstiges zusätzliches CMake-Paket.
- **C ABI:** Header und Implementierung werden gemeinsam versioniert. `VELIN_ABI_VERSION` ist `1u`.
- **Build-Konfiguration:** `CMakePresets.json` definiert `macos-debug` und `macos-release`; `scripts/check.sh`, `scripts/build-release.sh` und `scripts/reproducibility-check.sh` automatisieren Prüfung, Release und Nachweis.
- **Formatierung:** `rustfmt.toml` (Edition 2024, 100 Spalten, LF), `.clang-format` (LLVM-Basis, 4 Leerzeichen, 100 Spalten). `scripts/check.sh` prüft beides.
- **Statische Analyse:** `clippy` mit `-D warnings`; Clang-Static-Analyzer auf allen eigenen C++-Übersetzungseinheiten (`scripts/analyze-cpp.py`); QML-Lint (`qmllint`). `clang-tidy` ist als optionale CMake-Option vorbereitet, auf dem Referenzhost aber nicht installiert. Die Analyse nutzt dennoch den vorhandenen Clang-Static-Analyzer.
- **Tests:** CTest führt Qt-Integrationstest, Anwendungs-Smoke-Test, Schriftprüfung, Rust-Workspace-Tests, P03-Fixturetest und Registervalidierung aus. Die Tests laufen auch außerhalb der Anwendung über `cargo test`.
- **Ressourcen:** Die Referenzschriften Inter 4.001, Source Serif 4.004 und Bravura 1.482 liegen mit OFL-Texten und geprüften SHA-256-Werten unter `resources/fonts/`. Sie werden als Qt-Ressourcen eingebettet und beim Start registriert; `scripts/validate-fonts.py` ist Bestandteil des Qualitätsgates.
- **Reproduzierbarkeit:** Zwei getrennte Cargo-Targets erzeugen byteidentische `libvelin_ui_bridge.a`; zwei getrennte CMake-Release-Builds erzeugen byteidentische Anwendungsbundles und Qt-Integrationstests; zwei unabhängige P03-Generatorläufe sind byteidentisch. Die QML-Metadatenabhängigkeit vom Buildpfad wurde durch direkte Resource-Nutzung und `NO_CACHEGEN` entfernt.
- **Bootstrap:** `scripts/bootstrap-macos.sh` installiert Rust 1.99.0 und Qt 6.8.3 projektlokal; die Python-Bootstrap-Pakete sind in `scripts/requirements-bootstrap.txt` gepinnt und nicht Teil des Produkts.
- **Lizenzprüfung:** `scripts/audit-licenses.py` prüft die aufgelösten Cargo-Pakete gegen eine reviewte Allowlist; Qt-, Bootstrap- und Schriftlizenzen sind in [THIRD_PARTY.md](THIRD_PARTY.md) dokumentiert.

## 13. Was bis zum Etappe-3-Zwischenstand tatsächlich implementiert ist

| Bereich | Stand |
|---|---|
| Workspace/Modulgrenzen | 21 Rust-Pakete, C++/QML-App, Skripte, CMake, Presets, `.clang-format`, `.clang-tidy`, `rustfmt.toml`, Toolchain-Pin. |
| Rationale Zeit | `velin_time::Rational64` mit kanonischer Kürzung, geprüften Operationen, Überlaufschutz und Tests. |
| Identität | `velin_model::ObjectId` mit UUIDv4-/Variantenprüfung, Formatierung, Parsing, Erzeugung über `getrandom` und Tests. |
| Musikalisches Datenmodell | Dokumente, Sätze, Instrumente, Zeilen, Takte, vier Stimmen, Ereignisse, Köpfe, Teilungen, Vorschläge, Zeitanker, Zeichen, Halteketten, verknüpfte Zeilen und Sichten; zusätzlich Stil, Mixer, Ressourcen, Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte; Modellvalidierung und Abfragen. Die fachliche Auswertung in L/W folgt. |
| Testkit | Deterministische S/M/L-Generatorlogik, Manifeste, SHA-256, CLI `velin-fixturegen`, Integrationstest gegen das eingecheckte Manifest. |
| Benchmarks | `velin-bench` mit rationaler Arithmetik und P03-Ereignisiteration; `velin-model-bench` mit Modellaufbau und -validierung für S/M/L. Nur Entwicklungsmikrobenchmarks, keine P03-Produktabnahme. |
| C ABI | Versionierte Metadatenfunktionen, Header, statische Rust-Bibliothek. `velin-command`/`velin-format`/`velin-session` sind nicht exponiert. |
| Qt-Anwendung | Startfähige Qt-Quick-Diagnosehülle, `VelinBridge`, QML-From-Rust-Bindung, registrierte Referenzschriften, Smoke-Test. Unverändert aus Etappe 1/2. |
| Dokumentrevision | `velin-document` mit `Revision` und `DocumentSnapshot`; Single-Writer-Regel und atomare Veröffentlichung in der Befehlssitzung. |
| Befehlssitzung | `velin-command` mit Revision, Validierung, atomarem Rollback, Undo/Redo, Auswahl/Cursor und Dirty-Vergleich; erste Ereignis-, Wert-, Kopf-, Akkord-, Takt-, Taktart-, Taktteilungs-, Taktverbindungs-, Zeiterhalt-Umverteilungs- und Taktzahl-halten-Befehle. 25 Integrationstests inklusive 100.000 Änderungen, Takt-Einfügen/-Löschen, Taktart-/Taktlängenänderung, Taktteilung/-verbindung (DEC-0023), konservativer Zeiterhalt-Umverteilung (DEC-0024) und konservativem „Taktzahl halten“ (DEC-0025). |
| Sitzungskoordination | `velin-session::DocumentWorkspace` verbindet genau eine Befehlssitzung mit Dateiziel und optionalem Journal; automatische Journalisierung nach Execute/Undo/Redo, geprüftes Speichern mit Fremdfassungsschutz, ausdrückliches Verwerfen, Kopie ohne Zielwechsel (`save_copy`), Neuanlage, Speichern wiederhergestellter Kopien (`new`, `from_recovered`, `save_as_new`) und Recovery-Metadaten (`inspect_recovery`: Dateiname, Änderungszeit, gültige Einträge, erster ungültiger Block). 6 Integrationstests. |
| Natives Format | `velin-format` mit Manifest, SHA-256, kanonischem JSON/NFC, Ordner-/ZIP64-Aufbau, 32-Takt-Blöcken, Stil-/Sichtdateien und Mixer; atomare Dateisicherung mit fünf rotierenden Sicherungen, Fremdfassungsschutz, Journal/Recovery, 53-Bit-sicheren Ganzzahlen, exklusiver Neuanlage (`create_velin`) und erhaltenem Ausgleichstakt-Kennzeichen. 1 Unit- und 9 Integrationstests. |
| Tests | **123 Rust-Tests** (davon 65 in `velin-model`), sechs CTest-Tests aus Etappe 1/2, Qt-Integrationsnachweis, Registervalidierung, Lizenz- und Schriftprüfung, Nachweis der Fixture-Reproduzierbarkeit. Die vollständige Etappenprüfung nach Etappe 3 steht aus. |
| Musik-Bedienfunktionen | **Teilweise begonnen.** Befehle und Undo/Redo existieren als Rust-Bibliothek; Satz, Wiedergabe, Audio, MIDI, vollständige D03–D05-/X01-Funktionen, UI-Anbindung und Erweiterungen fehlen. |

## 14. Offene Architektur- und Vertragspunkte

Diese Punkte sind ausdrücklich **nicht** entschieden oder nicht umgesetzt:

1. vollständiges Feld- und Befehlsregister, ABI-Handle-/Puffervertrag und X01-Formatvertrag (P0.7),
2. Konkretisierung der Qt-Quick-Szenengraph-Anbindung, des Textshapings und des Renderthreads,
3. Audio-Backends und Gerätemodell je Plattform,
4. VST3-SDK-Anbindung, Hilfsprozess-Supervision und Zustandsübertragung (verortet in `velin-audio`),
5. Packaging, Bündelung der Qt-Frameworks und Distributionslizenzprüfung,
6. PNG-Referenzrenderer und vollständige Typografieintegration der bereits gebündelten Schriften,
7. native `.velin`-Fixturesuite und eingefrorener Feldvertrag (der vorläufige Writer ist vorhanden, die Feldregeln sind noch offen),
8. Windows-/Ubuntu-Build- und Testsysteme (die bisherigen Etappen wurden auf dem macOS-Host ausgeführt),
9. QML-Buildcache/Performanceoptimierung bei erhaltener Reproduzierbarkeit,
10. vollständige Inventar- und Referenzartefaktbeschaffung,
11. Wiederherstellungsauswahl Original/Kopie, 60-s-/200-Änderungen-Kadenz, Schreibabbruchsimulationen an jedem Schritt und Wiederherstellungsoberfläche.

Etappe 3 ist nicht abgeschlossen; offen sind insbesondere Taktartdialog/Gültigkeitsmodi, vollständige Umverteilung einschließlich überhängender Notenteilung, Zwischenablage/Transposition, Formatassets, Migration/read-only, Wiederherstellungs-UI/Schreibabbruchpfade und die C-ABI-Anbindung; eine einfache Taktteilung/-verbindung ist vorhanden. Die D01-Pflichtfelder sind strukturell umgesetzt (DEC-0019); offen bleiben ihre fachliche Auswertung in Satz, Wiedergabe und Mischung sowie der X01-Feldvertrag in P0.7. Die getroffenen Architekturentscheidungen und deren Begründung stehen in [DECISIONS.md](DECISIONS.md). Die offenen technischen Voraussetzungen stehen in [KNOWN_ISSUES.md](KNOWN_ISSUES.md).

## 15. Bewusste Ausschlüsse

- Keine Electron-, Browser- oder Weblaufzeit.
- Keine doppelte Speicherung von Musik in Auszügen, Sichten, Renderern oder der Wiedergabe.
- Keine Zeichnung, Dateidialoge oder Audiogeräte im Dokumentdienst.
- Keine Musikänderung im Satz- oder Austauschdienst.
- Keine Textmessung, Satzentscheidung oder lange Arbeit im Renderthread.
- Keine Allokation, Datei- oder GUI-Arbeit im Audiocallback.
- Keine automatische Startseite, kein dauerhaftes Symbolraster, keine dekorativen Scheinbefehle.
- Keine Cloud-Anmeldung, Telemetrie, Hintergrund-Updates oder Netzabfragen beim Start.
- Keine generative Komposition, keine mobile App, keine Mehrbenutzer-Livebearbeitung im ersten Bauauftrag.
- Keine Technologieänderung ohne versionierten Beschluss, Begründung und Test.

## 16. Querschnittliche Qualitätsattribute

| Attribut | Architekturmittel | Nachweis |
|---|---|---|
| Musikalische Korrektheit | Rationale Zeit, UUIDs, Ankerregeln, unveränderliche Revisionen, Projektionsverbot für Sichten. | Modellvergleich, NT-/W10-Fälle, Eigenschaftstests, Roundtrip. |
| Geringe Eingabelatenz | Keine Satzarbeit im Klickpfad, inkrementelle Satzboxen, begrenzte Hintergrundarbeiter, Rendercache. | P03-Messungen, S/M/L, Hochgeschwindigkeitsaufnahme; bisher noch nicht möglich. |
| Ressourcenschonung | Kachel-/Glyphencaches mit Obergrenzen, keine Leerlaufuhr, Sparprofil, Sampling-Cache 64 MiB. | Speicher-/CPU-/Audiomessungen. |
| Satzqualität | Buchprofil, deterministische Optimierung, Kontur-/Kollisionsprüfung, identische Metriken in Fenster und PDF. | L03-Golden, visuelle Abnahme V04. |
| Barrierefreiheit | Native Qt-/OS-APIs, Fokuskette, Ansageformat, Braille, Kontrast, reduzierte Bewegung. | VoiceOver/NVDA/Orca, Braille-Geräte, Tastaturläufe. |
| Datenintegrität | Atomares Speichern, Journal, Prüfsummen, Migration auf Kopie, keine stillen Verluste. | Schreibabbruch-, Crash-, Import- und Roundtrip-Tests. |
| Reproduzierbarkeit | Toolchain-/Qt-Pin, `Cargo.lock`, gesperrte Builds, deterministische Fixtures, kein buildpfadabhängiger QML-Cachegen-Code. | `scripts/reproducibility-check.sh`. |
| Erweiterbarkeit | Ein Befehlskatalog, versionierte C-Schnittstelle, versionierte Erweiterungs-API, Adapter in Hilfsprozessen. | Kompatibilitäts- und Erweiterungstests. |
| Offline-Fähigkeit | Keine Startnetzwerke, lokale Ressourcen, lokale Hilfen, optionale externe Adapter. | Netzwerkfreier Start und Offline-Installation. |

Die konkreten Zahlen stehen in P03 und werden in [PERFORMANCE.md](PERFORMANCE.md) geführt. Eine Architektur, die diese Grenzen nur durch stilles Weglassen von Musik erreicht, ist unzulässig.
