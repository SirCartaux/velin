# Etappe 7 · Musikalische Ausdruckszeichen und direkte Bedienung

Führe Etappe 7 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Entwickle die intuitive Bedienlogik für Ausdruckszeichen und kontextabhängige Bearbeitung gemäß B03, U04, U05, V02, V03, N und W.

Implementiere die lokale Befehlssuche. Prüfe mindestens diese Eingaben einzeln.

- p, mf, ff
- p < f
- rit 90, accel 140, a tempo
- fermate 150%
- 7/8 2+2+3
- ds al coda
- takt 17, +8 takte

Implementiere Dynamikstufen, Crescendo, Decrescendo, direkte Dynamikregler, Ritardando, Accelerando, editierbare Tempoverläufe, Fermaten unterschiedlicher Dauer, Artikulationen, Akzente, Spielanweisungen, Ornamente, Atemzeichen und Zäsuren. Ergänze den Takteditor mit frei bearbeitbaren, additiven und lokalen Taktarten.

Lege die Angaben als semantische musikalische Objekte an. Biete vor der Übernahme unmittelbare Vorschauen, präzise Griffe, direkte Manipulation und kompakte kontextabhängige Editoren. Halte die Wege für häufige Aktionen kurz.

## Abnahme

Prüfe V02 und V03 visuell und geometrisch. Weise nach, dass die Änderungen gespeichert, rückgängig gemacht und von der Wiedergabeplanung erkannt werden. Prüfe auch das folgenlose Abbrechen einer Vorschau.
