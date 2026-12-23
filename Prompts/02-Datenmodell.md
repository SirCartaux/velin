# Etappe 2 · Musikalisches Datenmodell

Führe Etappe 2 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Implementiere gemäß D01, D02 und den relevanten Definitionen aus N und W das musikalische Kerndatenmodell. Es muss ohne grafische Oberfläche funktionieren und automatisiert testbar sein.

- Dokumente, Sätze, Abschnitte, Instrumente, Notensysteme, Takte und Taktgrenzen
- Vier unabhängige Stimmen pro System, Noten, Notenköpfe, Akkorde und Pausen
- Exakte rationale Zeitberechnung, alle Notenwerte und Punktierungen, verschachtelte N-tolen und Vorschläge
- Halteketten, Objektverbindungen, klingende und geschriebene Tonhöhe, Vorzeichen und mikrotonale Abweichungen
- Musikalische Zeitanker, Einzelzeichen und zeitübergreifende Linien
- Stabile Objektidentitäten, verknüpfte Darstellungen und Stimmenauszüge

Verwende für musikalische Zeit ausschließlich exakte Brüche gemäß D. Vermeide Gleitkommafehler und feste MIDI-Raster. Definiere und prüfe alle Invarianten.

## Abnahme

Erstelle Unit-Tests, eigenschaftsbasierte Tests und reproduzierbare Zufallsfälle. Prüfe komplizierte Taktarten, verschachtelte Triolen und Quintolen, über Taktgrenzen gebundene Noten, unabhängige Stimmen, enharmonische Verwechslungen, große Partituren und ungültige oder überlaufende Zeitwerte.

Belege Korrektheit, Speichereffizienz und Determinismus. Beginne hier noch keine grafische Notendarstellung.
