# Etappe 10 · Professionelle Audio- und Wiedergabe-Engine

Führe Etappe 10 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Implementiere die endgültige Wiedergabe-Engine nach W01 bis W10. Integriere die vorhandene einfache Audiovorschau in dieselbe Architektur.

Implementiere samplegenaue Ereignisplanung und Echtzeit-Audio mit 48 kHz und 128 Frames als Standard. Binde die lokale instrumentale Klangbibliothek ein.

Setze Dynamik, Crescendo, Decrescendo, Ritardando, Accelerando, Fermaten, Atempausen, Artikulationen, Spieltechniken, Triller, Verzierungen, Swing, rhythmische Interpretation, Pedale, Controller, Tonhöhenverläufe und Bends hörbar um.

Erstelle den Formgraphen mit Wiederholungen, Volten, Da Capo, Dal Segno, Coda, Segno und Fine. Ergänze Schleifen, Metronom, Wiedergabecursor, Tempoüberschreibung und Einstieg an beliebiger musikalischer Position.

UI und Notensatz dürfen den Audiothread nie blockieren. Keine Speicherallokationen, Dateizugriffe oder blockierenden Sperren im Echtzeitcallback. Beachte W09 vollständig.

## Abnahme

Führe W10.01 bis W10.14 aus. Dokumentiere Abhängigkeiten von noch fehlenden Komponenten und wiederhole betroffene Fälle in Etappe 11.

Erzeuge die Kontrollpartitur „Faden“ nach P06. Prüfe alle neun Taktbesuche in der richtigen Reihenfolge, Tempoverlauf, Fermatendauer und die musikalische Schlussgrenze bei Frame 890470.

Bewerte hörbare Qualität, mathematisch korrekte Ereigniszeiten und technische Stabilität getrennt. Dokumentiere Messungen und Abweichungen.
