# Etappe 11 · Mixer, MIDI und VST3

Führe Etappe 11 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Implementiere die Audio- und Hardwarefunktionen aus W06 bis W09 und B02.

Erstelle den integrierten Mixer mit Lautstärke, Panorama, Solo, Mute, Pegelanzeigen, Master, Aux-Wegen, Hall, Effekten, Instrumenten- und Klangwechseln und individuellen Kanalzuordnungen.

Implementiere MIDI-Ein- und Ausgabe, Echtzeitaufnahme, Schritteingabe, Quantisierungsvorschau, Sustain und weitere Pedale sowie externe MIDI-Geräte.

Ergänze VST3-Instrumente und -Effekte, Latenzkompensation, isolierte Plug-in-Prozesse und Wiederherstellung gespeicherter Zustände.

## Abnahme

Teste die Anwendung bei erzwungenem Plug-in-Absturz und beim Trennen eines MIDI-Geräts während der Wiedergabe. Erstelle einen reproduzierbaren virtuellen MIDI-Testtreiber. Prüfe reale Hardware, soweit vorhanden. Kennzeichne fehlende Hardwareläufe als BLOCKED.

Führe den 30-minütigen Audio-Belastungstest nach P03 und alle noch offenen W10-Fälle aus. Erfasse Aussetzer, CPU-Auslastung, Echtzeitfristen, Speicherverbrauch und tatsächliche Latenzen. Prüfe den Offlineexport gemäß P5.
