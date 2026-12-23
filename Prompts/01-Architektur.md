# Etappe 1 · Architektur und technische Vorbereitung

Führe Etappe 1 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Prüfe die endgültige technische Architektur und richte die Entwicklungsumgebung ein. Arbeite insbesondere anhand von A02, P01, P02, P04 und R.

1. Prüfe vorhandene Compiler, Frameworks, Bibliotheken und bereits eingerichtete Werkzeuge.
2. Lege eine nachvollziehbare modulare Projektstruktur an. Nutze das bestehende Rust-Workspace, Qt/CMake und die C++20-Brücke weiter und ergänze fehlende Teile.
3. Definiere die Modulgrenzen für Datenmodell, rationale Zeit, Dokumentverwaltung, Befehle und Undo/Redo, Satz, Rendering, Oberfläche, Wiedergabe, Audio, MIDI, Dateiformate, Erweiterungen, Tests und Benchmarks.
4. Definiere Eigentumsverhältnisse, Speicherverwaltung, Threadgrenzen und Kommunikationswege.
5. Richte Formatierung, statische Analyse, automatisierte Tests und reproduzierbare Release-Builds ein.
6. Prüfe alle Abhängigkeiten auf Lizenzverträglichkeit und langfristige Wartbarkeit.
7. Ordne jede Anforderung aus der Prüfmatrix einem Modul zu. Schließe die offenen P0-Verträge und dokumentiere Nachweislücken.
8. Erstelle reproduzierbare Testdatengeneratoren für S, M und L aus P03.
9. Weise die Verbindung zwischen Rust und Qt durch eine minimale kompilierbare Desktop-Anwendung nach. Die musikalische Kernimplementierung gehört zu Etappe 2.

## Abnahme

Das Projekt kompiliert reproduzierbar, die Anwendung startet und ein automatisierter Integrationstest zwischen Rust und Qt besteht. Gleiche die Architektur mit dem Bauplan ab und bestätige anhand des Registers die Erfassung aller 360 Prüf-IDs.
