# PERFORMANCE.md — Leistungsziele, Messverfahren und Messprotokoll

Stand: 2026-12-23  
Status: **Keine Produktimplementierung, daher keine Produktmessungen.** Alle Zahlen in Abschnitt 2 sind verbindliche Zielwerte aus P03 und keine Messergebnisse. Die Spezifikationsprüfungen vom 2026-12-23 (Dokument- und Zählprüfungen) sind keine Leistungsmessungen.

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
| Release-Build | existiert nicht | erforderlich |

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

## 5. Messprotokoll

Es wurden noch **keine** Produktmessungen durchgeführt. Neue Einträge benötigen mindestens:

| Datum | Build/Commit | Gerät/OS | Profil | Messstrecke | Einheit | n | p95/Ergebnis | Ziel | Status | Nachweis |
|---|---|---|---|---|---|---|---|---|---|---|
| — | — | — | — | — | — | 0 | keine Messung | P03 | offen | — |

Zulässige Statuswerte für Messungen: `offen`, `in Messung`, `bestanden`, `nicht bestanden`, `blockiert`. Ein Messwert wird erst eingetragen, wenn der Lauf tatsächlich ausgeführt wurde. Ein Lauf mit blockierender Hardware-/Treiberabhängigkeit wird als `blockiert` geführt.

## 6. Umgang mit Zielverletzungen

- Verletzte Grenzwerte blockieren die Freigabe.
- Vor Komfortausbau werden die Messstrecken geprüft.
- Messungen werden nicht durch das Weglassen von Musik, stilles Überspringen von Stimmen oder Absenken der Testhärte „verbessert“.
- Die Ursache wird mit Profil/Build, Gerät und Reproduktion dokumentiert.
- Erst nach Korrektur und erneutem Lauf kann ein Ziel als bestanden gelten.
- Die Entscheidung, welche Messstrecke bei einer Verfehlung vorrangig behandelt wird, bleibt Teil der P0-/P2-Planung und darf keine Anforderung still streichen.
