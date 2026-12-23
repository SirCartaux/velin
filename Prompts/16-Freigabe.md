# Etappe 16 · Finale Qualitätsprüfung und Veröffentlichungsversion

Führe Etappe 16 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Arbeite als unabhängiger Release Engineer und kritischer Softwareprüfer. Überprüfe frühere Berichte anhand von Quellcode, laufender Anwendung und reproduzierbaren Tests.

1. Baue das Projekt aus einem sauberen Zustand in einem isolierten Verzeichnis, ohne fremde Arbeit zu löschen.
2. Führe sämtliche Unit- und Integrationstests aus.
3. Prüfe alle 360 Abnahmefälle einschließlich Unterfällen und neu hinzugekommener Anforderungen.
4. Führe NT01 bis NT15 und W10.01 bis W10.14 durch.
5. Prüfe „Faden“ aus P06 und die Laststücke S, M und L.
6. Prüfe Dateiformate und Absturzwiederherstellung.
7. Teste wiederholtes Öffnen und Schließen, Audio- und MIDI-Stabilität.
8. Prüfe alle Zielgrößen der Oberfläche und die Barrierefreiheit.
9. Kontrolliere Lizenzen, Abhängigkeiten und unbeabsichtigte Netzwerkzugriffe.
10. Prüfe Installation und Offlinebetrieb auf sauberen Zielsystemen.

Behebe reproduzierbare Fehler im Projektumfang. Wiederhole die betroffenen Prüfungen einschließlich Regressionstests.

## Lieferung und Abnahme

Erstelle einen optimierten Release-Build, ein installierbares macOS-App-Bundle sowie Windows- und Linux-Pakete, soweit die Umgebung es ermöglicht. Dokumentiere fehlende Plattformläufe. Erstelle Build-Anleitung, Benutzerhandbuch, Versionshinweise, Einschränkungen, vollständigen Test- und Performancebericht und aktualisiere das Anforderungsregister.

Keine kostenpflichtige Signierung, externe Veröffentlichung oder Übertragung ohne ausdrückliche Freigabe.

Verwende die Bezeichnung Version 1.0 erst bei nachgewiesener Erfüllung aller Freigabekriterien der Stufe P8 aus P04. Andernfalls kennzeichne den Stand als Release Candidate oder bei noch fehlender grundlegender Funktionalität als Teilversion. Liste sämtliche offenen Punkte auf.
