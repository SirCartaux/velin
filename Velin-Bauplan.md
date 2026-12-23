# Vélin · Technischer Bauplan 1.0

Stand 23. Dezember 2026. Verbindliche Übergabe für den späteren Bau. Alle beschriebenen Produkteigenschaften und Messwerte sind Anforderungen. Lies A02 und P04 zuerst, danach alle Fachkapitel und den vollständigen Abnahmekatalog. Diese Datei enthält sämtliche Regeln einschließlich Prüfkatalog und Inventar. Die Ansichten V01 bis V03 sind zusätzlich im Paket als Bilder hinterlegt.

# A · Produkt und Bauauftrag

## A01 | Vélin

Ein leeres Notensystem liegt vor dir. Du tippst N, dann C, E, G. Drei Viertel erscheinen, die vierte Zählzeit bleibt frei. Du beendest das Schreiben mit N, ziehst aus dem Leerraum über die drei Noten und drückst die Taste für eine öffnende Gabel. Unter der ersten Note erscheint der Beginn, unter der letzten das Ziel. Du ziehst den runden Lautstärkegriff auf ff. Ein Druck auf die Leertaste spielt genau diese Phrase. Die Auswahl bleibt stehen. Ein einziges Rückgängig nimmt die letzte Zieländerung zurück.

An diesem Ablauf ist das Produkt zu messen. Die schwierigste musikalische Aufgabe darf viele Parameter haben. Für den häufigsten Fall reicht eine direkte Handlung. Die Seite bleibt währenddessen am selben Ort. Der erste hörbare Ton, die geänderte Note und die gespeicherte Partitur müssen dieselbe Entscheidung wiedergeben.

**Arbeitsname** Vélin. Deutsch als erste Sprache, englischer Zweitkatalog. Lokale quelloffene Desktop-Anwendung, GPL-3.0-or-later als Projektentscheidung. Erstauslieferung für macOS 14+ auf Apple Silicon, Windows 11 x64 und Ubuntu 24.04 x64 unter Wayland und X11. Offline ab Installation einschließlich Basisklang, Vorlagen, Suche und Kurzhilfe. Keine Anmeldung, kein Netzwerkzugriff beim Start, keine Telemetrie. Updates und externe Dienste nur nach expliziter Anforderung. Touch auf Desktop ist vorgesehen. Mobile Apps, Mehrbenutzer-Livebearbeitung und generative Komposition gehören nicht zum ersten Bauauftrag.

## A02 | Verbindlichkeit und Übergabe

**Auftrag an die ausführende KI.** Lies die gesamte Übergabedatei einschließlich Matrix vor der ersten Änderung. Arbeite in der Reihenfolge P0 bis P8. Erstelle zuerst die dort genannten Prüfdaten. Keine alternative Bedienphilosophie, keinen alternativen Technologieaufbau, keine zusätzliche Startseite und keine eigenmächtigen Funktionskürzungen einführen. Führe für jede Anforderung die Zuordnung zu Oberfläche, Kernoperation, Testfall und Ergebnis. Ein Platzhalter, ein dekorativer Schalter, ein Bild und ein Menüeintrag erfüllen keine musikalische Funktion. Bei unvollständiger Lieferung die fehlenden IDs offen ausweisen.

**Rangfolge bei Konflikten.** Erhalt musikalischer Information und Wiederherstellbarkeit vor allem anderen. Für Zeit und Transaktionen gilt D, für Ton- und Objektsemantik N, für hörbare Ergebnisse W, für Satz L, für Oberflächen U und B, für Austausch X. Konkrete Regeln gehen allgemeinen vor. Nummerische Sollwerte und Testdaten gehen Illustrationen vor. Die Matrix ergänzt die Fachkapitel um Pflichten. Unbekannte Grenzfälle als offene Entscheidung mit kleinstem reproduzierbarem Beispiel dokumentieren, betroffene Freigabe sperren. Andere unabhängige Bereiche weiterbauen. Jede Abweichung braucht einen versionierten Beschluss samt neuem Test. Keine stillen Annahmen.

**Ziel der Übereinstimmung.** Identische Aktionen an gleichen Prüfdaten müssen dieselbe Musik, dieselben Umbrüche, dieselben erreichbaren Zustände und hörbar dieselben Ereignisse erzeugen. IDs werden zum Vergleich nach erster Verwendung nummeriert. Verglichen werden Inhalte, keine zufälligen UUIDs, Zeitstempel oder Betriebssystemrahmen. Pixelgleichheit ist nur im festgelegten Referenzrenderer prüfbar. Unterschiedliche interne Umsetzung bleibt möglich. Dieses Dokument beschreibt Sollverhalten. Kein Test gilt durch seine Niederschrift als bestanden.

## A03 | Umfang und feste Entscheidungen

Referenz ist [MuseScore Studio 4.7.8](https://musescore.org/en/4.7.8), Git-Stand [f40e076](https://github.com/musescore/MuseScore/tree/v4.7.8). Verlangt ist die gesamte musikalische Arbeitsmöglichkeit einschließlich seltener Werkzeuge, Stimmenauszüge, Zugänglichkeit, Austausch, Stapelbetrieb und erweiterbarer Klangerzeugung. R und die Matrix sind die erste Prüfliste. Die Referenz bleibt Untergrenze auch bei einer Lücke der Liste. Für jede Lücke ist vor Freigabe eine weitere Zeile mit Test anzulegen. Anbieterzugänge, alte Plug-in-Binärdateien und identische Fremdsamples werden separat bilanziert. Ein Ersatz muss das musikalische Ziel nachweislich erreichen.

Die Referenzinventur im Übergabepaket enthält zusätzlich die 646 Instrumentkennungen, 41 strukturierten Vorlagen, 274 registrierten Kürzelaktionen einschließlich interner Einträge und 153 englischen Handbuchseiten. Die Kennungen bestimmen die Prüfmenge, keine fremden Tastenvorgaben. Das eigenständige Beispiel My First Score wird durch das eigene Lernstück „Faden“ ersetzt. Entwicklungsaktionen werden mit Begründung aus der Benutzerabnahme entfernt. Der Index deckt auch Informationsseiten ab.

| Entscheidung | Verbindliche Auslegung |
|---|---|
| Hauptarbeitsfläche | Ein Dokument pro Fenster, eine Partitur mit verknüpften Sichten, maximal zwei gleichzeitig sichtbare Ausschnitte. Weitere Dokumente über Fensterliste. |
| Einstieg | Erststart direkt in ungespeichertem Klavierstück mit 16 Takten, 4/4, C-Dur, Viertel = 120, Stimme 1, erster Schlag oben. Leere Datei ohne Rückfrage verwerfbar. |
| Dauerhafte Oberfläche | Kopfzeile, Werkzeugzeile, Notenfläche und Statuszeile. Panels öffnen nur auf Wunsch. Kein dauerhaftes Symbolraster. |
| Standardaktion | Ein Klick wählt. N aktiviert Schreiben, ebenso ein Dauerwerkzeug ohne aktive Auswahl. Jede Vorschau kann mit Escape folgenlos enden. |
| Intelligenz | Lokale Regeln, explizite Ziele und sichtbare Vorschau. Kein automatischer Tonhöhenaustausch, kein heimliches Quantisieren, kein lernendes Umsortieren. |
| Geschwindigkeit | Vor dem Komfortausbau werden Anschlag, Eingabe, Scrollen, Speichern und RAM gemessen. Verletzte Grenzwerte blockieren die Freigabe. |

## A04 | Drei Wege zum gleichen Ergebnis

Eine Einsteigerin klickt eine Note und öffnet „Hinzufügen“, sucht „Fermate“ und sieht die Dauer direkt am Zeichen. Ein Arrangeur selektiert vier Systeme, tippt / und „rit 90“ und sieht genau eine globale Tempokurve. Eine blinde Komponistin springt mit F6 zur Notenfläche, erweitert den Bereich mit Umschalt und Pfeil rechts, wählt denselben Befehl und hört Anzahl, Ziel und Bereich. Alle drei Wege erzeugen dieselben fachlichen Befehle wie die CLI und die Erweiterungsschnittstelle. Der Rückweg über Rückgängig funktioniert auch nach einem Wechsel in den Stimmenauszug.

Ein einzelner Klick darf nie zugleich eine Auswahl aufheben und ein unbekanntes Objekt löschen. Ein Listenwechsel verschiebt keine Noten. Eine grafische Verschiebung darf keinen Ton ändern. Eine musikalische Änderung darf den Bildausschnitt nur so weit verschieben, wie es zum Anzeigen des Ziels erforderlich ist. Diese vier Bedingungen werden über alle Eingabegeräte geprüft.


# U · Gestalt und Bewegungsverhalten

## U01 | Raster und Farbe

Alle Oberflächenmaße in logischen Pixeln (dp) bei UI-Skalierung 100 %. Ursprung links oben im Inhaltsbereich unter dem nativen Fenstertitel. Rechte und untere Grenzen exklusiv. Pixelkanten auf Gerätepixel runden, bei halben Werten zur größeren Koordinate. Allgemeines Raster 4, Abstand innerhalb einer Gruppe 4, Gruppenabstand 12, Innenrand 12. Trennlinien 1. Keine Verläufe, bunten Akzente, Glasflächen oder sichtbaren Schatten auf Schaltflächen.

| Rolle | Heller Modus | Dunkler Modus |
|---|---|---|
| Arbeitsgrund / Leisten | #E9E9E9 / #F8F8F8 | #181818 / #222222 |
| Papier / Notendruck | #FFFFFF / #171717 | #303030 / #F5F5F5 |
| Primärtext / Sekundärtext | #191919 / #575757 | #F6F6F6 / #C6C6C6 |
| Haarlinie / tragender Rand | #DADADA / #777777 | #404040 / #A0A0A0 |
| Hover / gedrückt | #EBEBEB / #DEDEDE | #363636 / #494949 |
| Aktivfläche / darauf | #222222 / #FFFFFF | #F1F1F1 / #171717 |
| Fokus / Auswahl innen | #151515 / #EAEAEA | #FFFFFF / #494949 |
| Fehler / Warnung | Achteck mit ! / Dreieck mit !, jeweils Primärtext | identische Form und Text |

Standard hell. Dunkelmodus umkehrt nur Bildschirmrollen. Option „Papier weiß“ im Dunkelmodus behält helles Papier und dessen Zeichentinte. Datei- und Druckfarben bleiben erhalten. Auswahl zeigt zusätzlich eine 1,5-dp-Kontur, bei Mehrfachauswahl gestrichelt 4/3. Einzelnoten im 24-dp-Kreis mit invertiertem Kopf, Hals und Vorzeichen bleiben lesbar. Keine Statusinformation nur über Graustufen vermitteln.

**Schriften.** Inter 4.001 mit optischer Größe 14, regulär 400, Medium 500, Semibold 600. UI-Grundtext 13/18, Beschriftungen 12/16, Status 12/16, Zahlen tabellarisch, Popover-Titel 15/20 Semibold. Dokumenttitel Source Serif 4.004 Semibold 24 pt, Untertitel 12 pt, Autor 11 pt. Musiksymbole Bravura 1.482. Text im Notensatz Source Serif 4, sonst Inter. Keine künstliche Fettung. System-Fallback nur für fehlende Zeichen mit protokolliertem Font. Zu P0 Fontdateien per Prüfsumme festschreiben, fehlende Dateien als Fehler melden.

**Geometrie.** Standardbutton 32 × 32, Icon 18 × 18, Linie 1,65, runde Enden. Radius 8, segmentierte Gruppen außen 10, Panels 0, schwebende Flächen 14, Tooltips 7. Textbuttons mindestens 32 hoch und 12 Seitenpolster. Schwebende Ebenen mit 1-dp-Haarlinie und Schatten schwarz 12 %, Versatz 0/6, Unschärfe 20. Papier mit 1-dp-Haarlinie und Schatten 6 % bei 0/2/6. Kein Schatten auf Noten.

## U02 | Referenzfenster 1440 × 900

| Fläche | Rechteck x / y / Breite / Höhe | Inhalt in Leserichtung |
|---|---|---|
| Kopf | 0 / 0 / 1440 / 52 | Menü, Dokumentname, Änderungszeichen, Undo, Redo. Mittig Transport. Rechts Suche, Ansicht, Teilen der Ansicht, Eigenschaften. |
| Werkzeuge | 0 / 52 / 1440 / 48 | Zeiger, Schreiben, Pause, Dauern, Punkt, Bindungen, Vorzeichen, Stimmen, Hinzufügen. Rechts Ansicht der Besetzung und Tonhöhenmodus. |
| Notenraum | 0 / 100 / 1440 / 768 | Freie Fläche mit unverrückbarem Rollanker. In der Breitenansicht 32 Rand je Seite, maximal 1120 Papierbreite. |
| Status | 0 / 868 / 1440 / 32 | Links Ort, Auswahl und Dauer. Mitte Rückmeldung. Rechts Seitenindex, Minus, Zoom und Plus. |
| Papier im Muster | 160 / 124 / 1120 / 1584 | A4 hoch auf 1120 dp Breite gerundet, unteres Ende außerhalb des Ausschnitts. Zoomfeld zeigt „Breite“. |

**Kopf, Zentren bei y 26.** Menü x 28. Name beginnt 56, maximal 188 breit, Ellipse mittig, Punkt für ungesichert rechts daneben. Undo 280, Redo 316. Transportgruppe um Fenstermitte mit Zentren −116 Anfang, −76 Play/Pause als dunkler Kreis Ø36, −36 Schleife, +4 Metronom, +70 Tempo (84 breit), +130 Mixer. Rechts an Fensterbreite W ausgerichtet. Suche x W−290 mit Breite 100 ab dieser linken Kante, Ansicht W−182 mit Breite 102, Teilung Zentrum W−58, Eigenschaften W−22. Kein zusätzliches Logo in der Kopfzeile.

**Werkzeuge, Zentren bei y 76.** Zeiger 28, Stift 64, Pause 100. Ganze bis 64stel bei 152 + 36 je Schritt. Mehr unter langem Druck oder Rechtsklick. Punkt 408, Haltebogen 444, Bindebogen 480. Erniedrigen 532, Auflösen 568, Erhöhen 604. Stimmen 1–4 bei 660, 692, 724, 756. Hinzufügen ab 796, Breite 124. Systeme ab W−312, Breite 152. „Klingend“ ab W−152, Breite 140. Fortdauernde Auswahl der letzten Dauer auch im Zeigermodus durch hellgrauen Hintergrund, aktive Modi und aktive Stimme invers. Positionswerte gelten ab 1280.

**Panels.** Linkes Panel „Besetzung“ oder „Zeichen“ 248 breit, rechts „Eigenschaften“ 304, unten Timeline 164 oder Mixer 264 oder Klaviatur 132. Pro Seite genau ein Panel. Kopf und Status bleiben. Zwischen zwei Ausschnitten Trennsteg 6, Verhältnis 50/50, verstellbar bis Mindestbreite 360 pro Ansicht. Zweite Sicht standardmäßig Stimmenauszug des aktuellen Instruments. Zeitkopplung an, Zoom unabhängig. Zum Schließen der Teilung aktive Sicht behalten.

## U03 | Anpassung ohne springende Seite

Fenster mindestens 760 × 520. 1080–1279 blendet die Textanteile für Suche, Hinzufügen und Klingend aus, rückt die rechte Werkzeuggruppe auf W−148 und W−48 (84 und 36 breit). 920–1079 zeigt anstelle vier Stimmen ein Stimmmenü bei 660, Plus bei 704. Kopf links endet nach 224, Dokumentname erhält 72, Undo/Redo bei 164/200. Rechts nur vier Icons in den letzten 152. Unter 920 werden 32stel, 64stel, Bindebogen und Vorzeichen in „Mehr“ bei 496 gefasst, Stimme und Plus bei 540/580. Dann endet links der Kopf mit Name bei 196, Undo/Redo im Menü, Transport ohne Metronom und Mixer, rechte Gruppe wie zuvor. Kein Feld darf das Zentrum überdecken. Bei Textskalierung bis 200 % fällt die jeweils breiteste Gruppe zuerst ins Überlaufmenü, danach der Dokumentname, zuletzt bleiben Menü, Play, Dauer, Stift, Mehr und Suche. Touchprofil mindestens 44 × 44 und Leistenhöhe je 56.

Geöffnete Seitenleisten verkleinern die freie Fläche nur bei verbleibenden 720 dp Breite (bei Teilung 726 dp). Sonst überlagert die zuletzt geöffnete Leiste den Rand und schließt die gegenüberliegende. Bei 360 dp Resthöhe oder weniger wird ein unteres Panel schwebend. In Prozentzoom bleibt der letzte bearbeitete Notenkopf am selben Bildschirmort, begrenzt auf 24 dp Sicherheitsrand. In Anpassungsmodi erst nach Abschluss einmal neu skalieren. Scrollanker ist die Kombination aus Ereignis-ID, lokaler x/y-Differenz und Ansicht. Fällt das Ereignis weg, dieselbe Zeit im selben System, dann nächster Takt, dann Dokumentanfang.

## U04 | Bewegung als Rückmeldung

| Ereignis | Geometrie, Verlauf und Zeit |
|---|---|
| Betreten | Hintergrund in 90 ms. Icon von 100 auf 106 % und 1 dp aufwärts in 95 ms, zurück auf 103 % und −0,5 dp in 65 ms. |
| Verlassen | Vom Istwert zur Ruhe in 105 ms. Bei Wechsel zwischen Nachbarn entfallen die übrigen Überschwinger. |
| Drücken | Sofort gedrückte Fläche. Icon auf 93 % und +0,5 dp in 55 ms. Bei Loslassen im Ziel genau einmal auslösen. |
| Loslassen | In 95 ms auf 108 %, in 85 ms zum jeweiligen Hover- oder Ruhewert. Auswärtsziehen annulliert den Befehl und das Überschwingen. |
| Segmentwechsel | Dunkle Unterlage gleitet 135 ms zum neuen Feld, Textfarbe wechselt synchron bei 50 % Strecke. Logische Auswahl sofort. |
| Popover | Deckkraft 0–100 %, Skalierung 98–100 %, Weg 4 dp vom Anker weg in 130 ms. Schließen 85 ms ohne Rücksprung. |
| Panel | 160 ms Translation 12 dp und Deckkraft. Endgeometrie einmal berechnen. Während des Verschiebens keine fortgesetzte Seitensetzung. |
| Note einsetzen | Vollständiger drucktreuer Kopf im ersten möglichen Frame. Separater Ring Ø18 auf Ø26 mit 18 auf 0 % Deckkraft in 110 ms. Keine Skalierung des Notenkopfs. |

Einblenden kubische Bézier-Kurve (0,20 / 0,75 / 0,20 / 1), Ausblenden (0,40 / 0 / 1 / 1), einzelne Überschwingphasen (0,22 / 1 / 0,36 / 1). Unterbrechungen übernehmen den dargestellten Zwischenwert. Die Trefferfläche bewegt sich nie. Nach vier Betätigungen in 500 ms bis 300 ms Ruhe nur Flächenwechsel. Maximal acht aktive dekorative Effekte, bei Überlast ältesten beenden. Im Leerlauf keine Animationsuhr. Systemvorgabe für reduzierte Bewegung oder App-Schalter unterdrückt Translation, Skalierung und Ring, lässt höchstens 50 ms Deckkraft zu. Keine Töne auf Buttons.

## U05 | Kleine Oberflächen mit klaren Regeln

Popover bevorzugt 12 dp oberhalb der Auswahl, mittig zum ersten Anker. Falls zu wenig Platz, unten, rechts, links, in dieser Reihenfolge. Randabstand 12. Kollision mit markierten Noten oder Text verbietet die Position. Wenn keine passt, wird ein Randpanel geöffnet. Keine Kaskade aus mehreren überlappenden Popovern. Zugriff über Kontexttaste, Doppelklick auf Zeichen oder Rechtsklick. Einfache Auswahl erzeugt keine schwebende Bar über der nächsten Note.

Kurzhilfe nach 520 ms, bei benachbarten Zielen innerhalb 1 s nach 120 ms. Eine Zeile Name und Kürzel, zweite Zeile Wirkung, dritte nur bei gesperrtem Befehl mit konkretem Grund. Kein Tooltip bei Drag oder Schreiben. Zahleneingabe durch Tippen, Pfeile ±1, Umschalt ±10, Alt ±0,1 falls zulässig. Regler ziehen mit 2 dp pro Schritt, Alt zehnmal feiner. Doppelklick in die Zahl öffnet Texteingabe. Rücksetzpfeil entfernt die lokale Abweichung. Gemischte Werte als Gedankenstrich, erst explizite Änderung vereinheitlicht. Ein Drag führt zu genau einer Undo-Einheit.

Die Eigenschaften folgen der Auswahl, nie nur dem Hover. Reihenfolge „Musik“, „Wiedergabe“, „Aussehen“, „Position“. Die erste Gruppe ist offen. Eine Änderung zeigt darunter Gültigkeit „Partitur und Stimmen“ oder „Nur diese Ansicht“. Stiländerungen werden zuerst lokal angewendet. „Als Stil übernehmen“ zeigt betroffene Objektzahl und Wahl „Lokale Abweichungen behalten“ (Standard) oder „Aufheben“. Unzulässiger Wert bleibt im Feld mit zulässigem Intervall und Rückkehr zum letzten gültigen Wert. Kein lautloses Abschneiden.


# V · Visuelle Referenzen

## V01 | Schreiben

Das Dokument „Faden“ im Inhaltsfenster 1440 × 900. Der Zeiger ist aktiv, die Viertelnote als letzter Wert vorgemerkt. Der Punkt neben dem Dateinamen kennzeichnet eine ungesicherte Änderung. Die erste Seite beginnt 24 dp unter der Werkzeugleiste. Die Noten behalten ihre Druckfarbe, während die Oberfläche ausschließlich neutrale Grautöne nutzt.

Die drei statischen Entwurfsansichten sind im PDF und als PNG im Übergabepaket enthalten. Für die geometrische Abnahme gelten die Leisten, Bedienelemente und Zustände gemäß U. Die Partitur illustriert P06 im manuellen Umbruch. Endgültige Glyphenpositionen bestimmt L.

**Abnahmepunkte.** Vor dem ersten Klick auf den Notenbereich bleibt der Zeiger aktiv. Der Transport zeigt das Grundtempo am Dokumentanfang. Klick auf Play startet das Werk, Klick auf die Viertelnote bei leerer Auswahl aktiviert dagegen den Stift. Der Status links nutzt ausgeschriebene Namen, bis der Platz knapp wird. Dann entfallen zuerst „Zählzeit“ zugunsten von „Zz.“ und „Stimme“ zugunsten von „St.“. Der jeweils aktuelle Takt bleibt sichtbar.

| Ebene | Referenz und Prüfmethode |
|---|---|
| Fenster | Ansicht V01 bei 100 % öffnen. Die erste Notenlinie liegt in der dargestellten Probe bei y 360, der Papierbeginn bei y 124. Abnahme des Notensatzes getrennt nach L. |
| Auswahl | Nur aktive Optionen haben eine dunkle Fläche. Nach Auswahl einer anderen Stimme bleibt der Zeiger aktiv. |
| Bewegung | Während einer laufenden Animation in einen benachbarten Button wechseln. Keine Bewegung des Rasters und kein ausgelöster Vorgängerbefehl. |

## V02 | Dynamik direkt am Objekt

Doppelklick auf das p im ersten Takt. Der Editor sitzt in der Referenz bei x 271, y 239 mit 328 × 152 dp. Acht Stufen, die dritte ist aktiv. Der Regler steht bei 48. Ein Klick auf mp setzt 64, aktualisiert den Anfang der vorhandenen Gabel und lässt das f auf dem letzten Einsatz stehen. Escape vor einer Bestätigung lässt 48 stehen. Der ausgewählte Anker ist umrandet.

**Geometrie des Editors.** Innenrand 16, Überschrift links, Grundlinie 29 dp unter der Oberkante. Zentren der acht Auswahlfelder relativ zum Popover bei x 32 + 36 je Schritt und y 57. 36 × 32 je Stufe. Die aktive Fläche wechselt nach U04. Regler von x 91 bis 266 auf y 94. Anzeige rechtsbündig, Ausgangswert 48. Den Griff am linken Rand auf 0, am rechten auf 127, dazwischen linear auf nächste ganze Zahl. Bereichszeile bei y 128, erreichbar über Tab.

| Zustand | Aktion und sichtbares Ergebnis |
|---|---|
| Geöffnet | Fokus auf aktuellem p. Pfeil rechts markiert mp in der Vorschau. Die Partiturdatei bleibt unverändert. |
| Bestätigt | Eingabe oder direkter Klick auf mp setzt mp mit 64 und schließt. Dieselbe Auswahl bleibt für einen Folgebefehl erhalten. |
| Feinwert | Ziehen auf 61 behält den gedruckten Buchstaben. Der Regler zeigt 61, der Rücksetzpfeil wird verfügbar. Loslassen übernimmt die gesamte Änderung einmal. |
| Gültigkeit | „Instrument“ gilt für alle Zeilen der Violine I. Wechsel auf „Stimme 1“ zeigt nur betroffene Anker. Ein Konflikt mit einer bestehenden lokalen Angabe erfordert die Wahl des Vorrangs. |
| Tastatur | Tab wechselt von Stufen zu Regler, Gültigkeit und Mehr. Fokus verlässt das Popover nur über Übernehmen oder Abbrechen. Nach Schließen ist das ursprüngliche Zeichen fokussiert. |

## V03 | Taktwechsel mit Vorschau

Im dritten Takt öffnet die Suche das Formular bei x 510, y 162, Breite 420 und Höhe 536 dp. Die Vorschau der sieben Achtel zeigt die Gruppen 2+2+3. Das aktive Zahlenfeld erhält eine Kontur. Die Wahl „Zeiten erhalten“ bewahrt relative Anfangszeiten, der nächste Schritt zeigt die Grenzen aus D04 vor der endgültigen Übernahme. In diesem Entwurf ist die Partitur hinter dem Dialog noch unverändert.

## V04 | Visuelle Abnahme

Referenzgrößen zusätzlich 760 × 520, 1024 × 768 und 1920 × 1080. Jeweils hell, dunkel, 100 % und 200 % UI-Skalierung, Standard und reduzierte Bewegung. Kritische Bedienelemente dürfen sich nie überschneiden oder unzugänglich werden. Position und Größe ±1 dp, Baselines ±1 dp, Vollflächen ±1 je RGB-Kanal. Animation an Start, Phasengrenzen und Ende mit Toleranz eines Bildintervalls prüfen. Reiner Kanten-Antialiasingunterschied innerhalb eines Gerätepixels ist zulässig.

Fontdateien für den Vergleich nach SHA-256 prüfen. Inter 4.001 aus [Google Fonts](https://github.com/google/fonts/tree/main/ofl/inter) mit 29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031. Source Serif 4.004 aus [Google Fonts](https://github.com/google/fonts/tree/main/ofl/sourceserif4) mit 97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b. Bravura 1.482 aus [Steinberg](https://github.com/steinbergmedia/bravura) mit cdf0f893ee1fdb64b7f6713d71ee0dcfc349c0ac01429a8e451b01a9e79f5f3b. Der Anwendungsname ist eine Arbeitsbezeichnung. Eine Prüfung der Namensrechte ist nicht Bestandteil des Konzepts.


# B · Bedienung und Arrangieren

## B01 | Zustände und Fokus

Die Anwendung hat einen Bearbeitungsmodus (Auswählen, Schreiben, Höhe ersetzen, Rhythmus, Text, Objektgriffe), unabhängig davon einen Transportzustand (gestoppt, spielt, pausiert, zählt ein, nimmt auf) und höchstens eine aktive Vorschau. Ein modaler Dialog blockiert Dokumentbefehle. Escape bricht zuerst laufende Vorschau oder Drag ab, dann oberstes Menü, dann Textänderung, dann Sondermodus, dann Auswahl. Bei Aufnahme beendet Escape zuerst die Aufnahme und zeigt die übernehmbare Fassung. Wiedergabe pausiert über Leertaste oder Transport, auch während eine Palette offen ist. In Textfeldern ist die Leertaste Text.

| Ausgangslage | Handlung | Folgezustand und Wirkung |
|---|---|---|
| Keine Auswahl | Klick auf Kopf, Pause, Zeichen | Objekt gewählt, Einfügemarke am Beginn, Fokus Notenfläche. |
| Auswahl | N | Schreiben ab Auswahlbeginn, eingestellte Dauer, vorhandene Töne bleiben bis zur Eingabe sichtbar. |
| Schreiben | N oder Escape | Auswahl des zuletzt geschriebenen Ereignisses, sonst des ursprünglichen Ziels. |
| Auswählen | Doppelklick auf Kopf oder Pause | Schreiben mit dessen Dauer, Cursor am Beginn, noch keine Änderung. |
| Auswählen | Doppelklick auf Text, Zeichen, Linie | Texteingabe oder Objektgriffe, lokaler Editor mit aktueller Ausprägung. |
| Objektgriffe | Tab, Pfeil, Eingabe | Griff wechseln, Wert beziehungsweise Position ändern, gesamte Änderung übernehmen. |
| Auswahl | Umschalt-Klick auf anderes Ereignis | Bereich vom früheren Beginn bis zum späteren Ende einschließlich aller dazwischenliegenden Zeilen. |
| Auswahl | Primär-Klick | Objekt zur diskreten Auswahl hinzufügen oder herausnehmen. Bereich wird zu konkreter Liste. |
| Schreiben | Wechsel auf Stimme 2, 3 oder 4 | Cursorzeit bleibt, Hilfspausen in leerer Stimme erscheinen zunächst nur als Vorschau. |
| Jede Sicht | Wechsel der Sicht | Auswahl per ID projizieren, unsichtbare Treffer zählen, niemals unbemerkt auf ein anderes Instrument umdeuten. |

**Primär** ist Befehl auf dem Mac und Strg auf Windows und Linux. Sobald ein nativer Texteditor aktiv ist, gelten dessen lokale Kürzel. Danach haben modale Ebene, Griffe, Spezialeditor, Notenfläche und schließlich globale Befehle Vorrang. Wiederholte Tastensignale für Umschalter ignorieren. Pfeilbewegungen bis Loslassen in einer Änderung sammeln. Ein auslösender Befehl darf nie zusätzlich in ein soeben geöffnetes Feld geschrieben werden.

## B02 | Eingabe mit Tastatur, Maus und MIDI

| Taste auf der Notenfläche | Genaue Aktion |
|---|---|
| N, 1 bis 9 | N wechselt Schreiben. Dauern von 64stel über 32stel, 16tel, Achtel, Viertel, Halbe, Ganze, Brevis bis Longa. Im Auswahlmodus vorhandenen Wert nach D ändern, bei leerer Auswahl Schreiben vorbereiten. |
| C D E F G A H B | Im Schreiben nächsten Ton setzen. H ist H, B ist B im deutschen System. Internationales Profil mit B natural und B-flat als Variante. Außerhalb des Schreibens keine Noteneingabe durch einen einzelnen Buchstaben. |
| Umschalt + Tonname | Zum zuletzt eingegebenen Akkord am selben Beginn hinzufügen, nächsthöhere passende Lage über dem obersten Ton. Cursor bleibt. Bei fehlendem Akkord Erklärung. |
| 0, Punkt, +, −, = | Pause für aktuelle Dauer setzen. Punktierung zyklisch 0–3, vierfach im Menü. Nächsten Ton erhöhen, erniedrigen oder auflösen. Bei Auswahl außerhalb des Schreibens auf gewählte Köpfe anwenden. |
| Pfeil links / rechts | Voriger oder nächster Einsatz inklusive Pausen. Primär springt taktweise, Umschalt erweitert, Alt wechselt innerhalb der Unterelemente eines Akkords. |
| Pfeil auf / ab | Gewählten Ton chromatisch um einen Halbton versetzen, Alt diatonisch, Primär oktavweise. Beim leeren Eingabecursor bewegt sich die Vorschau diatonisch. |
| T, S, X, R | Haltebogen, Bindebogen, Halsrichtung wechseln, Auswahl direkt anschließend wiederholen. S und R nur außerhalb des Texteditors. |
| Kleiner / Größer | Öffnende oder schließende Dynamikgabel. Tastaturzeichen nach aktivem Layout lesen, auch wenn Umschalt erforderlich ist. |
| Alt + 1 bis 4, Primär + 2 bis 9 | Stimme wählen, N-tole über die markierte geschriebene Dauer beginnen. Komplexe Verhältnisse über „Teilung“. |
| Primär + L, K, T | Liedtext, Akkordsymbol, Systemzeilentext an der Auswahl. Tempo über /tempo. |
| / oder Primär + P mit Umschalt | Befehlssuche. Primär + F öffnet die Suche nach Position, Text und musikalischem Muster. |
| Leertaste, Umschalt + Leertaste | Start oder Pause ab Cursor oder Auswahl, Start des vollständigen Stücks ab Anfang. Ein aktiver Bereich spielt einmal bis zum Ausschlussende, Loop wiederholt ihn. |
| Entf oder Rückschritt | Kopf entfernen, letzten Kopf durch Pause ersetzen. Bei Zeichen nur das Zeichen. Bei Bereich alle im Filter aktiven Inhalte durch zeitgleiche Leere ersetzen. |
| Primär + Z, Primär + Umschalt + Z | Rückgängig und Wiederholen. Primär mit A, C, X, V, N, O, S und P wie üblich. Primär + Umschalt + S speichert unter neuem Namen. |

**MIDI-Schreibweise.** Standard folgt der Tonart. Bei Gleichstand Kreuz in Kreuztonarten sowie C-Dur, sonst Be. Im Eingabemenü erzwingt „Kreuze bevorzugen“ für MIDI 61 Cis4 und „Be bevorzugen“ Des4 im klingenden Klavier.

**Tonfindung.** Im leeren Violinschlüssel ist C4 Bezug, im Bass C3, im Alt C4, im Tenor C3. C4 ist MIDI 60. Sonst zuletzt dort eingegebene geschriebene Höhe, dann voriger Ton derselben Stimme. Den nächstliegenden Buchstaben nach diatonischen Schritten wählen. Tonart und bereits wirksame Alterationen einsetzen. Ein explizites Vorzeichen überschreibt diese nur für den nächsten Ton und wirkt dann gemäß N. Klangvorschau standardmäßig 180 ms, Überblendung nach W06. Vorzeichen oder Dauer allein erzeugen keinen Klang.

**Maus.** Anklicken im Schreiben bestätigt den gezeigten Schattenkopf. Zeilenposition auf halbe sp runden, Gleichstand zur oberen Linie. Im Takt zwischen rhythmischen Spalten stückweise linear interpolieren. Kandidaten sind vorhandene Einsätze und Vielfache der eingestellten wirksamen Dauer seit Gruppenbeginn, nur innerhalb des aktuellen Takts oder der N-tole. Zum nächstgelegenen x, Gleichstand früher. Bei weniger als 5 dp Abstand gewinnt ein vorhandener Einsatz. Auf einem existierenden Akkord fügt der Stift einen weiteren Kopf hinzu. Derselbe Kopf wird ausgewählt, ein zweiter Klick löscht ihn nie. Zum Ersetzen dient „Höhe ersetzen“. Ein Klick in die Pause beginnt exakt an deren Schattenposition.

**Schnelle Folgen.** Jeder Mausklick erhält beim Drücken die aktuell sichtbare Layoutrevision und Zielzeit, auch vor der nächsten Neuberechnung. Kein Entprellen unterschiedlicher Anschläge. Beim Schreiben sind zwei Klicks zwei Befehle. Eine automatisch verlängerte Zeile folgt erst nach Freigabe. Stiftvorschau zeigt die Zielzeit auch bei stehender Maus nach Layoutwechsel. Im Zeigermodus beginnt ein Drag ab 4 dp, Doppelklick gemäß Betriebssystem. Vertikal ziehen verändert diatonische Höhe, Alt fein chromatisch. Horizontal zeitlich verschieben nur mit Umschalt und Vorschau. Klick ins Leere hebt Auswahl auf, Drag im Leerraum erzeugt Bereich, Alt-Drag wählt alle berührten Zeichen.

**Alternativen.** „Höhe ersetzen“ durchläuft die vorhandenen Rhythmen und überspringt Pausen. Eine Akkordauswahl erwartet genau die vorhandene Zahl an Tönen oder die explizite Wahl „Akkord ersetzen“. Rhythmusmodus schreibt per Dauertaste den gewählten Platzhalterton, 0 schaltet den nächsten Einsatz zur Pause. „Ton zuerst“ puffert zuerst die gegriffenen Tonhöhen und bestätigt sie per Dauer. Beim MIDI-Schrittmodus beginnt die Gruppe mit Note-on, alle Anschläge bis 45 ms danach gehören dazu. Spätere beginnen die nächste Gruppe. Note-on mit Stärke null zählt als Loslassen. Haltepedal verändert diese Gruppierung nicht. Fokusverlust verwirft ungeöffnete Vorschauen, sendet Note-off, schließt vollständige Gruppen ab. Echtzeitaufnahme speichert Originalzeiten im Take, bietet Einzähler von 0 bis 4 Takten und manuelles Weiterschalten per Pedal. Die Vorschau quantisiert nach X. Erst „Übernehmen“ ersetzt die markierte Region.

## B03 | Vom Zeichen zur musikalischen Absicht

**Befehlssuche.** 480 breit, oberhalb der Auswahl oder bei fehlendem Platz zentriert 112 dp unter dem Kopf, maximal sieben Zeilen à 36. Einheitlicher Befehlsindex mit stabiler ID, deutschem und englischem Namen, Aliasen, Kategorie, zulässigen Zieltypen, Parametern, Vorschau, Erklärung und optionalem Kürzel. Suchbegriffe kleinsetzen, Umlaute in ae/oe/ue und ß in ss umwandeln, Leerraum vereinheitlichen. Sortierung nach exaktem Treffer, Präfix, Wortanfang, Teilstring und dann Editierdistanz 1 ab vier Buchstaben. Innerhalb derselben Stufe erst ausführbar, dann deutscher Name, dann ID. Keine Verlaufssortierung. Erster ausführbarer Treffer aktiv. Pfeile ändern Vorschau, Eingabe bestätigt, Escape entfernt sie. Freitext wird nie als Skript ausgeführt.

| Eingabe nach / | Auswertung und Wirkung |
|---|---|
| p, mf, ff, sfz | Semantische Dynamik am linken Anker. Bestehende gleiche Klasse dort ersetzen. Bei mehreren Instrumenten je eines, Klavier standardmäßig gemeinsam. |
| p < f | Startdynamik, öffnende Gabel und Zieldynamik als eine Änderung. Ziel letzter ausgewählter Einsatz, bei nur einem Einsatz dessen Ende. |
| rit 90 | Globale Verzögerung vom Bereichsbeginn bis zum exklusiven Ende, Ziel 90 Viertel/min. Ohne Zahl 75 % des Ausgangstempos. Einzelanker bis Taktende. |
| accel 140, a tempo | Beschleunigung auf Ziel oder Rückkehr zum gespeicherten vorherigen Grundtempo. Textsprache ändert keine Wiedergabewerte. |
| fermate 150% | Normale Fermate mit Faktor 1,5 an gewähltem Akkord oder Pause. Diskrete Liste einzeln, durchgehender Bereich nur letzter Einsatz je System. |
| 7/8 2+2+3 | Öffnet Taktvorschau mit Zählgruppen 2, 2 und 3. Zweite Bestätigung nach Sichtung der Umverteilung erforderlich, sofern Noten betroffen. |
| coda, segno, fine | Setzt Marke am Taktbeginn, Fine am Taktende. Bereits besetzte Marke fokussieren. Zweite Marke erhält neue ID und fortlaufenden Anzeigenamen. |
| ds al coda | Öffnet Formeditor am Taktende. Vorgeschlagen werden letztes früheres Segno, dazwischenliegendes To Coda und folgende Coda. Bei Mehrdeutigkeit Auswahl verlangen. |
| takt 17, +8 takte | Ort ansteuern beziehungsweise acht Takte nach dem letzten ausgewählten Takt einfügen. Fehlende Takte bei Ortssuche niemals automatisch erzeugen. |

**Direkte Dynamik.** Doppelklick auf die Dynamik öffnet 328 × 152 dp mit einer Reihe ppp, pp, p, mp, mf, f, ff, fff. Darunter Anschlag und Gültigkeit. Weitere Zeichen über „Mehr“. Auf dem Zeichen horizontal ziehen ab 6 dp, je 18 dp eine Stufe, Alt je 4 dp eine Anschlageinheit ohne Umbenennung. Vertikal mit Umschalt verschiebt nur den Satz. Bei einer Gabel bestimmt der horizontale Endgriff den musikalischen Endanker, der senkrechte die Öffnung im Druck, das runde Lautstärkegriffstück die Zielstärke. Ein verknüpftes Zielzeichen wird im selben Schritt geändert. Bei offener Gabel erzeugt das Ziehen auf eine beschriftete Stufe ein Zielzeichen am Endanker. Die bestehende Bereichsauswahl bleibt erhalten. Option „Nur Grafik“ entfernt Wiedergabewirkung dieser Gabel.

**Tempo.** Doppelklick auf rit. öffnet 320 × 244 dp mit Anfang, Ziel, Zielposition, Verlauf und Option „Ziel drucken“. Abweichende Anfangswerte als explizites Starttempo anlegen. Ein Verlauf zeigt auf x die Notenzeit, auf y Viertel/min. Alt-Ziehen des Endpunkts löst die relative Zielbindung und speichert absolutes Tempo. Einblendbare Vorschau „4 Schläge · 2,301 s“ bei 120 auf 90. Überlappungen auf derselben Spur zeigen Ersetzen, Abschneiden oder Abbrechen. Keine neue Kurve ohne Wahl.

**Fermate und Form.** Fermateneditor zeigt Form, Verlängerungsfaktor, feste Zusatzzeit sowie hörbare Dauer nach W. Formeditor zeichnet unter der Partitur eine fortlaufende Besuchsliste mit Takt und Durchgang. Fehler fokussieren beide fehlerhaften Anker. Bei fehlendem Ziel bleibt der Entwurf gespeichert und gekennzeichnet. Die betroffene Sprunganweisung lässt sich explizit deaktivieren. Schleifenprüfung folgt W. Ausgabe einer falschen Endlosschleife ist ausgeschlossen.

## B04 | Arrangieren ohne Vorarbeit

„Neu“ öffnet eine einzige Ansicht mit Suche, zuletzt genutzten fünf Besetzungen, Leerblatt, Klavier, Streichquartett, SATB, Leadsheet, Band, Orchester und allen Referenzvorlagen. Rechts besetzte Zeilen in Partiturreihenfolge. Darunter Tonart, Takt, Auftakt, Tempo und Taktzahl. Titel und Urheber optional. Eingabe bestätigt aktuelle gültige Auswahl. Standardwerte aus A. Neue Vorlagen speichern Instrumente, Stile, Mixer und Seitensichten. Noteninhalt nur über „Mit Musik speichern“.

Ein Instrument hinzufügen bedeutet Instrumentprofil, Zeilen, leere Stimmen, Wiedergabekanal und verknüpften Auszug in einem Schritt. Ordnen über Ziehgriff oder Alt + Pfeil im Panel. Klammern nach jeder Verschiebung neu prüfen. Beim Löschen einer bespielten Zeile zuerst Anzahl betroffener Takte und Auszüge zeigen, Wahl „In andere Zeile übertragen“, „Entfernen“, „Abbrechen“. Bei stumm und verborgen bleiben Musik und Ausgabeoptionen unabhängig. Temporäres Solo im Panel ist am Play-Knopf erkennbar.

Die Timeline bildet links die Zeilen in 24 dp Höhe ab, oben eine 28-dp-Spur für Teile, Tempo und Sprünge. Taktbreite 24, einstellbar 8–96. Höhe der grauen Zellfüllung entspricht dem Anteil belegter Zeit als Vereinigung der Stimmen. Leere Takte als Kontur. Klick springt, Ziehen markiert, Doppelklick öffnet Takteigenschaften. Ein Abschnittsgriff über dem Taktbereich verschiebt alle Instrumente samt globalen Ereignissen, Alt kopiert. Drag zeigt Herkunft, Ziel, Taktzahl, neu entstehende Wechsel und ungültige Spanner. Verschieben innerhalb der eigenen Auswahl ist wirkungslos. Beim Loslassen Vorschau bestätigen. Ziel ist immer eine Taktgrenze.

**Menüstruktur.** Datei enthält Neu bis Druck, Export und Wiederherstellung. Bearbeiten enthält Verlauf, Auswahlfilter, Zwischenablage und Suchen. Hinzufügen enthält Instrumente, Takte, Notation, Text, Form und Rahmen. Arrangieren enthält Tonhöhe, Rhythmus, Stimmen, Verteilen, Zusammenführen und Werkzeuge. Layout enthält Seite, Stil, Umbrüche, Auszüge, Rücksetzen. Klang enthält Transport, Aufnahme, Bibliotheken, Mixer und Diagnose. Ansicht enthält Sichten, Panels, Arbeitsbereiche und Zoom. Erweiterungen enthält verifizierte lokale Erweiterungen und Verwaltung. Hilfe enthält Kommandoliste, Kurzlektionen, Barrierefreiheit, Prüfbericht und Versionsangaben. Einstellungen gemäß Systemkonvention. Jede Funktion der Matrix braucht mindestens einen sichtbaren Pfad und einen Suchbegriff, auch ohne Tastenkürzel.

## B05 | Zugänglichkeit und Personalisierung

F6 und Umschalt + F6 wechseln zwischen Kopf, Werkzeugen, linkem Panel, Notenfläche, zweiter Sicht, rechtem Panel, unterem Panel und Status, fehlende Ziele überspringen. Tab betritt eine Gruppe, Pfeile navigieren, Eingabe löst aus. Escape bringt Fokus zum Aufrufer. Sichtbarer Doppelring 2 dp mit 2 dp Abstand. Rolle, Name, Wert, Auswahl, deaktivierter Grund und Kürzel über native Accessibility-APIs. Virtuell nur sichtbare Systeme und Nachbarn erzeugen, Zugriff auf beliebige Takte auf Anfrage.

Ansageformat „Violine I, Takt 3, Zählzeit 2, Stimme 1, E5, Viertel, staccato, piano“. Bei Folgeobjekten nur Änderungen sprechen. Wiederholtes Navigieren auf eine Meldung je 80 ms bündeln. Finale Position nie verschlucken. Volltexteingabe, Akkordnavigation, Notenlesezeile, sechspunktige Braille-Eingabe und BRF gemäß Matrix. Vor Freigabe mit VoiceOver, NVDA und Orca vom leeren Dokument bis zum Export ohne Maus testen. Normaltext mindestens 4,5 zu 1, Bedienelemente mindestens 3 zu 1, keine rein farbigen Fehler.

Arbeitsbereiche „Schreiben“ (Standard), „Arrangieren“ (Besetzung und Timeline), „Satz“ (Seiten und Eigenschaften), „Hören“ (Mixer) speichern Geräteprofil, Panelzustand und Werkzeuganordnung lokal. Kein Arbeitsbereich verändert den Score. Benutzerdefinierte Kürzel als versionierte Liste mit Kontext und Befehl, Konfliktprüfung schon bei Aufnahme. Doppelte aktive Belegung nur in disjunkten Kontexten. Zurücksetzen pro Bereich, vorherige Fassung als Profil erhalten.


# D · Dokumentmodell, Takt und Zeit

## D01 | Eine einzige musikalische Wahrheit

Ein Dokument enthält eine geordnete Liste von Sätzen. Jeder Satz beginnt bei Zeit null. Takte sind globale Synchronisationsbereiche, Systemzeilen sind die einzelnen Notenzeilen eines Instruments. „Akkolade“ bezeichnet alle gleichzeitig gedruckten Zeilen eines horizontalen Abschnitts. Ein Instrument kann mehrere Zeilen führen. „Stimme“ bedeutet rhythmische Ebene 1–4, „Auszug“ eine verknüpfte Darstellung eines oder mehrerer Instrumente. Im Druck genutzte Seitennummern, Taktbeschriftungen und Akkoladen sind niemals Identitäten.

| Typ | Pflichtinhalt und Kardinalität |
|---|---|
| Dokument | ID, Schema 1.0, Titel, Untertitel, Autor, Rechte, Sprache, mindestens ein Satz, Stil, Masteransicht, Auszüge, Mixer, Ressourcenverzeichnis. |
| Satz | ID, Name, Reihenfolge, mindestens ein Takt und Instrument, globale Zeitspuren und Formverbindungen. Abschnittswechsel können Nummern, Langnamen und Pausen neu starten. |
| Instrument | ID, Profil-ID, Lang- und Kurzname, 1 bis n geordnete Zeilenreferenzen, Transposition, Spielbereich, Wechselspur, Klangkanal und Solist-Flag. |
| Zeile | ID, Eigentümer, Zeilentyp, Notenschlüssel- und Tonartspur, Zeilenzahl, lokale Taktspur, optional Verweis auf gemeinsame musikalische Quelle. |
| Takt | ID, wirksame Länge, nominelle Signatur, Gruppierung, links/rechts Strichtyp, Nummernregel, optional ungemessen, Auftakt, Abschnitt, verborgene Dauer. |
| Ereignis | ID, logische Quellzeile, Takt-ID, Offset, Stimme, Akkord oder Pause, Basiswert, Punktzahl, geordnete Teilungs-IDs, gebundene Zeichen, Ausführungswerte. |
| Kopf | ID, Akkord-ID, klingende Höhe rational in Halbtönen ab MIDI 0, Feinstimmung in Milli-Cent, Schreibstufe, Oktave, Alteration, optionale Saite und Bund oder Schlag-ID. |
| Teilung | ID, Eltern-ID optional, Zeile, Stimme, Anfang, Ende, Anzahl tatsächlich und normal, Basiseinheit, Klammer und Zahlformat. Keine überkreuzten Intervalle. |
| Zeichen | ID, fachlicher Typ aus N oder W, typgerechter Anker, Geltung, Parameter, Druck sichtbar, Wiedergabe automatisch, Stilreferenz und lokale Abweichungen. |
| Linie | Zeichen mit Start, Ende, Endtyp, Verlauf, Endsymbolen, optionalen Zwischenpunkten. Jeder grafische Teil verweist auf dasselbe Objekt. |
| Sicht | ID, Quellen samt Reihenfolge und Masken, Anzeige der Tonhöhen, Papier, Stilbasis, lokale Umbrüche, Positionsabweichungen, ausgeschlossene Objekt-IDs. |
| Ressource | Inhaltsprüfsumme, Typ, Herkunft, Byteanzahl, Einbettungsrecht, optionaler Ersatz und Vorschau. Externe Pfade niemals stillschweigend laden. |

Alle Identitäten sind unveränderliche UUIDv4. Strukturelle Reihenfolge durch Listenplatz, musikalische Reihenfolge durch Satz, Taktordinal, rationalen Offset, Zeile, Stimme, Vorschlagsindex und Kopfhöhe. Bei Gleichheit gespeicherte Erstellungsreihenfolge statt Zufall oder Speicheradresse. Zeitanker immer Takt-ID plus Offset und Grenzbindung links oder rechts. Taktende rechts wird bei vorhandenem Folgetakt als dessen Null gespeichert. Der letzte rechte Rand ist ein eigenes Satzende. Zu einem gelöschten Zeitabschnitt gehörige Anker folgen D05.

## D02 | Exakte Zeit und Pausen

Zeit ist ein vollständig gekürzter Bruch ganzer Noten mit positivem Nenner. Null ist 0/1. Zähler und Nenner als vorzeichenbehaftete 64-Bit-Werte, Zwischenschritte in erweiterter Ganzzahlarithmetik, Überlauf nach Kürzung bricht die Änderung mit sichtbarem Hinweis ab. Keine Gleitkommazahlen und keine festen MIDI-Ticks in der Partitur. Innerhalb eines Akkords teilen Köpfe Einsatz und notierte Dauer. Unabhängige Dauern benötigen getrennte Stimmen. Halteketten bestehen aus mehreren Ereignissen und Kopfverbindungen. Vorschläge haben einen Wert für die Zeichnung, aber keine eigene metrische Dauer.

Der Basiswert reicht von Maxima (8 Ganze) bis 1/1024 in Zweierpotenzen. Bei d Punkten ist der Faktor 2 minus 1 geteilt durch 2 hoch d, d von 0 bis 4. Je Teilung den Faktor normal geteilt durch tatsächlich multiplizieren. Eine punktierte Achtel in 3 zu 2 belegt 1/8. Drei Achtel in 3 zu 2 belegen zusammen 1/4. Eine 5 zu 4 innerhalb von 3 zu 2 skaliert auf 8/15. Tatsächlich 2–255, normal 1–255, maximal 16 Ebenen. Standard für 2 ist 3, für 3 ist 2, für 4 ist 3, ab 5 die nächstkleinere Zweierpotenz, bei Zweierpotenz selbst drei Viertel dieser Zahl. Verhältnis und Basiseinheit vor Bestätigung anzeigen. Unvollständige Teilung mit gleich skalierten Pausen auffüllen.

Die belegten Zeitintervalle einer Stimme sind disjunkt und links geschlossen, rechts offen. Leere Bereiche werden als Lücken gehalten. Die Projektion füllt die erste Stimme lückenlos mit synthetischen Pausen. In Stimmen 2–4 bei Aktivität im Takt ebenfalls, sonst unsichtbar und unbelegt. Manuell geformte, unsichtbar geschaltete oder mit Zeichen belegte Pausen sind echte Ereignisse. Eine angeklickte synthetische Pause ist über Takt, Stimme, Beginn und Dauer adressierbar. Materialisierung erst beim Ändern. Leerer Takt zeigt eine zentrierte Ganztaktpause unabhängig von der Länge, Brevis bei doppelter Ganzer im entsprechenden Stil.

**Zerlegung.** Erst Takt- und Teilungsgrenzen, danach starke Gruppen. Bei synkopierten Pausen nicht über eine Gruppenmitte hinweg verschleiern. Ganze leere Gruppe als ein Wert, falls einfach oder einmal punktiert darstellbar. Sonst jeweils größten am aktuellen Unterraster zulässigen Wert wählen, Gleichstand weniger Punkte. Rest rekursiv bis null. Exotische Restbrüche als exakte explizite Hilfsteilung in der Vorschau anzeigen und bestätigen lassen. Bei Noten manuell eingetragene darstellbare Werte über Gruppengrenzen erhalten. „Rhythmen neu gruppieren“ erzeugt die gleiche Zerlegung wie für Pausen mit Haltebögen.

## D03 | Takteditor

Öffnung per Doppelklick auf Taktart, Rechtsklick auf Takt oder Suche. Breite 420, Höhe bis 540, Inhalt bei Bedarf scrollbar. Reihenfolge „Gilt ab“, „Gültigkeit“, „Dauer“, „Anzeige“, „Gruppierung“, „Verteilung“. Live-Vorschau oben mit Akzenten, Balken und Zahl der geänderten Takte. Erst „Übernehmen“ schreibt. Escape verwirft sämtliche Felder und die Vorschau. Eingabe akzeptiert Bruch 5/4, additive Schreibweise 3+2+3/8, zusammengesetzt 2/4 + 3/8 sowie abwechselnd 3/4 | 2/4. Im Taktartfeld steht der senkrechte Strich für zyklischen Wechsel. Unzulässig sind Null, negative Zahlen, leere Gruppen, unvollständige Brüche und nicht darstellbare Nenner. Fehler direkt am betreffenden Token mit unveränderter Musik.

Zähler je Summand 1–1024, Nenner 1–1024 einschließlich nichtbinärer Werte. Bei unüblichen Nennern auf die nächste kleinere oder gleiche Zweierpotenz als Schriftbasis beziehen und intern deren Verhältnis zum Nenner als metrischen Faktor speichern. 5/6 hat fünf angepasste Viertel mit Faktor 4/6, zusammen 5/6. Modus frei erlaubt jeden positiven darstellbaren Zeitbruch mit unabhängigem Anzeigetext. Ohne Metrum legt „Grenze setzen“ das Taktende fest. Ein offener Takt wächst mit dem letzten Ereignis, Mindestlänge 1/4, ohne sichtbare Füllpausen. Ein Auftakt von 1/8 bei 4/4 zählt als Takt 0, behält die Signatur und kürzt den Schlusstakt nur auf ausdrücklichen Wunsch.

Anzeige normal, C, durchgestrichenes C, eigene obere/untere Zeichenfolge, additiv, alternierend, unsichtbar oder groß über einer Instrumentengruppe. Sichtbare Zahlen werden nie mathematisch gekürzt. 6/8 und 3/4 bleiben verschieden. Anzeige ohne musikalische Änderung ist eigener Schalter. Balkengruppen werden als positive Liste in derselben Untereinheit gespeichert und müssen exakt aufsummieren. Standard bei Viertel und größeren Einheiten einzeln. Bei Achtel und kleiner 3 allein, ab 6 durch 3 teilbar in Dreiern, sonst Zweier mit abschließendem Dreier bei ungeradem Zähler, 1 bleibt allein. Eigene Gruppen haben Vorrang. Pro Nebenbalkenebene weitere Grenzen. Metronom folgt Hauptgruppen, innere Schläge optional.

**Gültigkeit.** Gesamtsatz ab Takt bis zum nächsten expliziten Wechsel als Standard, alternativ Auswahl, bis Ende oder lokal je Zeile. Bei Auswahl vorherigen Zustand am Ende ausdrücklich wiederherstellen. Lokale Anzeige mit einer genau passenden Taktlänge benötigt keinen Zeitwechsel. Modus „Strecken“ bildet lokale Werte proportional auf die globale Dauer ab. Drei lokale Viertel gegenüber vier globalen Vierteln dauern je 1/3 Ganze. Modus „Unabhängig“ führt echte lokale Taktstriche auf der gemeinsamen rationalen Zeitachse. Vier 3/4-Takte und drei 4/4-Takte treffen sich bei drei Ganzen. Lokale Takte können globale Grenzen überqueren. Die Daten teilen bei Bedarf verdeckt und zeigen dort keine künstlichen Bindungen. Nur globale Grenzen sind Sprung- und Abschnittsgrenzen.

## D04 | Umverteilung und Eingriffe

**Zeiten erhalten** ist Standard beim Wechsel der Länge. Alle Ereignisse und Tempoanker relativ zum linken Rand in absolute Brüche umrechnen. Neue Taktfolge bis zum alten Endzeitpunkt erzeugen. Das letzte Teilstück wird exakter verkürzter Takt mit Kennzeichen „Ausgleich“, niemals aufgefüllt ohne Wahl. Überhängende Noten an neuen Grenzen teilen und je Kopf verbinden. Alte Teilungsgruppen bei Durchschneidung als fortgeführte verknüpfte Fragmente mit gleichem Faktor und gemeinsamem Druckverhältnis führen. Ereignis-ID verbleibt beim ersten Fragment. Texte und Anschlagszeichen am ersten, Endfermate und Loslassbefehl am letzten. Nicht teilbare Beziehungen wie Zweinotentremolo vorab melden und Eingriff bis zur Auflösung sperren.

Vorhandene Takt-IDs bei identischem Beginn weiterverwenden. Ereignisanker folgen der ID. Zeitmarken folgen der absoluten Zeit. Wiederholungen, gesperrte Umbrüche, Abschnittswechsel und Formmarken, die so innerhalb eines Takts lägen, erzwingen dort eine zusätzliche verkürzte Grenze. Alle Konflikte in der Vorschau. Alternativ „Taktzahl halten“ belässt Inhalte pro Takt und ergänzt Lücken. Zu lange Takte sperren diese Wahl, solange ein klingendes Ereignis oder geschütztes Zeichen die neue Grenze überragt. „Nur Aussehen“ bewahrt Länge, Zeitspuren und Anschläge. Ein Wechsel über 2 ganze 4/4-Takte zu 3/4 ergibt 3/4, 3/4, 2/4 tatsächliche Längen. Die letzte Signatur bleibt nominell 3/4.

**Schreiben.** Der neue Wert ersetzt exakt sein halboffenes Intervall in einer Stimme. Bestehende Randstücke bleiben mit ihrer Tonhöhe bestehen, unterbrochene Bindungen entfallen. Bei Überschreiben weiterer klingender Einsätze außer dem Ziel vor Bestätigung schraffierte Vorschau und Anzahl. Über die Taktgrenze hinausragender Wert wird gebunden. Bei neuem Platzbedarf am Satzende Takt nach aktueller Regel ergänzen. Ein Abschlussstrich wandert mit, ein expliziter Formschluss braucht Bestätigung. Beim Kürzen einer Auswahl den freigewordenen Rest mit Pausen darstellen. Beim bloßen Wechsel der Tonhöhe sofort die gesamte Haltekette ändern, ausgenommen ausdrückliches „Hier trennen“. Teilung nicht durch stilles Ersetzen auflösen.

**Einfügemodus mit Verschieben.** Je nach Wahl aktuelle Stimme, Instrument oder gesamtes Ensemble. Daten ab Cursor um neuen Wert verschieben, neue Takte nur bei Bedarf. Globale Form verschiebt sich nur bei Wahl Ensemble. Strukturkonflikt im Voraus zeigen. Für normale Transposition über die Bereichsgrenze reichende Bindungen wahlweise gesamte Kette erweitern oder an der Grenze trennen. Keine implizite Entscheidung.

## D05 | Kopie, Taktoperationen und Verlauf

Zwischenablage intern mit Version, Dauer, relativen Offsets, Ursprungszeilen in Partiturreihenfolge, Stimmmaske, klingenden Tonhöhen, Anfangszustand und vollständigen Beziehungen. Zusätzlich MusicXML und Unicode-Text, wenn sinnvoll. Bereich beinhaltet Pausen, diskrete Liste nur markierte Objekte und deren gegenseitige Beziehungen. Standard fügt ab Zielzeit ein und erhält Klang. „Geschrieben übernehmen“ bewahrt Notennamen relativ zur Zieltransposition. „Doppelt“ und „Halb“ skalieren alle relativen Positionen und Dauerwerte inklusive Linien, ohne Tempoänderung. Bei mehr Quell- als Zielzeilen Zuordnung verlangen. Schlagwerk ohne passende Schlag-ID erfordert Mapping. Einzelne globale Angaben nur bei kompletten Takten aller Zeilen und gesetztem Filter „Systemangaben“. Kein unbeabsichtigtes Duplizieren einer globalen Kurve.

Kopieren erzeugt neue IDs, Verschieben erhält sie. Zeitabschnitt löschen verkürzt die gemeinsame Achse, rechts folgende Punkte wandern mit. Vollständig entfernte Beziehungen entfallen. Reine Zeitspannen, die den Schnitt überqueren, verkürzen sich bis zur Grenze. Bei Kopfbindungen gilt N01. Entfernte Sprungziele bleiben als expliziter ungelöster Verweis im Formprüfer. Der Zustand rechts der Naht für Tonart, Schlüssel, Instrument, Takt und Tempo bleibt durch einen synthetisierten Wechsel erhalten, falls er sich sonst ändern würde. Takt einfügen verlängert übergreifende Zeitspannen, ein Haltebogen darf keine neu eingefügte Pause überbrücken. Letzten verbliebenen Takt beim Löschen durch einen leeren Takt gleicher Signatur ersetzen.

**Transaktion.** Ausgangsrevision erfassen, Ziel-IDs prüfen, normalisierte Änderung samt Gegenänderung erstellen, Musikvalidierung durchführen, Ressourcen reservieren, atomar als nächste Revision veröffentlichen. Fehler lässt Revision, Auswahl und Wiedergabe unberührt. Verzögerte Ergebnisse nur bei passender Revision oder nach nachgewiesener Unverändertheit aller Eingaben übernehmen. Rückgängig restauriert Musik, Auswahl und Cursor, nie das Wiedergabegerät. Wiederholen verwirft keine vorherigen IDs. Neue Änderung nach Rückgängig trennt den Wiederholungszweig. Eine Noteneingabe je Schritt, eine Ziehbewegung je Schritt, Text bis Fokuswechsel oder 750 ms Pause gemeinsam, automatische Ersetzung von Anführungszeichen separat rückgängig machbar, komplexe Umverteilung samt Folgebindungen als ein Schritt. Mindestens 1000 Schritte pro Sitzung, ab 64 MiB ältere Blöcke ins lokale Journal auslagern. Ungespeichert-Markierung folgt Inhaltsgleichheit zur letzten erfolgreichen Sicherung.


# N · Notation und Instrumente

Dieser Anhang legt fest, was ein musikalisches Objekt bedeutet, woran es hängt und wie es sich bei Änderungen verhält. Eingabemodi, Auswahl und Raster folgen dem Hauptteil. Für Tempo, Dynamik, Fermaten, Sprünge, Wiederholungen und die klangliche Ausführung gilt W. Ein sp ist der Abstand zweier benachbarter Notenlinien. Ein Zeitintervall schließt den Anfang ein und das Ende aus. Die folgenden Werte sind Produktentscheidungen. Die verlinkten Handbuchseiten belegen den jeweiligen Vergleichsumfang.

## N01 | Verhalten jedes Zeichens

**Einmal setzen, direkt weiterarbeiten.** Ein ausgewähltes Zeichen zeigt nur seine bearbeitbaren Anker. Im ersten Schritt stehen die drei musikalisch wichtigsten Eigenschaften zur Verfügung. Beim Triller sind es Intervall, Anfangston und Nachschlag. Beim Gitarrenbend sind es Richtung, Ziel und Verlauf. Alle anderen Eigenschaften bleiben im vollständigen Editor erreichbar. Fokus oder Zeiger auf einem nicht verfügbaren Zeichen erklärt den fehlenden Anker, etwa „Für ein Glissando zwei verschiedene Tonhöhen wählen“. Fehlversuche erzeugen weder ein leeres Objekt noch einen Eintrag im Verlauf.

| Bindung | Beispiele | Regel beim Bearbeiten |
|---|---|---|
| Einzelner Kopf | Fingersatz, Vorzeichen, Saite, Einzelklammer | Folgt ausschließlich dessen ID. Beim Ersetzen der Höhe bleibt die ID erhalten. |
| Akkord oder Pause | Artikulation, Tremolo, Liedsilbe, Vorschlagsgruppe | Folgt der Ereignis-ID. Entfernen eines Kopfs lässt das Objekt bestehen, solange der Ankertyp gültig bleibt. |
| Zwei Köpfe | Haltebogen, Glissando, Hammer-on | Beide Enden speichern Kopf-IDs. Ein ungültiges Ende löscht die Verbindung zusammen mit dem auslösenden Edit. |
| Zwei Ereignisse | Phrasierungsbogen, Zweiklangtremolo | Endpunkt bezeichnet das letzte eingeschlossene Ereignis. Ein Intervall für die Ausführung reicht bis zu dessen Ende, sofern W nichts Spezifischeres festlegt. |
| Musikalische Position | Akkordsymbol, Harfenpedal, Instrumentenwechsel | Folgt dem musikalischen Zeitpunkt im gewählten Geltungsbereich. Das Löschen einer Note lässt die Position bestehen. |
| Zeitspanne | Pedal, Oktavierung, Techniklinie | Start und Ende sind unabhängig von einzelnen Noten positionierbar. Ein Bereich von N ausgewählten Noten endet unmittelbar nach der letzten ausgewählten Dauer. |

**Verlustschutz.** Die Vorschau nennt wegfallende Verbindungen und zeigt deren Enden. Ein Fehler im Zieltyp verhindert das Setzen. Beim Löschen des Ankers wird ein ausschließlich daran gebundenes Zeichen mit entfernt. Nach Rückgängig haben auch gelöschte Verbindungen wieder dieselben IDs. Kopien erhalten neue IDs. Beziehungen werden nur zwischen gemeinsam kopierten Ankern rekonstruiert. Offene Bindungen entstehen allein über den expliziten Befehl für Teilbögen.

**Gemeinsame Eigenschaften.** Jedes Stilfeld kennt „Vom Stil“, „Eigener Wert“ und „Zurücksetzen“. Position automatisch, oben oder unten. Manueller Versatz ab dem automatisch ermittelten Ort in Schritten von 0,05 sp. Größe regulär 100 %, klein 70 %, einzeln 10–400 %. Sichtbarkeit in Partitur und Auszug getrennt, „Wiedergeben“ davon unabhängig. Gemeinsames Bearbeiten zeigt für uneinheitliche Werte „—“ und meldet „Verschieden“. Ein Eingriff setzt ausschließlich das berührte Feld. Die Kollisionsregeln des Hauptteils gelten nach der Ankerauflösung.

## N02 | Besetzung, Wechsel und Arrangieren

Für die Vorlage Streichquartett gilt ausdrücklich Violine I, Violine II, Viola, Violoncello in dieser Reihenfolge.

**Katalog.** Der Mindestbestand wird gegen die [Instrumentendatei von MuseScore Studio 4.7.8](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/share/instruments/instruments.xml) geprüft. Die Referenz enthält 646 unterschiedliche Instrument-IDs einschließlich Varianten und Aliasen. Der Prüfstand ist durch SHA-256 24a64a2d44e541403283ca6a53aac03d0d6a26ac5359e626a7ce7b94766a4940 festgelegt. Für jede ID muss eine Zeile im späteren Prüfnachweis das eigene Instrument, die Variante und den geprüften Unterschied benennen. Eine Familie als Sammelersatz genügt nicht. Vererbte Angaben sind vor dem Vergleich aufzulösen. Identische Varianten können denselben Datensatz verwenden, sofern alle Suchbegriffe und Bezeichnungen auflösbar sind.

Pflichtfelder sind stabile Kennung, Familie, Lang- und Kurzname, Suchnamen Deutsch und Englisch, MusicXML-Zuordnung, Zeilenzahl, Zeilentyp, Schlüssel je Darstellung, Transposition, einfacher und erweiterter klingender Tonumfang, Gruppierung, Klangprofil und gegebenenfalls Saiten- oder Schlagzeugbelegung. Suchreihenfolge nach exaktem Namen, Wortanfang, enthaltenem Teilwort, anschließend lokalem Namen und Kennung. „Bb Clarinet“, „B-Klarinette“ und „Klarinette in B“ führen zur gleichen Variante. Eigene Varianten werden mit dem Projekt gespeichert und können danach in die persönliche Sammlung übernommen werden.

| Referenzfall | Notenzeilen und Schlüssel | Diatonische Schritte / Halbtöne vom üblichen Schriftbild zum Klang | Einfacher / erweiterter Bereich als MIDI-Nummern |
|---|---|---|---|
| Klavier | G auf Linie 2, F auf Linie 4, geschweifte Klammer | 0 / 0 | 21–108 / 21–108 |
| Violine | G auf Linie 2 | 0 / 0 | 55–88 / 55–103 |
| Piccolo | G auf Linie 2 | +7 / +12 | 74–105 / 74–108 |
| Klarinette in B | G auf Linie 2 | −1 / −2 | 50–89 / 50–94 |
| Altsaxofon in Es | G auf Linie 2 | −5 / −9 | 49–80 / 49–92 |
| Klassische Gitarre | G mit 8 unten | −7 / −12 einschließlich Schlüsseloktave | 40–83 / 40–83 |
| Tenor | G mit 8 unten | −7 / −12 einschließlich Schlüsseloktave | 48–69 / 48–72 |

Die Tabelle benutzt internationale Oktavnummern mit C4 bei MIDI 60. Bei erweiterten Lagen erscheint auf Anforderung ein einfacher Warnring, außerhalb des erweiterten Bereichs ein doppelter Ring samt Text. Beide sind reine Bildschirmhilfen. Größenwechsel, Umstimmen und Umsetzen aktualisieren sie. Echte Unspielbarkeit einer TAB-Belegung behandelt N08.

**Besetzungseditor.** Hinzufügen, Duplizieren ohne Musik, Entfernen mit Inhaltsvorschau, Umordnen, Gruppieren, Stimmenbezeichnungen, durchlaufende Taktstriche und deren Unterbrechungen, geschweifte, eckige oder einfache Klammer mit verschachtelbaren Ebenen. Standardreihenfolge im Orchester ist Holz, Blech, Schlagwerk, Harfe, Tasten, Gesang, Streicher. Manuelle Reihenfolge bleibt bis „Neu sortieren“ bestehen. Mehrfach besetzte gleiche Instrumente bekommen fortlaufende arabische Nummern ab 1. Im Notentext wird beim ersten System der Langname, danach die Abkürzung verwendet. Die Kopfzeile des Auszugs besitzt einen eigenen Namen.

Eine zusätzliche Notenzeile kann unabhängig oder mit einer vorhandenen verknüpft sein. Verknüpfungen teilen Ereignisse samt musikalischen Eigenschaften. Schlüssel, Zeilentyp, Kopfgröße und Sichtbarkeit sind lokal. „Verknüpfung lösen“ erzeugt vollständige Kopien mit intern neu zugeordneten Beziehungen. Die neue Kopie ist zunächst stumm, damit der Klang unverändert bleibt. Zeilentypwechsel an einer Taktgrenze steuert Linienzahl 1–16, Abstand 0,5–3 sp, Hilfslinien, Schlüssel, Takt- und Tonartanzeige sowie Notenköpfe. Ein ungültiger Wechsel zu TAB zeigt zuerst sämtliche unmöglichen Griffe. Vergleichsumfang gemäß [Zeilen- und Instrumenteigenschaften](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties).

**Instrumentenwechsel.** Ab gewählter Ereignisgrenze gelten neues Klangprofil, Schlüssel, Tonumfang und Transposition bis zum nächsten Wechsel. Mit Bereich kehrt das zuvor gültige Instrument am Ende zurück. Einschließlich einer durchgebundenen Note darf der Wechsel kein klingendes Ereignis zerschneiden. Bei einem Konflikt bietet die Vorschau die erste gemeinsame freie Grenze an. Voreinstellung „Klang erhalten“. „Griffbild erhalten“ ändert die klingende Höhe um die Differenz der Transpositionen. Die Vorschau zeigt beide Ergebnisse anhand des ersten betroffenen Tons. Die Beschriftung „zu …“ steht an der letzten vorausgehenden Pause desselben Instruments, sofern vorhanden, der neue Name am Einsatz. Quelle für den Vergleich ist [Instrumentenwechsel](https://handbook.musescore.org/notation/instruments-staves-and-systems/mid-score-instrument-changes).

**Verteilen.** Bereich wählen, Zielinstrumente von oben nach unten festlegen, Vorschau anwenden. Im Modus „Stimmen“ geht die erste belegte Stimme in die erste Zielzeile, die zweite in die zweite usw., dort jeweils in Stimme 1. Im Modus „Akkorde“ werden die Köpfe nach klingender Höhe absteigend, dann nach gespeicherter Erstellungsreihenfolge sortiert. Bei gleicher Anzahl erhält jede Zielzeile einen Kopf. Überschüsse verbleiben als Akkord im letzten Ziel. Bei zu vielen Zielen erhalten die übrigen Pausen. „Verdoppeln“ verteilt stattdessen jede Höhe gleich häufig, überzählige Verdopplungen von oben nach unten. Halteketten behalten ihre erste Zuordnung. Belegte Ziele sind dadurch reserviert. Transponierende Ziele übernehmen dieselbe klingende Höhe.

**Zusammenfassen.** Quellen in Partiturreihenfolge gehen in Stimmen 1–4 derselben Zeile. Mehr als vier unabhängige Verläufe erfordern eine weitere Zielzeile. „Als Akkorde“ vereinigt gleiche Einsätze mit gleicher Dauer und identischer Unterteilung. Verschiedene Dauern erfordern getrennte Stimmen. Gleich hohe Köpfe behalten die Herkunft, auch bei optischer Verschmelzung. Widersprüchliche Artikulationen bleiben stimmenbezogen. Alle Vorgänge verwenden zunächst eine Kopie. „Quellen leeren“ ist gesondert aktivierbar. Vorhandene Musik im Ziel erfordert die explizite Wahl „Ersetzen“ oder einen anderen Zielbereich. Bereiche mit nur teilweise erfassten Halteketten werden zur Erweiterung angeboten. Vergleich mit [Zusammenfassen und Verteilen](https://handbook.musescore.org/notation/instruments-staves-and-systems/implode-and-explode).

## N03 | Tonhöhe und Schreibweise

**Invariante.** Maßgeblich für den Klang ist die absolute Tonhöhe einschließlich Feinabweichung. Zusätzlich bleiben diatonische Schreibweise und absichtliche Umdeutungen je Darstellung erhalten. Deutsch verwendet H für die natürliche siebte Stufe von C-Dur und B für deren Erniedrigung. Im internationalen Modus entsprechen sie B und B♭. Eine Umstellung ändert ausschließlich die Darstellung einschließlich Akkordsymbolen. Chromatische Abweichungen werden als rationale Vielfache eines Halbtons, Feinstimmung in Cent geführt. Kein Runden auf MIDI vor der Ausgabe.

**Schlüssel.** Linien von unten ab 1. G-Schlüssel auf Linie 1 oder 2 verorten G4, F-Schlüssel auf Linie 3, 4 oder 5 verorten F3, C-Schlüssel auf einer der fünf Linien verorten C4. Hinzu kommen Oktavschlüssel um eine oder zwei Oktaven in beide Richtungen, französischer Tenorschlüssel, neutrale Schlagzeugschlüssel, Standard- und Serifen-TAB. Eine Schlüsseloktave zählt in der Gesamttransposition genau einmal. Beim Wechsel wird der Kopf neu platziert. Ein mitten im System eingefügter Schlüssel ist 75 % groß. Systemanfänge tragen ihn in Originalgröße. Vorankündigungen sind automatisch, immer oder nie möglich, auch getrennt für Sprünge und Wiederholungen. Vergleich mit [Schlüsseln](https://handbook.musescore.org/notation/pitch/clefs).

**Tonart.** Global, instrumentbezogen oder lokal je Zeile ab Position. Die engste explizite Festlegung gewinnt, bis sie endet oder „Wieder global“ gewählt wird. Dur, natürliches, harmonisches und melodisches Moll, sieben Kirchentonarten, frei ohne Vorzeichnung, atonal und selbst angelegte Skalen. Die Grundvorzeichnung für alle Mollvarianten entspricht natürlichem Moll. Harmonische und melodische Änderungen wirken auf die Skalenwerkzeuge. Eigene Vorzeichnungen speichern pro Stammton Alteration, Symbol, Reihenfolge und Oktavlage für den Schlüssel. Die Vorlage bietet 0–7 Kreuze oder Be, erweiterbar durch doppelte und mikrotonale Zeichen. Bei Wechsel werden entfallene Alterationen zuerst aufgelöst. Die Option „Nur neue Vorzeichnung“ unterdrückt diese Auflöser außer beim Wechsel zur leeren Vorzeichnung. Vergleich mit [Tonarten](https://handbook.musescore.org/notation/pitch/key-signatures).

**Versetzungszeichen.** Automatik je Zeile, Stammton und Oktave, über alle vier Stimmen. An jeder lokalen Taktgrenze und bei Tonartwechsel neu initialisieren. Gleichzeitig beginnende Ereignisse lesen denselben vorherigen Zustand. Bei zwei verschiedenen Alterationen derselben Stufe erhalten beide ein Zeichen. Das nächste Auftreten muss die Alteration erneut klären. Eine herübergebundene Note erhält an der Grenze kein neues Zeichen und ändert den Zustand im neuen Takt nicht. Nach einem chromatischen Hilfston einer Verzierung wird das nächste reguläre Auftreten derselben Stufe im Takt ausdrücklich geklärt.

Das Set umfasst Auflösungszeichen, einfache bis dreifache Kreuze und Be, Viertel- und Dreivierteltonzeichen, Pfeilvarianten, Stein-Zimmermann, Arel-Ezgi-Uzdilek und individuell zugeordnete SMuFL-Zeichen. Jedes selbst definierte Zeichen erhält einen verbindlichen Klangwert oder die ausdrückliche Kennzeichnung „nur grafisch“. Warnvorzeichen automatisch, erzwingen oder ausblenden, ohne Klammer, rund oder eckig. Ein absichtlich unterdrücktes notwendiges Zeichen bleibt im Prüfbericht sichtbar.

**Transponieren.** Intervall mit Richtung und Qualität, Anzahl Halbtöne, neue Tonart oder diatonische Stufen. Die Auswahl kann Vorzeichnung, Akkordsymbole, Bassnoten und Griffbilder einschließen, im gesamten Stück zunächst alle aktiviert. Schlagwerk ohne Tonhöhe bleibt unverändert. Vorgegebenes Intervall bestimmt erst den neuen Buchstaben, dann die Alteration. Bei freier enharmonischer Wahl gewinnt zunächst die kleinste Abweichung von der Zielvorzeichnung, danach die kleinste absolute Alteration, dann die zur Tonart passende Richtung, bei neutraler Vorzeichnung Kreuz vor Be. Explizite Wahl „Kreuze bevorzugen“ oder „Be bevorzugen“ setzt die gewünschte Richtung an erste Stelle, natürliche Töne bleiben zulässig. Keine Änderung von Hand übernommener Schreibweisen ohne aktivierte Option. Vergleich mit [Transposition](https://handbook.musescore.org/en_gb/notation/pitch/transposition).

## N04 | Köpfe, Balken und stimmübergreifender Satz

**Kopf und Hals.** Ein Ereignis besitzt einen logischen Notenwert. Je Kopf lassen sich Form, Füllung, Seite am Hals, Klammerung, Kleinsetzung und Sichtbarkeit getrennt bestimmen. Formen umfassen oval, Kreuz, eingekreuztes Kreuz, Raute, Dreieck mit beiden Spitzenrichtungen, Quadrat, Plus, Pfeil, Schrägstrich, durchgestrichen, Clustergrenzen und historische Formen. Schemata für Buchstaben, absolute oder relative Solmisation, vier und sieben Formnoten sowie eigene Zuordnungen pro Stufe. Die Reihenfolge für die Wahl lautet Einzelkopf, Zeilenschema, Dauerstandard. Unisono-Köpfe verschmelzen optisch nur bei identischem Einsatz, Schriftbild, Kopfform, Füllung und Punktierung sowie kompatiblen Hälsen. Beide IDs bleiben separat wählbar. Vergleich mit [Notenköpfen](https://handbook.musescore.org/notation/pitch/noteheads).

Bei einer Stimme weist der Hals ab der Mittellinie abwärts. Im Akkord bestimmt der von der Mittellinie am weitesten entfernte Kopf, bei Gleichstand abwärts. Bei mehreren Stimmen weisen 1 und 3 aufwärts, 2 und 4 abwärts. Schlagzeugprofil und manuelle Richtung haben Vorrang. „Ohne Hals“ entfernt nur das gezeichnete Element. Bei Sekunden wird ausgehend vom untersten Kopf für Aufwärtshälse und vom obersten für Abwärtshälse die Halsseite abwechselnd gewechselt. Gleichzeitige Pausen dürfen bei gleichem Wert, Punktierung und Einsatz verschmelzen. Manuelle vertikale Verschiebung trennt sie.

**Balken.** Die lokale Zählgruppierung aus dem Takteditor liefert die Grenzen. Je Ereignis sind automatisch, beginnen, fortsetzen, beenden, getrennt und Unterbrechung einer gewählten Nebenbalkenebene zulässig. Manuell fortgesetzte Balken dürfen Pausen und Taktstriche überbrücken. Jede Pause bleibt anwählbar. Für Fächerbalken bleiben Richtung, links und rechts 0–200 % des regulären Balkenabstands und ein eigener Wiedergabeschalter gespeichert. Die Darstellung allein ändert keine Dauer. Steigung automatisch, waagerecht oder über zwei Endgriffe. „Balken neu gruppieren“ entfernt ausschließlich lokale Gruppierungsänderungen im Bereich. Vergleich mit [Balken](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams).

**Zeilenübergreifend.** „In Nachbarzeile zeigen“ lässt Ereignisse, Stimme und Zeit in der ursprünglichen Zeile. Nur die Zeichenzuordnung wechselt zur gewählten Zeile desselben Instruments. Bei einem geteilten Balken liegen die Hälse zum Zwischenraum. Vorzeichen werden an der sichtbaren Zeile geprüft. Ein Wechsel zu ungestimmtem Schlagwerk ist gesperrt. Eine kopierte Passage verliert allein die Darstellungszuordnung, falls das Ziel keine passende Nachbarzeile besitzt. Die Vorschau nennt diesen Unterschied.

**Weitere Notationsarten.** Rhythmische Schrägstriche bewahren Dauer und darunter gespeicherte Töne. „Mit Schrägstrichen füllen“ setzt pro lokaler Zählgruppe einen stummen Platzhalter mit der jeweiligen Gruppendauer. Das Ersetzen klingender Musik bedarf der Vorschau. Mensuralmodus bietet Maxima, Longa, Brevis, Semibrevis und kleinere Zeichen, weiße oder schwarze Köpfe, zeilenübergreifenden Mensurstrich nur in den Zwischenräumen und verborgene Taktstriche. Die Dauer bleibt explizit gespeichert. Vergleich mit [Schrägstrichen](https://handbook.musescore.org/alternative-notation/slash-notation) und [Mensuralnotation](https://handbook.musescore.org/alternative-notation/mensural-notation-and-mensurstrich).

## N05 | Bindungen, Ornamente und Linien

**Haltebogen.** Als Ziel gilt der Kopf gleicher klingender Höhe unmittelbar am Ende des Ausgangskopfs in derselben logischen Stimme. In verknüpften Darstellungen wird nur eine Beziehung angelegt. Bei mehreren Kandidaten entscheidet zuerst dieselbe Saite, danach dieselbe Schreibweise. Bleibt die Wahl mehrdeutig, erscheint die Zielwahl. Verschiedene Tonhöhen, eine Pause dazwischen und Zyklen sind unzulässig. „Durch alle binden“ erzeugt je kompatiblem Kopf eine Beziehung und benennt die übrigen. Eine übergreifende Höhenänderung bewegt die ganze Kette. „Nur diesen Kopf ändern“ trennt dabei ungültig werdende Bindungen sichtbar auf.

**Teilbogen und Nachklang.** Ein aus- oder eingehender Teilbogen an Wiederholung, Sprung oder Abschnittswechsel kann auf ein Gegenstück und eine Durchlaufmenge zeigen. Ohne passendes Ziel bleibt er grafisch. Laissez vibrer hat einen Anfangskopf, freie gezeichnete Länge, anfänglich 2 sp, und optional ein explizites Dämpfungsende. Er erfordert keine Zielnote. Vergleich mit [Bindungen](https://handbook.musescore.org/en_gb/notation/expressive-markings/slurs-and-ties) und [Laissez vibrer](https://handbook.musescore.org/notation/expressive-markings/laissez-vibrer-ties).

**Legato und Phrasierung.** Über verschiedene Tonhöhen, Pausen, Vorschläge, Stimmen und Notenzeilen desselben Instruments zulässig. Anfang und Ende lassen sich unabhängig versetzen. Normale, gestrichelte, gepunktete und breit gestrichelte Kurve mit zwei End- und zwei Kontrollpunkten je Systemabschnitt. Die zwei Kontrollpunkte stehen zunächst bei einem und zwei Dritteln der horizontalen Distanz. An manuellen Griffen werden nur Abweichungen zur Automatik gespeichert. Bei geändertem Umbruch bleiben musikalische Endanker und deren Versatz erhalten. Manuelle Innengriffe gelten nur für denselben Abschnitt zwischen denselben Randereignissen.

**Artikulationen.** Pro Ereignis sind eine Dauerangabe aus Staccatissimo, Staccato, Portato und Tenuto sowie ein Akzent aus Akzent, Marcato und weichem Akzent direkt kombinierbar. Der Befehl für Tenuto bei vorhandenem Staccato erzeugt die Kombination aus Strich und Punkt. Erneuter Aufruf entfernt den hinzugefügten Strich. Übrige Wechsel in derselben Gruppe ersetzen das bisherige Zeichen. Bogenstrich auf/ab, offener oder gestopfter Ton, Flageolett, Schnapp-Pizzicato, Ab- und Aufschlag sowie Atem- und Zäsurzeichen sind eigenständige Typen. Die Reihenfolge ab Kopf lautet Dauer, Akzent, Technik, Fermate. Aufwärts gerichtete Hälse erhalten im einstimmigen Satz die Zeichen unten, bei mehreren Stimmen auf der Halsseite. Ausnahmen lassen sich je Zeichen einstellen.

**Vorschläge.** Vor- und Nachschläge werden je Hauptakkord als geordnete Liste von Einzelnoten oder Akkorden gespeichert. Durchgestrichene kurze Vorschläge, ungestrichene lange Vorschläge und freie Werte besitzen eigene Hals-, Balken-, Bogen- und Vorzeichenangaben. Anfangswert kurze Achtel mit Schrägstrich, Größe 70 %. Die geschriebenen Hauptzeiten ändern sich nie. Gruppen lassen sich als Vorlage sichern, einschließlich Dudelsackverzierungen, und nach Anwendung einzeln auflösen. Vergleich mit [Vorschlägen](https://handbook.musescore.org/notation/expressive-markings/grace-notes).

**Verzierungen.** Triller als Einzelzeichen oder Linie, Pralltriller, Mordent und Umkehrung, Doppelschlag und Umkehrung, verzögerter oder durchgestrichener Doppelschlag, Schleifer und kombinierte Barockformen. Obere und untere Nebennote erhalten unabhängig diatonischen Abstand, Alteration und Klammer. Standard ist die benachbarte Stufe der lokalen Tonart. Bei freier Tonart zählt die natürliche Nachbarstufe. Bei einem Trillerintervall größer als eine Sekunde wird eine geklammerte kleine Zielnote sichtbar. Andernfalls genügt das gegebenenfalls nötige Vorzeichen. Die Anzeige lässt sich auf immer oder nie stellen. Ein verlängerter Triller ist eine zusammenhängende Anweisung mit einer ID. Vergleich mit [Ornamenten](https://handbook.musescore.org/notation/expressive-markings/ornaments).

**Tremolo.** Ein- oder Zweinotentremolo mit ein bis vier Strichen, gemessen oder ungemessen, dazu Wirbel und Buzz Roll. Ein Tremolo zwischen zwei Ereignissen erfordert zwei unmittelbar benachbarte gleich lange Akkorde derselben Stimme mit identischem Unterteilungsverhältnis. Zwei Viertel erscheinen als zwei Halbe mit verbindenden Balken. Die Summe bleibt eine Halbe. Die Auflösung stellt beide ursprünglichen Viertel wieder her. Beim Einzelton zählen vorhandene Fähnchen zusätzlich zu den Strichen. Vergleich mit [Tremoli und Wirbeln](https://handbook.musescore.org/notation/expressive-markings/tremolos-and-rolls).

**Arpeggio und Glissando.** Arpeggien erfassen eine explizite Menge gleichzeitig beginnender Köpfe auch über beide Klavierzeilen. Wellenlinie auf- oder abwärts, Pfeil, Klammer und ausdrücklich gemeinsam anzuschlagender Akkord sind Varianten. Ein Glissando benötigt zwei verschiedene Tonhöhen mit wachsender Anfangszeit. Die Varianten sind gerade oder gewellt, mit frei editierbarem Text oder ohne Text. Jazzlinien wie Fall, Doit, Scoop und Plop behalten nur einen Anker, Richtung und freie Endlage. Vergleich mit [Arpeggien und Glissandi](https://handbook.musescore.org/notation/expressive-markings/arpeggios-and-glissandos).

**Universelle Linien.** Freie Linien, Textlinien, Pfeile, Trillerwellen, Klammern und Techniklinien besitzen getrennte Texte am Anfang, an Fortsetzungen und am Ende. Strichstärke 0,12 sp, bei Strichelung zunächst 1 sp Linie und 0,5 sp Lücke. Enden links und rechts unabhängig offen, Haken, Pfeil oder Kreis. Senkrechte eckige oder runde Klammern an Akkorden erfassen wählbare Teilmengen eines Griffs oder beide Hände. Eine Kopfklammer um den gesamten Akkord behandelt alle ausgewählten Köpfe als eine Einheit. Partiturtexte und ihre Linien werden je gewählter Instrumentengruppe einmal dargestellt. Vergleich mit [weiteren Linien](https://handbook.musescore.org/notation/expressive-markings/other-lines) und den [Ergänzungen in 4.7](https://musescore.org/en/4.7).

## N06 | Instrumentenspezifische Zeichen

| Bereich | Pflichtverhalten |
|---|---|
| Klavier und Orgel | Rechte und linke Hand, Fingersätze 1–5, Fingersatzwechsel mit Bogen, Daumen, Orgelspitze und -ferse je Fuß. [Pedallinien](https://handbook.musescore.org/idiomatic-notation/keyboard/pedal) für Haltepedal, Sostenuto und una corda. Tiefenwerte 0–127, Beginn standardmäßig 127, Ende 0. Wiedertritt an der gemeinsamen Grenze als Kerbe. Darstellung mit Text, Stern, Linie oder Haken. |
| Oktavierung | 8va, 8vb, 15ma, 15mb, 22ma, 22mb. Eine angelegte 8va zeigt vorhandene Töne eine Oktave tiefer und erhält den Klang. Eingaben an der angezeigten Position klingen eine Oktave höher. Die Umkehrung gilt für 8vb. Überlappungen derselben Stimme erfordern Kürzen oder Ersetzen. |
| Streicher | Saitenzahl römisch oder eingekreist arabisch, Lagenwechsel, Fingersatz 0–4 und Daumen. Arco, pizzicato, linke Hand, col legno, sul ponticello, sul tasto, con sordino, senza sordino, Natur- und Kunstflageolett. Beim künstlichen Flageolett gehören gegriffener Grundton und rautenförmiger Berührungspunkt zu einer Klangaktion. |
| Bläser und Gesang | Dämpferart, offen, gestopft, Flatterzunge, Luftton, Ventil- oder Griffsymbol, Atmung und Zäsur. „Normal“ beendet nur den gewählten Technikbereich. Eine beendete Dämpferwirkung entfernt keinen laufenden Triller. |
| Harfe | [Pedaldiagramm](https://handbook.musescore.org/idiomatic-notation/harp) an jeder Zeitposition. Reihenfolge links D C H, rechts E F G A, je drei Stellungen Be, natürlich, Kreuz. Vollständiges Diagramm oder Text der Änderungen zum vorigen Diagramm. Beginn mit sieben natürlichen Stellungen. Unerreichbare Töne zeigen ihre benötigte Pedalstellung an. |
| Akkordeon | [Registerzeichen](https://handbook.musescore.org/idiomatic-notation/keyboard/accordion-notation) für Diskant und Bass, Punktbelegung pro Registerfeld, Balg auf und zu, Fingersatz und Techniktext. Eigene Belegungen als benannte Kombination speichern. |
| Freie Symbole | Die vollständige SMuFL-Auswahl ist nach Name, Gruppe und Codepunkt durchsuchbar. Anker an Kopf, Ereignis oder Zeitposition. Ein reines Symbol erhält keine erfundene Klangwirkung. Eigene Kombinationen halten Reihenfolge und Abstände in sp fest. |

## N07 | Schlagwerk

Ein Set speichert je Schlag und Variante eine dauerhafte ID, Namen, Auslöser per MIDI und Tastatur, Klangzuordnung, Position, Kopfform je Dauer, Stimme, Hals, Dämpfungsgruppe, Pad-Zeile und Pad-Spalte. Im folgenden Grundset zählt die oberste Linie als 0 und jeder halbe Linienabstand abwärts als +1. Stimme 1 hat Hälse aufwärts, Stimme 2 abwärts. Die Reihenfolge in der Tabelle bestimmt die erste Pad-Reihe von links nach rechts. Weitere Zuordnungen folgen der Reihenfolge des gewählten Instrumentenprofils.

| Schlag | MIDI | Position | Kopf | Stimme |
|---|---|---|---|---|
| Bassdrum | 36 | 7 | Oval | 2 |
| Snare | 38 | 3 | Oval | 1 |
| Hi-Hat geschlossen | 42 | −1 | Kreuz | 1 |
| Hi-Hat offen | 46 | −1 | Kreis mit Kreuz | 1 |
| Crash | 49 | −2 | Kreuz | 1 |
| Ride | 51 | 0 | Kreuz | 1 |
| Tom hoch | 48 | 1 | Oval | 1 |
| Standtom | 43 | 5 | Oval | 1 |

**Ablauf.** Die Schlagwerkansicht zeigt die zur Zeile passenden Pads. Antippen in „Anhören“ spielt den Schlag ohne Eintrag. „Schreiben“ nutzt den gewählten Notenwert. „Akkord“ hält die Eingabeposition für zusätzliche Schläge, „Weiter“ schließt die Gruppe ab. Explizit gewählte Stimme vor Profilstimme, Profilstimme vor momentanem Standard. Zwei Schläge gleicher Stimme am selben Zeitpunkt und gleicher Dauer ergeben einen Akkord. Bei unterschiedlicher Dauer wird in der Reihenfolge 1, 2, 3, 4 die erste vollständig freie Stimme angeboten. Keine automatische Verkürzung. Geschlossene und getretene Hi-Hat dämpfen eine vorher offene im selben Set, auch bei anderer Stimme.

**Anpassen.** Pads verschieben, ausblenden, neu benennen und zurücksetzen bewahrt alle Noten-IDs. Geänderte Notationspositionen aktualisieren auch bestehende Schläge. Ändern eines Eingangstons wirkt ausschließlich auf neue Eingaben. Entfernen einer verwendeten Variante setzt eine Ersatzzuordnung voraus. Doppelte Auslöser im selben Kontext erfordern Auflösen des Konflikts oder ausdrückliche Zuordnung zu einem Mehrfachschlag. Profile und Pad-Anordnung sind getrennt speicherbar. Vergleich mit [Eingabe](https://handbook.musescore.org/idiomatic-notation/percussion/inputting-percussion-notation), [Pad-Anordnung](https://handbook.musescore.org/idiomatic-notation/percussion/customizing-the-percussion-panel) und [Set-Bearbeitung](https://handbook.musescore.org/idiomatic-notation/percussion/percussion-kit-customization).

## N08 | Saiten, Tabulatur und Gitarrentechniken

**Saitenmodell.** Eine Saite besitzt Leerton, nutzbaren Bundbereich, eventuelle Verkürzung und Kapodasterposition. Saite 1 steht in der Standardansicht oben. Ihre Nummer bleibt bei Umkehr der Ansicht gleich. Klassische Gitarre von 1 bis 6 hat E4, H3, G3, D3, A2, E2 und die Bünde 0–19. Bass von 1 bis 4 hat G2, D2, A1, E1. Eigene Stimmungen und bis zu 16 Saiten einschließlich doppelter Chöre sowie verkürzter Banjosaite sind speicherbar. „Leersaiten ändern“ bietet „Klang erhalten“ oder „Bünde erhalten“ mit Vorschau.

**Zuordnung.** Die klingende Höhe einer regulär gegriffenen Saite ergibt sich aus dem offenen Ton zuzüglich der tatsächlich greifenden Bundposition in Halbtönen. Ein Vollkapodaster im zweiten Bund ergibt auf Saite 1 bei relativer 0 den Ton Fis4. Die entsprechende absolute Anzeige ist 2. Bei Teilkapodaster gilt die Verschiebung nur für die gewählten Saiten. Die Standardzeile kann klingende, konventionell oktavierte oder kapodasterbezogene Griffnotation zeigen. Bei Griffnotation für Teilkapodaster muss zuerst die Saite feststehen. Eine Ansichtsumstellung erhält den Ton. Vergleich mit [Kapodastern](https://handbook.musescore.org/idiomatic-notation/guitar/applying-capos).

**Griffwahl.** Ein festgelegter Fingersatz auf einer Saite, durchgehende Bindungen und gehaltene Saiten anderer Stimmen sind unverrückbar. Pro neuem Akkord werden nur zulässige eindeutige Saitenbelegungen verglichen. Vorrang in dieser Reihenfolge haben kleinste Überschreitung einer Spanne von vier Bünden, kleinster Abstand des tiefsten gegriffenen Bunds zur vorigen Handlage, kleinste Bundsumme und schließlich die lexikografisch kleinsten Saitennummern in absteigender Tonhöhe. Leersaiten zählen bei Lage und Spanne nicht mit. Die Anfangslage ist 1. Reine Leersaiten behalten die vorherige Lage. Eine manuelle Umbelegung prüft auch gleichzeitig gehaltene Stimmen. Ist keine Lösung möglich, bleibt die musikalische Note bestehen und die TAB-Ansicht zeigt ein anwählbares Fragezeichen mit Ursache. Die Ausgabe dieser TAB-Stimme erfordert Korrektur oder explizit bestätigten Warnbericht.

**Darstellung.** Zahlen oder Buchstaben, auf oder zwischen Linien, Schrift, Größe, Maskierung, Saite 1 oben oder unten, Pausen sichtbar oder verborgen, Rhythmus durch Hälse, separate Symbole oder verborgen, Wiederholung des Werts bei Wechsel, Systemanfang, Taktanfang oder jeder Note. Halbe wahlweise verkürzter, doppelt gestrichener oder fehlender Hals. Gedämpfter Ton als X, Geisterton geklammert. Gebundene Zielziffer anzeigen, einklammern oder weglassen. Vergleich mit den [TAB-Eigenschaften](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties).

**Spieltechniken.** Hammer-on und Pull-off verlangen dieselbe Saite und steigende bzw. fallende Höhe. Tapping mit Handangabe, Slides mit oder ohne zweiten Anschlag, Slide hinein oder hinaus, Palm Mute, Let Ring, Vibrato, Triller, Rasgueado, Barré und Teilbarré mit Saite, Bund und Ende, rechte Hand p i m a c und linke Hand 0–4. Flageoletts speichern Typ, Grundton, Berührungsknoten und Teiltonnummer. Ein gekoppeltes Noten- und TAB-Paar realisiert dieselbe Technik einmal. Vergleich mit [Gitarrentechniken](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques).

**Bends und Tremolohebel.** Eine Kurve enthält streng aufsteigende Zeitpunkte als Bruchteile ihrer Dauer und relative Tonhöhen in Cent. Anfang 0, Ende 1, Zwischenpunkte frei. Die Höhe rastet auf 25 Cent ein und lässt sich auf 1 Cent genau eingeben. Standardbend von 0 bis +200 Cent, leichter Bend bis +50, Vorziehen ab +200, Release ab dem vorherigen Endwert zurück auf 0. „Halten“ legt zwei gleich hohe Punkte fest. Dip von 0 über −200 bei halber Dauer bis 0, Dive von 0 bis −200, Pre-Dive und Scoop von −200 bis 0. Tremolohebel betrifft alle markierten Saiten synchron. Unisono-Bend verändert allein die gebogene Saite. TAB zeigt Pfeil und Bruchwert in Ganztönen, Standardnotation den Zielkopf. Die Bearbeitung eines Endkopfs korrigiert die letzte Höhe der Kurve in beiden Ansichten. Vergleich mit [Bends und Dives](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-bends).

## N09 | Akkordsymbole und Griffbilder

**Lesen.** Ein Akkordsymbol gehört zu einer Position und einer Instrumentenspur. Gespeichert werden Originaleingabe, Schreibkonvention, Grundton, Qualität, Zusätze, veränderte oder ausgelassene Stufen, Basston und gegebenenfalls übereinanderstehende Teilakkorde. Der senkrechte Strich trennt oberen von unterem Teilakkord. Ein Schrägstrich vor einem Ton benennt den Bass. Die Folge 6/9 gehört zur Qualität. Groß- und Kleinschreibung unterscheidet M und m. Ein nicht verstandener Rest ist in der Vorschau unterstrichen. „Als Text behalten“ bewahrt dann das ganze Symbol ohne Wiedergabe. „N.C.“ beendet die Begleitung.

| Eingabegruppe | Halbtöne über dem Grundton |
|---|---|
| Dur, maj, M oder leer | 0, 4, 7 |
| Moll, min, m, Minus | 0, 3, 7 |
| dim oder ° / aug oder + | 0, 3, 6 / 0, 4, 8 |
| sus2 / sus4 oder sus / 5 | 0, 2, 7 / 0, 5, 7 / 0, 7 |
| 6 / 6/9 | zusätzlich 9 / zusätzlich 9 und 14 |
| 7 / maj7 oder Δ7 | zusätzlich 10 / zusätzlich 11 |
| dim7 / ø oder m7♭5 | 0, 3, 6, 9 / 0, 3, 6, 10 |
| 9 / 11 / 13 | Mit Septime, dann 14, zusätzlich 17, zusätzlich 21. „maj“ bestimmt die große Septime. |
| add, no, omit, ♭, ♯ | Benannte Stufe allein hinzufügen, weglassen oder ändern. ♭9 und ♯9 zusammen erzeugen zwei verschiedene Zusätze. |

**Realisieren.** Anfangs erklingt die Akkordbegleitung nur nach Aktivierung. Der Grundton des oberen Satzes liegt in MIDI 48–59, dazu kommen die Tabellenintervalle. Ein ausdrücklicher Basston wird einmal in 36–47 ergänzt. Ein oberer Teilakkord wandert so viele ganze Oktaven nach oben, bis sein tiefster Ton oberhalb des unteren Teilakkords liegt. Identische Unisonotöne werden einmal erzeugt. Gültig bis zum folgenden Symbol derselben Spur, N.C. oder Satzende, wahlweise bis zum Ende des Takts oder für eine gewählte Dauer. Alternative enge Lage ordnet jeden Akkordton in die erste Oktave ab Grundton ein. Weite Lage hebt jeden zweiten Ton der sortierten engen Lage um eine Oktave an. „In Noten umwandeln“ zeigt das Ergebnis in einer freien Stimme, bindet über Taktgrenzen und deaktiviert erst nach Übernahme die automatische Begleitung im Abschnitt. Der Originaltext bleibt bearbeitbar. Orientierung an [Akkordsymbolen](https://handbook.musescore.org/text/chord-symbols).

**Stufen.** Römische Analyse und Nashville-Zahlen bieten Alteration vor der Stufe, Qualität, Umkehrung und Zwischendominante. V7/ii in C-Dur löst sich funktional als A7 auf. Nashville 1, 4, 5 in D-Dur entsprechen D, G, A. Eine Transposition des Tonartkontexts erhält die Stufen und berechnet die neue Vorschau. Die Analyse bleibt standardmäßig stumm. Schreibweisen umfassen deutsch, international, Solfège und eigene Aliasliste. Hochgestellte Zusätze, gestapelte Alterationen, Rahmen, Klammer und Ausrichtung sind getrennte Stilfelder.

**Griffbilder.** Das erste Diagramm zeigt fünf Bünde ab Bund 1 mit gespielten, leeren und stummen Saiten, Fingernummern, Teil- und Vollbarrés. Vorrang hat ein persönlich gespeicherter Griff für dieselbe Stimmung, denselben Kapodaster und dasselbe Symbol. Andernfalls werden die angeforderten Tonklassen auf die Saiten verteilt. Pflicht sind Grundton, vorhandene Terz oder Ersatzstufe, Septime, explizite Zusätze und geforderter tiefster Basston. Zuerst möglichst viele verschiedene Akkordtöne, dann möglichst viele klingende Saiten, dann Griffwahl gemäß N08. Zulässig sind höchstens vier gegriffene Positionen, wobei ein möglicher zusammenhängender Barré als eine zählt. Ohne Lösung erscheint „Griff wählen“. Manuelle Punkte bleiben beim Ändern eines Symbols erhalten, bis der vorgeschlagene neue Griff übernommen wird. Eine Legende listet jede Kombination aus Symbol und Griff einmal in Reihenfolge des ersten Auftretens. Vergleich mit [Griffbildern](https://handbook.musescore.org/idiomatic-notation/guitar/fretboard-diagrams).

## N10 | Liedtext, Generalbass und Stimmung

**Liedtext.** Pro Stimme, Strophennummer ab 1 und Ereignis ist eine Silbe möglich. Die Silbe hat Wortposition einzeln, Anfang, Mitte oder Ende sowie einen optionalen Melismenendanker. Im Liedtextmodus trennt Leerzeichen Wörter, Bindestrich Silben, Unterstrich verlängert zur nächsten Note, Eingabe startet die nächste Strophe am Beginn der aktuellen Textzeile. Pausen, Vorschläge und fortgesetzte Halteketten werden bei der Silbenverteilung übersprungen. Eine Melismenlinie endet vor einer Pause. Geschütztes Leerzeichen, expliziter Bindestrich als Zeichen und Elision behalten mehrere Textteile unter einem Kopf. Ein mehrzeilig eingefügter Text wird strophenweise verteilt. Nicht zuordenbare Silben bleiben in einer sichtbaren Restliste. Bei vorhandenen Silben wird vor dem Ersetzen eine Vorschau verlangt. Bindestriche und Verlängerungen sind separat in Länge und Höhe anpassbar. Die Neuberechnung der Silbenposition bewahrt diese Differenzen. Vergleich mit [Liedtext](https://handbook.musescore.org/text/lyrics).

**Generalbass.** Ein Zeitanker trägt einen Stapel von Ziffernfolgen in Eingabereihenfolge. Jede Zeile besitzt optional Vorzeichen, Zahl, Schrägstrich, Plus, Klammer und Fortsetzungsende. Ein einzelnes Vorzeichen ohne Zahl gilt der Terz. Dauer zunächst bis zum nächsten Einsatz derselben Bassstimme, wahlweise über mehrere Ereignisse. Eine Fortsetzung über den Umbruch wird in Abschnitte mit gemeinsamem Anker geteilt. Die Bezifferung ist eine stumme Analyse. Vergleich mit [Generalbass](https://handbook.musescore.org/en_gb/text/figured-bass).

**Stimmung.** Ausgangspunkt ist die zwölfstufig gleichschwebende Stimmung. Eine alternative Stimmung besitzt Bezugston, Grundton, Wiederholungsintervall und pro Stufe eine Centabweichung oder ein positives Frequenzverhältnis. Bei Verhältnis r ergibt sich der Abstand in Cent als 1 200 mal Logarithmus zur Basis 2 von r. Die Abweichung wird relativ zur Stimmung des Bezugstons angewendet, anschließend die Feinkorrektur der Note. Eigene Tabellen können abschnittsweise, instrumentweise und für eine Auswahl gelten. Engere Festlegung gewinnt. Die absolute Referenzfrequenz folgt W.

Die [Stimmungstabellen der Referenzfassung](https://github.com/musescore/MuseScore/blob/v4.7.8/share/plugins/tuning/tuning.qml) bestimmen 71 zu prüfende Vorlagen, darunter reine, pythagoreische, mitteltönige und historische Stimmungen sowie arabische Modi. Für jede Kennung w01–w47 und a01–a24 sind alle zwölf Abweichungen zu prüfen. Die Referenzwerte stehen im Quintenzirkel ab dem Grundton. Bei Grundton C ist die Reihenfolge C, G, D, A, E, H, Fis, Cis, Gis, Dis, B, F. Für die chromatische Anzeige werden sie entsprechend umgeordnet. Eine Verschiebung des Grundtons verschiebt die Stufenzuordnung. Die Bedienung bietet beide Reihenfolgen, mindestens fünf eigene Speicherplätze und einen globalen Centversatz nach der Normalisierung auf den Bezugston.

## N11 | Verbindliche Abnahmefälle

Für alle Fälle sind Übernahme, Rückgängig, Wiederholen, Speichern, Schließen und Öffnen zu prüfen. Auszug, Seitenansicht und fortlaufende Ansicht müssen dieselben musikalischen IDs referenzieren. Die folgenden Aussagen bezeichnen erwartete Ergebnisse.

| ID | Aufbau und Handlung | Erwartetes Ergebnis |
|---|---|---|
| NT01 | B-Klarinette mit geschriebenem C4, Konzertansicht aktivieren und zurück | Klingend B3, MIDI 58 in beiden Ansichten, anschließend wieder C4. |
| NT02 | Gitarre mit E4 auf Saite 1, Bund 0 und G-Schlüssel mit 8 unten | MIDI 64, keine zweite Oktavverschiebung. |
| NT03 | In C-Dur gleichzeitig F4 und Fis4 aus zwei Stimmen, danach F4 | Auflöser und Kreuz am Zusammenklang, erneuter Auflöser beim Folgeeinsatz. |
| NT04 | C4–E4–G4 als Akkord auf Violine, B-Klarinette und Violoncello verteilen | Klingend G4, E4, C4. Klarinette liest Fis4. |
| NT05 | Zwei Viertel durch Zweinotentremolo verbinden und wieder lösen | Zwei gezeichnete Halbe, Gesamtdauer 1/2, danach wieder zwei Viertel. |
| NT06 | Vier Achtel im Klavier, dritte und vierte in der unteren Zeile anzeigen | Vier Tonanfänge in ursprünglicher Stimme, ein gemeinsamer Balken bei entsprechender Gruppierung. |
| NT07 | Offene Hi-Hat, dann geschlossene Hi-Hat und Bassdrum gleichzeitig | Die offene endet nach der in W festgelegten Ausblendung, Bassdrum in Stimme 2, geschlossene Hi-Hat in Stimme 1. |
| NT08 | Vollkapodaster 2, Saite 1, relative 0, TAB auf absolut schalten | Angezeigte 2, Klang Fis4 in beiden Ansichten. |
| NT09 | E4 und E4 auf zwei Saiten, nur erste Saite um 200 Cent biegen | Am Ende Fis4 und E4. Zwei Toninstanzen trotz vier dargestellter Köpfe in Standardnotation und TAB. |
| NT10 | Cmaj7/E mit Standardlage der Begleitung aktivieren, danach N.C. | MIDI 40, 48, 52, 55, 59, Freigabe am N.C.-Anker. |
| NT11 | Vier Einzelnoten und anschließende Pause, Text „Mor-gen“ über die ersten beiden, zwei Verlängerungen | Zwei Silben und eine Verlängerung bis zur vierten Note. Keine Linie über der Pause. |
| NT12 | Eine Halteverbindung per Tonänderung nur am Ziel trennen, dann rückgängig | Beide ursprünglichen Höhen und dieselbe Bogen-ID sind wiederhergestellt. |
| NT13 | Alle Instrument-IDs des Referenzbestands auflösen | 646 Zuordnungen, keine fehlende Variante. Vergleich von Transposition, Zeilen, Schlüssel, Bereich und instrumentenspezifischen Daten je Eintrag. |
| NT14 | Werckmeister III, Grundton C, A4 auf 440 Hz, ohne globalen Versatz | C liegt gegenüber der gleichstufigen Stimmung um 11,7 Cent höher, A bleibt unverändert. Sortieren der Anzeige ändert den Klang nicht. |
| NT15 | Auf bestehendes klingendes C5 im Klavier 8va anwenden, daneben auf derselben Höhe neu eingeben | Beide Köpfe erscheinen auf der Höhe von C4 und beide Klänge haben MIDI 72. Entfernen der Linie zeigt wieder zwei C5. |


# L · Notensatz und Partituransichten

## L01 | Sichten auf das gleiche Werk

| Ansicht | Umbruch und Navigation |
|---|---|
| Seite | Start in Seitenbreite. Weißes Papier, Einzelseiten vertikal mit 24 dp Abstand. Optional Doppelseite mit 16 dp Bund, erstes Blatt rechts. Manuelle Umbrüche sichtbar, Hilfen nicht drucken. |
| Zeilen | Druckzeilen unverändert untereinander, ohne Kopf, Fuß und Seitengrenzen. Seitensprung durch 24 dp Lücke angedeutet. |
| Umbruch am Fenster | Endlos vertikal gemäß MS-012. Verfügbare Breite abzüglich 32 dp je Seite in sp umrechnen und neu umbrechen. Nur Abschnittsgrenzen und nutzerseitig für diese Ansicht gesetzte Sperren erzwingen Zeilen. Drucklayout bleibt unangetastet. |
| Fluss | Alle Zeilen gleichzeitig entlang einer horizontalen Zeitachse. Linker Rand mit fixierten Namen, Schlüsseln, Tonart und Takt aktualisiert an erster sichtbarer Spalte. Keine Druckumbrüche. |
| Band | Wie Fluss, nur gewählte Zeilen, gesperrte Oberstimme darf beim vertikalen Scrollen stehen bleiben. Eignet sich zur Gegenüberstellung von Bass und Melodie. |
| Fokus | Bearbeitete Akkolade zentriert, benachbarte Akkoladen mit 45 % Deckkraft. Neue Akkolade nach Cursorwechsel, bei reduzierter Bewegung ohne Fahrt. |
| Druckprobe | Exaktes Exportbild ohne Markierungen. Doppelklick springt in die editierbare Seite zum angeklickten Objekt. |

Auszüge orthogonal zu allen Ansichten. Jeder Auszug wählt Instrumente, Zeilen, Stimmfilter, Reihenfolge, Seitenstil und Pausenzusammenfassung. Änderungen an Musik erscheinen sofort in der Partitur und allen Auszügen. Position, Umbruch, Seitenformat und Textsichtbarkeit können lokal sein. Ein lokaler Textersatz behält die Quell-ID samt sichtbarem Kettensymbol. „Wieder verknüpfen“ löscht nur die lokale Ausnahme. Auszug löschen entfernt allein die Sicht. Eigenständiges Abtrennen erzeugt eine neue Datei mit Herkunftsverweisen. Kein automatischer Rückimport.

Zwei Ansichten desselben Dokuments teilen die musikalische Auswahl. Beim Wechsel aus klingender zu transponierter Darstellung bleiben ausgewählte Köpfe und klingende Höhen identisch. Master standardmäßig klingend, Auszüge geschrieben. „Nur diese Instrumente“ blendet temporär aus, ohne den Druck zu ändern. Leere Zeilen ausblenden pro Akkolade, erste Akkolade ausgenommen. Zeilen mit sichtbaren Hinweisen, Stichnoten, Linienfortsetzungen, Instrumentenwechsel oder explizitem „Immer zeigen“ bleiben. Bei verwaister Klammer die Klammerebene lokal unterdrücken. Immer mindestens eine Zeile zeigen.

Zoom 10–800 %, 100 % entspricht 96 dp je Zoll. Stufen 25, 33, 50, 67, 75, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400, 600, 800 und Untergrenze 10. Trackpad kontinuierlich, Primär + Rad je Rastung Faktor 1,1 um den Mauspunkt. Modi „Breite“, „Seite“ und „Zwei Seiten“ berechnen aus freiem Raum minus Rand. In Wiedergabe folgt die Ansicht erst bei Überschreiten von 78 % der Breite und setzt den Cursor auf 25 %. Manuelles Scrollen suspendiert Folgen bis „Folgen“ oder Neustart. Keine automatische Rückfahrt während Korrekturen.

## L02 | Festes Satzprofil „Buch“

A4 210 × 297 mm. Innen und außen 15 mm, oben und unten 14 mm. Bund 0. Ein sp = 1,75 mm. Zeichenmaße auf 1/4096 sp, alle Zwischenrechnungen bei Gleichstand zur nächsten geraden Ganzzahl. Typografischer Punkt 1/72 Zoll. Bravura in 4 sp je em gemäß [SMuFL 1.4](https://www.w3.org/2021/03/smufl14/), Anker und Glyphenkonturen der [Referenzschrift](https://github.com/steinbergmedia/bravura) mitliefern. Grundlinien, Glyphenursprung und Messung folgen identischen Metriken im Fenster und PDF. Hinting nur nach der Platzierung. UI-Zoom, Sprache des Betriebssystems und Fensterbreite ändern keinen Seitenumbruch.

| Satzgröße | Standard in sp |
|---|---|
| Linie, Hilfslinie, Überstand je Seite | 0,10 / 0,16 / 0,38 |
| Halsbreite, Hals ab äußerem Kopf | 0,12 / 3,50 bis mindestens zur Mittellinie bei extremen Lagen |
| Balkendicke, Abstand der Mitten, größte Steigung | 0,50 / 0,75 / 0,25 je sp horizontal |
| Einfacher und dicker Taktstrich, Zwischenraum | 0,16 / 0,50 / 0,40 |
| Abstand Vorzeichen zu Kopf, Punkt zu Kopf, Folgepunkt | 0,25 / 0,35 / 0,50 |
| Nach Schlüssel, nach Tonart, nach Takt, vor Schlussstrich | 0,80 / 0,80 / 1,00 / 0,85 |
| Mindestabstand Konturen, Text, Liedsilben | 0,35 / 0,50 / 0,75 |
| Zwischen Zeilen eines Instruments, sonst, Akkoladen | 6 / 7 / 10 freie sp zwischen Linienrändern, jeweils vor Kollisionsaufschlag |
| Größe von Vorschlag, Stichnote, kleiner Zeile | 70 % / 75 % / 75 % |
| Dynamik, Gabelhöhe offen, Gabelstrich | 100 % Musikschrift / 1,20 / 0,12 |

Titelblock vor erster Akkolade. Oben am Satzspiegel, Titel zentriert, Untertitel mit 2 mm Abstand, darunter Autor rechts und Textautor links auf gleicher Grundlinie. Leere Zeilen entfallen. Danach 6 mm Abstand zur obersten Kontur. Ab Seite zwei Kopf außen Seitenzahl, Mitte Werktitel, innen Auszugsname, 9 pt. Fuß erste Seite Rechtehinweis mittig 8 pt. Platz für sichtbare Kopf- und Fußzeilen reservieren. Langnamen zuerst, Kurznamen danach, rechtsbündig 1 sp vor äußerster Klammer. Nur einzelne Instrumente standardmäßig ohne Namen. Gruppenklammer 0,5 sp vor Anfangsstrich, je weitere Ebene 1,1 sp weiter links.

## L03 | Von der Zeitspalte zur fertigen Seite

1. **Sammeln.** Sortiere alle sichtbaren Einsätze nach rationaler Zeit, einschließlich Teilungen, Silben, lokaler Taktgrenzen und unsichtbarer Platzhalter mit Platzbedarf. Gleiche Zeit ergibt dieselbe Spalte. Reihenfolge an Grenzen Abschlusszeichen, Strich, Schlüssel, Tonart, Takt, Vorschläge, Hauptakkord. Kopfkonflikte und Balken nach N auflösen. Alterationen von oben nach unten in die erste kollisionsfreie Spalte links setzen, mindestens 0,25 sp horizontal und 0,4 sp vertikal.
2. **Breite.** Minimaler Abstand zweier Spalten ist je überlappender Höhenzone die größte Summe aus rechtem Überhang, linkem Überhang der Folge und Mindestabstand. Texte über mehrere Spalten erzeugen zusätzliche Mindeststrecken. Diese Bedingungen von links nach rechts als längste erforderliche Strecke propagieren. Wunschabstand ist mindestens das Minimum, sonst 3,6 sp mal der vierten Wurzel aus dem Abstand in Vierteln. Zeitlose Spalten erhalten nur ihren Platzbedarf. Takt mindestens 5 sp breit. Teilungszahlen und Liedtexte auch bei versteckten Hilfselementen berücksichtigen, sofern sie drucken.
3. **Umbruch.** Für jede mögliche zusammenhängende Taktfolge Anfangszeichen und nötige Warnwechsel am Ende neu einrechnen. Zu breit bereits bei Minimum bedeutet unzulässig. Mit dynamischer Optimierung bis zum nächsten erzwungenen Umbruch Summe der Zeilenkosten minimieren. Kosten 1000 mal Quadrat der Differenz zwischen Wunschbreite und verfügbarer Breite geteilt durch das Quadrat der verfügbaren Breite, plus 12 je getrennter Phrasierung, 25 je getrennter Volta, 40 je Einzelzeile mit nur einem Takt. Letzte Zeile bei mindestens 60 % Füllung keine Dehnungskosten, unterhalb davon Kosten 100 und linksbündig mit Wunschbreite. Gleichstand bevorzugt mehr Takte in der früheren Zeile. Sperren sind harte Bedingungen.
4. **Verteilen.** Überschuss proportional zum jeweiligen Wunschabstand der zeittragenden Lücken, Defizit proportional zum jeweils kürzbaren Anteil. Minima bleiben erhalten. Rundungsreste je eine Einheit von links nach rechts. Falls ein einzelner Takt oder gesperrter Block zu breit ist, Überlauf markieren, Optionen „Entsperren“, „Lokale Größe ändern“, „Erlaubte Trennstelle“. Kein eigenmächtiges Verkleinern. Im Flussmodus ausschließlich Wunschweiten.
5. **Linien.** Für Balken Differenz der äußersten Halsenden durch Länge teilen, Steigung auf ±0,25 begrenzen und Endhöhen auf Viertel-sp runden. Zum nächstgelegenen sicheren Halsende verschieben. Haltebogenabstand 0,15 sp vom Kopf, Höhe 12 % der Breite begrenzt auf 0,5–1,5 sp. Bindebogen mit Kontrollpunkten bei 1/3 und 2/3 der Strecke, Ausgangshöhe 16 % begrenzt auf 1–3 sp. In Schritten von 0,25 sp bis 6 sp anheben, dann Konflikt melden. Manuelle Kontrollpunkte relativ zum jeweiligen Anker. Über Zeilenwechsel Fortsetzungen mit offenen Enden bis 0,5 sp an den Rand. Eine Kurve bleibt ein Ereignis.
6. **Kollision.** Je Zeile obere und untere Kontur aus tatsächlichen Formen in 1/16-sp-Intervallen erfassen. Reihenfolge fixierte Elemente, Köpfe/Hälse/Balken, Artikulationen, Bögen, Silben, Dynamiken und Gabeln, Akkordsymbole, Techniken, Tempo und Form. In jeder Ebene nach Beginn, Zeile, Stimme, Erstellungsreihenfolge. Das später platzierte Zeichen senkrecht in Schritten zu 0,125 sp nach außen schieben. Dynamiken derselben Spur innerhalb einer Akkolade an gemeinsamer äußerster Grundlinie ausrichten. Ab 12 sp Zusatzabstand ungelösten Konflikt melden. Manuell fixierte Positionen bleiben. Letzter Kontrolllauf prüft nur und startet keine Neuberechnungsschleife.
7. **Seiten.** Zeilen zum Mindestabstand plus nötiger Konturreserve von 1 sp stapeln. Akkoladen nacheinander bis zur unteren Grenze einpassen. Einzelne verwaiste Schlussakkolade mit vorheriger zusammen auf Folgeseite, sofern dort beide passen und davor mindestens zwei verbleiben. Manuelle Seitenumbrüche zuerst. Bei Füllung ab 70 % freien Rest gleichmäßig zwischen Akkoladen bis maximal 18 sp Zusatz verteilen. Keine Dehnung einer einzelnen Akkolade. Überhohe Akkolade als Fehler. Kein Beschnitt ohne ausdrückliche Ausgabeentscheidung.

## L04 | Auszüge, Rahmen und Feinarbeit

Mehrtaktpausen ab zwei vollständig leeren Takten in Auszügen, standardmäßig aus in der Partitur. Keine Zusammenfassung über Wechsel, Doppeltaktstrich, Wiederholung, sichtbare Tempo- oder Formmarke, expliziten Umbruch oder hörbaren Einsatz. Länge 6 sp plus 0,6 sp je Ziffer, Zahl mittig 1 sp über dem Zeichen. Doppelklick zeigt temporär die enthaltenen Takte. Neue Note löst den betroffenen Teilbereich sofort auf. Stichnoten behalten Quelle, Transposition des Empfängers, 75 % Größe, Instrumentenetikett und sind stumm. Nach Quelllöschung wahlweise als lokale Kopie erhalten oder verknüpft entfernen.

Stilebenen von niedrig nach hoch Werk, Satz, Auszug, Objekttyp der Sicht, Einzelelement, einzelnes Fortsetzungssegment. Nur gesetzte Felder überschreiben. „Automatik aus“ fixiert die gewählte Position, „Position zurücksetzen“ entfernt ausschließlich Versatz und Fixierung. Stilübernahme mit Vorschau der Umbrüche, ein Undo. Sperrung speichert erste und letzte Takt-ID einer Akkolade. „Takt hinüber“ verschiebt die Grenze um genau einen Takt. Leere Akkoladen löschen. Lineal, Einrasten 0,25 sp, Alt frei, Pfeil 0,125 sp, Umschalt 1 sp in Griffmodus.

Horizontale Rahmen belegen Breite innerhalb einer Akkolade, vertikale und Textrahmen nehmen Höhe zwischen Akkoladen ein, Bildrahmen erhalten Seitenverhältnis. Breite und Höhe jeweils fest, relativ zum Satzspiegel oder am Inhalt. Innenrand 1 sp, außen 0,5 sp. PNG, JPEG, SVG bereinigt, Originalressource erhalten. Verschieben, Zuschneiden, Vorder-/Hintergrund, Sperren, Textumfluss als reserviertes Rechteck. Verankern an Seite, Takt oder Zeit. Richtext speichert Unicode in NFC, Absätze und Spannen nach Graphemgrenzen, Schrift, Schnitt, Größe, Position, Unterstreichung, Durchstreichung, Ausrichtung, Zeilenabstand und eingebettete musikalische Symbole. Automatische Felder für Seitenzahl, Gesamtseiten, Satz, Datum, Auszug, Metadaten und Dateiname. Dynamisches Datum für reproduzierbare Ausgabe auf Exportdatum einfrieren.


# W · Wiedergabe und Klang

## W01 | Verbindliche Auslegung

Die hörbare Partitur entsteht in sechs Schritten. Der Planer löst die Form auf, stellt den musikalischen Zustand jedes Besuchs her, erzeugt die Zeitabbildung, realisiert die Noten, weist Klänge zu und liefert eine terminierte Ereignisliste an den Mischer. Vorschau, normale Wiedergabe, Schleife, Einzelstimmen und Export verwenden dieselben Regeln. Ein neuer Zeitplan ändert nie die gedruckten Notenwerte. Alle Zahlen dieses Kapitels sind Produktentscheidungen.

Die Vergleichsbasis umfasst [Transport und Wiedergabeoptionen](https://handbook.musescore.org/sound-and-playback/playback-controls), [Tempo](https://handbook.musescore.org/text/tempo-markings), [Fermaten und Atemzeichen](https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses), [Dynamik und Gabeln](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins) und [Sprungziele](https://handbook.musescore.org/notation/repeats/jumps-and-markers) aus dem MuseScore-Studio-Handbuch. Die verlinkten Texte dienen der Rückverfolgbarkeit. Für abweichende Werte gilt dieses Dokument.

**Einheiten.** Geschriebene Zeiten sind exakte Bruchteile ganzer Noten. In diesem Kapitel bezeichnet q die daraus abgeleitete Zahl der Viertel, also das Vierfache. Eine Viertel dauert bei 120 Vierteln/min genau 0,5 Sekunden. Ein Frame umfasst je einen Abtastwert aller Ausgangskanäle. Alle Intervalle enthalten ihren Anfang und schließen ihr Ende aus. Ein explizites Ende bewirkt den Zustandswechsel genau an der rechten Grenze.

**Protokoll.** Jedes geplante Ereignis trägt Dokumentrevision, Ursprungs-ID, Besuchsnummer ab 1, Ableitungsnummer ab 0, Instrument-ID, System-ID, Stimme 1–4, Notenposition, absoluten Frame, Art und Nutzwerte. Ein klingender Ton besitzt eine eigene Instanz-ID aus Ursprung, Besuch und Ableitungsnummer. Zum Ton gehören Start, Freigabe, klingende Tonhöhe, Anschlag, Verlauf von Lautheit und Tonhöhe sowie Spieltechnik. Die Diagnoseansicht „Wiedergabe prüfen“ zeigt dieselben Daten gruppiert nach Takt und Besuch. Ein Klick springt zum Ursprungsobjekt. Für die Abnahme lässt sich die Tabelle verlustfrei als UTF-8-TSV speichern.

**Vererbung.** Jedes musikalische Objekt besitzt „Wiedergeben“ mit den Werten automatisch, an, aus. Automatisch aktiviert semantische Angaben und reguläre Noten, deaktiviert rein grafische Duplikate, Stichnoten und Analysezeichen. Ausgeblendete reguläre Noten bleiben hörbar. Ein gespiegeltes System, etwa TAB neben Standardnotation, erzeugt genau eine Toninstanz pro gemeinsamer Noten-ID. Ein explizit abgeschalteter Klangbefehl wirkt auch bei einem späteren Einstieg nicht.

## W02 | Form, Wiederholungen und Sprünge

Der Planer zerlegt die Partitur an Satzgrenzen, Taktgrenzen, Sprungmarken, Voltenanfängen und -enden in Abschnitte. Pro Besuch speichert er Anfang, Ende, Vorgänger, Ausgangsgrund, Wiederholungsdurchläufe und nächste Ziel-ID. Ein Doppeltaktstrich allein hat keinerlei Navigationswirkung. Ein neuer Satz setzt Tempo, Dynamik, Spielweise, Pedal, Stimmungseingriffe und Sprungzustände auf seine Ausgangswerte zurück. Zwischen Sätzen liegen standardmäßig 2,0 s editierbare Stille, vor dem ersten und nach dem letzten keine.

1. **Wiederholung.** Ein Schlusszeichen gehört zum letzten offenen Anfang desselben Satzes. Fehlt dieser, gilt der Satzbeginn. Die Anzahl gibt die gesamten Durchläufe an, regulär 2, zulässig 2–99. Bei kombiniertem Doppelzeichen wird zuerst abgeschlossen, dann begonnen. Innere Wiederholungen beginnen je äußerem Durchlauf wieder bei 1. Ein verwaister Anfang ohne Schluss erhält eine Warnung und bleibt wirkungslos.
2. **Volten.** Jede Klammer referenziert einen Wiederholungsblock und eine sortierte Menge positiver Durchlaufnummern. Vor Eintritt überspringt der Planer unpassende Endungen einschließlich ihrer Sprungbefehle. Eine in einer übersprungenen Endung liegende Blockgrenze wird strukturell verarbeitet, damit die Zählung bis zum Ende der letzten Alternativklammer erhalten bleibt. Ein gewähltes Ende löst bei verbleibenden Durchläufen die Rückkehr zum Blockanfang aus. Mehrdeutige oder fehlende Zuordnung ist ein Formfehler. Eine offene Klammer braucht dennoch eine gespeicherte Endposition.
3. **D.C., D.S. und Varianten.** Die Felder heißen „Springe zu“, „Spiele bis“, „Weiter bei“ und „Wiederholungen nach Sprung“. Referenzen verwenden stabile IDs. D.C. zielt auf den Satzbeginn, D.S. auf das gewählte Segno. „Al Fine“ endet beim zugeordneten Fine, „al Coda“ wechselt am zugeordneten „Zur Coda“ zur Coda. Doppel-Segno und Doppel-Coda sind eigenständige Ziele. Umbenennen ändert keine Verbindung. Die Erstzuordnung erfolgt nur bei eindeutigem passenden Ziel im Satz.
4. **Rückwege.** Ein Sprungbefehl feuert pro Satzdurchlauf höchstens einmal. Fine und „Zur Coda“ sind auf dem Hinweg inaktiv, außer Fine hat die Option „Immer beenden“. Nach D.C. oder D.S. gilt standardmäßig die letzte Volta jedes Blocks und es gibt keine zusätzlichen Rückläufe. Bei aktivierter Option beginnt die Blockzählung des Zielbereichs von vorn. Ein verbrauchter Sprung am Ende eines Rückwegs ohne „Spiele bis“ beendet diesen Satz. Die Fortsetzung in der Coda beendet den Rückweg und verwendet wieder die normale Blocklogik.
5. **Konflikt an einer Grenze.** Vorrang haben aktives Fine oder „Zur Coda“, ausstehender Wiederholungsrücklauf, noch ungenutzter Sprung, Satzende, reguläres Weitergehen. Gleichrangige verschiedene Ziele sind ein Fehler. Der Schalter „Wiederholungen“ ist anfangs an. Aus liest alle geschriebenen Abschnitte jeweils einmal in ihrer Reihenfolge, einschließlich aller Endungen. Taktwiederholungen bleiben hörbar.
6. **Taktwiederholungen.** Ein-, Zwei- und Viertaktzeichen übernehmen aus den unmittelbar vorangehenden entsprechenden Takten die instrumentlokalen Noten, Pausen und Artikulationen unter den neuen lokalen Vorzeichen-, Dynamik- und Instrumentzuständen. Geschriebene Tonhöhen inklusive ihrer wirksamen Alteration bleiben erhalten. Lokale Angaben am Ziel haben Vorrang. Die Taktlängen müssen paarweise passen. Sprungbefehle, Tempo, globale Fermaten und Texte werden dabei nicht dupliziert. Ketten werden bis zur ersten echten Quelle aufgelöst.

Bei einem nicht benachbarten Übergang enden laufende Töne und Pedale. Nur ausdrücklich auf dieselbe klingende Tonhöhe und das tatsächliche Ziel gerichtete Haltebindungen über Sprünge dürfen weiterklingen. Danach stellt der Planer Tonart, Instrument, Stimmung, Spielweise, Dynamik und Tempo unmittelbar vor dem Ziel aus dem geschriebenen Kontext her. Lokale Befehle direkt am Ziel folgen einmal. In alternativen Endungen gilt der Eintrittszustand am Verzweigungspunkt zuzüglich der tatsächlich gespielten Endung. Eine übersprungene erste Volta färbt die zweite nicht.

**Fehlerschutz.** Der Planer erkennt identische vollständige Zustände aus Abschnitt, Blockzählern, verbrauchten Sprung-IDs und aktivem Rückweg. Ein wiederholter Zustand ohne Fortschritt, ein unerreichbares Pflichtziel, mehr als 1 000 000 Abschnittsbesuche oder mehr als 24 Stunden geplanter Dauer unterbrechen die Formanalyse. Der Befund benennt Takt, Ursache und beteiligte Marken. „Einmal linear hören“ ist als bewusste Alternative verfügbar. Ein Export der fehlerhaften Form bleibt blockiert. Eine vom Benutzer aktivierte Übeschleife liegt außerhalb der Formanalyse.

## W03 | Tempo, Ausdruckszeit und Synchronität

**Metronom.** Die Eingabe besteht aus Einheit inklusive Punkten, Wert und optionalem Wortlaut. Das interne Tempo entspricht Wert mal Länge der Einheit in Vierteln. Punktierte Viertel bei 80 ergeben 120 Viertel/min. Zulässig sind intern 1–1 000 Viertel/min bei einer Eingabeauflösung von 0,01. Ungültige Eingaben bleiben bis zur Korrektur im Feld. Bei metrischer Modulation wird das alte Vierteltempo mit dem Quotienten aus neuer und alter Einheitslänge multipliziert. Eine explizite Hörvorgabe hat Vorrang vor Metronomzahl, Modulation und Textvorgabe, in dieser Reihenfolge.

| Vorlage | Viertel/min oder Ziel relativ zum Beginn |
|---|---|
| Grave, Largo, Lento, Adagio | 40, 50, 56, 66 |
| Andante, Andantino, Moderato, Allegretto | 80, 88, 100, 112 |
| Allegro, Vivace, Presto, Prestissimo | 132, 156, 184, 208 |
| rit., rall., allarg., ritenuto | 75 %, 70 %, 80 %, 85 % |
| accel., stringendo, più mosso, meno mosso | 125 %, 120 %, 110 %, 90 % |

Ritenuto, più mosso und meno mosso wechseln sofort. Die übrigen Prozentvorlagen erzeugen einen Verlauf. „A tempo“ stellt das Tempo direkt vor Beginn der zuletzt wirksamen relativen Änderung wieder her. „Tempo primo“ stellt das erste Grundtempo des Satzes wieder her. Frei geschriebener Text bleibt klangneutral, bis eine Vorlage, Modulation oder Hörvorgabe damit verbunden wird. Eine visuelle Wiederholung über mehreren Systemen verweist auf denselben Befehl.

**Verlauf.** Anfangswert ist das am Start gültige Tempo einschließlich eines dort gesetzten Metronomzeichens. Ziel wahlweise als Prozentsatz oder absolute Zahl. Ein absolutes Tempo genau am Ende liefert das Ziel, solange „Ziel festhalten“ aus ist. Andernfalls gilt der Verlauf bis zur Grenze und dort der neue Wert. Ohne Folgemarke bleibt das erreichte Tempo bestehen. Ein neuer Start innerhalb eines Verlaufs schneidet dessen hörbaren Teil am erreichten Wert ab. Die ursprüngliche Kurvenlänge bleibt für die Berechnung maßgeblich. Zwei verschiedene aktive Starts gleicher Art an derselben Position erfordern eine Auswahl.

Für den relativen Weg u zwischen 0 und 1 gilt „Linear“ mit u, „Spät“ mit u², „Früh“ mit 1 − (1 − u)² oder „Weich“ mit 3u² − 2u³. Die Voreinstellung ist linear. Der Wert beträgt Anfang plus Differenz zum Ziel mal Kurvenwert. Die Zeit in Sekunden ist das Integral von 60 geteilt durch das momentane Vierteltempo über q. Ein linearer Wechsel über L Viertel von a nach b dauert bei unterschiedlichen Werten 60 × L × ln(b/a) geteilt durch (b − a). Für konstantes Tempo gilt 60 × L / a. Für nichtlineare Abschnitte gilt adaptive Simpson-Integration mit absoluter Fehlerschranke 0,00000001 s je Abschnitt und maximal 24 Halbierungen. Bei Nichterreichen wird der Abschnitt als Rechenfehler ausgewiesen.

**Fermaten.** Die Dehnung betrifft das gesamte Ensemble im Zeitintervall des Ankers, auch bei einem Pausenanker. Der Zeitintegrand erhält den Faktor der Fermate. Die Varianten sehr kurz, kurz, normal, lang und sehr lang entsprechen 1,1, 1,25, 1,5, 2 und 3. Eingabe 1–16 in Schritten von 0,05. Bei sich überschneidenden Intervallen zählt punktweise der größte Faktor. „Fester Zusatz“ verteilt alternativ 0–60 s proportional zur ungestreckten Dauer des Ankers. Eine Fermate am Taktstrich fügt stattdessen 1,0 s Stille ein. Gleichzeitige Grenzpausen verwenden den längsten Zusatz. Der Cursor zeigt während der Pause den Grenzstrich.

**Atemzeichen.** Standardmäßig kürzt das Atemzeichen nur den ausklingenden Ton des betroffenen Systems um den kleineren Wert aus 80 ms und 25 % seiner klingenden Dauer. Eine Zäsur fügt 0,35 s Stille für alle ein. Für beide Zeichen sind lokale Kürzung oder gemeinsame Unterbrechung und 0–10 s einstellbar. Bei gemeinsamer Unterbrechung werden aktive Töne vor der Pause freigegeben und Pedale gelöst. Über die Grenze fortgesetzte Töne beginnen danach mit dem dort gültigen Pegel. Eine Haltebindung wird in diesem Fall hörbar unterbrochen und markiert.

**Swing.** Die [Swing-Einstellungen](https://handbook.musescore.org/sound-and-playback/swing-playback) sind global, je System oder je Stimme speicherbar. Anfangs „Gerade“. „Swing“ verschiebt die Mitte jedes vollständigen Achtelpaars auf 60 % seiner Dauer. Alternativ Sechzehntelpaare und 50–80 % in Schritten von einem Prozentpunkt, zusätzlich der exakte Wert 2/3. Paarbeginn auf dem Raster ab Taktbeginn, keine Verschiebung über eine Takt-, Gruppen-, Fermaten- oder Tempobefehlsgrenze. Nur zwei gleich lange Noten oder Pausen ohne Unterteilung oder Triole sind berechtigt. Anfang und Ende des Paars bleiben fest.

**Umrechnung.** Übetempo 25–200 %, Standard 100 %, skaliert alle musikalischen Zeiten samt Atempausen und Zäsuren invers. Physikalische Gerätelatenz, Hall und Effektnachlauf bleiben unverändert. Erst die absoluten planmäßigen Sekunden werden auf den nächsten Frame gerundet, bei Gleichstand zur geraden Zahl. Summe einzeln gerundeter Dauern ist unzulässig. Verschiedene gleichzeitige Stimmen erhalten denselben Frame. Ein hörbarer Kurzton bleibt mindestens einen Frame lang. Bei unauflösbarem Tonkonflikt meldet die Diagnose die betroffene Stelle.

## W04 | Dynamik und Lautstärke

Die Dynamikadresse besteht aus Instrument und optional System und Stimme. Standard ist das gesamte Instrument einschließlich beider Klaviersysteme. Ein engerer Geltungsbereich hat bis zu seinem Befehl „Übernehmen“ Vorrang. „Alle Instrumente“ wirkt unterhalb dieser Ebenen. Eine einzelne Note kann einen absoluten Anschlag oder einen Versatz besitzen. Dieser wirkt auf alle Anschläge derselben realisierten Note, mit explizitem Einzelwert als letzter Stufe. Der Mischer verändert den nachfolgenden Signalpegel unabhängig davon.

| Zeichen | Wert | Zeichen | Wert | Zeichen | Wert |
|---|---|---|---|---|---|
| niente | 0 | pp | 32 | ff | 112 |
| pppppp | 4 | p | 48 | fff | 120 |
| ppppp | 8 | mp | 64 | ffff | 123 |
| pppp | 12 | mf | 80 | fffff | 125 |
| ppp | 16 | f | 96 | ffffff | 127 |

Ohne Zeichen gilt mf. Im Bereich 0–127 sind auch benutzerdefinierte Werte möglich. Alle Werte bleiben bis zum Anschlag ungerundet. Dann auf die nächste ganze Zahl runden, Gleichstand zur geraden Zahl. 0 bedeutet stumm. Beim Anschwellen aus niente beginnt ein Dauerton intern mit stummgeschaltetem Ausgang. Für die Klangfarbe wird der erste Zielwert größer null verwendet.

**Gabel.** Auf einer Auswahl aus mindestens zwei verschiedenen Einsätzen liegen Start und Ziel auf erstem und letztem Einsatz. Bei einer einzigen ausgewählten Note liegt das Ziel am Ende der Note. Endgriffe erlauben genaue Zeitanker einschließlich Pausen. Zu Beginn gilt die dort wirksame Dynamik. Ein am Ziel eingerastetes Zeichen bestimmt den Endwert. Ohne Zielzeichen gilt eine Änderung um 16 in Gabelrichtung bis zur zulässigen Grenze. Der Ring an einer Spitze setzt diese auf 0. Die Kurven und Regeln für Zwischenbefehle entsprechen W03, der Weg bezieht sich auf den geschriebenen Notenabstand. Eine sinkende Zahl an einer öffnenden Gabel erzeugt eine Warnung mit „Gabel wenden“. Das explizite Ziel bleibt maßgeblich. Eine Textlinie „cresc.“ oder „dim.“ besitzt dieselbe Wirkung. Ein grafisch über den Umbruch geteiltes Zeichen bildet eine einzige Kurve.

**Akzentdynamik.** sf und sfz erhöhen den Anschlag um 20, sffz um 32, rf und rfz um 12. Danach kehrt der Pegel über den kürzeren Zeitraum aus 120 ms und halbem Notenwert zum Grundwert zurück. fp, ffp und sfp starten bei 96, 112 und 116, gehen über dieselbe Zeit auf 48 und belassen diesen Wert. Subito ist ein sofortiger Wechsel. Alle Versätze werden addiert und zuletzt auf 0–127 begrenzt.

**Klangumsetzung.** Bei Klavier, gezupften Saiten und Schlagwerk beeinflusst die Dynamik primär neue Anschläge. Bei gehaltenen Bläsern, Streichern, Chor und Orgel läuft die Hüllkurve auch innerhalb des Tons weiter. Der lokale Synthesizer wählt die Anschlagsschicht nach Anfangswert, bei niente nach Zielwert. Der Amplitudenfaktor folgt dem Quadrat des Verhältnisses aus momentanem Wert und Schichtanschlag. Steuersignale erhalten Stützpunkte an jeder musikalischen Grenze und spätestens alle 5 ms, dazwischen lineare Interpolation je Frame. Lautstärkestufen bei absichtlichem Subito werden über 3 ms geglättet. „Nur Anschlag“ oder „Fortlaufend“ überschreibt die Instrumentvorgabe.

## W05 | Ausführung der Noten und Spieltechniken

Tonhöhen, Stimmungen, Transposition, Griffbilder, Schlagwerkzuordnungen und Akkordrealisation stammen aus N. Das interne Instrument empfängt die **klingende** Tonhöhe mit 0,01 Cent Auflösung. Der Grundbezug ist a′ = 440 Hz, einstellbar 400–480 Hz. Die Frequenz ergibt sich aus dem Grundbezug mal zwei hoch dem Abstand zu a′ in Cent geteilt durch 1 200. Konzertansicht und transponierte Ansicht klingen identisch.

**Reihenfolge.** Pro tatsächlichem Besuch Halteketten bilden, Swing anwenden, Vorschläge abzweigen, Verzierungen und Tremoli auflösen, Akkorde auffächern, klingende Längen und Hüllkurven berechnen, manuelle Abweichungen anwenden, Pedal und Gerätezuteilung ausführen. Bindeanfänge erzeugen einen Anschlag. Eine Haltekette reserviert alle Teilwerte bis auf den regulären Abzug am letzten Wert. Die letzte Note bestimmt die Freigabeartikulation. Wiederholte gleich hohe Töne derselben Stimme lösen den Vorgänger vor dem Folgeanschlag. Absichtlich unabhängige Stimmen bleiben unabhängig.

| Zeichen oder Technik | Verbindliche Ausführung im Grundprofil |
|---|---|
| Ohne Artikulation, Tenuto, Portato | 92 %, 100 %, 75 % der verfügbaren Dauer |
| Staccato, Staccatissimo | 50 %, 25 % |
| Weicher Akzent, Akzent, Marcato | +6 und +12 mit unveränderter Länge, +18 und 65 % |
| Bindebogen | Bei direkt benachbarten Tönen derselben Stimme bis zum Folgeanschlag plus 20 ms oder 5 % des Folgetons, je nachdem was kürzer ist. Bei gleicher Tonhöhe endet der alte Ton genau am neuen Beginn. Pausen bleiben still. |
| Mehrere Zeichen | Kürzeste explizite Artikulationslänge gewinnt. Sie verdrängt Bogen und Standardwert. Der stärkste artikulatorische Akzent zählt einmal zusätzlich zur Dynamik. Tenuto mit Staccato ergibt Portato. |
| Akkordbrechung | Aufwärts, Pfeil abwärts umgekehrt. 30 ms zwischen Nachbarn, Gesamtausdehnung höchstens die Hälfte der kürzesten Dauer. Gleiches Ende wie ohne Auffächerung. Über mehrere Systeme gemeinsam sortieren, bei gleicher Höhe nach System und Erstellungsreihenfolge. Klammer für gemeinsamen Anschlag ohne Zeitversatz. |
| Vorschläge | Durchgestrichen vor dem Schlag, als Gruppe höchstens 80 ms oder ein Viertel des Vorgängerwerts. Bei fehlendem Vorgänger ab dem Schlag aus dem Hauptwert. Ungestrichen ab dem Schlag mit der Hälfte des Hauptwerts, bei einfacher Punktierung mit zwei Dritteln. Aufteilung nach notierten Gewichten. Nachschläge beanspruchen das letzte Viertel des Hauptwerts. |
| Triller, Praller, Mordent, Doppelschlag | Triller beginnt regulär auf Hauptton und wechselt mit oberem Nachbarn bei 12 Anschlägen/s. Anzahl auf nächste gerade Zahl runden, mindestens 2. Praller Haupt–oben–Haupt, Mordent Haupt–unten–Haupt. Doppelschlag oben–Haupt–unten–Haupt, umgekehrt gespiegelt. Die kurzen Figuren belegen die erste Hälfte, der letzte Ton klingt bis zur regulären Freigabe. |
| Tremolo | Gemessen je Strich eine zusätzliche Teilungsstufe ab Viertel oder kürzerem notiertem Wert. Bei zwei Akkorden beide Werte zusammenfassen und auf den Teilungen abwechseln. Ungemessen 12 Anschläge/s, mindestens 2, gleich verteilt. Einzelne gleichzeitige Töne desselben Akkords bleiben synchron. |
| Glissando | Letzte Hälfte bis zum Zielanschlag, höchstens 500 ms. Chromatisch in Halbtönen, diatonisch gemäß Tonart, alternativ weiße oder schwarze Tasten, kontinuierlich ohne Neuanschlag. Folge beginnt mit Ausgangston, Ziel gehört zur Zielnote. Ohne Zwischenton kein Zusatzanschlag. |
| Bend, Dive, Vibrato | Punktzeit als Anteil der Dauer, Höhe in Cent, linear zwischen Punkten. Vorbend wirkt vor Anschlag. Gleichzeitige Hebel- und Saitenwerte addieren sich. Vibrato sinusförmig ab Phase null mit 5,5 Hz und ±20 Cent, Einblendung 80 ms. |
| Flageolett, Hammer-on, Pull-off | Flageolett spielt die in N bestimmte Resultante genau einmal. Gebundene Griffwechsel bei geeigneter Bank als Übergang, sonst zweiter Anschlag um 12 reduziert. |
| Let ring, Palm mute, Dead note | Nachklang bis zum nächsten Einsatz derselben Saite, spätestens Zeichenende. Dämpfung 45 % und −8. Geisterhafter perkussiver Ersatz für Dead note, 35 ms, −16. |
| Schlagwerk | MIDI-Note und Ausschlussgruppe nach Instrumenttabelle. Geschlossene Hi-Hat beendet offene derselben Gruppe mit 5-ms-Ausblendung. Wirbel wie ungemessenes Tremolo. |
| Laissez vibrer | Natürlicher Ausklang bis zum Dämpfungsende, nächsten Anschlag gleicher Tonhöhe oder Satzende, zuerst erreichte Grenze gilt. |
| Fächerbalken | Hörbare Beschleunigung nur bei eingeschalteter Wiedergabe. Dauergewichte der Einzelnoten linear vom Faktor 1,5 auf 0,5, für Verlangsamung umgekehrt. Auf ursprüngliche Gruppendauer normieren. |
| Rasgueado, Tapping | Rasgueado abwärts, aufwärts, abwärts, aufwärts in vier gleichen Zeitteilen, je Teil arpeggiert mit höchstens 10 ms je Saite. Tapping als gebundener Griff mit −6 Anschlag. |
| Fall, Doit, Scoop, Plop | Fall und Doit verlaufen über die letzte Hälfte um −400 bzw. +400 Cent. Scoop und Plop beginnen 200 Cent unter bzw. über dem Ziel und erreichen es nach einem Viertel der Dauer. |

Bei Verzierungen gelten lokale Vorzeichen über den Nebennoten vor tonal berechneten Nachbarn. Ein einstellbarer Startton, Intervall, Tempo 1–40 Anschläge/s und Beginn als Anteil 0–99 % überschreiben die Vorlage. Je erklingendem Ton kann nur ein rhythmischer Generator aktiv sein. Bei konkurrierenden Generatoren ist die sichtbare Auswahl des wirksamen Zeichens erforderlich. Importkonflikte werden markiert, bis zur Klärung gilt Tremolo vor Triller vor kurzer Verzierung.

**Pedale.** Dämpfer, Sostenuto und Una corda senden CC64, CC66 und CC67. Die Tiefe aus N wird direkt auf der Skala 0–127 übernommen. „An“ entspricht 127, „Aus“ 0. Der linke Anker aktiviert das Pedal, der rechte beendet es am gespeicherten Zeitpunkt. Ein isoliertes Ende an einer gewählten Note schließt deren Dauer ein. Ein Wechsel löst am Folgeeinsatz und tritt 20 ms danach erneut, spätestens unmittelbar vor der nächsten Freigabe. Sostenuto bindet nur bereits gehaltene Tasten. Una corda reduziert im Ersatzklang den Anschlag um 12. Dämpferwerte 1–63 verlängern die Freigabe um den Anteil Wert/64 einer Sekunde, ab 64 wird gehalten. Alle aktiven Pedale enden bei Stopp.

**Klangwechsel.** Eine eigenständige Klangmarke enthält Instrumentbezug, fakultative System- und Stimmliste, Gruppen für Grundklang, Ansatz, Dämpfer, Kontaktstelle, Bogentechnik, Vibrato und Schlagmittel sowie „Zurücksetzen“. Pro Gruppe gilt die letzte Wahl ab Anker. Kombinierte Merkmale bleiben kumulativ, ordinario setzt alle Gruppen zurück. Pizzicato, arco, col legno, sul ponticello, sul tasto, con/senza sordino, Flatterzunge, Besen und Stöcke müssen auswählbar sein. Der Text ist separat editierbar, das Steuersymbol bleibt im Druck unsichtbar. Ein fehlender Spezialklang verwendet zunächst den nächstliegenden Eintrag der Instrumenttabelle, sonst den Grundklang und einen dauerhaft sichtbaren Hinweis. Eine solche Annäherung erfüllt noch keinen Test auf authentischen Spezialklang.

Die Referenzfunktionen sind im Handbuch zu [Artikulationen](https://handbook.musescore.org/notation/expressive-markings/articulations), [Verzierungen](https://handbook.musescore.org/notation/expressive-markings/ornaments), [Pedal](https://handbook.musescore.org/idiomatic-notation/keyboard/pedal), [Gitarrentechniken](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-bends) und [Klangmarken](https://handbook.musescore.org/sound-and-playback/sound-flags) beschrieben.

## W06 | Transport und unmittelbare Rückmeldung

**Start.** Ohne Auswahl ab Abspielposition, bei ausgewählter Note ab Einsatz und bei Zeitbereich vom enthaltenen Start bis zum ausgeschlossenen Ende. Die Auswahl filtert nur bei „Auswahl solo“ die Instrumente. Im Auszug sind zunächst dessen Instrumente aktiv. „Gesamt hören“ hebt diese Einschränkung auf. Liegt ein Start mehrfach vor, gilt der explizit gewählte Besuch, sonst der erste. Der Zeitindikator nennt Takt, Schlag, Durchlauf und abgelaufene Zeit. Pause hält die Position und blendet über 5 ms aus. Fortsetzen stellt Zustand und Restdauern wieder her. Stopp setzt an den zuletzt bewusst gewählten Start zurück.

**Schleife.** A ist eingeschlossen, B ausgeschlossen. Die Grenzen beziehen sich auf eine Folge konkreter Besuche. Bei Rücksprung aktive Töne über 5 ms beenden, Pedale zurücksetzen und Zustand vor A herstellen. Töne an B gehören zum nächsten Abschnitt. Keine Wiederholung des Einzählers ohne gesetzte Option. Summierte exakte Schleifendauern bestimmen die ganzzahligen Startframes jeder Runde. Änderung einer gelöschten Grenze stoppt die Schleife mit Hinweis.

**Metronom.** Standard aus. Bei Aktivierung folgt es dem gewählten Dirigiersystem, der Taktgruppierung und allen Tempoänderungen. Erster Schlag 1 760 Hz, weitere Gruppenanfänge 1 320 Hz, Unterteilungen 880 Hz, jeweils ein 25-ms-Sinuston mit 1 ms Anstieg und linearem Abfall. Unterteilungen anfangs aus. Einzähler aus oder ein bis vier Volltakte im Starttempo. Start vor einem Auftakt vervollständigt den letzten Einzähltakt mit dem Auftakt. Klickspur separat regelbar, Standard −12 dB und beim Export stumm.

**Vorhören.** Bei Eingabe oder bewusster Tonhöhenänderung 180 ms im gewählten Klang abspielen, bei Akkorden gleichzeitig. Wiederholte Vorschauen derselben Eingabestelle mit 5 ms überblenden. Cursorbewegung ohne Änderung bleibt stumm. „Vorhören“ ist abschaltbar. Laufende Wiedergabe deaktiviert synthetische Eingabevorschau, manuelles MIDI-Monitoring bleibt wählbar. Jede Noteninstanz bietet unter „Ausführung“ Zeitversatz ±500 ms, klingende Dauer 1–400 %, Anschlag absolut oder relativ ±127 sowie Feinabstimmung ±1 200 Cent. Standard ist original, jeder Wert einzeln rücksetzbar. Keine Zeitverschiebung darf vor den Satzbeginn reichen.

## W07 | Lokale Klangquellen und externe Erweiterungen

**Grundprofil.** Offline mitzuliefern ist FluidR3 GM aus [fluid-soundfont-gm 3.1-5.2](https://packages.debian.org/en/bullseye/arm64/sound/fluid-soundfont-gm) einschließlich [Lizenz- und Urheberhinweisen](https://sources.debian.org/src/fluid-soundfont/3.1-5.2/README). Die Referenzbank, ihr SHA-256-Fingerabdruck und die Zuordnung aller Instrumentkennungen zu Bank, Programm und Schlagwerktaste gehören ins versionierte Abnahmeverzeichnis. Programme intern 0–127, in der Oberfläche 1–128. Klavier Bank 0 Programm 0 intern. Die akustische Vergleichsmessung verwendet dieses Profil, keine externen Effekte und ausgeschaltete Zufallsvariation. Fehlende Klänge bei Instrumenten ohne exaktes GM-Pendant sind durch eigene oder offen verfügbare Ergänzungen abzudecken und separat auszuweisen.

Zusätzliche SF2- und SF3-Banken per Datei oder überwachten Ordner einbinden. Import validiert Format, Tabellenbereiche, Sample-Grenzen, Schleifen und Programme vor Registrierung. Ein identischer Dateiinhalt erhält nur eine Bibliotheks-ID. Ersetzen, deaktivieren und entfernen zeigen betroffene Instrumente. Klangauswahl durchsuchbar nach Bibliothek, Bank, Programm, Preset und Spieltechnik. Ein Projekt speichert ID, Version, Fingerabdruck und Zuordnung. Fehlt die Bibliothek, bleiben alle Verweise erhalten. „Vorläufig Grundklang“ ist rückgängig zu machen. SFZ über einen kompatiblen VST3-Sampler. Vergleich mit [SoundFonts](https://handbook.musescore.org/sound-and-playback/soundfonts).

**VST3.** Instrumente und Insert-Effekte erhalten je Instanz einen getrennten Hilfsprozess. Ein schmaler Adapter an der C-Schnittstelle kapselt das jeweilige SDK. Beim ersten Aufruf des Plug-in-Managers oder nach manueller Anforderung werden System- und Benutzerpfade in einem eigenen Prüfprozess inventarisiert. Gespeichert werden Klassen-ID, Hersteller, Version, Plattform, Ein- und Ausgänge, Parameter, Latenz, Nachlauf und Zustandsblock. Nach Absturz oder 15 s ohne Rückmeldung Eintrag sperren, Fehler anzeigen und nur auf Wunsch erneut prüfen. Kein Scan beim regulären Start. Im Dokument vorhandene unbekannte Erweiterungen erst nach Freigabe laden.

Der Transport kompensiert gemeldete Latenz einschließlich eines Blocks Prozessübertragung auf allen parallelen Wegen. Die Ausgabe wartet beim Start um den längsten Weg. Ein verspäteter Effekt liefert für diesen Block das passend verzögerte trockene Signal. Ein verspätetes Instrument blendet auf Stille. Nach drei Ausfällen in einer Sekunde wird die Instanz umgangen. Der Mischer zeigt „Neu laden“ und „Ersetzen“. Nicht verfügbare Originalzustände bleiben im Dokument. Export bei fehlender Instanz erst nach ausdrücklicher Wahl des Ersatzes. Siehe [VST und VSTi](https://handbook.musescore.org/sound-and-playback/working-with-vst-and-vsti).

**Externe Klangerzeugung.** [MuseSounds](https://handbook.musescore.org/sound-and-playback/musesounds) und anbieterspezifische [Online-Klänge](https://handbook.musescore.org/sound-and-playback/musesounds/online-sounds) sind Vergleichsziele. Konkrete Fremdbanken setzen eine verfügbare, autorisierte Schnittstelle voraus. Verpflichtend ist eine austauschbare Anbindung für lokal oder extern berechnete Phrasen einschließlich Textsilben, Sprache, Phonemen, Melismen, Dynamik und Spielweisen. Die Abnahme erfordert eine tatsächlich singende Teststimme mit verständlich vertonten Silben. Ein Summklang allein genügt nicht.

Bei einem externen Anbieter vor Übertragung ausgewählte Stimmen, Taktbereich, Text, Zielanbieter und Umfang anzeigen. Erst nach Freigabe senden. Phrasen an Pausen ab einer Viertel trennen. Lokale Zwischenspeicherung nach Inhalt einschließlich Tempoverlauf, Sprache, Klang und Version. Änderungen entwerten nur betroffene Phrasen und übergebundene Nachbarn. Zustände „Lokal“, „Ausstehend“, „Bereit“, „Veraltet“ und „Fehler“. Abbrechen, erneut berechnen und Cache löschen sind immer erreichbar. Bei Offlinebetrieb bleibt der lokale Klang spielbar. Veraltete Ergebnisse dürfen nicht unbemerkt exportiert werden.

## W08 | Mischer und Signalweg

Das 264 hohe Panel trägt oben eine 32 hohe Leiste mit Profil, Spurfilter, Aux-Anzeige und Pegelrücksetzung. Je 88 breitem Streifen folgen von oben nach unten Spurname 28, Klangwahl 28, Effekt- und Send-Menü 28, Panorama 24, Fader samt Stereoanzeige 72, Zahlenwert 24 und Mute/Solo 28. Master rechts fixiert, weitere Streifen horizontal nach Partiturreihenfolge. Voller Name bei Fokus. Separate Spuren je Instrument, auf Wunsch je Klangwechsel, zusätzlich Akkordsymbole, Metronom, Aux 1, Aux 2 und Master. [Referenzumfang des Mischers](https://handbook.musescore.org/sound-and-playback/mixer).

Signalfolge je Spur ist Klangquelle, Inserts von oben nach unten, Fader, Panorama, Mute/Solo, direkte Summe und parallele Post-Fader-Sends. Aux-Rückwege haben eigene Inserts und Fader, keinerlei weitere Sends. Master-Inserts vor Master-Fader. Bis 16 Inserts je Streifen, mit Umordnen, Bypass, Editor und Entfernen. Standardfader 0 dB, Bereich −60 bis +12 dB in 0,1 dB, darunter stumm. Panorama −100 bis +100, Mitte 0. Mono nach konstanter Leistung mit Cosinus links und Sinus rechts über 0–90°. Stereo bei Mitte unverändert, abgewandte Seite per Cosinus bis null. Parameterfahrten über 5 ms glätten.

Mute gewinnt gegenüber Solo. Mehrfachsolo bildet die Vereinigungsmenge samt aktiven Effektwegen. Doppelklick stellt den jeweiligen Vorgabewert wieder her. Spitzenspeicher 1,5 s, Rücklauf 18 dB/s, Übersteuerung ab 0 dBFS bleibt bis zum Klick markiert. Kein automatischer Pegelausgleich. Aux 1 enthält einen vollständig nassen Hall, Send −18 dB. Aux 2 leer und Send aus. Hallvorgabe 20 ms Vorverzögerung, 1,4 s Nachhall, Höhenabsenkung ab 6 kHz. Für den Nullvergleich aller trockenen Spuren beide Aux stumm schalten.

## W09 | Echtzeitbetrieb und MIDI

**Audiokern.** 48 kHz, 128 Frames, Stereo, intern 32-Bit-Fließkomma je Kanal. Blockdauer 2,667 ms. Sparprofil 256 Frames. Nur explizite Wahl weiterer Gerätetakte und Puffer, bei nicht unterstützter Vorgabe tatsächliche Werte zeigen. Ereigniszeiten auch innerhalb eines Blocks samplegenau. Keine Speicherreservierung, Freigabe, Dateioperation, Protokollierung, Sperre oder GUI-Nachricht im Audiocallback. Eigener Planer bereitet 2 s voraus. Übergabe unveränderlicher Zeitpläne an Blockgrenzen über vorreservierte Warteschlangen. Ein einziges leeres Fenster aktiviert das Gerät erst beim Vorhören oder Start. Bei Stopp und abgeklungenem Signal nach 5 s auf Ruhebetrieb wechseln.

Eine laufende Änderung erzeugt einen neuen Plan ab der nächsten sicheren Blockgrenze. Identische noch aktive Toninstanzen bleiben erhalten. Gelöschte Töne 5 ms ausblenden. Bei geänderter Form am aktuellen Anker und Besuch fortsetzen. Fehlt er, pausieren und Nachfolger markieren. Änderungen während des Renderns lassen dessen eingefrorene Revision unberührt. Bei Geräteverlust Transport pausieren, Pedale intern lösen und Gerätauswahl zeigen.

Sampledaten bedarfsgesteuert aus dem Speicherabbild vorladen. Aktiver Cache 64 MiB mit Verdrängung nach letzter Nutzung, laufende Samples schützen. Fehlende Daten blockieren den Audiothread nie. Bei zu spätem Nachladen Ton sanft beenden und Fehler zählen. Standard 256, Orchesterprofil 512 gleichzeitig klingende Toninstanzen. Zuerst leiseste freigegebene, dann leiseste gehaltene, bei Gleichstand älteste, dann früheste Erstellungsreihenfolge, dann kleinste Besuchs- und Ableitungsnummer verdrängen. Beim Offlineexport alle benötigten Stimmen vorplanen und bei unzureichendem Speicher sichtbar abbrechen. Keine stillen Auslassungen.

**MIDI.** Geräte pro Ein- und Ausgang wählbar. Eingabe und Monitoring getrennt schaltbar. Anschlagsstärke null als Freigabe. Wahl „Klingend“ oder „Geschrieben“ für transponierende Instrumente. Bei klingender Darstellung immer klingend. [MIDI-Vergleich](https://handbook.musescore.org/sound-and-playback/working-with-midi). Externe Ausgabe verteilt Tonhöhenverläufe auf freie Kanäle in aufsteigender Nummer, Schlagwerk standardmäßig Kanal 10. Gemeinsamer Kanal nur bei kompatiblen Programm-, Pedal-, Tonhöhen- und Lautheitsverläufen. Biegebereich initial ±2 Halbtöne, bedarfsweise per RPN 0 auf die nächste ausreichende ganze Zahl bis 48 erweitern. Reichen die Kanäle nicht, meldet die Vorschau den ersten Konflikt. Weitere Ports oder ausdrücklich bestätigte Vereinfachung anbieten.

Bei gleichem Frame zuerst alte Töne freigeben, Pedale lösen, Bank und Programm setzen, Controller und Pitch Bend setzen, neue Töne starten. Innerhalb einer Gruppe nach Instrumentreihenfolge, System, Stimme, steigender Tonhöhe, Erstellungsreihenfolge, Besuchs- und Ableitungsnummer. „Alle Töne aus“ löst aktive Noten, setzt Pedale auf null, sendet CC123 und CC120, zentriert Tonhöhensteuerung und leert Warteschlangen. Das Gehörte kann ohne externe Hardware gegen das Ereignisprotokoll geprüft werden.

## W10 | Abnahmepartituren

Je Fall leeres Klavierstück mit 4/4, 120 Vierteln/min, 100 % Übetempo, ohne Effekte oder Einzähler, Startframe 0 und 48 kHz. Vier Viertel haben regulär Einsätze bei 0, 24 000, 48 000 und 72 000. Endpositionen und Pegel gelten vor dem Mischer.

| ID | Änderung | Exaktes Soll |
|---|---|---|
| W10.01 | Linearer rit. über einen Takt auf 90 | Mitte Frame 51 276, Folgeeinsatz am Taktstrich Frame 110 470, dort 90. |
| W10.02 | Derselbe Verlauf bei 50 % Übetempo | Ende Frame 220 940. Geschriebene Tempoangabe unverändert. |
| W10.03 | Normale Fermate auf Viertel 2 in beiden Systemen | Viertel 3 beginnt bei 60 000, nächster Takt bei 108 000. |
| W10.04 | Zäsur nach Viertel 2 | Viertel 3 beginnt bei 64 800. |
| W10.05 | p auf erster, f auf vierter Note, lineare Gabel | Anschläge 48, 64, 80, 96. Unabhängige Stimme mit eigenem mf bleibt bei 80. |
| W10.06 | Achtelpaar mit Swing, dann Achteltriole | Einsätze 0, 14 400, 24 000, 32 000, 40 000. |
| W10.07 | Segno vor 2, Zur Coda nach 3, D.S. al Coda nach 5, Coda vor 6, Ende nach 7 | Besuchsfolge 1, 2, 3, 4, 5, 2, 3, 6, 7. |
| W10.08 | Wiederholung 1–3, erste Klammer 3, zweite 4, Ende nach 5 | 1, 2, 3, 1, 2, 4, 5. Dynamik nur in 3 beeinflusst 4 nicht. |
| W10.09 | Zwei gebundene Viertel ohne weitere Zeichen | Ein Anschlag bei 0, Freigabe bei 46 080. |
| W10.10 | Viertel staccato, danach Viertel mit Akzent | Freigabe bei 12 000, danach Anschlag 92 bei 24 000. |
| W10.11 | Schleife ab Schlag 2 bis vor Schlag 4 | Einsätze 2, 3, 2, 3. Kein Anschlag auf 4. |
| W10.12 | Physisch getrenntes MIDI-Gerät und ausgefallene VST3-Instanz | Kein hängender Ton. Dokument und Originalzustand bleiben beim Speichern erhalten. |
| W10.13 | Änderung nur der Anzeige von B-Klarinette und verknüpfter TAB | Identische klingende Ereignisse vor und nach Umschaltung. |
| W10.14 | Ungültiges Coda-Ziel | Betroffener Sprung ist anwählbar, kein automatisches Endlosspiel und kein unbemerkter linearer Export. |

Für jeden Fall sind Protokoll und Rückweg über Rückgängig zu prüfen. Zudem einmal unmittelbar vor dem zweiten Auftreten eines Takts starten. Ab dem Einstieg müssen aktive Zustände denen des fortlaufenden Durchspiels entsprechen. Die exakten Frameangaben prüfen den Zeitplan vor Gerätepuffer und Latenzausgleich. Externe Samples und Hall werden anhand der musikalischen Ereignisse, Routingzustände und gemessenen Pegel geprüft.


# X · Dateien, Austausch und Erweiterungen

## X01 | Natives Format 1.0

Eine .velin-Datei ist ein ZIP64-Paket mit UTF-8-Namen und Deflate Stufe 3. Alternative ist ein offener Ordner mit gleicher Struktur. Nutzdaten in UTF-8-JSON, keine Binärzeiger, keine impliziten Standardwerte für musikalische Zeiten. Dezimale Ganzzahlen jenseits der sicheren 53-Bit-Grenze als Zeichenketten, Brüche immer als zwei Dezimalzeichenketten Zähler und Nenner. UUIDs in Kleinbuchstaben mit Bindestrichen. Boolesche Werte explizit. Fehlendes optionales Feld bedeutet Vererbung. Null nur bei ausdrücklich entfernbarer Referenz. Jede Sammlung mit fachlicher Reihenfolge als Liste. Objektfelder lexikografisch nach UTF-8-Bytes sortieren, Texte NFC, Zeilenende LF. Einheiten stets gemäß D oder im Feldnamen.

| Pfad | Inhalt |
|---|---|
| manifest.json | Formatname Vélin, Version 1.0, Dokument-ID, Revisionsnummer, erforderlich unterstützte Merkmale, Reihenfolge der Sätze, Pfade, Längen und SHA-256 aller Nutzdateien außer Manifest. |
| score.json | Metadaten, Reihenfolge und Definitionen der Instrumente und Zeilen, Instrumentenprofile als eingefrorene Kopie, Takttabelle je Satz, Stimmungs- und Formspuren. |
| music/ | Je Satz Unterordner mit Satz-ID, je 32 Takte eine Datei mit der ersten Takt-ID und Endung .json. Ereignisse, Köpfe, Teilungen und Zeichen nach D. Übergreifende Objekte nur im Startblock. |
| views/ und styles/ | Je ID eine JSON-Datei. Hauptansicht, Auszüge, Overrides, manuell gesetzte Rahmen, Stilfelder samt Größenbezug, eingebettete Darstellungsvorgaben. |
| mixer.json | Kanäle, Verbindungen, Parameter, Automationen und Verweise auf Zustandsdaten. Keine Gerätekennungen oder lokalen Zugangsdaten. |
| assets/ und foreign/ | Je Prüfsumme ein Objekt. Bilder, genehmigte Schriften, Zustandsblöcke, erhaltene undurchsichtige Importdaten samt Verweis auf Quellobjekt und Ursprungsversion. |
| preview.png | Optionale Darstellung des ersten Blatts mit 512 px Breite. Keine Pflicht für die Wiederherstellung. |

Keine Prozesszustände, Undo-Historie, temporären Soli, Fensterpositionen, Cachepfade oder Passwörter im Paket. Ansichtssitzung lokal nach Dokument-ID und Gerät speichern. Vor Veröffentlichung des ersten Schreibers ein vollständiges Feldverzeichnis pro Typ samt Datentyp, Einheit, Standard, Grenzen, Abhängigkeit und Beispiel als versionierte Vertragsdatei aus D, N und W einfrieren. Für jedes Objekt ein Minimal- und ein Vollbeispiel. Neue optionale Felder unverändert weiterreichen. Bei unbekannter Hauptversion oder erforderlichem Merkmal schreibgeschützt öffnen, Original niemals überschreiben. Migration pro Versionsschritt auf einer Kopie, welche nur nach validierter Wiederöffnung aktiv wird.

**Sicherung.** Bearbeitungen fortlaufend mit Sequenz, Basis-Prüfsumme, Länge und Prüfsumme in benutzerspezifisches Journal, spätestens nach einer Sekunde auf Datenträger synchronisieren. Alle 60 s oder 200 Änderungen konsistenten Zwischenstand schreiben. Manuell in neue temporäre Datei im Zielordner, synchronisieren, Inhaltsverzeichnis und Prüfsummen erneut lesen, dann atomar ersetzen. Ordnerformat mit neuen Inhaltsblöcken und Manifestwechsel zuletzt. Letzte fünf gültige Stände lokal rotieren. Neuere Änderungen während des Speicherns bleiben als ungesichert markiert. Veränderte Fremdfassung bei abweichender Prüfsumme niemals überschreiben. „Vergleichen“, „Kopie“, „Abbrechen“ anbieten. Zweiter Schreiber erhält Lesemodus oder Kopie.

Bei Absturz ausschließlich vollständige Journalblöcke ab letztem passenden Stand anwenden. Wiederherstellung zeigt Zeit, Dateiname, Zahl der Änderungen und ersten nicht verwendbaren Block. Wahl zwischen Original und wiederhergestellter Kopie, beide erhalten. Bei vollem Datenträger Eingabe im Speicher behalten, gleichbleibende Warnleiste, Speicherziel wechseln. Verwerfen vor dem Schließen explizit. Für die Abnahme Abbruch nach jedem einzelnen Schreibschritt simulieren. Es muss immer mindestens die letzte erfolgreiche Fassung lesbar bleiben.

## X02 | Importvertrag

Dateityp an Container und Inhalt erkennen, Endung nur als Hinweis. Vollständiger Parser in isoliertem Prozess ohne Netz und ohne Schreibzugriff auf Eingaben. Keine externen XML-Entitäten, Skripte oder absoluten Pfade, keine Verzeichnisausbrüche, symbolischen Links und Namensdubletten. Grenzen 20 000 Einträge, 2 GiB entpackt, 256 MiB je Objekt, 128 Verschachtelungsebenen, 64 Megapixel je Bild. Überschreitung mit benanntem Objekt abbrechen. Fehlerhafte Eingabe erzeugt kein neues leeres Projekt.

Drei Schritte „Lesen“, „Zuordnen“, „Prüfen“. Automatische Öffnung nur ohne Verlust. Jede Abweichung im Bericht mit Klasse exakt, angenähert, nur sichtbar, nur hörbar, unaufgelöst oder verworfen, Quelle, Ziel-ID, Takt, Stimme und Handlung. Ein Klick springt zur Stelle. Bericht exportierbar. Fremddaten nur bei weiterhin gültigem Anker und passendem Ausgabeformat zurückschreiben. Keine unbekannte Erweiterung ausführen.

**MusicXML.** [MusicXML 4.0](https://www.w3.org/2021/06/musicxml40/) unkomprimiert und MXL, partwise und timewise lesen, partwise schreiben. Zeitzeiger je Takt mit divisions je Viertel, Vor- und Rückschritten, Akkordfortsetzung am Vorgängerbeginn, Vorschlägen ohne Fortschritt. Stimmen nach erstem Auftreten je Zeile, fünfte unabhängige Stimme in zusätzlicher Zeile mit Warnung. Dauer und dargestellten Wert einschließlich Teilung getrennt prüfen. Schreibweise und Transposition vor Höhenberechnung auflösen. Unabhängige Klang- und Druckbindungen bewahren. Richtungsoffsets auf rationalen Zeitpunkt beziehen. Nummerierte Linien nach Typ, Instrument, Stimme und Nummer paaren. Export verwendet kleinstes gemeinsames Vielfaches der benötigten Nenner in Vierteln je Takt. Bei unzulässiger Auflösung explizite Verlustwahl oder Abbruch. Seitenumbruch, Texte, Akkorde, TAB, Schlagwerk und Layout über eigene Testdateien prüfen. Export gegen eingefrorenes Schema validieren.

**Weitere Notenformate.** MSCZ und MSCX einschließlich entpackter Ressourcen, Auszüge und 3.x-Migration nach MS-282–286, neue Dateien gegen 4.7.8 öffnen. MEI Basic mit [Schema 5.1](https://music-encoding.org/resources/schemas.html), Zeitbezüge und IDs vor Referenzauflösung vollständig erfassen. Altimporte nach MS-294–301 je eigener Erkennungsregel und Testkorpus. Bei Tabulaturen zuerst Saiten und Stimmung, dann Bünde, Zeit und Effekte. Bei Karaokedaten Silben per Einsatz verbinden. Bei Scans, Audio und Video nur explizit gewählter Adapter, lokal bevorzugt. Ergebnis zunächst unabhängiger Entwurf, fragliche Takte mit Quelle und Sicherheit anzeigen, keine direkte Übernahme in die offene Partitur.

**MIDI.** Typ 0 und 1. Spuren und Kanäle separierbar. Originaleinsätze und Dauern im Take behalten. Startwerte Raster 1/16, Erkennung von Triolen aktiv, optionale Raster 1/4 bis 1/128. Für jede lokale Zählgruppe gerade und dreigeteilte Kandidaten bilden. Passendes Triolenraster hat drei Schritte je zwei normale. Summe quadrierter Abweichungen aller Einsatz- und Endpunkte in Rastereinheiten, für Triolen Zuschlag 0,1 pro Gruppe, Gleichstand gerade. Auf nächsten Rasterpunkt runden, Gleichstand früher, Mindestdauer ein Schritt. Gleiche gerundete Grenzen zu Akkorden. Überlappungen zuerst an die freie Stimme mit geringstem Abstand zur letzten Tonhöhe, dann niedrigere Stimmnummer, nach vier Stimmen weitere Zeile mit Bericht. Haltepedal wahlweise als Linie oder Dauerverlängerung, nie doppelt. Export Typ 1 mit eigener Tempospur, 960 Schritte je Viertel als Minimum, bei Bedarf ganzzahliges Vielfaches bis 32 767, sonst Rundungsbericht. Nichtlineare Tempi adaptiv bis maximal 1 ms Zeitfehler an jedem Einsatz, andernfalls melden. Wiederholungen in Besuchsreihenfolge ausschreiben.

## X03 | Ausgabe und Stapelverarbeitung

Exportdialog zeigt Ausgabeart, gewählte Sichten, Seiten oder Zeitbereich, Zielordner, Namensvorschau, geschätzte Dateizahl, Warnungen und „Exportieren“. Vorgabe Werkname, Leerzeichen, Gedankenstrich, Leerzeichen, Auszugsname, gegebenenfalls dreistellige Seite. Unzulässige Pfadzeichen durch Unterstrich ersetzen. Namenskonflikte mit aufsteigender Nummer ab 2 lösen. Bestehende Ziele nur nach Entscheidung ersetzen. Gleiche Revision für gesamte Serie einfrieren, Fortschritt pro Datei, abbrechbar, temporäre Dateien entfernen. Erfolgreich geschriebene Dateien auflisten.

| Ausgabe | Fester Ausgangswert und Optionen |
|---|---|
| PDF / Druck | Vektoren, Schriften als eingebettete Teilmengen oder Pfade, echte Seitengröße, keine Bearbeitungshilfen. Wahl kombiniert oder einzeln, doppelseitig mit Leerseiten auf Wunsch. Druck 100 %, Vorschau bei Abweichung vom Papier. |
| SVG / PNG | SVG eine Seite je Datei, Glyphenpfade. PNG sRGB, 300 dpi, Alpha optional, 72–2400 dpi. Auswahl nach äußerster Kontur, Rand 0–50 mm, Breite und Höhe erst am Ende runden. |
| BRF | Musikbraille als Braille-ASCII mit Seitenumbruch, 40 Zellen × 25 Zeilen, einstellbar. Taktweise parallele Ausrichtung und Legende. Gegen geprüfte Braille-Transkription vergleichen. |
| Audio | WAV PCM 24 Bit, 48 kHz, Stereo voreingestellt. Auch 16 Bit, FLAC, MP3 320 kbit/s, Ogg Vorbis Qualität 6 und AAC-LC 256 kbit/s. Kein automatischer Pegelabgleich. Dither bei Reduktion optional mit festem Teststartwert. |
| Video | Lokaler FFmpeg-Adapter, MP4 mit H.264, 1920 × 1080, 30 fps, AAC. Bildzeit anhand des Audioplans inklusive Wiederholungen. Cursor exakt an Besuchsposition. Standseite oder horizontaler Verlauf. |

Audio-Nachlauf bis der Spitzenpegel beider Kanäle für zwei Sekunden unter −90 dBFS bleibt, höchstens 30 s und dann Warnung. Bei exaktem Loop-Export an B schneiden. Einzelspuren mit demselben Nullpunkt und derselben Endlänge, wahlweise trocken oder inklusive je Spur wirksamer Effekte. Mastereffekte für trockene Spuren aus. Clipwarnung mit Zeitpunkt, keine heimliche Kompression.

**Kommandozeile.** Die ausführbare Datei velin unterstützt die Aufträge convert, inspect, compare, transpose, parts, run-extension, batch und diagnose. Einheitlicher Auftragsdatensatz mit Version, Kennung, Quelle, Ziel, Format, Sicht, Bereich, Stil, Optionen und Überschreibregel. Auftragslisten UTF-8-JSON, Ausgaben ein Ergebnis je Zeile mit Kennung, Status, Dateinamen und Warnungen. Diagnosen getrennt auf Fehlerkanal. Rückgabewert 0 vollständig, 1 einzelne fehlgeschlagen, 2 ungültiger Auftrag, 3 Quelle defekt, 4 Ausgabe gesperrt, 5 fehlende Komponente, 6 interner Fehler. Keine Rückfragen, keine Fenster. Bei unbestätigtem Verlust oder vorhandener Datei standardmäßig fehlschlagen. Vergleich prüft normalisierte Musik und Metadaten getrennt von Layout und Mixer.

**Erweiterungen.** Lokale WebAssembly-Module mit Manifest für ID, Version, kompatible API, deutsche und englische Namen, Befehle, zulässige Anker, Berechtigungen. Zugriff nur auf schreibgeschützten Snapshot und validierte Befehlsliste, Änderungen als eine Transaktion. Kein pauschaler Datei- oder Netzzugriff. 64 MiB Standardspeicher, 2 s für interaktive Arbeit, 30 s je Stapelauftrag. Abbruch ohne Teiländerung. VST3 folgt W. Mitgelieferte Werkzeuge nach MS-332–337. Für fremde Erweiterungen Funktion einzeln portieren und mit identischen Eingaben prüfen. Keine Behauptung binärer Kompatibilität.


# P · Architektur, Leistung und Freigabe

## P01 | Schichten und Grenzen

**Produktionsaufbau.** Rust 2024 für Modell, Befehle, Satz, Klangplanung, Renderer-Daten und Austausch. Qt 6.8 mit Qt Quick für native Fenster, Eingabe, Accessibility, Fokus und sichtbare Bedienelemente. Kleine C++20-Brücke über eine versionierte C-Schnittstelle. Keine Weblaufzeit. Widgets halten ausschließlich vorübergehende Interaktionszustände. Eine gemeinsam verwendete Befehlsregistrierung legt Voraussetzungen, Parametertypen, Standardwerte, Vorschau, Mutation, betroffene Bereiche, Gegenänderung, Kurzbeschreibung und Diagnose fest. Derselbe Kern läuft ohne Oberfläche. Einzelne Notenköpfe sind keine eigenen UI-Komponenten.

| Verantwortung | Eingabe und Ausgabe | Ausschlüsse |
|---|---|---|
| Dokumentdienst | Einziger Schreiber je Dokument. Befehle gegen Revision, unveränderlicher Folgestand und präzise Änderungsliste. | Keine Zeichnung, Audiogeräte oder Dateidialoge. |
| Satzdienst | Dokument, Sicht und Stil ergeben Seitenplan, Vektorlisten, räumlichen Trefferindex und Objektzuordnung. | Keine Änderung musikalischer Daten. |
| Darstellung | Qt-Szenengraph mit gruppierten Linien, Glyphenatlashüllen und Pfaden. CPU-Referenzweg über gleiche Zeichenliste. | Keine Textmessung oder Satzentscheidung im Renderthread. |
| Klangdienst | W erzeugt getrennten Formplan, Besuchs- und Ereignislisten. Eigener Echtzeitthread je aktivem Ausgabegerät. | Keine Abhängigkeit von Seiten oder geöffneten Panels. |
| Austausch | Versionierte Lese- und Schreibadapter erhalten feste Stände. Externe Komponenten in Hilfsprozessen. | Keine Mutation am offenen Werk während einer Konvertierung. |
| Sitzung | Fokus, Panels, Auswahl, Verlauf, Wiederanlauf und Nutzerprofile. | Keine zweifache Speicherung der Musik in Auszügen. |

Eine UI-Eingabe trägt Gerätezeit, Fenster, Ansicht, angezeigte Revision, Ziel, Eingabemodus und Parameter. Ergebnis enthält Auftrags-ID, neue Revision oder Ablehnungsgrund, Dirty-Bereiche für Klang, Satz und Anzeige, Cursor und Ansagetext. Primitive Änderungen im Hauptthread nur wenn auf betroffene Blöcke begrenzt. Umverteilung, Stapelarbeit und Importe auf separatem Stand im Hintergrund. Bei geänderter Basisrevision niemals Resultat unbemerkt über jüngere Arbeit legen. „Neu berechnen“ oder „Verwerfen“. Eingaben in Reihenfolge bearbeiten. Nur Bewegungs- und Vorschauereignisse derselben Quelle zusammenfassen, nie Anschläge, Freigaben oder Bestätigungen.

## P02 | Kosten einer einzelnen Note

1. Geordneter Baum aus Blöcken zu 32 Takten mit aggregierten Dauern, nach Zeile unterteilt. Pro Zeile und Stimme sortierte Einsätze. ID-Index direkt zum Objekt. Intervallindex für Linien, Rückverweise für Bindungen und Auszüge. Bei Bearbeitung nur geänderten Blattblock und seinen Pfad kopieren. Gespiegelte Zeilen enthalten Referenzen.
2. Nach Änderung eines Kopfes nur betroffenen Akkord, Vorzeichenkontext bis Taktende, Balkengruppe, direkte Linien und Stimmenkollisionen neu prüfen. Neue Taktbox mit alter Breite, Höhe und Grenzzustand vergleichen. Gleicher Außenraum bedeutet nur betroffene Zeichenliste neu erstellen. Änderungen von Dynamik oder Klangfarbe verwenden keine Notenneuberechnung, außer sichtbare Zeichenmaße ändern sich.
3. Umbrüche zwischen festen Grenzen optimieren. Gespeicherte Teilkosten und Vorgänger nur bis zur stabilen Grenze weiterführen. Falls globale Optimalität nicht nachweisbar, ganzen ungesperrten Bereich im Hintergrund lösen. Sofortige lokale Anzeige behält bisherigen Umbruch bis zur fertigen Revision. Neue Seitenliste als Ganzes austauschen. Tests vergleichen inkrementelles Resultat nach jeder Befehlsfolge gegen vollständigen Neusatz.
4. Priorität Cursor und aktuelle Akkolade, dann sichtbare Seiten, je eine Nachbarseite, übrige Struktur, zuletzt geschlossene Auszüge. Maximal vier Hintergrundarbeiter, auf Geräten mit weniger als sechs logischen Kernen höchstens Kernzahl minus zwei, mindestens einer. Audio und Eingabe erhalten Vorrang. Alte Arbeit an Taktgrenzen abbrechen. Keine langen Aufgaben auf der Ereignisschleife.
5. Pan und Zoom transformieren bestehende Listen. Nur freigelegte Kacheln 512 × 512 Gerätepixel nachladen. Spätestens 100 ms nach Zoomende in neuer Auflösung zeichnen. Glyphe nach Fontprüfsumme, Glyphenindex, Skalierungsstufe und Geräteskala puffern. Druck nutzt Pfade. Räumlicher Index pro Akkolade. Trefferreihenfolge aktive Griffe, Kopf, Vorzeichen, Pause, Text, Linie, Takt. Bei Gleichstand kleinste Distanz, dann Zeichenreihenfolge von vorn. Alt-Klick wechselt zyklisch durch überlagerte Kandidaten.
6. Speichergrenzen Standard in MiB für Rasterkacheln 48, Glyphen 16, fertige Zeichenlisten 32, Samples 64, heißer Verlauf 64. Das sind Obergrenzen, keine Vorreservierungen. Bei Speicherdruck unsichtbare Kacheln, geschlossene Auszüge und Verlauf im Speicher zuerst räumen. Aktive Töne, ungespeicherte Daten und sichtbare Partitur schützen. Im Hintergrund keine laufende Uhr außer aktivem Transport, Aufnahme oder fälliger Sicherung.

## P03 | Leistungsabnahme

Referenzgerät MacBook Air M1 mit 8 GB, 60 Hz, Netzbetrieb, 1440 × 900 logische Pixel, Skalierung 2, lokaler SSD, Release-Build, System ohne fremde Last. Gegenproben Windows 11 und Ubuntu 24.04 auf Ryzen 5 5600U, 16 GB, integrierte Grafik, 1920 × 1080 bei 60 Hz. Für vergleichbare Layoutläufe gleiche logische Fenstergröße. Betriebs- und Treiberversion, Temperaturzustand, Font- und Buildprüfsummen erfassen. Zahlen sind Freigabeziele ohne bisherige Messungen.

**Laststücke.** In jeder Zeile pro 4/4-Takt acht Achtel in Stimme 1, Tonfolge C4, E4, G4, A4, G4, E4, D4, H3, Wiederholung ab erstem Takt. In jedem vierten Takt zusätzlich vier Viertel C3 in Stimme 2, in jedem achten eine Gabel p bis f und Bindebogen über die acht Achtel. Jede Zeile eigene Flöte, eigener Auszug. Je acht Takte ein globales Probenzeichen. Keine externen Effekte. S hat 2 Zeilen × 32 Takte = 576 Tonereignisse. M hat 16 × 256 = 36 864. L hat 48 × 1024 = 442 368. Unabhängige Instrumente ohne verknüpfte Zeilen. L dient als Belastungstest, für Klang zusätzlich W-Orchesterprofil. Alle drei Varianten nativ vorab speichern, ohne vorberechnete Layoutdatei.

| Messstrecke | S | M | L |
|---|---|---|---|
| Öffnen bis zur editierbaren ersten Akkolade, warm, p95 | 180 ms | 650 ms | 2,5 s |
| Bestätigung bis erstes Bild mit richtiger Note, p95 | 33 ms | 33 ms | 50 ms |
| Bearbeitungszeit der lokalen Kernoperation, p95 | 2 ms | 4 ms | 6 ms |
| Lokale stabile Akkolade nach Tonänderung, p95 | 25 ms | 50 ms | 90 ms |
| Vollständiger Erstsatz im Hintergrund, p95 | 0,4 s | 3 s | 25 s |
| Dauer des manuellen Speicherns, p95 | 150 ms | 600 ms | 3 s |
| Prozessspeicher nach 30 s Ruhe, ohne aktive Samples | 180 MiB | 320 MiB | 850 MiB |
| Prozessspeicher mit laufendem Basisklang | 280 MiB | 450 MiB | 1050 MiB |

**Verfahren.** Drei Aufwärmläufe, dann 30 Starts und Öffnungen je Profil, 1000 lokale Eingriffe nach festem Taktmuster 1, Mitte, Ende, Mitte, jeweils E4 auf F4 und zurück. Messwerte sortieren, p95 ist Rang aufgerundet aus 0,95 mal Anzahl. Zeit ab Zustellung des Eingabeereignisses bis zur tatsächlichen Präsentation, getrennt von interner Rechenzeit. Bei mindestens 30 Aktionen zusätzlich Hochgeschwindigkeitsaufnahme für Eingabegerät bis Bildschirm. Start nach Neustart gesondert fünfmal protokollieren. Erstes interaktives leeres Fenster warm p95 maximal 800 ms, nach Neustart Median maximal 2 s. Kein versteckter Vorstartdienst.

60 Sekunden gleichmäßiges Scrollen bei 900 dp/s und zehn Zoomzyklen 75–175 %. Mindestens 98 % der Bildintervalle höchstens 18 ms, p99 höchstens 34 ms, keines über 80 ms. 60 Sekunden unverändert und fokussiert nach Sicherung ohne MIDI-Monitoring durchschnittlich unter 0,5 % eines CPU-Kerns und keine wiederkehrenden Vollbilder. Auslastung über CPU-Zeit messen. Physischer privater Prozessspeicher einschließlich eigener Hilfsprozesse, GPU separat ausweisen, externe Instrumente separat und zusätzlich in Gesamtsumme. Nach 50 Öffnen-Schließen-Zyklen höchstens 10 MiB mehr als nach Zyklus fünf.

Audio 30 Minuten mit M in Schleife, gleichzeitig alle zwei Sekunden Tonänderung und alle zehn Sekunden speichern. Null Aussetzer, keine verspäteten internen Ereignisse, Callback p99 unter 1,6 ms bei 128 Frames. Bereits geöffnetes Gerät, MIDI-Eingang bis erster hörbarer Sample über Loopback p95 höchstens 15 ms bei gemessener Hardwarelatenz bis 8 ms. Kaltstart separat unter 180 ms. Bei Verfehlung erst dekorative Effekte abschalten, Cache und Planung prüfen, kein stilles Auslassen von Musik. Profilwechsel nur mit Anzeige. Ergebnisse je Plattform, Speicher und Energie separat veröffentlichen.

## P04 | Verbindliche Baureihenfolge

| Stufe | Lieferschnitt und Austrittsbedingung |
|---|---|
| P0 · Vertrag | Versionen, Schriftdateien, Quellinventar, Befehls- und Feldregister einfrieren. Jedem MS-Fall Modul, Testdatei und Verantwortlichkeit zuordnen. Doppeldeutige Fälle vor ihrer Umsetzung lösen. Prüfdatensätze und Designmaße unabhängig reviewen. |
| P1 · Kern | Brüche, Zeitbaum, IDs, Stimmen, Halteketten, Verlauf, Paket und Journal. 100 000 reproduzierbare Änderungen mit anschließendem vollständigem Undo/Redo, Validierung nach jedem Schritt. Jede Unterbrechung der Speicherung testen. |
| P2 · Erster spielbarer Ausschnitt | Startfenster, Eingabe und Navigation, Klavier, ein Bogen, eine Gabel, eine Taktänderung, Basiston und PDF. A01 von Tastatur und Maus identisch ausführen. Erste S/M/L-Messung, Abweichung vor Ausbau beheben. |
| P3 · Satz und Sichten | L vollständig, Auszüge, Texte, Druck, Timeline, Barrierefreiheitsbaum. Umbrüche inkrementell und komplett identisch. Wechsel zwischen zwei Sichten ohne Verlust von Cursor, Klang und Verknüpfung. |
| P4 · Musikalische Breite | N vollständig, alle Profile, Stimmungen, D03/D04, Spezialzeichen, Teilungen und Werkzeuge. NT01–NT15 und zugehörige Matrixfälle durchführen. |
| P5 · Klang | W vollständig, Formgraph, Aufnahme, Mischer, Kanäle, Geräte, Offlineexport und Ausfalltests. W10.01–14, 30-Minuten-Lauf und erzwungener Hilfsprozessausfall. |
| P6 · Austausch | X vollständig, CLI, Erweiterungen, Datei- und Medientests, lokale Ersatzwege. Referenzdateien und Fremdprogramme zum Rücklesen. Keine ungemeldeten Verluste. |
| P7 · Bedienqualität | Alle Layoutgrößen und Bewegungszustände prüfen. Drei Plattformen, Screenreader, Braille, Tastatur, Maus, Stift und MIDI. Nutzertests und nach jeder Korrektur neuer Lauf. |
| P8 · Freigabe | Alle Kern- und Ersatzfälle auf geeigneten Systemen bestanden, Referenzinventur geschlossen, P03 bestanden, keine offenen Datenverlust-, Absturz- oder Barrierefreiheitsblocker. Installations- und Offlineprüfung auf sauberem System. |

Jede Stufe muss die früheren Tests weiter bestehen. Ein Zwischenstand heißt ausdrücklich Prototyp oder Teilversion. Für jede Änderung maschinenlesbaren Laufbericht und menschenlesbare Liste verbleibender Lücken pflegen. Neue Codebasis nur in einer späteren beauftragten Bauphase. Der hier übergebene Stand ist eine Spezifikation.

## P05 | Wann das Programm sich leicht anfühlt

Je zwölf Musikerinnen und Musiker mit und ohne Erfahrung in Notensatzprogrammen, Notenlesen vorausgesetzt. Unmoderiert nach 90 Sekunden freier Erkundung, frisches Profil, Reihenfolge der Aufgaben rotieren. Hilfe zählt als eigener Nutzungsschritt. Zeiten beginnen nach Aufgabenverständnis. Fehler, Rückwege und versehentliche Änderungen protokollieren. Kein Vorführen der gesuchten Funktion.

| Aufgabe | Ziel für mindestens 10 von 12 je Gruppe |
|---|---|
| Vier Viertel eingeben, dritte Note korrigieren, hören | 60 s ohne unbeabsichtigtes Überschreiben |
| Von p bis f ansteigen, Ziel auf ff korrigieren | 45 s, genau eine Gabel, beide Zeichen erhalten |
| Takt 3 auf 7/8 mit 2+2+3 ändern | 60 s, nachfolgende Melodie zeitlich unverändert |
| Takt 4 verlangsamen, Fermate ergänzen | 75 s, beide Wirkungen hörbar und separat rückgängig |
| Thema in ein zweites Instrument kopieren | 45 s, ursprüngliche Töne bleiben unverändert |
| Nur den Violaauszug als PDF speichern | 60 s, Partiturumbruch unverändert |

Zusätzlich sechs erfahrene Tastaturnutzer, davon mindestens zwei mit Screenreader, und drei Personen mit Braillezeile für die einschlägigen Aufgaben. Alle Kernhandlungen ohne Zeigegerät erreichbar. Bei wiederholtem Scheitern Ursache anhand der tatsächlichen Fehlbedienung korrigieren und mit frischer Gruppe prüfen. Eine schnellere Animation zählt nicht als Behebung eines unklaren Befehls.

## P06 | Zusammenhängende Kontrollpartitur „Faden“

Streichquartett, sieben 4/4-Takte, C-Dur, Viertel = 120. Erste Violine je Takt vier Viertel in folgender Reihenfolge. Violine II jeden Takt zwei Halbe E4 und G4, Viola eine Ganze C4, Violoncello eine Ganze C3. Nach Takt 4 Akkoladenumbruch. Auszüge einzeln erzeugen.

| Takt | Violine I | Zusatz |
|---|---|---|
| 1 | C5 D5 E5 G5 | p auf C5, Gabel bis f auf G5, Bogen über vier Töne |
| 2 | A5 G5 E5 D5 | Segno vor Takt 2 |
| 3 | C5 E5 G5 H5 | Zur Coda nach Takt 3 |
| 4 | A5 G5 F5 E5 | rit. über exakt einen Takt auf 90, „Ziel festhalten“ an |
| 5 | D5 E5 F5 G5 | Viertel = 120 am Beginn, D.S. al Coda am Ende |
| 6 | G5 E5 D5 H4 | Coda vor 6, Viertel = 120 |
| 7 | C5 E5 G5 C6 | Normale Fermate auf letzter Viertel, Schlussstrich |

**Erwartetes Ergebnis.** 56 rhythmische Ereignisse, vier Auszüge, neun Taktbesuche laut W10.07. Ohne Klick und Nachhall sieben normale Taktbesuche zu 2 s, ein rit. von 2,30145658 s und ein Schlusstakt von 2,25 s. Insgesamt 18,55145658 s bis zur Schlussgrenze, gerundet Frame 890 470 bei 48 kHz. Gedruckt sieben Takte. Beim Löschen des Coda-Ziels verhindert W den automatischen Formexport. Nach Undo dieselbe ID und Folge. Im Violaauszug Umbruch nach Takt 3 setzen, anschließend C4 in Takt 2 auf D4 ändern. Der erste Umbruch der Gesamtpartitur bleibt nach Takt 4, nur deren Viola klingt dort neu. Nach Speichern und Wiederöffnen beide Ergebnisse erneut prüfen.


# R · Referenz und Prüfumfang

## R01 | Was „mindestens wie MuseScore 4“ bedeutet

Referenz für den musikalischen Umfang ist [MuseScore Studio 4.7.8 vom 3. Dezember 2026](https://musescore.org/en/4.7.8), Git-Tag [v4.7.8](https://github.com/musescore/MuseScore/releases/tag/v4.7.8), Revision f40e076. Prüfstichtag 23. Dezember 2026. Das [Handbuch](https://handbook.musescore.org/about-the-handbook) deckt die ganze 4er-Reihe ab und wird unabhängig von einzelnen Builds geändert. Der [Dokumentationsindex](https://handbook.musescore.org/llms.txt), der [4.7-Funktionsstand](https://github.com/musescore/MuseScore/releases/tag/v4.7.0) und das Verhalten des festgeschriebenen Builds sind gemeinsam heranzuziehen. Die Matrix enthält selbst formulierte Anforderungen an Vélin. Beispielwerte, neue Wege und strengere Ergebnisse sind Produktentscheidungen.

Der Vergleich betrifft musikalische Ergebnisse, Bearbeitbarkeit, erreichbare Funktionen und Austausch. Abweichende Tasten und Anordnung sind zulässig, wenn B und U sie vorgeben. Für den Prüffall „Ganzer Akkord“ genügt in Vélin der gleichnamige Befehl. Die Doppelklick-Geste bleibt gemäß B dem Schreiben zugeordnet. Eine Darstellung als Bild, ein stummer Ersatz für eine spielbare Technik oder ein Export mit abgeflachten Stimmen erfüllen die jeweilige Anforderung nicht.

## R02 | Matrix lesen

Die Tabelle hat 360 fortlaufende IDs von MS-001 bis MS-360 und 25 Bereiche. Als separate Datei ist sie UTF-8 mit einer Kopfzeile, Tabulatoren zwischen sechs Feldern und genau einer Zeile pro Prüffall. Die Spalten heißen ID, Bereich, Funktion, Soll-Test, Quelle, Typ. Jede ID bleibt dauerhaft bestehen. Neue Fälle erhalten die nächste freie Nummer. Ein entfallener Fall erhält im Prüfprotokoll den Verweis auf seinen Nachfolger. Quelle bezeichnet den Ausgangspunkt des fachlichen Vergleichs. Der Test formuliert den verbindlichen Sollzustand von Vélin. Dies ist ein Abnahmekatalog. Für die spätere Freigabe müssen alle Tests tatsächlich durchgeführt werden.

| Prüfgruppe | IDs | Zu überprüfendes Ergebnis |
|---|---|---|
| Anlegen, Orientierung, Zugang | 001–027 | Datei, Ansichten, Fokus, Braille |
| Eingabe und Bearbeitung | 028–061 | Töne, Stimmen, Auswahl, Zwischenablage |
| Besetzung und Auszüge | 062–083 | Gekoppelte Musik und unabhängiger Satz |
| Rhythmus, Tonhöhe und Ausdruck | 084–161 | Ereignisse, Verknüpfungen, Darstellung und Verlauf |
| Ablauf, Spezialnotation, Instrumente | 162–205 | Abspielfolge, Griffe, Trommeln, Techniken |
| Texte und Satz | 206–249 | Textrollen, Harmonie, Papier und Druck |
| Tempo und Klang | 250–279 | Zeitverlauf, Signalweg, Geräte |
| Dateien, Ausgabe und Freigabe | 280–318 | Austausch, Medien und externe Wege |
| Anpassung und Erweiterbarkeit | 319–345 | Benutzerprofile, Werkzeuge, Stapelbetrieb |
| Weitere Befehle | 346–360 | Sonderfälle der Tastatur- und Menüinventur |

**353 Zeilen „Kern“.** Funktion auf jedem Zielsystem bereitstellen. Plattformgebundene Schnittstellen werden nur auf den passenden Plattformen geprüft. Ein Gerätetest erfordert sowohl einen reproduzierbaren Testtreiber als auch mindestens einen Hardwarelauf vor Freigabe. Bei Dateiformaten sind alle genannten Varianten eigene Unterfälle. Die Altimporte MS-294 bis MS-301 sind vorsorglich verbindlich. Das [aktuelle Öffnen-Kapitel](https://handbook.musescore.org/file-management/opening-and-saving-scores) verweist für sie auf die [ältere Formatübersicht](https://musescore.org/en/handbook/3/file-formats). Deren Nennung belegt keine vollständige Unterstützung jeder Variante in 4.7.8. Auch MSCZ/MSCX-Ausgabe ist ein ausdrückliches Interoperabilitätsziel.

**7 Zeilen „Extern“.** Verbindliche musikalische Ersatzwege für MS-270, MS-271 und MS-314 bis MS-318. Der [Klangkatalog](https://handbook.musescore.org/sound-and-playback/musesounds), die [Dateikonvertierung](https://handbook.musescore.org/file-management/convert-a-file) und die [in 4.7.6 erwähnte Videokonvertierung](https://github.com/musescore/MuseScore/releases/tag/v4.7.6) werden getrennt von eigenen Bibliotheken, Import und Ausgabe erfasst. Ein fremdes Konto, die Original-Samples und der Zugriff auf eine fremde Plattform sind keine zugesicherten Bestandteile. Den lokalen Ersatz in jedem Fall prüfen und ein vorhandenes Anbietermodul zusätzlich separat ausweisen. Der Status „Ersatz bestanden“ darf nie als getestete Anbieterkompatibilität ausgegeben werden.

Für Erkennungstests eine eigene vier Takte lange einstimmige Melodie im 4/4-Takt mit je vier Vierteln bei 90 Vierteln/min verwenden. Folge C4 D4 E4 G4, F4 E4 D4 C4, E4 F4 G4 A4, G4 E4 D4 C4. Für den Notenscan als vier Takte auf einer Zeile, 300 dpi, weißer Grund. Für Ton und Video trockener einstimmiger Klavierklang ohne Hall, 48 kHz. Vier editierbare Takte und alle 16 Tonhöhen nach Quantisierung im vorgegebenen Viertelraster prüfen. Der Kurztest mit nur vier Tönen aus MS-315 bleibt zusätzlich bestehen. Aus diesen kontrollierten Fällen lässt sich keine allgemeine Erkennungsquote für beliebige Aufnahmen ableiten.

## R03 | Reproduzierbare Prüfung

1. Zu P0 den Build, das Betriebssystem, die geladenen Schriften und den verwendeten Klangstand protokollieren. Für jeden Fall Eingangsdatei, Vorbedingungen und erwartetes Ergebnis mit Prüfsumme archivieren. Wenn nichts anderes genannt ist, gelten A03 und der Schreibmodus für Eingabeaktionen. Bei Taktangaben über 16 vorab die erforderlichen leeren Takte ergänzen. Für Sichttests Seiten und Zeilen durch explizite Umbrüche herstellen.
2. Referenzfall in einer getrennten Kopie ausführen. Aktionen einschließlich Auswahl, Optionen und Reihenfolge protokollieren. Modell, Druck und Klang getrennt vergleichen. Bei Abweichung zwischen Handbuch und Referenz eine reproduzierbare Beobachtung protokollieren. Ein bekannter Datenverlust oder Absturz der Referenz wird in Vélin immer als Fehler gewertet.
3. Für jede musikalische Änderung in Vélin den Vorzustand sichern, Operation auslösen, rückgängig machen, wiederholen, speichern, schließen und neu öffnen. Der Rückweg muss den Vorzustand herstellen und die Wiederöffnung das Ergebnis. Explizite Änderungen am Arbeitsbereich getrennt vom musikalischen Verlauf prüfen.
4. Modellvergleich in Reihenfolge von Satz, absolutem Einsatz, Instrumentreihenfolge, System, Stimme und Tonhöhe. Zeitwerte als gekürzte Brüche vergleichen. Tonhöhe, Schreibweise, Dauer, Wiederholungsbesuch, Textrolle und Start- und Zielobjekte müssen exakt übereinstimmen. Grafische Fragmente werden auf ihr gemeinsames Objekt zurückgeführt. Für zulässige Darstellungsunterschiede gelten L und U, für absolute Spielzeit und Audiotoleranzen W.
5. Für jeden Lauf Prüf-ID, Unterfall, Zielsystem, Build, Eingabestand, Befehlspfad, Ergebnis, Nachweisdatei und Verantwortlichen festhalten. Statusfolge „offen“, „in Prüfung“, „bestanden“ bzw. „Ersatz bestanden“, „fehlgeschlagen“ oder „blockiert“. Ein fehlender Fremdtreiber blockiert den betroffenen Lauf. Andere Prüfungen laufen weiter. Ein Funktionsbereich darf nur bei vollständiger Abdeckung als geprüft gemeldet werden.

## R04 | Fehlende Fälle entdecken

Die Matrix bildet eine Untergrenze. Die mitgelieferten Inventare zu [Instrumenten](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/share/instruments/instruments.xml), Vorlagen, [Kürzelaktionen](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml) und Handbuchseiten getrennt mit den Test-IDs verbinden. Für jede Familie auch alle erreichbaren Menüs, Dialoge, Kontextmenüs, Eigenschaften, Paletten, Exportvarianten und die mitgelieferten Erweiterungen am Referenzbuild durchgehen. Die Kürzelliste erfasst nur einen Teil der Aktionen. Zu jeder Variante mindestens einen regulären und einen unzulässigen oder grenzwertigen Fall festlegen. Jede bisher nicht abgebildete musikalische Fähigkeit erweitert die Matrix und sperrt die Freigabe bis zur Erfüllung.

Die Abdeckung wird aus der Zahl einzeln geprüfter Varianten geteilt durch alle identifizierten Varianten angegeben, jeweils nach Bereich, Plattform und Typ. Offene, blockierte oder nur dokumentierte Fälle zählen nicht als bestanden. Zusätzlich sind die Funktionslücken namentlich auszuweisen. Bei einem neuen 4.x-Vergleichsstand zuerst die Änderungen gegenüber 4.7.8 erfassen, neue Tests hinzufügen und die bisherigen beibehalten. Die hier eingefrorene Vergleichsversion bleibt bis zur ausdrücklichen Änderung des Bauauftrags maßgeblich.


# M · Abnahmekatalog

Alle folgenden Fälle sind offen. Quelle ist der zugehörige Ausgangspunkt der Referenzprüfung.


## Projekt

- **MS-001 · Freie Besetzung** (Kern) — Neues Stück mit zwei Flöten und Klavier anlegen. Die Besetzung ergibt drei Instrumente und vier Notensysteme. [Quelle](https://handbook.musescore.org/basics/setting-up-your-score)
- **MS-002 · Vorlage** (Kern) — Streichquartett aus Vorlage öffnen. Vier Stimmen erscheinen in der Reihenfolge Violine I, Violine II, Viola, Violoncello. [Quelle](https://handbook.musescore.org/basics/setting-up-your-score)
- **MS-003 · Startwerte** (Kern) — Zwölf Takte, d-Moll, 6/8 und punktierte Viertel = 60 festlegen. Kontrolle nach Wiederöffnung an Takt 1 und 12. [Quelle](https://handbook.musescore.org/basics/setting-up-your-score)
- **MS-004 · Werkangaben** (Kern) — Titel, Untertitel, Komponist, Textdichter und Rechtevermerk eingeben. Druck und Dateieigenschaften zeigen dieselben Inhalte. [Quelle](https://handbook.musescore.org/basics/setting-up-your-score)
- **MS-005 · Eigene Metadaten** (Kern) — Feld „Werkverzeichnis“ mit dem Wert „Op. 12 Nr. 3“ hinzufügen. Speichern und Wiederöffnen erhält Schlüssel und Wert. [Quelle](https://handbook.musescore.org/file-management/project-properties)
- **MS-006 · Zuletzt geöffnet** (Kern) — Zwei gleichnamige Stücke aus verschiedenen Ordnern öffnen. Beide lassen sich am Pfad unterscheiden und erneut laden. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-007 · Mehrere offene Werke** (Kern) — Zwei Werke parallel bearbeiten. Rückgängig in Werk A ändert weder Werk B noch dessen Bearbeitungsverlauf. [Quelle](https://handbook.musescore.org/navigation/the-user-interface)
- **MS-008 · Automatische Rettung** (Kern) — Änderung nach dem letzten manuellen Speichern vornehmen. Nach dem nächsten Sicherungsintervall Prozess beenden und Änderung aus Rettungsstand laden. [Quelle](https://handbook.musescore.org/file-management/backup-and-recovered-files)
- **MS-009 · Sicherungskopie** (Kern) — Zweimal mit unterschiedlichen Titeln speichern. Der ältere Titel bleibt über die vorherige Dateiversion wiederherstellbar. [Quelle](https://handbook.musescore.org/file-management/backup-and-recovered-files)

## Navigation

- **MS-010 · Seitenansicht** (Kern) — Bei zwei Seiten zwischen horizontaler und vertikaler Anordnung wechseln. Umbrüche und selektiertes Element bleiben identisch. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-011 · Endlos horizontal** (Kern) — Zehn Takte mit gesetztem Seitenumbruch öffnen. Alle zehn erscheinen auf einer Horizontalachse ohne Seitenlücke. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-012 · Endlos vertikal** (Kern) — Fensterbreite halbieren. Die Musik bricht in zusätzliche Zeilen um. Die gespeicherten Druckumbrüche bleiben identisch. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-013 · Zoomstufen** (Kern) — 100 %, Seitenbreite, ganze Seite und Doppelseite wählen. Jede Stufe zeigt genau den gewählten Ausschnitt, ohne das Druckformat zu ändern. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-014 · Notennavigation** (Kern) — In einem Dreiklang die Köpfe durchlaufen und zum nächsten Akkord springen. Takt und Stimme bleiben angesagt. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-015 · Seitenübersicht** (Kern) — In der Miniaturansicht auf Seite 3 springen. Sichtfenster liegt auf Seite 3 und folgt anschließend dem Scrollen. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-016 · Gezielte Suche** (Kern) — Zu Takt 23, Seitenzahl 2 und Probenmarke D springen. Jede Suche landet am ersten passenden Anker. [Quelle](https://handbook.musescore.org/navigation/navigating-your-score)
- **MS-017 · Bereich anspringen** (Kern) — Takte 4 bis 9 suchen und markieren. Die Auswahl umfasst genau sechs komplette Takte. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-018 · Zeitachse** (Kern) — Takt 6 mit Tempowechsel und leerer Flöte darstellen. Metazeile zeigt Wechsel und Flötenzelle bleibt als leer erkennbar. [Quelle](https://handbook.musescore.org/navigation/timeline)
- **MS-019 · Zeitachse auswählen** (Kern) — In der Übersicht Takte 3–5 über zwei Instrumente ziehen. Die Notenansicht markiert exakt dieselbe Fläche. [Quelle](https://handbook.musescore.org/navigation/timeline)
- **MS-020 · Zeitachse anpassen** (Kern) — Tempozeile verschieben, Metazeilen einklappen, Instrument ausblenden und Zoomen. Die Taktposition des Cursors bleibt erhalten. [Quelle](https://handbook.musescore.org/navigation/timeline)

## Zugänglichkeit

- **MS-021 · Vollständige Tastaturbedienung** (Kern) — Ohne Zeigegerät Werk öffnen, Takt wählen, Note einfügen, Eigenschaft ändern, Dialog verlassen und speichern. Kein Fokus bleibt gefangen. [Quelle](https://handbook.musescore.org/navigation/accessibility)
- **MS-022 · Screenreader** (Kern) — Mit VoiceOver, NVDA und Orca jeweils dieselbe Note anspringen. Ton, Dauer, Takt, Zählzeit, Stimme und Instrument sind abfragbar. [Quelle](https://handbook.musescore.org/navigation/accessibility)
- **MS-023 · Fokuswiederherstellung** (Kern) — Eigenschaften über die Tastatur öffnen und schließen. Fokus und Ansage kehren zum zuvor gewählten Objekt zurück. [Quelle](https://handbook.musescore.org/navigation/accessibility)
- **MS-024 · Braille-Ausgabe** (Kern) — Zweitaktige Melodie auswählen. Bildschirmfeld und angeschlossene Braillezeile geben dieselben Musikbraille-Zellen aus. [Quelle](https://handbook.musescore.org/navigation/braille)
- **MS-025 · Braille-Navigation** (Kern) — In der Brailleansicht eine Note wählen. Der zugehörige Notenkopf wird sichtbar fokussiert, umgekehrt folgt die Braillezeile. [Quelle](https://handbook.musescore.org/navigation/braille)
- **MS-026 · Braille-Eingabe** (Kern) — Über Sechspunktakkorde eine Viertelnote und eine Pause eingeben. Beide Objekte sind anschließend grafisch und taktil editierbar. [Quelle](https://handbook.musescore.org/navigation/braille)
- **MS-027 · Kontrast** (Kern) — Im Hochkontrastmodus leere, ausgewählte, gesperrte und deaktivierte Elemente auch ohne Farbwahrnehmung unterscheiden. [Quelle](https://handbook.musescore.org/customization/appearance)

## Eingabe

- **MS-028 · Mauseingabe** (Kern) — Im Schreibmodus vier Viertel in ein leeres 4/4-System klicken. Jedes erzeugt genau eine Note auf der angezeigten Linie oder im Zwischenraum. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-029 · Computertastatur** (Kern) — C, D, E, F als vier Viertel ab C4 eingeben. Ereignisse liegen auf den Zählzeiten 1 bis 4. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-030 · Dauer zuerst** (Kern) — Achtel wählen, drei Tonhöhen eingeben. Alle drei erben die gewählte Dauer ohne erneutes Aktivieren. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-031 · Ton zuerst** (Kern) — Tonhöhe und anschließend Dauer wählen. Vor Wahl der Dauer besteht lediglich eine Vorschau, danach exakt ein Ereignis. [Quelle](https://handbook.musescore.org/basics/input-by-duration-mode)
- **MS-032 · Akkord vorbereiten** (Kern) — C4, E4 und G4 im Modus „Ton zuerst“ vormerken. Eine Dauerwahl bestätigt den gesamten Akkord. [Quelle](https://handbook.musescore.org/basics/input-by-duration-mode)
- **MS-033 · Rhythmusmodus** (Kern) — Viertel, Achtel, Achtel, Halbe als Rhythmus eingeben. Einsätze ergeben 0, 1/4, 3/8 und 1/2 im Takt. [Quelle](https://handbook.musescore.org/basics/alternative-note-input-methods)
- **MS-034 · Tonhöhe ersetzen** (Kern) — Vier vorhandene Noten neu einspielen. Zeitpunkte, Dauern und bereits gesetzte Dynamik bleiben erhalten. [Quelle](https://handbook.musescore.org/basics/alternative-note-input-methods)
- **MS-035 · Echtzeit mit Puls** (Kern) — Bei 60 Vierteln/min vier synchron zum Klick gespielte MIDI-Töne auf Viertel quantisieren. Ein 4/4-Takt entsteht. [Quelle](https://handbook.musescore.org/basics/alternative-note-input-methods)
- **MS-036 · Echtzeit mit manuellem Puls** (Kern) — Während eines gehaltenen MIDI-Tons zwei Viertelschritte manuell auslösen. Es entsteht die Dauer einer Halben. [Quelle](https://handbook.musescore.org/basics/alternative-note-input-methods)
- **MS-037 · MIDI-Schritteingabe** (Kern) — Drei innerhalb von 30 ms angeschlagene MIDI-Tasten bei aktiver Vierteldauer bilden einen Akkord und versetzen den Cursor genau einmal. [Quelle](https://handbook.musescore.org/sound-and-playback/working-with-midi)
- **MS-038 · MIDI-Schreibweise** (Kern) — MIDI 61 einmal mit Kreuz- und einmal mit B-Vorgabe spielen. Cis4 und Des4 haben dieselbe Klanghöhe. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-039 · Intervall ergänzen** (Kern) — Über C4 eine Terz und darunter eine Quarte in C-Dur ergänzen. G3, C4 und E4 teilen sich den Einsatz. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-040 · Punktierung** (Kern) — Eine Viertel bis zur Doppelpunktierung erweitern. Ein Punkt ergibt 3/8, zwei Punkte ergeben 7/16. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-041 · Pausen** (Kern) — Eine halbe Pause in die erste Takthälfte setzen. Sie verbraucht eine halbe Note und löst keinen Ton aus. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-042 · Oktavlage** (Kern) — Eine Note um eine Oktave nach oben und wieder nach unten versetzen. Schreibweise und Dauer kehren exakt zurück. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)
- **MS-043 · Vier Stimmen** (Kern) — In einem Takt vier unabhängige Stimmen mit je einem Ganzenwert füllen. Keine neue Stimme verdrängt die vorherige. [Quelle](https://handbook.musescore.org/basics/working-with-multiple-voices)
- **MS-044 · Stimmenwechsel** (Kern) — Noten aus Stimme 1 in eine freie Stimme 2 überführen. Zeitposition und Tonhöhe sind unverändert, Halsrichtung passt sich an. [Quelle](https://handbook.musescore.org/basics/working-with-multiple-voices)
- **MS-045 · Stimmen tauschen** (Kern) — Stimmen 1 und 3 über zwei Takte tauschen. Stimmen 2 und 4 und Nachbartakte sind unverändert. [Quelle](https://handbook.musescore.org/basics/working-with-multiple-voices)

## Bearbeiten

- **MS-046 · Überlagerte Elemente** (Kern) — Zwei überlappende Symbole durch zyklische Auswahl einzeln erreichen. Das jeweils andere bleibt unverändert. [Quelle](https://handbook.musescore.org/basics/selecting-elements)
- **MS-047 · Ganzer Akkord** (Kern) — Einen Kopf eines Dreiklangs wählen und „Ganzen Akkord auswählen“ aufrufen. Alle drei Töne und keine benachbarte Note sind markiert. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-048 · Listenwahl** (Kern) — Drei nicht benachbarte Noten auswählen und artikulieren. Das Ergebnis betrifft genau diese drei Noten. [Quelle](https://handbook.musescore.org/basics/selecting-elements)
- **MS-049 · Ähnliche auswählen** (Kern) — Ausgehend von einem p alle p desselben Systems auswählen. Ein f und ein p im Nachbarsystem bleiben unmarkiert. [Quelle](https://handbook.musescore.org/basics/selecting-elements)
- **MS-050 · Auswahlfilter** (Kern) — Im Bereich über zwei Systeme Liedtext und Stimme 2 ausschließen. Kopieren lässt beide im Ziel unverändert. [Quelle](https://handbook.musescore.org/basics/selecting-elements)
- **MS-051 · Note entfernen** (Kern) — Mittleren Kopf eines Dreiklangs löschen. Die äußeren Töne bleiben. Nach Löschen des letzten Kopfs bleibt die Zeit als Pause erhalten. [Quelle](https://handbook.musescore.org/basics/editing-notes-and-rests)
- **MS-052 · Einzeldauer** (Kern) — Viertel vor einer Viertelpause auf eine Halbe verlängern. Die Pause entfällt, der folgende Einsatz bleibt stehen. [Quelle](https://handbook.musescore.org/basics/editing-notes-and-rests)
- **MS-053 · Dauern skalieren** (Kern) — Vier Achtel in einem leeren 4/4-Takt verdoppeln und wieder halbieren. Zunächst entstehen vier Viertel, danach die ursprünglichen Achtel. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-054 · Bereich übertragen** (Kern) — Zweitaktiges Motiv mit Bindung in anderes System kopieren. Der neue Bogen verweist ausschließlich auf die neuen Endpunkte. [Quelle](https://handbook.musescore.org/basics/copy-and-paste)
- **MS-055 · Einzelobjekte übertragen** (Kern) — Artikulation vom ersten auf den dritten Schlag kopieren. Die Tonhöhen beider Schläge ändern sich nicht. [Quelle](https://handbook.musescore.org/basics/copy-and-paste)
- **MS-056 · Zwischenablage tauschen** (Kern) — Gleich lange Phrasen A und B per Tausch vertauschen. Danach liegt die verdrängte Phrase unverändert in der Zwischenablage. [Quelle](https://handbook.musescore.org/basics/copy-and-paste)
- **MS-057 · Motiv wiederholen** (Kern) — Einen Dreiklang einmal wiederholen. Sein Duplikat beginnt am unmittelbar folgenden freien Schlag und ist getrennt bearbeitbar. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-058 · Ausschneiden** (Kern) — Zwei Schläge ausschneiden und in einen anderen Takt einfügen. Am Ursprung bleiben zwei Schläge Pause, das Ziel erklingt einmal. [Quelle](https://handbook.musescore.org/basics/copy-and-paste)
- **MS-059 · Palettenanwendung** (Kern) — Fermate durch Palette auf eine markierte Note und per Ziehen auf eine Pause setzen. Beide erhalten einen musikalischen Anker. [Quelle](https://handbook.musescore.org/basics/using-the-palettes)
- **MS-060 · Mehrfachwerte** (Kern) — Zwei Objekte mit verschiedener Größe wählen. Das Feld meldet Mischwerte, Eingabe von 90 % setzt beide, Rückgängig stellt beide Originale her. [Quelle](https://handbook.musescore.org/basics/properties-panel)
- **MS-061 · Direkte Korrektur** (Kern) — Dynamik verschieben und Position zurücksetzen. Nur der grafische Versatz entfällt, Klang und Einsatz bleiben gleich. [Quelle](https://handbook.musescore.org/basics/adjusting-elements-directly)

## Besetzung

- **MS-062 · Instrumentenkatalog** (Kern) — Für jede der 646 eindeutigen Instrument-IDs im Referenzkatalog ein äquivalentes Profil mit passender Systemzahl, Grundschlüssel und Transposition nachweisen. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/share/instruments/instruments.xml)
- **MS-063 · Reihenfolge** (Kern) — Oboe vor Flöte ziehen. Alle Noten, Taktwechsel und Instrumentenkanäle folgen ihrer jeweiligen Instrument-ID. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/instruments-and-system-markings)
- **MS-064 · Systemweite Zeichen** (Kern) — Tempo über Holzbläsern und Streichern anzeigen. Änderung an einer Wiederholung aktualisiert beide Anzeigen, die Wiedergabe erhält nur einen Tempobefehl. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/instruments-and-system-markings)
- **MS-065 · Namen und Umfang** (Kern) — Langnamen, Kurzbezeichnung und spielbaren Umfang ändern. Erste und folgende Zeilen zeigen die passenden Namen, ein Ton außerhalb des Umfangs erhält einen Hinweis. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties)
- **MS-066 · Zusatzsystem** (Kern) — Einem Klavier ein drittes unabhängiges System hinzufügen. Eine dort eingegebene Note wird nur dort gesetzt. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties)
- **MS-067 · Gekoppelte Systeme** (Kern) — Ein gekoppeltes Zweitsystem ergänzen. Tonhöhenänderung im zweiten erscheint auch im ersten und erzeugt nur einen Klang. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties)
- **MS-068 · Leere Systeme** (Kern) — Flöte schweigt in Zeile 2 und spielt in Zeile 3. Automatisch nur dort ausblenden, wo sie vollständig schweigt. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/showing-staves-only-where-needed)
- **MS-069 · Sichtbarkeit erzwingen** (Kern) — Ein leeres Klaviersystem ausdrücklich sichtbar lassen. Der globale Filter für leere Systeme greift weiterhin bei anderen Instrumenten. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/showing-staves-only-where-needed)
- **MS-070 · Instrumentenwechsel** (Kern) — Ab Takt 3 von Flöte zu Piccolo wechseln. Ab dort ändern sich Anzeige, Transposition und Klang, Takt 2 bleibt unverändert. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/mid-score-instrument-changes)
- **MS-071 · Systemtyp wechseln** (Kern) — Schlagwerk ab Takt 4 einlinig statt fünflinig zeigen und ab Takt 8 zurückwechseln. Auftakte aller betroffenen Takte bleiben synchron. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-type-change)
- **MS-072 · Klammergruppen** (Kern) — Drei Holzbläser mit eckiger Klammer und zwei Klaviersysteme mit Akkolade zusammenfassen. Neuumbruch erhält die Gruppen. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/brackets)
- **MS-073 · Verteilen** (Kern) — Vier gleichzeitige Töne auf vier Zielsysteme verteilen. In jedem System erscheint ein Ton, oben der höchste. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/implode-and-explode)
- **MS-074 · Zusammenführen** (Kern) — Zwei rhythmisch identische Einzelstimmen zu Zweiklängen vereinigen. Alle Originaltonhöhen und Einsätze sind vertreten. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/implode-and-explode)
- **MS-075 · Polyphone Zusammenführung** (Kern) — Zwei unterschiedlich rhythmisierte Systeme als getrennte Stimmen auf ein System führen. Beide Rhythmusfolgen bleiben abrufbar. [Quelle](https://handbook.musescore.org/notation/instruments-staves-and-systems/implode-and-explode)

## Auszüge

- **MS-076 · Einzelstimmen** (Kern) — Für drei Instrumente die drei zugehörigen Auszüge öffnen. Jeder zeigt seine Musik und die gemeinsamen Tempomarken. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-077 · Eigene Besetzung** (Kern) — Aus einer Orchesterpartitur Flöte und Oboe in einen gemeinsamen Auszug aufnehmen. Nur diese beiden erscheinen im Druck. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-078 · Stimmenfilter** (Kern) — Aus einem System mit Sopran und Alt nur Stimme 2 extrahieren. Sämtliche Töne der Altstimme erscheinen, kein Sopranton. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-079 · Bidirektionale Bearbeitung** (Kern) — Im Auszug einen Ton erhöhen und im Gesamtwerk löschen. Die Änderung und die Löschung erscheinen jeweils am Gegenstück. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-080 · Unabhängiger Satz** (Kern) — Im Auszug einen Systemumbruch vor Takt 6 setzen. Seitenfolge und Umbrüche der Gesamtpartitur ändern sich nicht. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-081 · Eigenschaft lösen** (Kern) — Die Position eines Texts im Auszug entkoppeln, verschieben und erneut koppeln. Die sichtbare Position folgt zuletzt wieder dem Gesamtwerk. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-082 · Stile verteilen** (Kern) — Zwei von drei Auszügen einen gemeinsamen Stil zuweisen. Nur diese beiden erben den geänderten Notenlinienabstand. [Quelle](https://handbook.musescore.org/basics/parts)
- **MS-083 · Spanner in Auszügen** (Kern) — Systemübergreifenden Bogen im Auszug kürzen, rückgängig machen, Auszug schließen und erneut öffnen. Beide Endanker sind gültig. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.8)

## Takt und Rhythmus

- **MS-084 · Takte einfügen** (Kern) — Vor Takt 3 zwei leere Takte einfügen. Der bisherige Takt 3 ist nun Takt 5 und behält seine gebundenen Objekte. [Quelle](https://handbook.musescore.org/basics/adding-and-removing-measures)
- **MS-085 · Takte anhängen** (Kern) — Drei Takte an ein Werk in 5/8 anhängen. Alle neuen Takte haben eine nominelle Länge von 5/8. [Quelle](https://handbook.musescore.org/basics/adding-and-removing-measures)
- **MS-086 · Takte entfernen** (Kern) — Zwei vollständige Takte aus der Mitte löschen. Die Folgetakte rücken in allen Instrumenten um dieselbe Zeit vor. [Quelle](https://handbook.musescore.org/basics/adding-and-removing-measures)
- **MS-087 · Teilen und verbinden** (Kern) — 4/4 nach Schlag 1 in 1/4 und 3/4 tatsächlicher Dauer teilen und wieder verbinden. Die ursprüngliche Zeitfolge wird rekonstruiert. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-properties)
- **MS-088 · Abweichende Ist-Dauer** (Kern) — Einen nominellen 3/4-Takt auf reale 2/4 kürzen. Nächster Takt beginnt nach zwei Vierteln, die Taktart bleibt 3/4. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-properties)
- **MS-089 · Auftakt** (Kern) — Ein Werk mit 1/8 Auftakt vor 4/4 anlegen. Erster Volltakt hat Nummer 1, der Auftakt beansprucht exakt eine Achtel. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/pickup-and-non-metered-measures)
- **MS-090 · Freier Takt** (Kern) — Neun Viertel ohne angezeigte Taktart setzen. Der folgende gebundene Takt beginnt nach genau diesen neun Vierteln. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/pickup-and-non-metered-measures)
- **MS-091 · Taktart wechseln** (Kern) — Ab Takt 2 von 4/4 auf 3/4 wechseln. Vorhandene Musik behält ihren Zeitwert und Überhänge werden mit Bindung fortgesetzt. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-092 · Additive Taktart** (Kern) — 7/8 als 2+2+3 gruppieren. Sieben Achtel ergeben zwei Zweierbalken und einen Dreierbalken. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-093 · Freie Darstellung** (Kern) — Funktionales 5/8 als „3+2“ über „8“ anzeigen. Umstellung auf „5“ verändert keine Einsatzzeit. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-094 · Lokale Taktart** (Kern) — In einem leeren 3/4-Takt für ein System 18/16 setzen. Achtzehn lokale Sechzehntel und drei globale Viertel enden gleichzeitig. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-095 · Traditionelle Zeichen** (Kern) — Zwischen 4/4 und C sowie 2/2 und Alla breve umschalten. Pro Paar bleibt die Zähldauer identisch. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-096 · Größe und Sichtbarkeit** (Kern) — Große Taktart gruppenweise anzeigen und in einem System ausblenden. Die betroffenen Systeme teilen weiter dasselbe Metrum. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures)
- **MS-097 · Hälse und Fähnchen** (Kern) — Eine Achtel nach unten ausrichten, Hals verlängern und auf Automatik zurückstellen. Fähnchen folgt der Halsrichtung. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/stems-and-flags)
- **MS-098 · Balken erzwingen** (Kern) — Vier Achtel zu einem Balken verbinden und vor Note 3 teilen. Es bleiben zwei Zweiergruppen. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams)
- **MS-099 · Teilbalken** (Kern) — Bei vier Sechzehnteln den zweiten Balken vor Note 3 brechen. Der erste Balken bleibt durchgehend. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams)
- **MS-100 · Pausen überbalken** (Kern) — Achtel, Achtelpause und Achtel verbinden. Ein Balken überspannt die Pause, diese bleibt stumm. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams)
- **MS-101 · Balken über Taktstrich** (Kern) — Letzte und erste Achtel benachbarter Takte zusammenbalken. Die Taktgrenze bleibt musikalisch erhalten. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams)
- **MS-102 · Balkenform** (Kern) — Neigung ändern und fächerförmigen Balken wählen. Die Außenabstände ändern sich, die notierten Dauern bleiben gleich. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams)
- **MS-103 · Rhythmus neu gruppieren** (Kern) — Einen über die Gruppengrenze reichenden Notenwert im 6/8-Takt neu aufteilen. Die Bindung erhält Dauer und Anzahl der Anschläge. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/regroup-rhythms)
- **MS-104 · Triole** (Kern) — Drei Achtel im Verhältnis 3 zu 2 setzen. Jede dauert 1/12 einer ganzen Note, die Gruppe ein Viertel. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/tuplets)
- **MS-105 · Freies Verhältnis** (Kern) — Sieben Sechzehntel auf den Platz von fünf setzen. Die Gruppe endet exakt nach 5/16. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/tuplets)
- **MS-106 · Verschachtelung** (Kern) — In einer Achteltriole einen Teil durch eine gleichmäßige Fünfergruppe ersetzen. Jeder Unterwert ist 1/60 und die äußere Gruppe bleibt 1/4. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/tuplets)
- **MS-107 · N-tolen-Darstellung** (Kern) — Zwischen Zahl, Verhältnis und versteckter Zahl umschalten sowie Klammer und Lage ändern. Abspielzeiten bleiben gleich. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/tuplets)
- **MS-108 · Taktstricharten** (Kern) — Einfachen, doppelten, gestrichelten, gepunkteten und Schlussstrich erzeugen. Jeder behält seine Form im PDF. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/barlines)
- **MS-109 · Durchgezogene Taktstriche** (Kern) — Taktstriche durch ein Klavierpaar führen und vor dem Gesangssystem enden lassen. Wechsel betrifft nur die gewählte Gruppe. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/barlines)
- **MS-110 · Taktzählung** (Kern) — Nummern alle fünf Takte setzen, einen Takt von der Zählung ausnehmen und im nächsten Satz bei 1 beginnen. Angezeigte Folge entspricht der Zählregel. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-numbering)
- **MS-111 · Ganztaktpause** (Kern) — In 7/8 die erste Stimme vollständig leeren. Eine zentrierte Ganztaktpause repräsentiert 7/8. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-and-multimeasure-rests)
- **MS-112 · Mehrtaktrasten** (Kern) — Sechs leere Takte im Auszug bündeln. Eine Probenmarke zu Beginn von Takt 4 teilt den Block in zwei Dreiergruppen. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-and-multimeasure-rests)
- **MS-113 · Mehrtaktraste brechen** (Kern) — Einen zusammengefassten Pausenblock vor einem gewählten Takt manuell aufbrechen. Die Taktzahl des Werks bleibt konstant. [Quelle](https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-and-multimeasure-rests)

## Tonhöhe

- **MS-114 · Schlüsselwechsel** (Kern) — Von Violin- zu Bassschlüssel wechseln. C4 behält seinen Klang und wandert auf die passende Hilfslinie. [Quelle](https://handbook.musescore.org/notation/pitch/clefs)
- **MS-115 · Weitere Schlüssel** (Kern) — Alt-, Tenor-, oktavierten Violin-, Schlagzeug- und TAB-Schlüssel anwenden. Der passende Schlüssel bleibt nach dem Neuladen erhalten. [Quelle](https://handbook.musescore.org/notation/pitch/clefs)
- **MS-116 · Tonartwechsel** (Kern) — D-Dur durch F-Dur ersetzen. Vorzeichen und Auflösungszeichen folgen der gewählten Anzeigeregel. [Quelle](https://handbook.musescore.org/notation/pitch/key-signatures)
- **MS-117 · Lokale Tonart** (Kern) — Nur die Oboe erhält eine lokale Vorzeichnung. Die übrigen Systeme behalten ihre bisherige Tonart. [Quelle](https://handbook.musescore.org/notation/pitch/key-signatures)
- **MS-118 · Offene und eigene Tonart** (Kern) — Atonale Signatur und anschließend eine frei zusammengesetzte Vorzeichnung einsetzen. Beide lassen sich von C-Dur unterscheiden. [Quelle](https://handbook.musescore.org/notation/pitch/key-signatures)
- **MS-119 · Klingende Ansicht** (Kern) — Geschriebenes C4 einer B-Klarinette als klingendes B3 anzeigen. Beim Umschalten ändert sich kein Audioereignis. [Quelle](https://handbook.musescore.org/notation/pitch/transposition)
- **MS-120 · Chromatische Transposition** (Kern) — C-Dur mit C4, E4, G4 um eine große Sekunde aufwärts transponieren. D-Dur mit D4, Fis4, A4 entsteht. [Quelle](https://handbook.musescore.org/notation/pitch/transposition)
- **MS-121 · Diatonische Transposition** (Kern) — In C-Dur E4 um eine diatonische Sekunde nach oben bewegen. Ergebnis ist F4 bei gleicher Vorzeichnung. [Quelle](https://handbook.musescore.org/notation/pitch/transposition)
- **MS-122 · Zieltonart** (Kern) — Eine Passage von C-Dur nach Es-Dur übertragen. Grundton und zugehörige Vorzeichnung wechseln zusammen. [Quelle](https://handbook.musescore.org/notation/pitch/transposition)
- **MS-123 · Akkord- und Grifftransposition** (Kern) — C-Dur mit Akkordsymbol und Griffbild um einen Ganzton aufwärts übertragen. Symbol und gegriffene Töne ergeben D-Dur. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-124 · Oktavierung** (Kern) — 8va, 8vb, 15ma und 15mb auf leere Bereiche anwenden, dann jeweils denselben geschriebenen Ton eingeben. Klangdifferenzen sind +12, −12, +24 und −24 Halbtöne. [Quelle](https://handbook.musescore.org/notation/pitch/octave-lines)
- **MS-125 · Notenkopfformen** (Kern) — Für einzelne Noten Kreuz, Raute, Dreieck und Schrägstrich setzen. Nach Rücksetzen ist wieder der jeweilige Standard sichtbar. [Quelle](https://handbook.musescore.org/notation/pitch/noteheads)
- **MS-126 · Notenkopfsysteme** (Kern) — Eine diatonische Tonleiter mit Formnoten und mit Buchstabenköpfen darstellen. Die acht Tonhöhen bleiben erhalten. [Quelle](https://handbook.musescore.org/notation/pitch/noteheads)
- **MS-127 · Ambitus** (Kern) — Melodie von D4 bis G5 auswerten, höchste Note zu A5 ändern und neu berechnen. Die Anzeige nennt D4 und A5. [Quelle](https://handbook.musescore.org/notation/pitch/ambitus)
- **MS-128 · Enharmonik** (Kern) — Cis4 als Des4 umschreiben. Die Tonhöhe bleibt gleich, Notenlinie und Vorzeichen ändern sich. [Quelle](https://handbook.musescore.org/notation/pitch/respell-pitches)
- **MS-129 · Bereich neu schreiben** (Kern) — Nur Takte 3–4 mit bevorzugten B-Vorzeichen umschreiben. Andere Takte und klingende Höhen bleiben unverändert. [Quelle](https://handbook.musescore.org/notation/pitch/respell-pitches)
- **MS-130 · Vorzeichen** (Kern) — Einen Ton nacheinander mit Doppelkreuz, Doppel-B, Auflösung und eingeklammertem Warnvorzeichen versehen. Notensatz unterscheidet alle Zustände. [Quelle](https://handbook.musescore.org/basics/entering-notes-and-rests)

## Ausdruck

- **MS-131 · Artikulationen** (Kern) — Akzent, Marcato, Tenuto, Staccato und Staccatissimo auf fünf aufeinanderfolgende Töne setzen. Jedes Symbol bleibt einzeln wählbar. [Quelle](https://handbook.musescore.org/notation/expressive-markings/articulations)
- **MS-132 · Kombination** (Kern) — Staccato und Tenuto auf demselben Ton kombinieren. Entfernen eines Zeichens lässt das andere bestehen. [Quelle](https://handbook.musescore.org/notation/expressive-markings/articulations)
- **MS-133 · Dynamikauswahl** (Kern) — An einer Note p wählen und durch ff ersetzen. Am Anker gibt es ein wirksames Lautstärkezeichen und einen höheren Zielwert. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-134 · Impulsdynamik** (Kern) — Auf einer gehaltenen Note fp setzen. Im Ereignisprotokoll folgt dem kräftigen Ansatz ein leiserer Verlauf. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-135 · Stimmenbezug** (Kern) — Dynamik ausdrücklich nur Stimme 2 zuweisen. Bei gleichem Instrument behält Stimme 1 ihren bisherigen Wert. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-136 · Crescendo** (Kern) — Zwischen p und f über vier Schläge eine öffnende Gabel setzen. Die Zielwerte steigen über die Strecke und erreichen f am Schlussanker. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-137 · Diminuendo** (Kern) — Zwischen ff und p eine schließende Gabel setzen und um einen Takt verlängern. Dauer der Änderung folgt dem neuen Schlussanker. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-138 · Gabeldarstellung** (Kern) — Öffnungshöhe, Neigung und Niente-Kreis ändern. Die gewählten grafischen Werte bleiben beim Seitenumbruch erhalten. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-139 · Textübergänge** (Kern) — Eine Gabel als „cresc.“ mit Verlängerungslinie anzeigen. Der dynamische Verlauf bleibt dem der Gabel gleich. [Quelle](https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins)
- **MS-140 · Haltebogen** (Kern) — Zwei gleich hohe Viertel binden. Ein Anschlag, notierte Gesamtdauer 1/2, hörbare Freigabe gemäß W10.09. [Quelle](https://handbook.musescore.org/notation/expressive-markings/slurs-and-ties)
- **MS-141 · Akkordteilbindung** (Kern) — Nur einen gemeinsamen Ton zweier Dreiklänge binden. Am zweiten Einsatz werden genau zwei Töne neu angeschlagen. [Quelle](https://handbook.musescore.org/notation/expressive-markings/slurs-and-ties)
- **MS-142 · Legatobogen** (Kern) — Drei verschiedene Töne über einen Umbruch binden. Zwei grafische Teilbögen gehören zu einem Objekt und alle drei Einsätze bleiben erhalten. [Quelle](https://handbook.musescore.org/notation/expressive-markings/slurs-and-ties)
- **MS-143 · Systemübergreifender Bogen** (Kern) — Bogen von Stimme 1 im oberen zu Stimme 2 im unteren Klaviersystem setzen. Nach Umbruch zeigt er auf dieselben zwei Noten. [Quelle](https://handbook.musescore.org/notation/expressive-markings/slurs-and-ties)
- **MS-144 · Laissez vibrer** (Kern) — Offenen Haltebogen an einem letzten Ton anfügen. Kein künstlicher Zielton und keine ungültige Verknüpfung entstehen. [Quelle](https://handbook.musescore.org/notation/expressive-markings/laissez-vibrer-ties)
- **MS-145 · Fermaten** (Kern) — Kurze, normale und lange Fermate auf drei gleich langen Tönen anwenden. Die Haltezeiten steigen in derselben Reihenfolge. [Quelle](https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses)
- **MS-146 · Fermate über Pause** (Kern) — Eine Viertelpause bei 60 Vierteln/min mit Faktor 2 verlängern. Der nächste gemeinsame Einsatz folgt nach zwei Sekunden. [Quelle](https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses)
- **MS-147 · Atemzeichen** (Kern) — Atemzeichen im Modus „gemeinsame Unterbrechung“ setzen und dessen Wiedergabepause zwischen null und positiv umschalten. Nur der positive Wert verschiebt den Folgeeinsatz. [Quelle](https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses)
- **MS-148 · Zäsur** (Kern) — Eine Zäsur von einer Sekunde zwischen zwei Akkorden in mehreren Systemen einfügen. Die zusätzliche Sekunde fällt genau einmal an. [Quelle](https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses)
- **MS-149 · Verzierungen** (Kern) — Triller, Mordent und Doppelschlag an je eine Halbe setzen. Die drei Ereignisfolgen unterscheiden sich und bleiben im Zeitfenster der Hauptnote. [Quelle](https://handbook.musescore.org/notation/expressive-markings/ornaments)
- **MS-150 · Verzierungsvorzeichen** (Kern) — Triller mit verändertem oberem Nebenton abspielen. Nur der Nebenton ändert seine Höhe. [Quelle](https://handbook.musescore.org/notation/expressive-markings/ornaments)
- **MS-151 · Arpeggio** (Kern) — Einen Dreiklang zuerst aufwärts und dann abwärts brechen. Die Anschlagsreihenfolge kehrt sich um, alle Töne erscheinen. [Quelle](https://handbook.musescore.org/notation/expressive-markings/arpeggios-and-glissandos)
- **MS-152 · Arpeggio über Systeme** (Kern) — Einen gemeinsamen Arpeggiostrich über beide Klaviersysteme ziehen. Die Anschläge aller beteiligten Töne bilden eine Folge. [Quelle](https://handbook.musescore.org/notation/expressive-markings/arpeggios-and-glissandos)
- **MS-153 · Glissando und Portamento** (Kern) — C4 nach G4 chromatisch und anschließend gleitend verbinden. Die erste Kurve enthält Halbtonstufen, die zweite einen kontinuierlichen Übergang. [Quelle](https://handbook.musescore.org/notation/expressive-markings/arpeggios-and-glissandos)
- **MS-154 · Vorschläge** (Kern) — Kurzen, langen und mehrstimmigen Vorschlag anlegen. Keiner verlängert den notierten Takt, alle bleiben an der Hauptnote. [Quelle](https://handbook.musescore.org/notation/expressive-markings/grace-notes)
- **MS-155 · Nachschläge** (Kern) — Zwei kleine Noten nach einem Hauptton anfügen. Sie stehen zwischen Hauptton und nächstem regulären Ereignis. [Quelle](https://handbook.musescore.org/notation/expressive-markings/grace-notes)
- **MS-156 · Einton-Tremolo** (Kern) — Eine Halbe mit gemessenem Sechzehntel-Tremolo versehen. Es entstehen acht regelmäßige Anschläge derselben Höhe. [Quelle](https://handbook.musescore.org/notation/expressive-markings/tremolos-and-rolls)
- **MS-157 · Zweiton-Tremolo** (Kern) — Zwei Töne mit gemessenem Tremolo verbinden. Die Folge wechselt ab und überschreitet die definierte Gesamtdauer nicht. [Quelle](https://handbook.musescore.org/notation/expressive-markings/tremolos-and-rolls)
- **MS-158 · Linien** (Kern) — Durchgezogene, gestrichelte und punktierte Linien mit Anfangs-, Fortsetzungs- und Endtext über zwei Zeilen führen. Texte erscheinen am zugehörigen Teil. [Quelle](https://handbook.musescore.org/notation/expressive-markings/other-lines)
- **MS-159 · Pfeile und Klammern** (Kern) — Textlinie mit Endpfeil und Akkordklammer anlegen, verlängern und neu umbrechen. Pfeil sitzt am letzten Abschnitt, Klammer umfasst die gewählten Noten. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-160 · Akkord in Klammern** (Kern) — Gesamten Dreiklang einklammern. Ein später ergänzter Akkordton liegt innerhalb der gemeinsamen Klammer. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-161 · Freies Symbol** (Kern) — Zeichen aus dem Musikzeichensatz an einer Note verankern. Beim Verschieben der Note bleibt der lokale Abstand erhalten. [Quelle](https://handbook.musescore.org/notation/expressive-markings/other-symbols)

## Ablauf

- **MS-162 · Wiederholung** (Kern) — Takte 2–3 von vier Takten zweimal spielen. Die Reihenfolge lautet 1, 2, 3, 2, 3, 4. [Quelle](https://handbook.musescore.org/notation/repeats/repeat-signs)
- **MS-163 · Mehrfache Wiederholung** (Kern) — Die Anzahl der Durchläufe eines Zweitakters auf drei setzen. Beide Takte erklingen je dreimal. [Quelle](https://handbook.musescore.org/notation/repeats/repeat-signs)
- **MS-164 · Volten** (Kern) — Auf gemeinsamen Takt 1 folgen Takt 2 als erstes und Takt 3 als zweites Ende. Die Folge lautet 1, 2, 1, 3. [Quelle](https://handbook.musescore.org/notation/repeats/voltas)
- **MS-165 · Mehrfachvolta** (Kern) — Die erste Klammer den Durchläufen 1 und 3, die zweite dem Durchlauf 2 zuweisen. Jeder Durchlauf nutzt das ausgewählte Ende. [Quelle](https://handbook.musescore.org/notation/repeats/voltas)
- **MS-166 · Da capo al Fine** (Kern) — Fine nach Takt 2, D.C. al Fine nach Takt 4 setzen. Die Reihenfolge lautet 1, 2, 3, 4, 1, 2. [Quelle](https://handbook.musescore.org/notation/repeats/jumps-and-markers)
- **MS-167 · Dal segno al Coda** (Kern) — Segno in 2, To Coda nach 3, D.S. al Coda nach 5 und Coda in 7 setzen. Bei acht Takten folgt 1, 2, 3, 4, 5, 2, 3, 7, 8. [Quelle](https://handbook.musescore.org/notation/repeats/jumps-and-markers)
- **MS-168 · Eigene Sprungmarke** (Kern) — Sprung auf benanntes Ziel setzen, danach das Ziel entfernen. Diagnose benennt den offenen Sprung und die Wiedergabe endet kontrolliert. [Quelle](https://handbook.musescore.org/notation/repeats/jumps-and-markers)
- **MS-169 · Bindung am Sprung** (Kern) — Haltebogen vom Stammteil in beide Volten setzen. In jedem Durchlauf bleibt nur der Anschluss der betretenen Volta aktiv. [Quelle](https://handbook.musescore.org/notation/repeats/items-across-repeats-and-jumps)
- **MS-170 · Text und Legato am Sprung** (Kern) — Melisma und Legatobogen am Wiederholungsrand teilen. Zusammengehörige Segmente bleiben im Auszug dem richtigen Anschluss zugeordnet. [Quelle](https://handbook.musescore.org/notation/repeats/items-across-repeats-and-jumps)
- **MS-171 · Warnzeichen bei Sprüngen** (Kern) — Tonart-, Taktart- und Schlüsselwechsel am Sprungziel ankündigen. Ausblenden der Voranzeige ändert die Zielvorzeichnung nicht. [Quelle](https://handbook.musescore.org/notation/repeats/changes-and-courtesies-at-repeats-and-jumps)
- **MS-172 · Faulenzer** (Kern) — Ein-, Zwei- und Viertaktwiederholung auf jeweils gleich lange Vorgänger anwenden. Abgespielte Töne entsprechen dem jeweils referenzierten Block. [Quelle](https://handbook.musescore.org/notation/repeats/measure-and-multimeasure-repeats)

## Tasten und Spezialnotation

- **MS-173 · Haltepedal** (Kern) — Pedal über zwei kurze Akkorde setzen. Der erste klingt nach Loslassen bis zur Freigabe weiter. [Quelle](https://handbook.musescore.org/idiomatic-notation/keyboard/pedal)
- **MS-174 · Pedalwechsel** (Kern) — Zwischen zwei Akkorden einen Pedalwechsel setzen. Am Wechsel endet der erste Nachklang und die Pedalwirkung beginnt erneut. [Quelle](https://handbook.musescore.org/idiomatic-notation/keyboard/pedal)
- **MS-175 · Systemwechsel** (Kern) — Mittlere Noten einer Balkengruppe in das zweite Klaviersystem versetzen. Gemeinsamer Balken und zeitliche Zuordnung bleiben erhalten. [Quelle](https://handbook.musescore.org/idiomatic-notation/keyboard/cross-staff-notation)
- **MS-176 · Akkordeon** (Kern) — Diskant- und Bassregisterzeichen setzen. Beide Symbole bleiben auch im exportierten Auszug sichtbar. [Quelle](https://handbook.musescore.org/idiomatic-notation/keyboard/accordion-notation)
- **MS-177 · Harfe** (Kern) — Alle sieben Pedale als Diagramm setzen, zu Text wechseln und wieder zurück. Die sieben Zustände sind identisch. [Quelle](https://handbook.musescore.org/idiomatic-notation/harp)
- **MS-178 · Mensuralnotation** (Kern) — Mensurzeichen und mensurale Notenköpfe verwenden. Druck zeigt die gewählten Zeichen an den korrekten Einsätzen. [Quelle](https://handbook.musescore.org/alternative-notation/mensural-notation-and-mensurstrich)
- **MS-179 · Mensurstrich** (Kern) — Taktstriche nur zwischen zwei Vokalsystemen setzen. Ein durchgehaltener Wert kann optisch über die Taktgrenze reichen. [Quelle](https://handbook.musescore.org/alternative-notation/mensural-notation-and-mensurstrich)
- **MS-180 · Schrägstriche nach Puls** (Kern) — Einen 4/4-Takt mit vier gleichmäßigen Schrägstrichen füllen. Die Begleithinweise erzeugen keine vier zusätzlichen Melodietöne. [Quelle](https://handbook.musescore.org/alternative-notation/slash-notation)
- **MS-181 · Rhythmische Schrägstriche** (Kern) — Synkope in rhythmische Schrägstriche umwandeln. Dauern und Einsatzpunkte bleiben sichtbar erhalten. [Quelle](https://handbook.musescore.org/alternative-notation/slash-notation)
- **MS-182 · Eigene Systeme** (Kern) — Benutzerdefiniertes Dreiliniensystem mit verändertem Abstand speichern und wiederverwenden. Zweite Instanz übernimmt Linienzahl und Abstand. [Quelle](https://handbook.musescore.org/alternative-notation/custom-staff-types)

## Gitarre und TAB

- **MS-183 · Tabulatur** (Kern) — Für eine sechssaitige Gitarre ein gekoppeltes TAB anlegen. Ton auf leerer hoher E-Saite steht auf Saite 1 als Bund 0. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/creating-a-tablature-staff)
- **MS-184 · Bundnummern** (Kern) — Bund 12 auf Saite 1 eingeben. Klang liegt eine Oktave über der leeren Saite, die Ziffern bilden eine einzige Bundangabe. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/entering-and-editing-tablature-notation)
- **MS-185 · Saitenwechsel** (Kern) — Gleich klingendes E4 von Saite 1 Bund 0 auf Saite 2 Bund 5 verschieben. Die Tonhöhe bleibt gleich. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/entering-and-editing-tablature-notation)
- **MS-186 · TAB-Stil** (Kern) — Zwischen reinen Bundzahlen und rhythmischer Darstellung mit Hälsen wechseln. Die Saitenzuordnung bleibt identisch. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/customizing-a-tablature-staff)
- **MS-187 · Kapodaster** (Kern) — Kapodaster am zweiten Bund setzen. Sicht zwischen gegriffener und klingender Höhe wechseln, der abgespielte Ton bleibt gleich. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/applying-capos)
- **MS-188 · Kapodaster ohne TAB-Transposition** (Kern) — Griffvereinfachung ohne Verschiebung der Bundzahlen wählen. Alle ursprünglichen TAB-Ziffern bleiben erhalten. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-189 · Scordatura** (Kern) — Tiefe E-Saite auf D stimmen. Bund 0 klingt nun D, die anderen fünf Saiten bleiben unverändert. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/alternate-string-tunings)
- **MS-190 · Griffbrettdiagramm** (Kern) — Offene und gedämpfte Saiten, Barré, Fingerziffern und Startbund setzen. Die Grafik rekonstruiert alle Angaben nach Wiederöffnung. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/fretboard-diagrams)
- **MS-191 · Griffübersicht** (Kern) — Dasselbe Griffbild an drei Stellen nutzen und Legende erzeugen. Das identische Bild erscheint in der Übersicht einmal. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/fretboard-diagram-legend)
- **MS-192 · Hammer-on und Pull-off** (Kern) — Auf einer Saite die Folge 5–7–5 mit Auf- und Abzug verbinden. Bogen und Kennzeichen zeigen die passende Richtung. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques)
- **MS-193 · Gitarrenslide** (Kern) — Auf- und Abwärts-Slide mit veränderlichen Endpunkten setzen. Die Linie folgt beim Verschieben der jeweiligen Zielnote. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques)
- **MS-194 · Flageolett** (Kern) — Natürliches und künstliches Flageolett auf einem gekoppelten System eintragen. Beide bleiben als verschiedene Techniken erkennbar. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques)
- **MS-195 · Barré und Tremolohebel** (Kern) — Barrélinie über zwei Griffe und Hebelzeichen über einer Note setzen. Nur die Linie spannt beide Griffe. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques)
- **MS-196 · Bending** (Kern) — Halb- und Ganztonbending mit Rückführung setzen. Tonhöhenkurve erreicht +100 bzw. +200 Cent und endet bei 0. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-bends)
- **MS-197 · Vorziehen** (Kern) — Vorgezogenen Ganzton mit Rückführung eintragen. Die Kurve startet 200 Cent über der Grundhöhe. [Quelle](https://handbook.musescore.org/idiomatic-notation/guitar/guitar-bends)
- **MS-198 · Dive** (Kern) — Abwärtsbewegung des Tremolohebels mit Rückkehr anlegen. Standardnotation und TAB zeigen das Ereignis, die Klanghöhe kehrt zum Startwert zurück. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)

## Schlagwerk

- **MS-199 · Pad-Eingabe** (Kern) — Bassdrum und Hi-Hat am selben Schlag setzen. Beide bleiben mit eigenem Notenkopf, Platz und Klang anwählbar. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/inputting-percussion-notation)
- **MS-200 · MIDI-Schlagzeug** (Kern) — Ein Gerät mit zwei den Trommeln zugeordneten Tasten nutzen. Beide Eingaben erzeugen die gespeicherten Instrumente. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/inputting-percussion-notation)
- **MS-201 · Pad-Layout** (Kern) — Zwei Pads tauschen, Spaltenzahl ändern, Layout speichern und erneut laden. Positionen und Mausklickziele stimmen überein. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/customizing-the-percussion-panel)
- **MS-202 · Pad-Ansicht** (Kern) — Zwischen Namen und Notenvorschau wechseln. Ein Klick an derselben Stelle löst dasselbe Instrument aus. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/customizing-the-percussion-panel)
- **MS-203 · Eigenes Set** (Kern) — Ein Instrument mit eigener Linienposition, Stimme, Halsrichtung, Notenkopf und Taste definieren. Erneute Eingabe nutzt alle gesetzten Merkmale. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/percussion-kit-customization)
- **MS-204 · Wirbel und Diddles** (Kern) — Schlagfolge mit gemessenem Wirbel und Doppelschlag versehen. Beide Techniken bleiben im PDF getrennt zu erkennen. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/other-percussion-notation)
- **MS-205 · Handsatz** (Kern) — R und L sowie Pedallinie an Schlagzeugnoten setzen. Die Beschriftungen bleiben auch nach Zeilenwechsel zugeordnet. [Quelle](https://handbook.musescore.org/idiomatic-notation/percussion/other-percussion-notation)

## Text und Harmonie

- **MS-206 · Textbearbeitung** (Kern) — Text eingeben, Teilwort markieren, ersetzen, Zeilenumbruch setzen und zurückgehen. Das ersetzte Wort erscheint nur einmal. [Quelle](https://handbook.musescore.org/text/entering-and-editing-text)
- **MS-207 · Musiksymbole im Text** (Kern) — Notenglyphe und Sonderzeichen in eine Tempobeschriftung einsetzen. Kopieren und Einfügen erhält beide Zeichen. [Quelle](https://handbook.musescore.org/text/entering-and-editing-text)
- **MS-208 · Gemischte Formatierung** (Kern) — Einen Text mit kursivem Wort, fetter Zahl und hochgestelltem Zusatz anlegen. Nach Wiederöffnung bleiben drei getrennte Auszeichnungen. [Quelle](https://handbook.musescore.org/text/formatting-text)
- **MS-209 · Ausrichtung** (Kern) — Eine linksbündige Textspalte mittig auf der Seite verankern. Die Zeilen teilen ihre linke Kante, die Spalte bleibt zentriert. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-210 · Zeichengröße im Text** (Kern) — Ein eingebettetes Notensymbol skalieren. Schriftgrad der benachbarten Wörter und ihr Inhalt bleiben konstant. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-211 · Anführungszeichen** (Kern) — Gerade Zeichen bei der Eingabe typografisch ersetzen. Ein Rückgängig stellt die geraden Zeichen wieder her, der Inhalt bleibt bestehen. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-212 · Systemtext** (Kern) — Eine Anweisung nur für die Oboe anlegen. Sie erscheint im Oboenauszug und fehlt im Flötenauszug. [Quelle](https://handbook.musescore.org/text/staff-system-and-expression-text)
- **MS-213 · Partiturtext** (Kern) — Globale Spielanweisung in der Partitur setzen. In jedem zugehörigen Auszug erscheint sie genau einmal. [Quelle](https://handbook.musescore.org/text/staff-system-and-expression-text)
- **MS-214 · Ausdruckstext** (Kern) — „dolce“ direkt neben einem p setzen und die gemeinsame Grundlinie prüfen. Die Worte bleiben getrennt editierbar. [Quelle](https://handbook.musescore.org/text/staff-system-and-expression-text)
- **MS-215 · Silben** (Kern) — „Son-ne“ zwei aufeinanderfolgenden Noten zuordnen. Dazwischen steht ein Trennstrich, jede Silbe besitzt einen eigenen Anker. [Quelle](https://handbook.musescore.org/text/lyrics)
- **MS-216 · Mehrere Strophen** (Kern) — Zwei Strophen unter dieselbe Melodie schreiben. Eine Korrektur in Strophe 2 verändert Strophe 1 nicht. [Quelle](https://handbook.musescore.org/text/lyrics)
- **MS-217 · Melisma** (Kern) — Eine Silbe über vier Noten einschließlich eines Zeilenumbruchs verlängern. Die Linie folgt bis zum letzten zugehörigen Ton. [Quelle](https://handbook.musescore.org/text/lyrics)
- **MS-218 · Silbenlinien justieren** (Kern) — Bindestrich und Melismenlinie einzeln anwählen und verschieben. Weder Silbeninhalt noch Notenzuordnung ändern sich. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-219 · Liedtext einfügen** (Kern) — Eine vorbereitete Folge von vier durch Leerzeichen getrennten Silben einsetzen. Nach vier Fortschritten liegt je eine Silbe auf vier Noten. [Quelle](https://handbook.musescore.org/text/lyrics)
- **MS-220 · Fingersatz** (Kern) — Dreiklang mit 1, 3 und 5 versehen. Änderung der mittleren Ziffer betrifft nur den mittleren Ton. [Quelle](https://handbook.musescore.org/text/fingering)
- **MS-221 · Gitarrenfingersatz** (Kern) — Linke Hand, rechte Hand und Saitennummer am selben Ton ergänzen. Drei Rollen bleiben unabhängig einstellbar. [Quelle](https://handbook.musescore.org/text/fingering)
- **MS-222 · Akkordsyntax** (Kern) — Cmaj7, Dm7, G7(♭9) und C/E eingeben. Grundton, Struktur, Alteration und abweichender Basston sind getrennt erkennbar. [Quelle](https://handbook.musescore.org/text/chord-symbols)
- **MS-223 · Akkordstopp** (Kern) — Nach einem gehaltenen C-Dur-Symbol „N.C.“ setzen. Die Begleitung endet genau am zweiten Anker. [Quelle](https://handbook.musescore.org/text/chord-symbols)
- **MS-224 · Akkorde aussetzen** (Kern) — C/E als Noten realisieren. Tiefster Ton ist E, die Tonklassen C, E und G sind vertreten. [Quelle](https://handbook.musescore.org/text/chord-symbols)
- **MS-225 · Stufenanalyse** (Kern) — Die Folge I, ii⁶, V⁷, I als römische Analyse unterbringen. Groß- und Kleinschreibung und Hochstellung bleiben erhalten. [Quelle](https://handbook.musescore.org/text/chord-symbols)
- **MS-226 · Nashville-System** (Kern) — In C-Dur die Stufen 1, 4 und 5 eingeben. Bei Zieltonart D-Dur bleiben Zahlen gleich und werden als D, G, A interpretiert. [Quelle](https://handbook.musescore.org/text/chord-symbols)
- **MS-227 · Generalbass** (Kern) — Die Ziffern 6 und 4 übereinander mit Vorzeichen und Verlängerung setzen. Die Spalte bleibt am Basston verankert. [Quelle](https://handbook.musescore.org/text/figured-bass)
- **MS-228 · Probenmarken** (Kern) — A und B erzeugen, dazwischen eine Marke einschieben und neu ordnen. Die Folge lautet A, B, C und stimmt in allen Auszügen. [Quelle](https://handbook.musescore.org/text/rehearsal-marks)
- **MS-229 · Kolumnentitel** (Kern) — Werkname, Auszugsname und Seitenzahl für gerade und ungerade Seiten getrennt setzen. Erste Seite auf Wunsch aussparen. [Quelle](https://handbook.musescore.org/text/header-and-footer)
- **MS-230 · Textblöcke** (Kern) — Mehrzeilige Strophen außerhalb der Notensysteme anfügen. Änderungen am letzten Notentakt überschreiben den Block nicht. [Quelle](https://handbook.musescore.org/text/text-blocks)

## Satz und Druck

- **MS-231 · Papierformat** (Kern) — A4 hoch und Letter quer einstellen. PDF-Seitengrößen entsprechen 210 × 297 mm und 11 × 8,5 Zoll. [Quelle](https://handbook.musescore.org/formatting/page-layout-concepts)
- **MS-232 · Notengröße** (Kern) — Notenlinienabstand um 10 % vergrößern. Systeme und musikalische Zeichen skalieren proportional, die Papiergröße bleibt konstant. [Quelle](https://handbook.musescore.org/formatting/score-size-and-spacing)
- **MS-233 · Ränder** (Kern) — Innenrand 20 mm und Außenrand 12 mm im beidseitigen Satz setzen. Gerade und ungerade Seiten spiegeln die Satzspiegel. [Quelle](https://handbook.musescore.org/formatting/score-size-and-spacing)
- **MS-234 · Kollisionen** (Kern) — Liedtext, Gabel und tiefe Hilfslinien auf engem Raum setzen. Bei aktivierter Automatik überdecken sich ihre sichtbaren Konturen nicht. [Quelle](https://handbook.musescore.org/formatting/positioning-of-elements)
- **MS-235 · Lokale Ausnahme** (Kern) — Automatische Platzierung eines Texts deaktivieren und ihn bewusst verschieben. Nach Umbruch bleibt der relative Versatz erhalten. [Quelle](https://handbook.musescore.org/formatting/positioning-of-elements)
- **MS-236 · Ausrichten** (Kern) — Drei Dynamiken desselben Systems auf eine Basislinie bringen. Spätere Korrektur eines Zeichens beeinträchtigt die übrigen nicht. [Quelle](https://handbook.musescore.org/formatting/positioning-of-elements)
- **MS-237 · Systemumbruch** (Kern) — Nach Takt 4 eine neue Zeile erzwingen. Takt 5 bleibt trotz vergrößerter Seitenbreite erster Takt der Folgezeile. [Quelle](https://handbook.musescore.org/formatting/systems-and-horizontal-spacing)
- **MS-238 · Zeile sperren** (Kern) — Takte 5–8 in einer Zeile sperren und Nachbartakt verlängern. Die gesperrte Gruppe bleibt zusammen oder meldet Platzmangel. [Quelle](https://handbook.musescore.org/formatting/systems-and-horizontal-spacing)
- **MS-239 · Horizontaler Platz** (Kern) — Raum vor einer Note und Dehnung eines Takts separat erhöhen. Nach Zurücksetzen stimmen die ursprünglichen Abstände wieder. [Quelle](https://handbook.musescore.org/formatting/systems-and-horizontal-spacing)
- **MS-240 · Seitenumbruch** (Kern) — Seite nach Takt 8 beenden. Im PDF beginnt die Folge auf einer neuen Seite. [Quelle](https://handbook.musescore.org/formatting/pages-and-vertical-spacing)
- **MS-241 · Abstandhalter** (Kern) — Abstand zwischen zwei Systemen erhöhen. Die vorgegebene Untergrenze bleibt auch bei dichtem Umbruch erhalten. [Quelle](https://handbook.musescore.org/formatting/pages-and-vertical-spacing)
- **MS-242 · Vertikale Verteilung** (Kern) — Drei Zeilen auf einer Seite ausgleichen. Die Abstände folgen dem gewählten Verteilungsmodus und überschreiten keine festgelegte Obergrenze. [Quelle](https://handbook.musescore.org/formatting/pages-and-vertical-spacing)
- **MS-243 · Akkoladentrenner** (Kern) — Trenner zwischen zwei Orchesterzeilen skalieren und versetzen. Die Änderung bleibt im Druck erhalten. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-244 · Rahmen** (Kern) — Vertikalen, horizontalen und Textrahmen einfügen. Jeder belegt den angegebenen Raum und lässt sich unabhängig entfernen. [Quelle](https://handbook.musescore.org/formatting/using-frames-for-additional-content)
- **MS-245 · Bilder** (Kern) — PNG, JPEG und SVG im Rahmen sowie an einer Note platzieren. Nach Verschieben der Quelldateien bleiben eingebettete Bilder sichtbar. [Quelle](https://handbook.musescore.org/formatting/working-with-images)
- **MS-246 · Bildskalierung** (Kern) — Bild proportional auf die halbe Breite setzen und in eine Palette übernehmen. Erneutes Platzieren behält das Seitenverhältnis. [Quelle](https://handbook.musescore.org/formatting/working-with-images)
- **MS-247 · Mehrere Sätze** (Kern) — Neuen Satz mit eigenem Titel, erster Taktnummer 1 und einstellbarer Zwischenpause anlegen. Das vorherige Satzende bleibt erhalten. [Quelle](https://handbook.musescore.org/formatting/using-sections-for-multiple-movements-or-songs)
- **MS-248 · Musikschrift** (Kern) — Zu einer zweiten geeigneten Musikschrift wechseln. Notenköpfe, Hälse und Fähnchen sind neu gesetzt und weiterhin verbunden. [Quelle](https://handbook.musescore.org/appendix/music-fonts)
- **MS-249 · Druckauswahl** (Kern) — Im Druckdialog Seiten 2–3 eines Auszugs auswählen. Der Druckauftrag enthält ausschließlich diese beiden Seiten in richtiger Reihenfolge. [Quelle](https://handbook.musescore.org/navigation/the-user-interface)

## Tempo und Transport

- **MS-250 · Metronomwert** (Kern) — Punktierte Viertel = 60 im 6/8-Takt setzen. Der vollständige Takt dauert zwei Sekunden ohne weitere Modifikatoren. [Quelle](https://handbook.musescore.org/text/tempo-markings)
- **MS-251 · Ritardando** (Kern) — Über vier Viertel linear von 120 auf 60 verlangsamen. Dauer der Strecke beträgt 4 × ln(2) Sekunden vor Rundung. [Quelle](https://handbook.musescore.org/text/tempo-markings)
- **MS-252 · Accelerando** (Kern) — Über vier Viertel linear von 60 auf 120 beschleunigen. Viertelabstände nehmen ab und der Zielwert wird am Ende erreicht. [Quelle](https://handbook.musescore.org/text/tempo-markings)
- **MS-253 · Tempo zurücknehmen** (Kern) — Nach Ritardando „a tempo“ setzen. Der vorherige Wert wird wieder aktiv, „Tempo primo“ setzt das Satzanfangstempo. [Quelle](https://handbook.musescore.org/text/tempo-markings)
- **MS-254 · Metrische Modulation** (Kern) — Viertel alt gleich punktierte Viertel neu anlegen. Bei zuvor 80 Vierteln/min gilt danach 120 Viertel/min. [Quelle](https://handbook.musescore.org/text/tempo-markings)
- **MS-255 · Transport** (Kern) — Ab Mitte des Stücks starten, pausieren und fortsetzen. Position bleibt beim Pausieren stehen und läuft am selben Punkt weiter. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)
- **MS-256 · Auswahl als Start** (Kern) — Beim Abspielen eine andere Note wählen und ab letzter Auswahl starten. Die Wiedergabe beginnt an deren Einsatz. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-257 · Bereichsschleife** (Kern) — Zwei Takte als Schleife abspielen. Dreimal denselben Anfang und dasselbe Ende ohne fortklingende Resttöne nach Stopp prüfen. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)
- **MS-258 · Wiederholungen umgehen** (Kern) — Einen Zweitakter mit Wiederholung bei abgeschalteter Sprungauswertung abspielen. Beide Takte erklingen je einmal. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)
- **MS-259 · Übetempo** (Kern) — Bei 120 Vierteln/min den Faktor auf 50 % stellen. Ein 4/4-Takt dauert vier Sekunden, die Druckangabe bleibt 120. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)
- **MS-260 · Vorzählen und Klick** (Kern) — Bei 4/4 einen Takt vorzählen. Vor dem ersten Ton sind vier Schläge hörbar, der erste ist hervorgehoben. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)
- **MS-261 · Swing** (Kern) — Achtelpaar explizit mit Verhältnis 2 zu 1 abspielen. Der zweite Einsatz liegt bei zwei Dritteln des unveränderten Viertels. [Quelle](https://handbook.musescore.org/sound-and-playback/swing-playback)
- **MS-262 · Abspielcursor** (Kern) — Bei einem Zeilenwechsel folgt die Ansicht dem aktiven Einsatz, ohne die vorherige Bearbeitungsauswahl zu ersetzen. [Quelle](https://handbook.musescore.org/sound-and-playback/playback-controls)

## Klang

- **MS-263 · Kanalzüge** (Kern) — Zwei Instrumente getrennt pegeln und im Panorama verteilen. Nur der jeweils adressierte Kanal erhält die neue Einstellung. [Quelle](https://handbook.musescore.org/sound-and-playback/mixer)
- **MS-264 · Solo und Stumm** (Kern) — Zwei von drei Kanälen solo schalten und einen davon stummschalten. Nur der andere Solokanal erklingt. [Quelle](https://handbook.musescore.org/sound-and-playback/mixer)
- **MS-265 · Master** (Kern) — Summenpegel absenken. Beide Testinstrumente werden gleichermaßen leiser, ihre individuellen Regler ändern sich nicht. [Quelle](https://handbook.musescore.org/sound-and-playback/mixer)
- **MS-266 · Effektkette** (Kern) — Zwei Effekte nacheinander einsetzen und einen überbrücken. Klangpfad und gespeicherte Reihenfolge bleiben unterscheidbar. [Quelle](https://handbook.musescore.org/sound-and-playback/mixer)
- **MS-267 · Aux-Send** (Kern) — Zwei Instrumente auf denselben Hallbus senden, einen Send auf null setzen. Nur der andere speist den Nachhall. [Quelle](https://handbook.musescore.org/sound-and-playback/mixer)
- **MS-268 · Klangsuche** (Kern) — Im Mixer nach Instrument und Effekt suchen. Treffer lassen sich mit Tastatur wählen und dem aktuellen Kanal zuordnen. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-269 · SoundFonts** (Kern) — Eine SF2- und eine SF3-Bank laden, Programme wechseln und neu öffnen. Bank, Programm und Kanal werden reproduziert. [Quelle](https://handbook.musescore.org/sound-and-playback/soundfonts)
- **MS-270 · Samplebibliothek** (Extern) — Eine lokale dynamische Streicherbank mit arco und pizzicato laden und beide Techniken hörbar umschalten. Keine anbieterspezifischen Dateien voraussetzen. [Quelle](https://handbook.musescore.org/sound-and-playback/musesounds)
- **MS-271 · Online-Klang** (Extern) — Externen Klanganbieter abschalten. Die lokale Ersatzbank übernimmt mit sichtbarem Hinweis und erhält Rhythmus, Dynamik und Spieltechnik. [Quelle](https://handbook.musescore.org/sound-and-playback/musesounds/online-sounds)
- **MS-272 · Klangmarke** (Kern) — Pizzicato ab Takt 3 und arco ab 5 setzen. Direkter Start in Takt 4 verwendet sofort Pizzicato. [Quelle](https://handbook.musescore.org/sound-and-playback/sound-flags)
- **MS-273 · Mehrere Klangoptionen** (Kern) — Dämpfung und Spieltechnik an einer Marke kombinieren und deren Drucktext verbergen. Der Klangzustand bleibt wirksam. [Quelle](https://handbook.musescore.org/sound-and-playback/sound-flags)
- **MS-274 · VST3-Instrument** (Kern) — Auf allen drei Zielsystemen ein freies VST3-Testinstrument laden. Eine gespielte Note erzeugt Audio, der Zustand überlebt Speichern. [Quelle](https://handbook.musescore.org/sound-and-playback/working-with-vst-and-vsti)
- **MS-275 · VST3-Effekt** (Kern) — Effekt mit verändertem Parameter laden, umgehen und erneut aktivieren. Der geänderte Wert wird wieder wirksam. [Quelle](https://handbook.musescore.org/sound-and-playback/working-with-vst-and-vsti)
- **MS-276 · Windows-Audio** (Kern) — Bei installiertem ASIO-Treiber ein 256-Frame-Gerät auswählen und tatsächliche Gerätegröße melden. Ohne ASIO funktioniert die Standardausgabe. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-277 · MIDI-Maschinensteuerung** (Kern) — Mit aktiviertem MMC einen Ortswechsel eines kompatiblen Plug-ins empfangen. Anzeiger und Wiedergabe springen zum empfangenen Zeitpunkt. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-278 · Gerätewahl** (Kern) — Zwei MIDI-Eingänge verbinden und einen aktivieren. Nur dessen Noten landen in der Eingabe, Trennen erzeugt keine hängenden Töne. [Quelle](https://handbook.musescore.org/sound-and-playback/working-with-midi)
- **MS-279 · Stimmung** (Kern) — Referenzton von 440 auf 442 Hz ändern und eine ungleichstufige Stimmung wählen. Frequenz von a′ und abweichende Intervallwerte werden messbar. [Quelle](https://handbook.musescore.org/customization/plugins)

## Dateien

- **MS-280 · Lokales Projekt** (Kern) — Projekt mit Bildern und zwei Auszügen offline als Paket speichern und auf einem zweiten Rechner öffnen. Musik und eingebettete Ressourcen bleiben erhalten. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-281 · Offener Projektordner** (Kern) — Projekt unkomprimiert ablegen und wieder einlesen. Nach Abgleich der logischen IDs stimmt das Ergebnis mit dem komprimierten Projekt überein. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-282 · MSCZ lesen** (Kern) — Referenzstück aus 4.7.8 mit zwei Stimmen, Bogen, Text und Bild als MSCZ laden. Musik und Verknüpfungen bleiben erhalten, jede Abweichung wird benannt. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-283 · MSCX lesen** (Kern) — Unkomprimierten Referenzordner öffnen. Hauptdatei, mitgelieferte Stile und eingebettete Bildverweise werden gemeinsam aufgelöst. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-284 · Austausch mit MuseScore** (Kern) — Ein kurzes Stück als MSCZ und MSCX zur Weiterarbeit ausgeben. Beide Varianten in 4.7.8 erneut laden und Tonfolge, Takte, Texte und Auszüge vergleichen. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-285 · Frühere Projekte** (Kern) — Ein Werk aus 3.x öffnen. Die ursprüngliche Datei bleibt unberührt, Migrationseffekte werden vor dem Speichern aufgelistet. [Quelle](https://handbook.musescore.org/appendix/upgrade-from-musescore-3.x)
- **MS-286 · Ältere Schlagwerkprofile** (Kern) — Ein vormals auf MDL beruhendes Set öffnen. Jede Schlagposition ist einem lokalen Klang zugeordnet oder einzeln als fehlend markiert. [Quelle](https://handbook.musescore.org/appendix/changes-for-mdl-percussion)
- **MS-287 · MusicXML 4.0** (Kern) — Eine Datei mit zwei Stimmen, Quintole, Text, Gabel und Überbindung importieren und erneut exportieren. Vergleich aller Anker und rationalen Dauern. [Quelle](https://handbook.musescore.org/file-management/working-with-musicxml-files)
- **MS-288 · MXL** (Kern) — Dasselbe Werk komprimiert und unkomprimiert austauschen. Beide Fälle ergeben nach Import derselben Quelle dieselbe musikalische Struktur. [Quelle](https://handbook.musescore.org/file-management/working-with-musicxml-files)
- **MS-289 · Umbruchoptionen** (Kern) — Eine Datei zweimal einlesen, einmal mit und einmal ohne importierte Umbrüche. Nur die erste Fassung behält die manuellen Umbrüche. [Quelle](https://handbook.musescore.org/file-management/working-with-musicxml-files)
- **MS-290 · Import bereinigen** (Kern) — Erzwungene Hälse, Textverschiebungen und Anfangsabstände einzeln zurücksetzen. Nur die jeweils gewählte Klasse ändert sich. [Quelle](https://handbook.musescore.org/file-management/working-with-musicxml-files)
- **MS-291 · MEI Basic** (Kern) — Ein zweistimmiges MEI-Basic-Stück mit Schlüssel und Dynamik importieren, exportieren und gegen das festgelegte Schema validieren. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-292 · MIDI-Datei importieren** (Kern) — Standard-MIDI-Dateien der Typen 0 und 1 mit Tempoänderung einlesen. Kanal, Einsatz, quantisierte Länge und Tempo sind prüfbar. [Quelle](https://handbook.musescore.org/file-management/opening-and-saving-scores)
- **MS-293 · MIDI-Datei exportieren** (Kern) — Wiederholung, Pedal, Tempowechsel und zwei Instrumente ausgeben. Ein unabhängiger MIDI-Leser findet alle resultierenden Ereignisse in Spielreihenfolge. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-294 · Karaoke-MIDI** (Kern) — KAR-Datei mit Gesangstext einlesen. Silben werden den passenden musikalischen Zeitpunkten zugewiesen. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-295 · Guitar Pro** (Kern) — Je eine Datei GTP, GP3, GP4, GP5, GPX und GP einlesen. Sechs Saiten, Stimmung, Bundfolge und angegebene Effekte pro Datei vergleichen. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-296 · Power Tab** (Kern) — PTB-Testdatei mit zwei Gitarren öffnen. Beide Besetzungen und die vereinbarten Bundfolgen sind vorhanden. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-297 · Capella** (Kern) — CAP- und CAPX-Datei mit zwei Stimmen einlesen. Beide Stimmen und die jeweilige Taktfolge bleiben erhalten. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-298 · Overture und Score Writer** (Kern) — Eine OVE- und eine SCW-Datei der Generation 3 oder 4 laden. Anzahl der Takte und ersten acht Einsatzhöhen je Stimme abgleichen. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-299 · Bagpipe Music Writer** (Kern) — BWW-Datei mit Vorschlagsfigur einlesen. Haupttöne und Vorschläge bleiben unterscheidbar. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-300 · Band-in-a-Box** (Kern) — MGU mit Melodie und SGU mit Akkorden laden. Vorhandene Melodie und Harmonie werden den richtigen Takten zugeordnet. [Quelle](https://musescore.org/en/handbook/3/file-formats)
- **MS-301 · MuseData** (Kern) — MuseData-Notendatei von gleichnamigem Markdown unterscheiden. Im Musikfall werden Takt und Tonereignisse extrahiert. [Quelle](https://musescore.org/en/handbook/3/file-formats)

## Ausgabe

- **MS-302 · PDF** (Kern) — Zwei Seiten mit Musikschrift und Text ausgeben. Seitenzahl, Ränder und Zeichen bleiben bei starker Vergrößerung korrekt. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-303 · Auszugspakete** (Kern) — Gesamtwerk und zwei Auszüge einmal getrennt und einmal kombiniert als PDF ausgeben. Drei Dateien bzw. eine Datei mit gleicher Seitenfolge entstehen. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-304 · SVG** (Kern) — Eine Seite als SVG exportieren. Öffnen auf einem System ohne installierte Musikschrift zeigt alle Notenköpfe und Vorzeichen. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-305 · PNG** (Kern) — Eine 25,4 mm breite Auswahl bei 300 dpi ohne Rand und mit transparentem Grund ausgeben. Das Ergebnis ist 300 Pixel breit. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-306 · Musikbraille** (Kern) — Zwei Systeme als BRF ausgeben. ASCII-Zeichen und taktweise übereinstimmende Spalten für beide Systeme sind überprüfbar. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-307 · WAV** (Kern) — Dasselbe Werk als lineares PCM mit 16 und 24 Bit exportieren. Ein unabhängiger Leser meldet jeweils richtige Bittiefe und Abtastrate. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.0)
- **MS-308 · FLAC** (Kern) — Trockenen Testton als FLAC und gleich quantisiertes PCM ausgeben. Dekodierte Abtastwerte stimmen bei abgeschaltetem Dither überein. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-309 · MP3** (Kern) — Einen Testmix als MP3 ausgeben. Nach Korrektur der Encoderverzögerung stimmen erster Einsatz und Kanalzuordnung. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-310 · OGG** (Kern) — Ogg-Vorbis-Datei exportieren. Container, Codec und Kanalzahl sind lesbar, der letzte Akkord endet vollständig. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-311 · AAC** (Kern) — Stereo-Testmix als AAC exportieren. Unabhängiger Decoder gibt beide Testkanäle in korrekter Zuordnung wieder. [Quelle](https://handbook.musescore.org/file-management/file-export)
- **MS-312 · MP4** (Kern) — Scrollende Partitur mit Ton als MP4 rendern. Beim Taktwechsel nach einer Wiederholung liegen Cursor und Audio höchstens ein Videobild auseinander. [Quelle](https://handbook.musescore.org/video/exporting-video)
- **MS-313 · Videokomponente** (Kern) — Fehlende Videokomponente vor Renderbeginn melden. Lokaler Audio- und Grafikexport bleibt möglich, nach Konfiguration ist MP4 erneut wählbar. [Quelle](https://handbook.musescore.org/video/installing-ffmpeg)

## Externe Arbeitsweisen

- **MS-314 · Notenscan** (Extern) — Eigene klare Einseiter als PDF, PNG und JPEG in einen Erkennungsweg geben. Die Vorschau zeigt vier editierbare Takte und markiert unsichere Lesarten. [Quelle](https://handbook.musescore.org/file-management/convert-a-file)
- **MS-315 · Audiotranskription** (Extern) — Einstimmige Viertelfolge als WAV, FLAC und MP3 über einen Transkriptionsweg konvertieren. Die Vorschau enthält die erwarteten vier editierbaren Tonhöhen. [Quelle](https://handbook.musescore.org/file-management/convert-a-file)
- **MS-316 · Videotranskription** (Extern) — Eine freigegebene eigene Videoquelle mit einstimmiger Tonspur als lokale Datei verarbeiten. Ergebnis wie beim Audiofall, keine verdeckte Übertragung. [Quelle](https://github.com/musescore/MuseScore/releases/tag/v4.7.6)
- **MS-317 · Partitur teilen** (Extern) — Eine private, exportierbare Freigabekopie mit Titel, Vorschaubild, Partitur und optionalem Ton erzeugen. Veröffentlichung erfordert separate Zielwahl und Bestätigung. [Quelle](https://handbook.musescore.org/file-management/publish-to-musescore.com)
- **MS-318 · Audiomix teilen** (Extern) — Audiokopie mit Werkangaben für eine ausgewählte Plattform bereitstellen. Abbruch vor dem Senden überträgt keine Inhalte. [Quelle](https://handbook.musescore.org/file-management/share-on-audio.com)

## Anpassung

- **MS-319 · Sprachen** (Kern) — Zwischen Deutsch und Englisch wechseln. Menütexte und Suche passen sich an, die eigenen Liedtexte bleiben unverändert. [Quelle](https://handbook.musescore.org/customization/language)
- **MS-320 · Farbschema** (Kern) — Zwischen Hell, Dunkel und System wechseln. Bei Dunkel ist weißes Papier optional, exportierte Druckfarben bleiben unverändert. [Quelle](https://handbook.musescore.org/customization/appearance)
- **MS-321 · Werkzeugleisten** (Kern) — Eine selten verwendete Aktion ausblenden und wieder einblenden. Die Aktion bleibt durchgehend in der Befehlssuche erreichbar. [Quelle](https://handbook.musescore.org/customization/toolbars-and-windows)
- **MS-322 · Abgedockte Fenster** (Kern) — Den Mixer auf einen zweiten Monitor ziehen und diesen trennen. Alle Bedienelemente sind danach auf dem Hauptschirm erreichbar. [Quelle](https://handbook.musescore.org/customization/toolbars-and-windows)
- **MS-323 · Eigene Vorlagen** (Kern) — Leere Bandbesetzung mit Namen und Stimmenauszügen speichern. Zwei neue Werke daraus bleiben voneinander und von der Vorlage unabhängig. [Quelle](https://handbook.musescore.org/customization/templates-and-styles)
- **MS-324 · Stil speichern** (Kern) — Musikgröße, Textstil und Linienbreiten in ein zweites Werk übernehmen. Dessen Besetzung und Notenfolge ändern sich nicht. [Quelle](https://handbook.musescore.org/customization/templates-and-styles)
- **MS-325 · Eigene Palette** (Kern) — Drei häufige Zeichen, darunter ein selbst erstelltes, in eine neue Palette legen, sortieren und erneut laden. Reihenfolge und Eigenschaften bleiben erhalten. [Quelle](https://handbook.musescore.org/customization/palettes)
- **MS-326 · Arbeitsbereiche** (Kern) — Arbeitsbereiche zum Eingeben und Mischen mit unterschiedlichen Panels speichern. Wechsel verändert weder Musik noch Undo-Verlauf. [Quelle](https://handbook.musescore.org/customization/workspaces)
- **MS-327 · Tastenbelegung** (Kern) — Einen belegten Befehl einer anderen Taste zuweisen. Konflikte werden vor dem Speichern gemeldet und der Export lässt sich wieder importieren. [Quelle](https://handbook.musescore.org/customization/keyboard-shortcuts)
- **MS-328 · Voreinstellungen** (Kern) — Autosicherung, Eingabevorschau und Standardordner ändern. Nach Neustart gelten alle drei Vorgaben weiterhin. [Quelle](https://handbook.musescore.org/customization/preferences)
- **MS-329 · Werkseinstellungen** (Kern) — Einstellungen nach bestätigter Rücksetzung neu laden. Benutzerwerke, gesicherte eigene Vorlagen und Sicherungsstände bleiben erhalten. [Quelle](https://handbook.musescore.org/support/revert-to-factory-settings)
- **MS-330 · Hilfe** (Kern) — Kontexthilfe zu einer markierten Triole öffnen. Der zugehörige lokale Artikel ist ohne Netz erreichbar. [Quelle](https://handbook.musescore.org/support/getting-help)

## Erweiterungen

- **MS-331 · Verwaltung** (Kern) — Eine Test-Erweiterung installieren, aktivieren, deaktivieren und aktualisieren. Nur die aktivierte Version stellt den Befehl bereit. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-332 · Noten färben** (Kern) — Tonklassen einer Auswahl unterschiedlich einfärben. Bei Rückgängig kehren sämtliche Originalfarben zurück. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-333 · Warnvorzeichen ergänzen** (Kern) — Nach Fis vor einem Taktstrich ein freiwilliges Auflösungszeichen am folgenden F setzen. Der Klang des F bleibt gleich. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-334 · LilyPond-Liedtexte** (Kern) — Silbentrennung und Melisma aus LilyPond-Liedtext übernehmen und zurückgeben. Die Silbengrenzen bleiben erhalten. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-335 · Intervalle spiegeln** (Kern) — C4, D4, E4 chromatisch an C4 spiegeln. Ergebnis sind C4, B3 und As3 in deutscher Schreibweise. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-336 · Notennamen** (Kern) — Die Tonfolge B3, H3, C4 deutsch beschriften. Bei englischer Ausgabe erscheinen B♭3, B3 und C4. [Quelle](https://handbook.musescore.org/customization/plugins)
- **MS-337 · Krebs** (Kern) — Drei gleich lange Töne C4, E4, G4 in umgekehrter Folge ausgeben. Das Ergebnis G4, E4, C4 bleibt einzeln editierbar. [Quelle](https://handbook.musescore.org/customization/plugins)

## Stapelbetrieb

- **MS-338 · Konvertieren** (Kern) — Ohne grafisches Fenster eine lokale Partitur in PDF umwandeln. Seiteninhalt stimmt mit dem interaktiven Export überein. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-339 · Auftragsliste** (Kern) — Drei Konvertierungen mit einer fehlerhaften Eingabe starten. Beide gültigen Ergebnisse erscheinen, Fehlerbericht nennt den fehlerhaften Auftrag. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-340 · Auszüge und Metadaten** (Kern) — Auszugsliste und Werkangaben maschinenlesbar ausgeben und jeden Auszug einzeln drucken. Anzahl und Namen entsprechen der Oberfläche. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-341 · Automatischer Stil** (Kern) — Vor der Ausgabe einen gespeicherten Stil anwenden. Ziel nutzt den Stil und die Eingabedatei bleibt unverändert. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-342 · Vergleich** (Kern) — Zwei Fassungen mit verändertem Ton und geändertem Titel vergleichen. Bericht lokalisiert beide Unterschiede ohne Datumsrauschen. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-343 · Stapeltransposition** (Kern) — Ein Stück im Stapel um eine Quinte aufwärts transponieren. Ergebnis entspricht der interaktiven Transposition. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-344 · Erweiterungsauftrag** (Kern) — Eine freigegebene Erweiterung ohne Fenster auf eine Kopie anwenden. Gleiches Ergebnis wie beim Aufruf aus der Oberfläche. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)
- **MS-345 · Diagnose** (Kern) — Versionsstand, Audiokonfiguration und MIDI-Ereignisse auf Anforderung protokollieren. Die Diagnose ist standardmäßig ausgeschaltet. [Quelle](https://handbook.musescore.org/appendix/command-line-usage)

## Ergänzende Werkzeuge

- **MS-346 · Skaliert einsetzen** (Kern) — Vier Viertel nacheinander mit halben und doppelten Werten in freie Takte einfügen. Die Gruppen dauern 1/2 bzw. zwei Ganze. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-347 · Zeit entfernen** (Kern) — Den zweiten Viertelschlag eines 4/4-Takts in allen Systemen mit „Zeit entfernen“ ausschneiden. Die letzten beiden Schläge rücken um ein Viertel vor. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-348 · Bis Folgeton verlängern** (Kern) — Viertelnote mit nachfolgender Viertelpause bis zum nächsten Einsatz verlängern. Dauer der Note ist jetzt eine Halbe. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-349 · Einfügemodus** (Kern) — Eine Achtel vor einen bestehenden Einsatz einschieben. Nachfolgende Ereignisse der betroffenen Folge rücken exakt um eine Achtel weiter. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-350 · Große Werte** (Kern) — Brevis und Longa in hinreichend langen freien Takten schreiben. Die Dauern betragen zwei und vier Ganze. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-351 · Intervallwerkzeuge** (Kern) — Je eine diatonische Dezime auf- und abwärts von C4 in C-Dur ergänzen. Oben entsteht E5 und unten A2. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-352 · Bildschirmklavier** (Kern) — Virtuelle Klaviatur öffnen und auf C4 klicken. Im Schreibmodus entsteht C4, die Auswahl im Notentext markiert die zugehörige Taste. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-353 · Kopf spiegeln** (Kern) — Einen Notenkopf auf die Gegenseite des Halses spiegeln. Klanghöhe, Dauer und Akkordzugehörigkeit bleiben identisch. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-354 · Unsichtbare Objekte** (Kern) — Eine Note unsichtbar setzen. Die Bearbeitungsansicht kann sie als Hilfe zeigen, im Druck fehlt sie und die Wiedergabe bleibt aktiv. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-355 · Gesamtlayout sperren** (Kern) — Alle aktuellen Zeilen festsetzen, Text hinzufügen und anschließend entsperren. Bis zur Freigabe bleiben die Taktgrenzen jeder Zeile erhalten. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-356 · Takt in Nachbarzeile** (Kern) — Letzten Takt einer Zeile in die Folgezeile schieben und zurückholen. Reihenfolge und Verknüpfungen bleiben identisch. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-357 · Pausieren und markieren** (Kern) — Im zweiten Takt einer Melodie den Transport mit Auswahl stoppen. Am zuletzt gespielten Einsatz steht die bearbeitbare Auswahl. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-358 · Vollbild** (Kern) — Im Vollbild eine Note wählen und zur Fensteransicht zurückkehren. Die Auswahl ist sichtbar und das ursprüngliche Fenstermaß ist wiederhergestellt. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-359 · Masterpalette** (Kern) — Ein seltenes Zeichen außerhalb der persönlichen Palette suchen. Es kann direkt angewandt oder in eine eigene Sammlung aufgenommen werden. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)
- **MS-360 · Ortsansage** (Kern) — Bei einer Note im dritten Takt die Positionsauskunft auslösen. Takt, Schlag, Stimme und Instrument sind ohne Maus abrufbar. [Quelle](https://raw.githubusercontent.com/musescore/MuseScore/v4.7.8/src/app/configs/data/shortcuts.xml)


# I · Inventar

Quellen gemäß R04, N und [Vorlagen](https://github.com/musescore/MuseScore/tree/v4.7.8/share/templates). Reine Vergleichskennungen, keine Programmdateien.


## Instrument

- 11-string-alto-guitar
- 12-string-guitar
- 5-string-electric-bass
- 5-string-electric-bass-high-c
- 5-string-electric-bass-tab
- 5-string-electric-bass-tab-high-c
- 6-string-electric-bass
- 6-string-electric-bass-tab
- 7-string-guitar
- 7-string-guitar-tablature
- a-bass-clarinet
- a-bass-clarinet-bass-clef)
- a-bass-duduk
- a-clarinet
- a-cornet
- a-dizi
- a-duduk
- a-horn
- a-piccolo-trumpet
- a-trumpet
- ab-horn
- accordion
- acoustic-bass
- acoustic-bass-guitar
- agogo-bells
- ajaeng
- almglocken
- alphorn
- alto
- alto-bugle
- alto-c-clef
- alto-chalumeau
- alto-clarinet
- alto-cornamuse
- alto-cornett
- alto-crumhorn
- alto-flute
- alto-gemshorn
- alto-guitar
- alto-kalimba
- alto-kelhorn
- alto-mandola
- alto-recorder
- alto-sackbut
- alto-sarrusophone
- alto-saxophone
- alto-shawm
- alto-sheng
- alto-steel-drums
- alto-trombone
- alto-viol
- anvil
- archlute-14-course
- atmosphere-synth
- aulochrome
- automobile-brake-drums
- b-duduk
- bagpipe
- balalaika
- balalaika-alto
- balalaika-bass
- balalaika-contrabass
- balalaika-piccolo
- balalaika-prima
- balalaika-secunda
- bamboo-wind-chimes
- ban
- bandoneon
- bandurria
- bandurria-tablature
- bangu
- bangzi
- banjo
- banjo-tablature
- baritone
- baritone-bugle
- baritone-c-clef
- baritone-guitar
- baritone-horn
- baritone-horn-central-europe
- baritone-horn-central-europe-treble
- baritone-horn-treble
- baritone-sarrusophone
- baritone-saxophone
- baritone-ukulele
- baroque-lute-13-course
- baroque-oboe
- baroque-trumpet
- baryton
- bass
- bass-chalumeau
- bass-clarinet
- bass-cornamuse
- bass-crumhorn
- bass-drum
- bass-eb-tuba
- bass-f-tuba
- bass-flute
- bass-gemshorn
- bass-guitar
- bass-guitar-tablature
- bass-harmonica
- bass-harmonica-hohner
- bass-harmonica-huang
- bass-kelhorn
- bass-marimba
- bass-oboe
- bass-recorder
- bass-sackbut
- bass-sarrusophone
- bass-saxophone
- bass-shawm
- bass-sheng
- bass-steel-drums
- bass-synthesizer
- bass-trombone
- bass-trumpet
- basset-clarinet
- basset-horn
- bassoon
- bb-alto-ocarina
- bb-baroque-trumpet
- bb-bass-clarinet
- bb-bass-clarinet-bass-clef
- bb-bass-ophicleide
- bb-bass-trumpet
- bb-clarinet
- bb-cornet
- bb-duduk
- bb-horn-alto
- bb-horn-basso
- bb-piccolo-trumpet
- bb-soprano-ocarina
- bb-sousaphone
- bb-sousaphone-treble
- bb-trumpet
- bb-tuba
- bb-tuba-treble
- bb-wagner-tuba
- bb-xaphoon
- bell-plate
- bell-tree
- berda
- bflat-tin-whistle
- bird-call
- bongos
- bouzouki-3-course
- bouzouki-4-course
- bowed-synth
- bowl-gongs
- boy-soprano
- brac
- brass
- brass-synthesizer
- brightness-synth
- bugarija
- bugle
- buk
- c-alto-ocarina
- c-baroque-trumpet
- c-bass-ocarina
- c-bass-ophicleide
- c-bass-trumpet
- c-clarinet
- c-cornet
- c-dizi
- c-duduk
- c-horn
- c-horn-alto
- c-horn-bass
- c-quena
- c-soprano-ocarina
- c-tin-whistle
- c-trumpet
- c-tuba
- cabasa
- cajon
- cannon
- carillon
- castanets
- cavaquinho
- cavaquinho-tablature
- celesta
- cello-steel-drums
- cello-steel-drums-four
- celo
- chains
- chalumeau
- china-cymbal
- chinese-tom-toms
- choir-synth
- cimbalom
- cimbasso
- clarinet
- claves
- clavichord
- clavinet
- concertina
- conch
- congas
- contra-alto-clarinet
- contra-alto-flute
- contra-guitar
- contrabass
- contrabass-bugle
- contrabass-clarinet
- contrabass-flute
- contrabass-marimba
- contrabass-recorder
- contrabass-sarrusophone
- contrabass-saxophone
- contrabass-trombone
- contrabasses
- contrabassoon
- contralto
- cornamuse
- cornett
- cornettino
- countertenor
- cowbell
- crash-cymbal
- cromorne
- crotales
- crumhorn
- crystal-synth
- cuica
- cymbal
- d-baroque-trumpet
- d-clarinet
- d-dizi
- d-duduk
- d-horn
- d-quena
- d-tin-whistle
- d-trumpet
- d-violone
- d-xaphoon
- dabo
- daegeum
- dagu
- daluo
- danso
- db-piccolo
- didgeridoo
- djembe
- double-bass
- double-bass-plucked
- double-contrabass-flute
- doumbek
- drum-kit-4
- drum-kit-5
- drumset
- duduk
- dulcian
- dulcimer
- e-dizi
- e-duduk
- e-horn
- e-trumpet
- eb-alto-horn
- eb-alto-ophicleide
- eb-baroque-trumpet
- eb-bass-trumpet
- eb-clarinet
- eb-contrabass-ophicleide
- eb-cornet
- eb-horn
- eb-piccolo
- eb-trumpet
- eb-tuba
- eb-tuba-treble
- echoes-synth
- effect-synth
- electric-bass
- electric-bass-4-str-tab
- electric-guitar
- electric-guitar-tablature
- electric-guitar-treble-clef
- electric-piano
- english-flageolet
- english-horn
- erhu
- euphonium
- euphonium-bugle
- euphonium-treble
- f-alto-horn
- f-alto-ocarina
- f-alto-ophicleide
- f-baroque-trumpet
- f-dizi
- f-duduk
- f-quena
- f-soprano-ocarina
- f-trumpet
- f-tuba
- f-wagner-tuba
- fife
- finger-cymbals
- finger-snap
- fiscorn
- flageolet
- flexatone
- flugelhorn
- flute
- frame-drum
- french-flageolet
- fretless-electric-bass
- fs-castilian-dulzaina
- g-alto-ocarina
- g-clarinet
- g-dizi
- g-duduk
- g-horn
- g-quena
- g-soprano-ocarina
- g-xaphoon
- garklein-recorder
- gayageum
- gemshorn
- glass-harmonica
- glass-wind-chimes
- glockenspiel
- goblins-synth
- grand-piano
- great-bass-shawm
- greatbass-crumhorn
- greatbass-kelhorn
- greatbass-recorder
- guiro
- guitar-nylon
- guitar-nylon-tablature
- guitar-nylon-treble-clef
- guitar-steel
- guitar-steel-drums
- guitar-steel-tablature
- guitar-steel-treble-clef
- guqin
- guzheng
- halo-synth
- hammond-organ
- hand-bells
- hand-chimes
- hand-clap
- harmonica
- harmonica-c12c
- harmonica-c12g
- harmonica-c12tenor-c
- harmonica-c14c
- harmonica-c16c
- harmonica-chordet
- harmonica-d10a
- harmonica-d10c
- harmonica-d10d
- harmonica-d10f
- harmonica-d10g
- harmonica-d10high-g
- harmonica-d10low-d
- harmonium
- harp
- harpsichord
- heckelphone
- heckelphone-clarinet
- helicon
- hi-hat
- hichiriki
- honky-tonk-piano
- horagai
- horn
- hyperbass-flute
- irish-flute
- irish-tenor-banjo
- irish-tenor-banjo-tablature
- iron-pipes
- janggu
- jing
- kakko
- kalimba
- kane
- kazoo
- kkwaenggwari
- ko-tsuzumi
- koto
- kuhlohorn
- laud
- laud-tablature
- log-drum
- lupophone
- lute
- lute-tablature
- mallet-synthesizer
- mandocello
- mandola
- mandolin
- mandolin-tablature
- maracas
- marching-bass-drums
- marching-cymbals
- marching-show-tenors
- marching-snare
- marching-tenor-drums
- marimba
- marimba-single
- mark-tree
- mellophon-bugle
- mellophone
- melodica
- melody-saxophone
- men
- metal-castanets
- metal-wind-chimes
- metallic-synth
- metallophone
- mezzo-soprano
- mezzo-soprano-c-clef
- mezzo-soprano-saxophone
- military-drum
- miya-daiko
- mtn-dulcimer-baritone
- mtn-dulcimer-bartn-chrom-tab
- mtn-dulcimer-bass
- mtn-dulcimer-bass-chrom-tab
- mtn-dulcimer-std
- mtn-dulcimer-std-chrom-tab
- musical-glasses
- musical-saw
- naobo
- new-age-synth
- nyckelharpa
- o-tsuzumi
- oboe
- oboe-d'amore
- oboe-da-caccia
- ocarina
- ocean-drum
- octave-mandolin
- octavin
- octobass
- okedo-daiko
- ondes-martenot
- opera-gong
- ophicleide
- orff-alto-glockenspiel
- orff-alto-metallophone
- orff-alto-xylophone
- orff-bass-metallophone
- orff-bass-xylophone
- orff-soprano-glockenspiel
- orff-soprano-metallophone
- orff-soprano-xylophone
- organ
- oud
- pad-synth
- pan-flute
- pardessus-de-viole
- pedal-steel-guitar
- percussion
- percussion-synthesizer
- percussive-organ
- piano
- piccolo
- piccolo-clarinet
- piccolo-heckelphone
- piccolo-oboe
- piccolo-snare-drum
- piccolo-trumpet
- pipa
- pipe-organ
- pocket-trumpet
- poly-synth
- posthorn
- prim
- quena
- quijada
- rackett
- rag-dung
- rain-synth
- ratchet
- rauschpfeife
- recorder
- reed-contrabass
- reed-organ
- ren.-tenor-lute-10-course
- ren.-tenor-lute-5-course
- ren.-tenor-lute-6-course
- ren.-tenor-lute-7-course
- ren.-tenor-lute-8-course
- ren.-tenor-lute-9-course
- ride-cymbal
- rotary-organ
- roto-toms
- samul-buk
- samul-janggu
- sandpaper-blocks
- sanjo-janggu
- sarrusophone
- saw-synth
- saxhorn
- saxophone
- sci-fi-synth
- serpent
- shaker
- shakuhachi
- shamisen
- shekere
- shell-wind-chimes
- shenai
- sheng
- shime-daiko
- sho
- shofar
- shoko
- sine-synth
- sitar
- slap
- sleigh-bells
- slide-trumpet
- slide-whistle
- slit-drum
- snare-drum
- sogo
- sopranino-chalumeau
- sopranino-rauschpfeife
- sopranino-recorder
- sopranino-sarrusophone
- sopranino-saxophone
- sopranino-shawm
- sopranissimo-saxophone
- soprano
- soprano-bugle
- soprano-c-clef
- soprano-chalumeau
- soprano-clarinet
- soprano-cornamuse
- soprano-cornett
- soprano-crumhorn
- soprano-flute
- soprano-gemshorn
- soprano-guitar
- soprano-kelhorn
- soprano-rauschpfeife
- soprano-recorder
- soprano-sarrusophone
- soprano-saxophone
- soprano-shawm
- soprano-sheng
- soprano-steel-drums
- soprano-trombone
- sori-buk
- soundtrack-synth
- sousaphone
- splash-cymbal
- square-synth
- stamp
- steel-drums
- stones
- string-synthesizer
- strings
- subcontra-alto-flute
- subcontrabass-saxophone
- subcontrabass-tuba
- sweep-synth
- tablas
- taiko
- tam-tam
- tambourine
- tarogato
- temple-blocks
- tenor
- tenor-banjo
- tenor-bass-steel-drums
- tenor-c-clef
- tenor-chalumeau
- tenor-cornamuse
- tenor-cornett
- tenor-crumhorn
- tenor-gemshorn
- tenor-kelhorn
- tenor-mandola
- tenor-recorder
- tenor-sackbut
- tenor-sarrusophone
- tenor-saxophone
- tenor-shawm
- tenor-sheng
- tenor-steel-drums
- tenor-trombone
- tenor-trumpet
- tenor-ukulele
- tenor-viol
- theorbo-14-course
- theremin
- thundersheet
- timbales
- timpani
- timple-canario
- timple-canario-tablature
- tom-toms
- toy-piano
- traverso
- treble-flute
- treble-kalimba
- treble-viol
- triangle
- trombone
- trombone-treble
- trumpet
- tsuri-daiko
- tuba
- tubaphone
- tubo
- tubular-bells
- tuned-gongs
- tuned-klaxon-horns
- ukulele
- ukulele-4-str-tab
- ukulele-low-g
- upright-piano
- vibraphone
- vibraslap
- vienna-horn
- viola
- viola-da-gamba
- viola-da-gamba-tablature
- violas
- violin
- violins
- violoncello
- violoncellos
- violone
- virginal
- voice
- vuvuzela
- wagner-tuba
- warm-synth
- whip
- wind-gong
- winds
- women
- wood-blocks
- wooden-wind-chimes
- xaphoon
- xiaogu
- xiaoluo
- xylomarimba
- xylophone
- yangqin

## Vorlage

- share/templates/01-General/01-Treble_Clef/01-Treble_Clef.mscx
- share/templates/01-General/02-Bass_Clef/02-Bass_Clef.mscx
- share/templates/01-General/03-Grand_Staff/03-Grand_Staff.mscx
- share/templates/02-Choral/01-SATB/01-SATB.mscx
- share/templates/02-Choral/02-SATB_+_Organ/02-SATB_+_Organ.mscx
- share/templates/02-Choral/03-SATB_+_Piano/03-SATB_+_Piano.mscx
- share/templates/02-Choral/04-SATB_Closed_Score/04-SATB_Closed_Score.mscx
- share/templates/02-Choral/05-SATB_Closed_Score_+_Organ/05-SATB_Closed_Score_+_Organ.mscx
- share/templates/02-Choral/06-SATB_Closed_Score_+_Piano/06-SATB_Closed_Score_+_Piano.mscx
- share/templates/02-Choral/07-Voice_+_Piano/07-Voice_+_Piano.mscx
- share/templates/02-Choral/08-Barbershop_Quartet_(Men)/08-Barbershop_Quartet_(Men).mscx
- share/templates/02-Choral/09-Barbershop_Quartet_(Women)/09-Barbershop_Quartet_(Women).mscx
- share/templates/02-Choral/10-Liturgical_Unmetrical/10-Liturgical_Unmetrical.mscx
- share/templates/02-Choral/11-Liturgical_Unmetrical_+_Organ/11-Liturgical_Unmetrical_+_Organ.mscx
- share/templates/03-Chamber_Music/01-String_Quartet/01-String_Quartet.mscx
- share/templates/03-Chamber_Music/02-Wind_Quartet/02-Wind_Quartet.mscx
- share/templates/03-Chamber_Music/03-Wind_Quintet/03-Wind_Quintet.mscx
- share/templates/03-Chamber_Music/04-Saxophone_Quartet/04-Saxophone_Quartet.mscx
- share/templates/03-Chamber_Music/05-Brass_Quartet/05-Brass_Quartet.mscx
- share/templates/03-Chamber_Music/06-Brass_Quintet/06-Brass_Quintet.mscx
- share/templates/04-Solo/01-Guitar/01-Guitar.mscx
- share/templates/04-Solo/02-Guitar_+_Tablature/02-Guitar_+_Tablature.mscx
- share/templates/04-Solo/03-Guitar_Tablature/03-Guitar_Tablature.mscx
- share/templates/04-Solo/04-Piano/04-Piano.mscx
- share/templates/05-Jazz/01-Jazz_Lead_Sheet/01-Jazz_Lead_Sheet.mscx
- share/templates/05-Jazz/02-Big_Band/02-Big_Band.mscx
- share/templates/05-Jazz/03-Jazz_Combo/03-Jazz_Combo.mscx
- share/templates/06-Popular/01-Rock_Band/01-Rock_Band.mscx
- share/templates/06-Popular/02-Bluegrass_Band/02-Bluegrass_Band.mscx
- share/templates/07-Band_and_Percussion/01-Concert_Band/01-Concert_Band.mscx
- share/templates/07-Band_and_Percussion/02-Small_Concert_Band/02-Small_Concert_Band.mscx
- share/templates/07-Band_and_Percussion/03-Brass_Band/03-Brass_Band.mscx
- share/templates/07-Band_and_Percussion/04-Marching_Band/04-Marching_Band.mscx
- share/templates/07-Band_and_Percussion/05-Small_Marching_Band/05-Small_Marching_Band.mscx
- share/templates/07-Band_and_Percussion/06-Battery_Percussion/06-Battery_Percussion.mscx
- share/templates/07-Band_and_Percussion/07-Large_Pit_Percussion/07-Large_Pit_Percussion.mscx
- share/templates/07-Band_and_Percussion/08-Small_Pit_Percussion/08-Small_Pit_Percussion.mscx
- share/templates/07-Band_and_Percussion/09-European_Concert_Band/09-European_Concert_Band.mscx
- share/templates/08-Orchestral/01-Classical_Orchestra/01-Classical_Orchestra.mscx
- share/templates/08-Orchestral/02-Symphony_Orchestra/02-Symphony_Orchestra.mscx
- share/templates/08-Orchestral/03-String_Orchestra/03-String_Orchestra.mscx

## Aktion

- nav-dev-show-controls
- diagnostic-show-accessible-tree
- multiwindows-dev-show-info
- nav-next-section
- nav-prev-section
- nav-next-panel
- nav-prev-panel
- nav-next-tab
- nav-prev-tab
- nav-right
- nav-left
- nav-up
- nav-down
- nav-first-control
- nav-last-control
- nav-nextrow-control
- nav-prevrow-control
- nav-trigger-control
- action://copy
- action://cut
- action://paste
- action://undo
- action://redo
- action://delete
- action://cancel
- help
- file-open
- file-save
- file-save-as
- file-close
- file-new
- print
- notation-paste-half
- notation-paste-double
- extend-to-next-note
- notation-swap
- instruments
- note-input-by-note-name
- note-input-by-duration
- note-input-repitch
- interval1
- interval2
- interval3
- interval4
- interval5
- interval6
- interval7
- interval8
- interval9
- interval10
- interval-2
- interval-3
- interval-4
- interval-5
- interval-6
- interval-7
- interval-8
- interval-9
- interval-10
- note-a
- note-b
- note-c
- note-d
- note-e
- note-f
- note-g
- chord-a
- chord-b
- chord-c
- chord-d
- chord-e
- chord-f
- chord-g
- chord-tie
- insert-a
- insert-b
- insert-c
- insert-d
- insert-e
- insert-f
- insert-g
- rest
- realtime-advance
- add-staccato
- add-tenuto
- add-marcato
- add-sforzato
- sharp
- nat
- flat
- stretch+
- stretch-
- flip
- flip-horizontally
- pitch-up
- pitch-up-diatonic
- pitch-up-octave
- up-chord
- top-chord
- first-element
- last-element
- next-segment-element
- prev-segment-element
- next-element
- prev-element
- palette-search
- get-location
- move-up
- pitch-down
- pitch-down-diatonic
- pitch-down-octave
- down-chord
- bottom-chord
- move-down
- notation-move-left
- notation-move-left-quickly
- notation-move-right
- notation-move-right-quickly
- select-prev-chord
- select-prev-measure
- select-next-chord
- move-right
- move-left
- select-next-measure
- select-begin-line
- select-end-line
- select-begin-score
- select-end-score
- select-staff-above
- select-staff-below
- scr-prev
- scr-next
- page-prev
- page-next
- page-top
- page-end
- add-slur
- hammer-on-pull-off
- add-dynamic
- add-hairpin
- add-hairpin-reverse
- time-delete
- full-measure-rest
- append-measure
- append-measures
- insert-measure
- insert-measures
- duplet
- triplet
- quadruplet
- quintuplet
- sextuplet
- septuplet
- octuplet
- nonuplet
- note-longa
- note-breve
- pad-note-1
- pad-note-2
- pad-note-4
- pad-note-8
- pad-note-16
- pad-note-32
- pad-note-64
- pad-dot
- tie
- acciaccatura
- voice-1
- voice-2
- voice-3
- voice-4
- voice-assignment-all-in-instrument
- voice-assignment-all-in-staff
- toggle-instruments
- toggle-palettes
- toggle-mixer
- toggle-braille-panel
- toggle-timeline
- quit
- lyrics
- tempo
- system-text
- staff-text
- expression-text
- chord-text
- rehearsalmark-text
- play
- play-from-selection
- pause-and-select
- notation-select-all
- system-break
- page-break
- apply-system-lock
- move-measure-to-prev-system
- move-measure-to-next-system
- edit-element
- reset
- show-keys
- find
- zoomin
- zoomout
- zoom100
- mirror-note
- double-duration
- half-duration
- inc-duration-dotted
- dec-duration-dotted
- repeat-sel
- enh-both
- enh-current
- fullscreen
- toggle-piano-keyboard
- toggle-percussion-panel
- inspector
- figured-bass
- masterpalette
- next-word
- next-text-element
- prev-text-element
- next-syllable
- add-melisma
- next-lyric-verse
- prev-lyric-verse
- add-lyric-verse
- toggle-visible
- toggle-score-lock
- toggle-system-lock
- make-into-system
- pad-note-1-TAB
- pad-note-2-TAB
- pad-note-4-TAB
- pad-note-8-TAB
- pad-note-16-TAB
- pad-note-32-TAB
- pad-note-64-TAB
- pad-note-128-TAB
- rest-TAB
- string-above
- string-below
- fret-0
- fret-1
- fret-2
- fret-3
- fret-4
- fret-5
- fret-6
- fret-7
- fret-8
- fret-9
- fret-10
- fret-11
- fret-12
- fret-13
- fret-14
- advance-longa
- advance-breve
- advance-1
- advance-2
- advance-4
- advance-8
- advance-16
- advance-32
- advance-64
- prev-beat-TEXT
- next-beat-TEXT
- add-parentheses
- toggle-mmrest
- text-b
- text-i
- text-u
- toggle-insert-mode
- notation-context-menu
- standard-bend
- grace-note-bend

## Handbuch

- https://handbook.musescore.org/readme.md)
- https://handbook.musescore.org/about-the-handbook.md)
- https://handbook.musescore.org/about-the-handbook/editing-the-handbook.md)
- https://handbook.musescore.org/about-the-handbook/style-guide.md)
- https://handbook.musescore.org/about-the-handbook/using-gitbook.md)
- https://handbook.musescore.org/about-the-handbook/license.md)
- https://handbook.musescore.org/introduction/download-and-installation.md)
- https://handbook.musescore.org/introduction/create-your-first-score.md)
- https://handbook.musescore.org/introduction/upgrading-from-earlier-versions.md)
- https://handbook.musescore.org/navigation/accessibility.md)
- https://handbook.musescore.org/navigation/the-user-interface.md)
- https://handbook.musescore.org/navigation/navigating-your-score.md)
- https://handbook.musescore.org/navigation/timeline.md)
- https://handbook.musescore.org/navigation/braille.md)
- https://handbook.musescore.org/basics/setting-up-your-score.md)
- https://handbook.musescore.org/basics/entering-notes-and-rests.md)
- https://handbook.musescore.org/basics/working-with-multiple-voices.md)
- https://handbook.musescore.org/basics/input-by-duration-mode.md)
- https://handbook.musescore.org/basics/alternative-note-input-methods.md)
- https://handbook.musescore.org/basics/adding-and-removing-measures.md)
- https://handbook.musescore.org/basics/selecting-elements.md)
- https://handbook.musescore.org/basics/editing-notes-and-rests.md)
- https://handbook.musescore.org/basics/copy-and-paste.md)
- https://handbook.musescore.org/basics/using-the-palettes.md)
- https://handbook.musescore.org/basics/properties-panel.md)
- https://handbook.musescore.org/basics/adjusting-elements-directly.md)
- https://handbook.musescore.org/basics/parts.md)
- https://handbook.musescore.org/basics/default-keyboard-shortcuts.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/instruments-and-system-markings.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/showing-staves-only-where-needed.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/implode-and-explode.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/mid-score-instrument-changes.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-type-change.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/staff-part-properties.md)
- https://handbook.musescore.org/notation/instruments-staves-and-systems/brackets.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/time-signatures.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/stems-and-flags.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/beams.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/regroup-rhythms.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/tuplets.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/barlines.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-numbering.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-and-multimeasure-rests.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/pickup-and-non-metered-measures.md)
- https://handbook.musescore.org/notation/rhythm-meter-and-measures/measure-properties.md)
- https://handbook.musescore.org/notation/pitch.md)
- https://handbook.musescore.org/notation/pitch/clefs.md)
- https://handbook.musescore.org/notation/pitch/key-signatures.md)
- https://handbook.musescore.org/notation/pitch/transposition.md)
- https://handbook.musescore.org/notation/pitch/octave-lines.md)
- https://handbook.musescore.org/notation/pitch/noteheads.md)
- https://handbook.musescore.org/notation/pitch/ambitus.md)
- https://handbook.musescore.org/notation/pitch/respell-pitches.md)
- https://handbook.musescore.org/notation/expressive-markings.md)
- https://handbook.musescore.org/notation/expressive-markings/articulations.md)
- https://handbook.musescore.org/notation/expressive-markings/dynamics-and-hairpins.md)
- https://handbook.musescore.org/notation/expressive-markings/slurs-and-ties.md)
- https://handbook.musescore.org/notation/expressive-markings/laissez-vibrer-ties.md)
- https://handbook.musescore.org/notation/expressive-markings/breaths-and-pauses.md)
- https://handbook.musescore.org/notation/expressive-markings/ornaments.md)
- https://handbook.musescore.org/notation/expressive-markings/arpeggios-and-glissandos.md)
- https://handbook.musescore.org/notation/expressive-markings/grace-notes.md)
- https://handbook.musescore.org/notation/expressive-markings/tremolos-and-rolls.md)
- https://handbook.musescore.org/notation/expressive-markings/other-lines.md)
- https://handbook.musescore.org/notation/expressive-markings/other-symbols.md)
- https://handbook.musescore.org/notation/repeats.md)
- https://handbook.musescore.org/notation/repeats/repeat-signs.md)
- https://handbook.musescore.org/notation/repeats/voltas.md)
- https://handbook.musescore.org/notation/repeats/jumps-and-markers.md)
- https://handbook.musescore.org/notation/repeats/items-across-repeats-and-jumps.md)
- https://handbook.musescore.org/notation/repeats/changes-and-courtesies-at-repeats-and-jumps.md)
- https://handbook.musescore.org/notation/repeats/measure-and-multimeasure-repeats.md)
- https://handbook.musescore.org/idiomatic-notation/keyboard.md)
- https://handbook.musescore.org/idiomatic-notation/keyboard/pedal.md)
- https://handbook.musescore.org/idiomatic-notation/keyboard/cross-staff-notation.md)
- https://handbook.musescore.org/idiomatic-notation/keyboard/accordion-notation.md)
- https://handbook.musescore.org/idiomatic-notation/guitar.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/fretboard-diagrams.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/guitar-techniques.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/creating-a-tablature-staff.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/entering-and-editing-tablature-notation.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/customizing-a-tablature-staff.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/applying-capos.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/alternate-string-tunings.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/guitar-bends.md)
- https://handbook.musescore.org/idiomatic-notation/guitar/fretboard-diagram-legend.md)
- https://handbook.musescore.org/idiomatic-notation/harp.md)
- https://handbook.musescore.org/idiomatic-notation/percussion.md)
- https://handbook.musescore.org/idiomatic-notation/percussion/inputting-percussion-notation.md)
- https://handbook.musescore.org/idiomatic-notation/percussion/customizing-the-percussion-panel.md)
- https://handbook.musescore.org/idiomatic-notation/percussion/percussion-kit-customization.md)
- https://handbook.musescore.org/idiomatic-notation/percussion/other-percussion-notation.md)
- https://handbook.musescore.org/alternative-notation/mensural-notation-and-mensurstrich.md)
- https://handbook.musescore.org/alternative-notation/slash-notation.md)
- https://handbook.musescore.org/alternative-notation/custom-staff-types.md)
- https://handbook.musescore.org/text/entering-and-editing-text.md)
- https://handbook.musescore.org/text/formatting-text.md)
- https://handbook.musescore.org/text/staff-system-and-expression-text.md)
- https://handbook.musescore.org/text/tempo-markings.md)
- https://handbook.musescore.org/text/lyrics.md)
- https://handbook.musescore.org/text/fingering.md)
- https://handbook.musescore.org/text/chord-symbols.md)
- https://handbook.musescore.org/text/figured-bass.md)
- https://handbook.musescore.org/text/rehearsal-marks.md)
- https://handbook.musescore.org/text/header-and-footer.md)
- https://handbook.musescore.org/text/text-blocks.md)
- https://handbook.musescore.org/formatting/page-layout-concepts.md)
- https://handbook.musescore.org/formatting/positioning-of-elements.md)
- https://handbook.musescore.org/formatting/score-size-and-spacing.md)
- https://handbook.musescore.org/formatting/systems-and-horizontal-spacing.md)
- https://handbook.musescore.org/formatting/pages-and-vertical-spacing.md)
- https://handbook.musescore.org/formatting/using-frames-for-additional-content.md)
- https://handbook.musescore.org/formatting/working-with-images.md)
- https://handbook.musescore.org/formatting/using-sections-for-multiple-movements-or-songs.md)
- https://handbook.musescore.org/file-management/opening-and-saving-scores.md)
- https://handbook.musescore.org/file-management/convert-a-file.md)
- https://handbook.musescore.org/file-management/file-export.md)
- https://handbook.musescore.org/file-management/working-with-musicxml-files.md)
- https://handbook.musescore.org/file-management/backup-and-recovered-files.md)
- https://handbook.musescore.org/file-management/project-properties.md)
- https://handbook.musescore.org/file-management/publish-to-musescore.com.md)
- https://handbook.musescore.org/file-management/share-on-audio.com.md)
- https://handbook.musescore.org/sound-and-playback/playback-controls.md)
- https://handbook.musescore.org/sound-and-playback/mixer.md)
- https://handbook.musescore.org/sound-and-playback/soundfonts.md)
- https://handbook.musescore.org/sound-and-playback/musesounds.md)
- https://handbook.musescore.org/sound-and-playback/musesounds/online-sounds.md)
- https://handbook.musescore.org/sound-and-playback/sound-flags.md)
- https://handbook.musescore.org/sound-and-playback/swing-playback.md)
- https://handbook.musescore.org/sound-and-playback/working-with-midi.md)
- https://handbook.musescore.org/sound-and-playback/working-with-vst-and-vsti.md)
- https://handbook.musescore.org/video/exporting-video.md)
- https://handbook.musescore.org/video/installing-ffmpeg.md)
- https://handbook.musescore.org/customization/language.md)
- https://handbook.musescore.org/customization/appearance.md)
- https://handbook.musescore.org/customization/toolbars-and-windows.md)
- https://handbook.musescore.org/customization/templates-and-styles.md)
- https://handbook.musescore.org/customization/palettes.md)
- https://handbook.musescore.org/customization/workspaces.md)
- https://handbook.musescore.org/customization/keyboard-shortcuts.md)
- https://handbook.musescore.org/customization/preferences.md)
- https://handbook.musescore.org/customization/plugins.md)
- https://handbook.musescore.org/support/getting-help.md)
- https://handbook.musescore.org/support/revert-to-factory-settings.md)
- https://handbook.musescore.org/support/troubleshooting.md)
- https://handbook.musescore.org/appendix/command-line-usage.md)
- https://handbook.musescore.org/appendix/all-keyboard-shortcuts.md)
- https://handbook.musescore.org/appendix/changes-for-mdl-percussion.md)
- https://handbook.musescore.org/appendix/upgrade-from-musescore-3.x.md)
- https://handbook.musescore.org/appendix/glossary.md)
- https://handbook.musescore.org/appendix/music-fonts.md)

## Stimmung

- w01
- w02
- w03
- w04
- w05
- w06
- w07
- w08
- w09
- w10
- w11
- w12
- w13
- w14
- w15
- w16
- w17
- w18
- w19
- w20
- w21
- w22
- w23
- w24
- w25
- w26
- w27
- w28
- w29
- w30
- w31
- w32
- w33
- w34
- w35
- w36
- w37
- w38
- w39
- w40
- w41
- w42
- w43
- w44
- w45
- w46
- w47
- a01
- a02
- a03
- a04
- a05
- a06
- a07
- a08
- a09
- a10
- a11
- a12
- a13
- a14
- a15
- a16
- a17
- a18
- a19
- a20
- a21
- a22
- a23
- a24
