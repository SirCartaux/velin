# Etappe 3 · Bearbeitungslogik, Undo und Speicherung

Führe Etappe 3 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Implementiere gemäß D03 bis D05 und X01 die Bearbeitungs- und Dokumentlogik. Sämtliche Veränderungen einer Partitur laufen durch dieselbe Befehlsarchitektur.

- Noten einsetzen, entfernen, ersetzen und Notenwerte verändern
- Akkorde aufbauen und bearbeiten
- Rhythmische Umverteilung, Taktarten ändern, Takte hinzufügen, löschen, teilen und verbinden
- Bereiche markieren, kopieren, ausschneiden, einfügen, skalieren, transponieren und verschieben
- Vollständiges Undo/Redo und atomare Transaktionen
- Natives .velin-Dateiformat, automatische Sicherung, Absturzwiederherstellung, Versionsmigration und Schutz vor beschädigten Eingaben

Jede Änderung muss deterministisch, validierbar und vollständig rückgängig zu machen sein.

## Abnahme

Führe gemäß P04 mindestens 100.000 reproduzierbare Änderungen mit Validierung nach jedem Schritt und vollständigem Undo/Redo durch. Vergleiche den rückgängig gemachten Zustand mit dem Anfang und das wiederholte Resultat strukturell mit dem erwarteten Endzustand.

Simuliere unterbrochene Speichervorgänge an jedem Schreibschritt, beschädigte Dateien und fehlenden Speicherplatz. Weise nach, dass musikalische Informationen nicht unbemerkt verloren gehen.
