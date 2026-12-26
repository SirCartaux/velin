# PERFORMANCE.md — Leistungsziele, Messverfahren und Messprotokoll

Stand: 2026-12-23  
Status: **Etappe 1 (technische Basis) und Etappe 2 (D01 vollständig, D02-Modellkern) sind implementiert; es gibt weiterhin keine musikalische Produktoberfläche und keine P03-Messungen.** Alle Zahlen in Abschnitt 2 sind verbindliche Zielwerte aus P03 und keine Messergebnisse. Abschnitt 5 enthält ausschließlich gemessene **Entwicklungsmikrobenchmarks**; sie ersetzen keine P03-Abnahme. Die Spezifikationsprüfungen vom 2026-12-23 (Dokument- und Zählprüfungen) sind keine Leistungsmessungen.

## 1. Referenz- und Messumgebung

### 1.1 Verbindliche Referenzgeräte

- **Referenzgerät:** MacBook Air M1 mit 8 GB RAM, 60 Hz, Netzbetrieb, 1440 × 900 logische Pixel, Skalierung 2, lokale SSD, Release-Build, System ohne fremde Last.
- **Gegenproben:** Windows 11 und Ubuntu 24.04 auf Ryzen 5 5600U, 16 GB RAM, integrierte Grafik, 1920 × 1080 bei 60 Hz. Für vergleichbare Layoutläufe gleiche logische Fenstergröße.
- Zu jedem Lauf werden Betriebs- und Treiberversion, Temperaturzustand, Font- und Buildprüfsummen erfasst.
- Physischer privater Prozessspeicher einschließlich eigener Hilfsprozesse; GPU separat ausweisen; externe Instrumente separat und zusätzlich in der Gesamtsumme.

### 1.2 Aktueller Host (nicht die Referenz)

| Merkmal | Aktueller Host | P03-Referenz |
|---|---|---|
| Gerät | Apple M1 Pro | MacBook Air M1 |
| RAM | 16 GB | 8 GB |
| Bildschirm/Hz | nicht für Messung genutzt | 1440 × 900 logisch, 60 Hz, Skalierung 2 |
| Betriebssystem | macOS 27.0.1 arm64 | macOS 14+ (M1-Referenz) |
| Release-Build | vorhanden (Etappe 2: technische Basis und Kerndatenmodell) | erforderlich |

Messwerte auf dem aktuellen Host sind deshalb keine P03-Abnahmewerte. Zusätzlich fehlen Windows- und Ubuntu-Prüfsysteme.

## 2. Verbindliche Zielwerte (P03)

### 2.1 S/M/L-Laststücke

Jede Zeile hat pro 4/4-Takt acht Achtel in Stimme 1 mit der Tonfolge C4, E4, G4, A4, G4, E4, D4, H3, ab Takt 1 wiederholt. In jedem vierten Takt zusätzlich vier Viertel C3 in Stimme 2; in jedem achten Takt eine Gabel p bis f und ein Bindebogen über die acht Achtel. Jede Zeile ist eine eigene Flöte mit eigenem Auszug; je acht Takte ein globales Probenzeichen; keine externen Effekte.

| Profil | Umfang | Tonereignisse | Anmerkung |
|---|---|---:|---|
| S | 2 Zeilen × 32 Takte | 576 | Basismessung |
| M | 16 × 256 | 36.864 | 30-Minuten-Audioprüfung nutzt M in Schleife |
| L | 48 × 1024 | 442.368 | Belastungstest; für Klang zusätzlich W-Orchesterprofil |

Alle Varianten werden nativ vorab gespeichert, ohne vorberechnete Layoutdatei.

### 2.2 Messstrecken und Ziele

| Messstrecke | S | M | L |
|---|---:|---:|---:|
| Öffnen bis zur editierbaren ersten Akkolade, warm, p95 | 180 ms | 650 ms | 2,5 s |
| Bestätigung bis erstes Bild mit richtiger Note, p95 | 33 ms | 33 ms | 50 ms |
| Bearbeitungszeit der lokalen Kernoperation, p95 | 2 ms | 4 ms | 6 ms |
| Lokale stabile Akkolade nach Tonänderung, p95 | 25 ms | 50 ms | 90 ms |
| Vollständiger Erstsatz im Hintergrund, p95 | 0,4 s | 3 s | 25 s |
| Dauer des manuellen Speicherns, p95 | 150 ms | 600 ms | 3 s |
| Prozessspeicher nach 30 s Ruhe, ohne aktive Samples | 180 MiB | 320 MiB | 850 MiB |
| Prozessspeicher mit laufendem Basisklang | 280 MiB | 450 MiB | 1050 MiB |

### 2.3 Start, Interaktion, Leerlauf und Langzeit

| Messstrecke | Ziel |
|---|---|
| Erstes interaktives leeres Fenster, warm, p95 | ≤ 800 ms |
| Erstes interaktives leeres Fenster nach Neustart, Median | ≤ 2 s |
| Versteckter Vorstartdienst | unzulässig |
| Scrollen 60 s bei 900 dp/s und zehn Zoomzyklen 75–175 % | ≥ 98 % der Bildintervalle ≤ 18 ms; p99 ≤ 34 ms; keines > 80 ms |
| 60 s unverändert/fokussiert nach Sicherung, ohne MIDI-Monitoring | durchschnittlich < 0,5 % eines CPU-Kerns; keine wiederkehrenden Vollbilder |
| Speicher nach 50 Öffnen-Schließen-Zyklen | höchstens 10 MiB mehr als nach Zyklus 5 |
| Audio 30 min mit M in Schleife, alle 2 s Tonänderung, alle 10 s Speichern | null Aussetzer, keine verspäteten internen Ereignisse |
| Audio-Callback, 128 Frames | p99 < 1,6 ms |
| MIDI-Eingang bis erster hörbarer Sample über Loopback, Gerät bereits geöffnet | p95 ≤ 15 ms bei gemessener Hardwarelatenz bis 8 ms |
| Kaltstart Audio separat | < 180 ms |

Bei einer Verfehlung werden zuerst dekorative Effekte abgeschaltet, dann Cache und Planung geprüft. Ein stilles Auslassen von Musik ist unzulässig. Profilwechsel erfolgen nur mit Anzeige. Ergebnisse werden je Plattform, Speicher und Energie separat veröffentlicht.

## 3. Messverfahren

1. Drei Aufwärmläufe.
2. Danach 30 Starts und Öffnungen je Profil.
3. 1000 lokale Eingriffe nach festem Taktmuster: Takt 1, Mitte, Ende, Mitte, jeweils E4 auf F4 und zurück.
4. Messwerte sortieren; p95 ist der Rang `ceil(0,95 · n)`.
5. Zeit ab Zustellung des Eingabeereignisses bis zur tatsächlichen Präsentation messen; interne Rechenzeit getrennt ausweisen.
6. Bei mindestens 30 Aktionen zusätzlich Hochgeschwindigkeitsaufnahme des Wegs vom Eingabegerät bis zum Bildschirm.
7. Start nach Neustart gesondert fünfmal protokollieren.
8. Für Layoutvergleiche gleiche logische Fenstergröße verwenden.
9. Build-ID, Betriebssystem, Treiber, Temperatur, geladene Schriften, SoundFont-Fingerabdruck und Energiezustand mitführen.
10. Rohdaten und Auswertung archivieren; keine p95-Angabe ohne Rohdaten und Verfahren.

Die Messung wird nicht durch eine andere Testdatei ersetzt. S, M und L werden nativ gespeichert und ohne vorberechnete Layoutdatei geöffnet. Eingabevorgänge werden einzeln gemessen; nur Bewegungs-/Vorschauereignisse derselben Quelle dürfen zusammengefasst werden, nie Anschläge, Freigaben oder Bestätigungen.

## 4. Architekturbezogene Budgets (P02)

Diese Werte sind keine Messergebnisse, sondern Architekturvorgaben für die spätere Implementierung:

| Ressource | Obergrenze |
|---|---|
| Rasterkacheln | 48 MiB |
| Glyphen | 16 MiB |
| Fertige Zeichenlisten | 32 MiB |
| Samples | 64 MiB |
| Heißer Verlauf | 64 MiB |
| Hintergrundarbeiter | maximal 4; bei weniger als 6 logischen Kernen höchstens Kernzahl − 2, mindestens 1 |
| Änderungsverlauf pro Sitzung | mindestens 1000 Schritte |
| Auslagerung älterer Verlaufsblöcke | ab 64 MiB ins lokale Journal |
| Sample-Cache | 64 MiB, Verdrängung nach letzter Nutzung |
| Standardklangstimmen | 256; Orchesterprofil 512 |

Die Obergrenzen sind keine Vorreservierungen. Bei Speicherdruck werden zuerst unsichtbare Kacheln, geschlossene Auszüge und Verlauf im Speicher geräumt. Aktive Töne, ungespeicherte Daten und die sichtbare Partitur sind geschützt.

## 5. Entwicklungsmikrobenchmarks der Etappen 1 bis 3

### 5.1 Etappe 1

Gemessen am 2026-12-23 auf dem aktuellen Host (Apple M1 Pro, 16 GB, macOS 27.0.1 arm64) mit dem Release-Profil. Der Host ist **nicht** die P03-Referenz. Verfahren: `cargo build --workspace --release --locked`, danach `./build/cargo/release/velin-bench` in drei Läufen. Die Rohausgaben liegen unter `build/bench-stage1-run1.tsv` bis `run3.tsv`. Es handelt sich um isolierte CPU-Mikrobenchmarks der vorhandenen Etappe-1-Funktionen, nicht um Satz-, Öffnungs-, Eingabe-, Speicher- oder Audiomessungen des Produkts.

| Benchmark | Iterationen × Operationen | Gemessene Spanne (drei Läufe) | ns/Operation | Aussage |
|---|---:|---:|---:|---|
| `velin-time/rational-checked-add` | 2.000.000 × 1 | 42,105–43,675 ms | 21 | Geprüfte Addition zweier `Rational64`-Werte inklusive Kürzung. |
| `velin-testkit/iterate-p03-S` | 200 × 576 | 0,790–0,843 ms | 6–7 | Iteration über die 115.200 S-Tonereignisse. |
| `velin-testkit/iterate-p03-M` | 20 × 36.864 | 5,543–5,602 ms | 7 | Iteration über die 737.280 M-Tonereignisse. |
| `velin-testkit/iterate-p03-L` | 2 × 442.368 | 6,487–7,028 ms | 7 | Iteration über die 884.736 L-Tonereignisse. |

Die Zahlen sind keine P03-Zielwerte und dürfen nicht als solche zitiert werden. Die S/M/L-Fixtures sind Testkit-Dateien, keine nativen `.velin`-Dateien. Es wurde keine QML-, Layout-, Audio- oder MIDI-Leistung gemessen; diese Funktionen existieren noch nicht.

### 5.2 Etappe 2 · Modellaufbau und -validierung

Gemessen am 2026-12-23 auf demselben Host (Apple M1 Pro, 16 GB, macOS 27.0.1 arm64) mit Rust 1.99.0 und dem Release-Profil. Verfahren:

```bash
source scripts/env.sh
cargo build --workspace --release --locked
for profile in S M L; do
  /usr/bin/time -l ./build/cargo/release/velin-model-bench "$profile"
done
```

Der Benchmark bildet den **Notenereignis-Kern** der P03-Profile S, M und L als `Score` auf und validiert ihn. Er enthält keine Gabeln, Bindebögen, Probenzeichen, Auszüge, Sichten, Layout- oder Audiodaten. Die drei Läufe je Profil sind getrennte Prozesse; die Wertebereiche stammen aus `build/model-bench-runs-d01.tsv`, die Prozessspitzen aus `build/model-bench-rss-d01.log`.

| Profil | Instrumente | Takte | Tonereignisse | Ereignisplätze | Aufbau | Validierung | Prozessspitze (RSS) |
|---|---:|---:|---:|---:|---:|---:|---:|
| S | 2 | 32 | 576 | 576 | 0,056–0,087 ms | 0,278–0,390 ms | 2.670.592 B (2,55 MiB) |
| M | 16 | 256 | 36.864 | 36.864 | 2,555–3,360 ms | 15,637–18,459 ms | 29.900.800–29.917.184 B (28,5 MiB) |
| L | 48 | 1.024 | 442.368 | 442.368 | 30,620–31,082 ms | 186,329–189,083 ms | 305.692.672 B (291,5 MiB) |

- `Ereignisplätze` ist die Summe der `Vec::capacity`-Werte aller Ereignisvektoren. Sie entspricht in allen drei Profilen genau der Zahl der Tonereignisse: Die Modellvektoren haben in diesem Aufbau keine Überkapazität.
- `size_of::<Event>()` beträgt 232 Byte, `size_of::<NoteHead>()` 112 Byte, `size_of::<EventExecution>()` 80 Byte. `ObjectId` ist 16 Byte, `NoteValue`, `Dots` und `VoiceNumber` sind je 1 Byte. Die Ereignisgröße stieg gegenüber dem Kerndatenmodell von 160 auf 232 Byte, weil die vollständigen W06-Ausführungswerte als exakte rationale Optionen enthalten sind; die geprüfte Obergrenze von 256 Byte bleibt eingehalten.
- Die Prozessspitze wurde mit `/usr/bin/time -l` gemessen und enthält den Prozessgrundverbrauch, die P03-Notenlast und Temporärdaten der Validierung. Sie ist keine P03-Produktmessung und enthält weder Qt noch Layout, Datei- oder Audiodaten.
- Die Validierung prüft Identitäten, Takt-/Stimmenordnungen, Teilungshierarchie und Anker; die gemessene M-Validierung umfasst 36.864 Ereignisse, die L-Validierung 442.368 Ereignisse.

Die Ergebnisse belegen für den Etappe-2-Umfang die Speichergröße der Kernobjekte und eine lineare, beherrschbare Modellverarbeitung. Sie sind **kein** Nachweis der P03-Grenzwerte für Prozessspeicher, Öffnungszeit, Layout, Wiedergabe oder Bedienung; diese Messstrecken bleiben bis zum Vorliegen der zugehörigen Produktfunktionen offen.

### 5.3 Etappe 3 · Korrektheitslauf ohne P03-Benchmark

Etappe 3 hat **keinen neuen Produkt- oder P03-Benchmark** hervorgebracht. Gemessen wurde lediglich die Laufzeit des Debug-Testprozesses für die 25 Befehlstests in `crates/velin-command/tests/commands.rs`: **5,46 s** am 2026-12-23 auf demselben Host (M1 Pro, 16 GB, macOS 27.0.1, Rust 1.99.0, Debug-Profil; `build/workspace-tests-stage3-12.log`). Darin enthalten ist `hundred_thousand_changes_validate_and_round_trip`: 100.000 `SetHeadPitch`-Ausführungen, 100.000 Undo- und 100.000 Redo-Schritte mit Validierung. Das ist **kein** Leistungsbenchmark: Er misst eine wiederholte Kopfhöhenänderung an einem Ereignis, nicht Speichern, Öffnen, Layout, Audio oder allgemeine Befehle. Es wurden keine Journal-, Sicherungs-, Format- oder Streamingleistung und kein RSS gemessen.

Die P03-Messstrecken für Speichern und Öffnen bleiben offen, bis die vollständige Etappe-3-Speicherung und eine native P03-Fixturesuite vorliegen.

## 6. Messprotokoll

Es wurden noch **keine** Produkt- oder P03-Messungen durchgeführt. Neue Einträge benötigen mindestens:

| Datum | Build/Commit | Gerät/OS | Profil | Messstrecke | Einheit | n | p95/Ergebnis | Ziel | Status | Nachweis |
|---|---|---|---|---|---|---|---|---|---|---|
| — | — | — | — | — | — | 0 | keine Messung | P03 | offen | — |

Zulässige Statuswerte für Messungen: `offen`, `in Messung`, `bestanden`, `nicht bestanden`, `blockiert`. Ein Messwert wird erst eingetragen, wenn der Lauf tatsächlich ausgeführt wurde. Ein Lauf mit blockierender Hardware-/Treiberabhängigkeit wird als `blockiert` geführt.

## 7. Umgang mit Zielverletzungen

- Verletzte Grenzwerte blockieren die Freigabe.
- Vor Komfortausbau werden die Messstrecken geprüft.
- Messungen werden nicht durch das Weglassen von Musik, stilles Überspringen von Stimmen oder Absenken der Testhärte „verbessert“.
- Die Ursache wird mit Profil/Build, Gerät und Reproduktion dokumentiert.
- Erst nach Korrektur und erneutem Lauf kann ein Ziel als bestanden gelten.
- Die Entscheidung, welche Messstrecke bei einer Verfehlung vorrangig behandelt wird, bleibt Teil der P0-/P2-Planung und darf keine Anforderung still streichen.

## Nachprüfung Etappen 1 und 2 · 473e58a

dense_tuplets_allow_adjacent_siblings_and_detect_missing_membership, macOS arm64, Debug, cargo test --locked -p velin-model dense_tuplets. Je ein Lauf mit 2048 Takten in umgekehrter Teilungsreihenfolge, einmal gültig und anschließend mit Grenzverletzung. Vorher 2,10 s, danach 0,04 s laut Testharness. Protokolle build/dense-before.log und build/dense-after.log. Keine Aussage über P03 oder allgemeine UI-Latenz.

## Zoomen im Fenster · Paket 0091

macOS arm64, Release, Fenster 1200 × 850 auf einem Bildschirm mit doppelter Auflösung, 256 volle Takte. Je 120 Zoomschritte von 2 % über `zoomAt`, gemessen vom Aufruf bis zum fertigen, zurückgelesenen Fensterbild. Angaben in Millisekunden als Median, 95 % und größter Wert.

| Stand | Klavier | Quartett |
|---|---|---|
| `edd5085` | 38,2 / 67,1 / 75,4 | 47,3 / 84,8 / 93,6 |
| 0091, zwei Läufe | 5,8 / 12,1 / 22,1 und 5,7 / 9,5 / 20,8 | 6,5 / 9,5 / 16,5 und 6,0 / 10,4 / 21,3 |

Nicht gemessen: ein echtes Trackpad und die 120 ms später folgende scharfe Zeichnung.

## Eingabe bis zum fertigen Bild · `2addcb3`

macOS arm64, Release, 256 volle Takte, eine Noteneingabe bis zum fertigen Fensterbild. Angaben in Millisekunden als Median, 95 % und größter Wert.

| Stand | Klavier | Quartett |
|---|---|---|
| `fbea5fe`, Median und größter Wert | 13,2 / 15,1 | 25,5 / 30,2 |
| `2addcb3` | 15,0 / 17,4 / 17,5 | 29,9 / 32,5 / 32,9 |
| `eb53e6b` | 15,6 / 17,8 / 20,1 | 30,1 / 33,3 / 36,2 |
| `d59ed7e` | 16,5 / 19,6 / 20,1 | 33,6 / 35,8 / 36,7 |
| `39a56e0` | 14,1 / 16,1 / 17,6 | 26,1 / 28,8 / 35,7 |
| `adf21f7` | 14,3 / 16,4 / 17,5 | 26,7 / 29,7 / 29,9 |
| `65cec23` | 11,7 / 14,0 / 14,4 | 22,7 / 25,4 / 26,2 |
| `65cec23` mit 1000 Takten | 19,4 / 22,8 / 22,9 | 40,6 / 51,6 / 53,4 |
| `27a65c7` | 11,9 / 14,2 / 15,6 | 22,7 / 24,4 / 30,2 |
| `27a65c7` mit 1000 Takten | 18,9 / 22,4 / 22,5 | 39,3 / 45,8 / 52,6 |

Die Verlangsamung bis `d59ed7e` lag im Kern: Modellprüfung mit langsamer Streufunktion, neuer Platzbedarf für jeden Takt und der Text jedes Einsatzes. `39a56e0` merkt sich den Bedarf unveränderter Takte, streut Kennungen kürzer und schreibt die Texte direkt. Je Stand eine Messreihe, der größte Wert schwankt zwischen Läufen um mehrere Millisekunden.

## Wechsel zwischen Partitur und Stimmen · DEC-0161

macOS arm64, Release, ohne Bildschirm (`offscreen`), Fenster 1440 × 900, ein echtes Stück mit fünf Stimmen. Je 14 Wechsel mit `Tab` und `F` im Abstand von 0,9 s. Angegeben ist die längste Unterbrechung der Oberfläche je Wechsel in Millisekunden. Unterbrechungen unter 20 ms wurden nicht einzeln erfasst.

| Stand | Angehalten | Beim Abspielen |
|---|---|---|
| `2f3155c` | 40–118 | bis 1120 in der Endloszeile |
| DEC-0161 | 9 von 14 unter 20, größte 28,3 | 10 von 14 unter 20, größte 34,7 |

Je Stand eine Messreihe mit einem vorläufigen Messprogramm. Nicht gemessen: ein echter Bildschirm und Wechsel schneller als im Abstand von 0,9 s, die den Vorrat überholen können.
