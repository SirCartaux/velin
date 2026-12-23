# Vélin · Etappen für DeepSeek

Öffne den Projektstamm `Velin` in einem Coding-Agenten mit Dateizugriff. Lade die Prompts aus diesem Ordner. Der Bauplan, das Register und alle weiteren Projektdateien liegen eine Ebene höher.

## Kurzbefehle

| Eingabe | Auftrag |
|---|---|
| „Weiter mit Etappe 6“ oder „Etappe 06“ | Lies die verlinkte Datei der Nummer und führe den noch offenen Teil der Etappe aus. |
| „Weiter“ | Nutze [Fortsetzung](Fortsetzung.md) für die zuletzt aktive Etappe. |
| „Prüfe Etappe 6“ | Lies den Etappenprompt als Maßstab und führe [Qualitätsprüfung](Qualitaetspruefung.md) aus. |
| „Nur Review von Etappe 6“ | Prüfe ausschließlich lesend. |
| „Masterprompt“ | Lies [Masterprompt](00-Masterprompt.md) und prüfe das Projektgedächtnis ohne Neuinitialisierung. |

Falls dein Werkzeug Projektanweisungen nicht automatisch lädt, sende einmal „Lies AGENTS.md und Prompts/README.md im Projektstamm. Weiter mit Etappe 1.“ Ersetze die Nummer nach Bedarf.

## Auswahl der Etappe

- [Etappe 1 · Architektur und technische Vorbereitung](01-Architektur.md)
- [Etappe 2 · Musikalisches Datenmodell](02-Datenmodell.md)
- [Etappe 3 · Bearbeitungslogik, Undo und Speicherung](03-Bearbeitung-und-Speicherung.md)
- [Etappe 4 · Benutzeroberfläche und Designsystem](04-Designsystem.md)
- [Etappe 5 · Notensatz und Rendering](05-Notensatz.md)
- [Etappe 6 · Interaktiver Noteneditor](06-Noteneditor.md)
- [Etappe 7 · Musikalische Ausdruckszeichen und direkte Bedienung](07-Ausdruck-und-Bedienung.md)
- [Etappe 8 · Instrumente, Arrangieren und Spezialnotation](08-Instrumente.md)
- [Etappe 9 · Partituransichten, Stimmenauszüge und Druck](09-Partituransichten.md)
- [Etappe 10 · Professionelle Audio- und Wiedergabe-Engine](10-Wiedergabe.md)
- [Etappe 11 · Mixer, MIDI und VST3](11-Mixer-MIDI-VST3.md)
- [Etappe 12 · Import, Export und Kompatibilität](12-Import-Export.md)
- [Etappe 13 · Vollständigkeit, Erweiterungen und Barrierefreiheit](13-Vollstaendigkeit.md)
- [Etappe 14 · Performance-Optimierung](14-Performance.md)
- [Etappe 15 · UX-Feinschliff und Bediengefühl](15-Bediengefuehl.md)
- [Etappe 16 · Finale Qualitätsprüfung und Veröffentlichungsversion](16-Freigabe.md)

## Ausführung

1. Lies die Projektanweisungen, den [Masterprompt](00-Masterprompt.md) als dauerhaften Kontext, die gewählte Datei und die zum Auftrag gehörenden Originalkapitel. Der Masterprompt ist im bestehenden Projekt bereits eingerichtet. Wiederhole die Erstinitialisierung nicht.
2. Gleiche die Etappennummer mit Status, Übergabe, Register, Quellcode, Git-Änderungen und Testnachweisen ab. Wenn etwas fehlt, dokumentiere die Abweichung. Erhalte vorhandene Arbeit und prüfe bereits implementierte Funktionen, bevor du sie veränderst.
3. Arbeite an der gewählten Etappe. Bei ausdrücklich beauftragter Umsetzung schließt das tatsächliche Implementierung, Build und Tests ein. Prüfe erforderliche Vorarbeiten und halte konkrete Hindernisse fest. Ist die Etappe nachweislich fertig, melde den Stand, ohne sie neu aufzubauen.
4. Halte in SESSION_HANDOFF.md und DEVELOPMENT_STATUS.md aktive Etappe, P-Stufe, letzte nachgewiesene Arbeit, offene Prüf-IDs und nächsten konkreten Schritt fest. Beginne keine andere Etappe allein aufgrund des Abschlusses.
5. Die Befehle „Etappe 1“ bis „Etappe 16“ sind Arbeitspakete. P0–P8 in P04 sind davon getrennte fachliche Freigabestufen. Die Prüfung der P-Stufen bleibt in der Reihenfolge des Bauplans. So kann Etappe 8 bereits Instrumente implementieren, während die Freigabe P4 die vorherige Abnahme P3 einschließlich der Sichten aus Etappe 9 voraussetzt. P6 allein ist kein Kürzel für Etappe 6.
