# Etappe 12 · Import, Export und Kompatibilität

Führe Etappe 12 von Vélin gemäß [Projektanweisungen](../AGENTS.md), [Etappenübersicht](README.md) und [Masterprompt](00-Masterprompt.md) aus. Setze am tatsächlichen Arbeitsstand an. Dokumentiere abschließend Tests, offene Punkte und den nächsten Schritt.

Implementiere X01 bis X03 und MS-280 bis MS-318. Teile den Auftrag intern in getrennte, einzeln überprüfbare Formatimplementierungen. Prüfe zuerst die vorhandene native Speicherung.

- Natives Vélin-Format, MusicXML 4.0, MXL, MSCZ, MSCX, frühere MuseScore-Dateien und MEI Basic
- MIDI, Karaoke-MIDI, Guitar Pro, Power Tab, Capella, Overture, Score Writer und sämtliche übrigen geforderten Altformate
- PDF, SVG, PNG und Musikbraille
- WAV, FLAC, MP3, OGG, AAC und MP4

Definiere und dokumentiere je Format die vorgeschriebenen Import- und Ausgaberichtungen. Beachte die Schutzgrenzen von X02. Implementiere die vorgesehenen Ersatzwege für externe Konvertierung und Freigabe. Behaupte keine ungetestete Anbieterkompatibilität. Übertrage keine Nutzerdaten ohne ausdrücklichen Auftrag.

## Abnahme

Teste einfache und komplexe Partituren durch Speichern und Wiedereinlesen, soweit das Format beides unterstützt. Vergleiche Tonhöhen, Notenwerte, Stimmen, Instrumente, Artikulationen, Texte, Wiederholungen, Tempoverläufe, Layout und Verknüpfungen.

Melde jede unvermeidbare Konvertierungsabweichung verständlich. Lies Ergebnisse soweit möglich mit unabhängigen Programmen zurück. Halte fehlende Nachweise offen.
