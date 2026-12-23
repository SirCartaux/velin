# Etappe 14 · Performance-Optimierung

Führe Etappe 14 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Arbeite als Performance Engineer für native Desktop-Anwendungen und Echtzeit-Audiosoftware. Weise die Anforderungen aus P01 bis P03 nach.

Erstelle vor Änderungen eine vollständige Leistungsmessung des aktuellen Release-Builds mit den Laststücken S, M und L.

Untersuche Kalt- und Warmstart, Speicher, CPU im Leerlauf, Framezeiten, Eingabelatenz, Scrollen, Zoom, Treffererkennung, Satzberechnung, Öffnen großer Dateien, Speicherdauer, Undo/Redo, Audiolatenz, Callback-Dauer, GPU-Speicher, unnötige Hintergrundaktivitäten und Speicherlecks.

Suche gezielt nach unnötigen Neuberechnungen, redundanten Kopien, ineffizienten Algorithmen, übermäßigen Allokationen, überflüssigen Renderdurchläufen, blockierenden Sperren, unnötiger CPU-GPU-Synchronisation und ungeeigneten Caches.

Optimiere anhand gemessener Engpässe. Erhalte sämtliche Funktionen und die musikalische Präzision. Vergleiche musikalische Ergebnisse vor und nach den Änderungen.

## Abnahme

Dokumentiere vor und nach jeder wesentlichen Optimierung die tatsächlichen Messwerte. Erstelle einen Bericht mit Median, p95, p99 und relevanten Maximalwerten. Nenne Gerät, Build, Messverfahren, Sollwert und Abweichung. Markiere nicht messbare Zielplattformen als offen.
