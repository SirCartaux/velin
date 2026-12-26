# Vélin · Handbuch

Die lokale Qt-Anwendung bearbeitet Partituren vom Soloinstrument bis zu 64 Notenzeilen, mit 1 bis 1000 Takten und wechselnden Taktarten. Je Zeile sind vier Stimmen, Akkorde, Pausen und einfache Vorzeichen möglich. Dateien im vorläufigen Format `.velin` lassen sich sichern und wieder öffnen. Der Export zeichnet alle Seiten als mehrseitiges A4-PDF oder untereinander in eine SVG-Datei mit Vektorpfaden. Ungespeicherte Änderungen sichert die App nach spätestens einer halben Sekunde im Hintergrund und bietet sie nach einem Absturz als Kopie an. Die erste Wiedergabe auf macOS verwendet einen synthetischen Klang. WAV wird im Hintergrund in 24 Bit, 48 kHz und Stereo exportiert.

| Bedienung | Wirkung |
|---|---|
| Neu oder ⌘N | Vorlage suchen oder mit ↑ ↓ wählen, Eingabe legt das Stück sofort an. 42 Vorlagen vom leeren Notenblatt bis zum Sinfonieorchester, die letzten fünf stehen oben. Tab führt zu Titel, Komponist, Tonart, Taktart, Auftakt, Tempo und Taktzahl. |
| „Besetzung“ unten rechts oder `/besetzung` | Instrument suchen (z. B. „Bratsche“ oder „Bb Clarinet“) und mit Eingabe hinzufügen. Es landet an seinem üblichen Platz. ↑ ↓ × ordnen und entfernen, die Felder ändern Lang- und Kurznamen. Jede Änderung ist ein Schritt für ⌘Z. |
| Takte unten rechts | Takte einfügen, am Ende anhängen oder einen leeren Takt ab Takt 2 entfernen. |
| / und dann `+12 takte` | 12 Takte nach dem aktuellen Takt in derselben Taktart einfügen. ⌘Z nimmt alle 12 auf einmal zurück. |
| Bild ↑ / Bild ↓ | Zum Anfang der vorherigen oder nächsten Seite springen |
| N, anschließend C D E F G A H oder B | Schreiben umschalten und Ton eingeben. B klingt einen Halbton tiefer als H. |
| Umschalt + Tonname | Akkord um einen höheren Ton erweitern |
| 1 bis 7 und 0 | Vierundsechzigstel (1) über Sechzehntel (3), Achtel (4) und Viertel (5) bis Ganze (7) wählen, mit 0 eine Pause setzen. Ein zu langer Wert wird am Taktstrich geteilt und gebunden. |
| T | Haltebogen zum nächsten gleichen Ton setzen oder lösen. Beim Schreiben verlängert T den letzten Ton um den gewählten Wert. |
| ⌥1 bis ⌥4 | Stimme wählen. Beim Schreiben gilt sie für neue Noten, in der Auswahl wechseln die gewählten Noten in diese Stimme. Ein Klick wählt die Stimme mit der näheren Note. `/stimmen 1 2` tauscht zwei Stimmen in den gewählten Takten. |
| „Verteilen …“ und „Zusammenfassen …“ unter Eigenschaften oder `/verteilen`, `/zusammenfassen` | Die gewählten Takte einer Zeile auf mehrere verteilen oder mehrere Zeilen in der aktuellen vereinen, als Akkordtöne oder Stimmen. ↑ ↓ und Leertaste wählen Zeilen, Eingabe übernimmt. |
| „Partitur“ unten oder `/partitur`, `/auszug flöte`, `/klingend`, `/geschrieben` | Ganze Partitur oder Einzelstimme zeigen und bearbeiten. Auszüge stehen in der geschriebenen Tonlage. Der Export gibt die gezeigte Ansicht aus. |
| S | Legatobogen zur nächsten Note oder über die Auswahl. |
| ⇧S, ⇧N, ⇧V, ⇧O | Staccato, Tenuto, Akzent, Marcato. Beim Schreiben gilt die zuletzt gesetzte Note. |
| L | Liedtext ab der gewählten Note. Leerzeichen trennt Wörter, Bindestrich Silben, Unterstrich verlängert, ↑ ↓ wechselt die Strophe. Eingefügter Text verteilt sich auf die Noten. |
| K | Akkordsymbol, etwa `Cmaj7`, `F#m7b5/C` oder `N.C.`. Leertaste springt zur nächsten Zählzeit. |
| X | Text für das Instrument, mit Tab für alle oder als Ausdruck wie dolce |
| M | Übemarke am Taktanfang setzen oder entfernen, Buchstaben ordnen sich selbst |
| `/akkorde hören`, `/akkorde stumm`, `/akkorde ausschreiben` | Akkordsymbole als Begleitung oder als Noten |
| `/wiederholung`, `/wiederholung 3`, `/klammer 1 3` | Gewählte Takte wiederholen oder als Klammer für Durchläufe setzen, auch im Menü „Takte“ |
| Klammer anklicken und ein Ende ziehen, ⌥← und ⌥→ | Macht sie länger oder kürzer. Sie rastet am Taktstrich ein, das Wiederholungszeichen und die nächste Klammer gehen mit. |
| `/pause teilen` | Mehrtaktpause im Auszug vor dem gewählten Takt teilen oder wieder verbinden, ein Doppelklick zeigt ihre Takte. Texte, Textlinien, Dynamik und Gabeln an leeren Takten trennen sie nicht. Der Balken reicht bis an den Taktrand. |
| `/mischer` | Pegel, Panorama, Stumm und Solo je Instrument, Metronom und Summe, Doppelklick setzt einen Regler zurück |
| Name unter „Metronom“ im Mischer | Wählt den Klang des Metronoms: Signalton, Mechanisch, Holzblock, Claves, Sticks, Rimshot, Kuhglocke oder Hi-Hat. Ohne Wiedergabe ist gleich ein Takt zu hören. |
| `/schlüssel bass`, `/schlüssel alt`, `/schlüssel violin 8 tiefer` | Schlüssel der Zeile ab dem gewählten Takt, auch im Menü „Takte“ |
| `/schleife`, `/klick`, `/vorzählen 2` | Auswahl oder Stück wiederholen, Metronom, Takte vorzählen, auch im Tempomenü |
| Tempomenü beim Abspielen | Übetempo, Metronom und „Wiederholungen spielen“ wirken sofort, die Musik läuft an ihrer Stelle weiter |
| `/swing`, `/swing 2/3`, `/swing 16 55`, `/gerade` | Achtel oder Sechzehntel schwingen lassen und wieder gerade spielen |
| `/segno`, `/coda`, `/zur coda`, `/fine`, `/d.c. al fine`, `/d.s. al coda`, `/ohne form` | Sprünge und ihre Ziele |
| `/triller`, `/mordent`, `/doppelschlag`, `/tremolo 2`, `/atem`, `/zäsur 1,5`, `/finger 1 3 5`, `/abstrich`, `/ohne zeichen` | Zeichen an der Note oder Auswahl, auch als Knöpfe unter „Eigenschaften“. |
| `/stimme 2 p` | Dynamik nur für eine Stimme. `/fp` klingt stark an und leise weiter. |
| Punkt | Werte von der Ganzen bis zur Zweiunddreißigstel punktieren oder den Punkt entfernen |
| Taktart in der Werkzeugleiste oder / | Zum Beispiel `7/8 2+2+3` eingeben, Geltungsbereich prüfen und übernehmen. Die Taktzahl bleibt erhalten. Zu lange Noten werden vorab gemeldet. |
| − / = / + | Erniedrigen, auflösen oder erhöhen |
| `/kreuz`, `/b`, `/auflösung`, `/doppelkreuz`, `/bb`, Palette „Vorzeichen“ | Setzt das Vorzeichen vor die gewählte Note, auch wo es sich von selbst versteht. Noch einmal steht es nur, wo es nötig ist. |
| Triller, Praller oder Mordent wählen, dann `/kreuz` oder `/b`, oder das Zeichen aus der Palette darauf ziehen | Das Vorzeichen steht über der Verzierung und gilt der Nebennote, auch beim Abspielen. |
| `/stichnoten`, „Stichnoten“ in den Eigenschaften | Kleine Noten, auch für einen Bereich samt seinen Pausen oder für einen einzelnen Kopf im Akkord. „Klingt“ oder `/stichnoten stumm` nimmt sie aus der Wiedergabe. |
| Esc, dann Notenkopf anklicken | Auswählen und unter Eigenschaften Tonhöhe oder Dauer ändern |
| ↑ / ↓ | Gewählte Note oder Auswahl um einen Halbton verschieben und hören, beim Schreiben sofort die zuletzt gesetzte Note. Ohne Note die Zeile wechseln. |
| ⌘↑ / ⌘↓ | Gewählte Noten eine Oktave höher oder tiefer |
| ⇧⌘↑ / ⇧⌘↓ | Zeile immer wechseln |
| ⇧↑ / ⇧↓ | Gewählte Note um eine Tonstufe verschieben |
| Klick auf eine Note beim Spielen oder in der Pause | Note wählen. Beim Spielen springt ein Doppelklick dorthin, sonst startet die Leertaste dort. |
| Beim Spielen über eine Notenzeile fahren und neben die Noten klicken | Ein kleiner Strich folgt dem Zeiger, der Klick springt zum nächsten Einsatz. |
| Tempomenü, `Klick beim Abspielen`, oder `/sprung sofort`, `/sprung im takt` | Der Sprung geschieht gleich oder erst, wenn die Musik in ihrem Takt so weit ist wie das Ziel. Der Puls läuft dann durch, am Ziel zeigt ein Kreis mit Ring das Warten. |
| Klick in einen Takt neben die Noten, wenn nichts spielt | Der ganze Takt dieser Zeile ist gewählt, ⇧-Klick nimmt weitere Takte und Zeilen dazu. |
| Klick ins Leere über, unter oder neben den Notenzeilen | Nichts ist mehr gewählt, Tasten und Befehle für Noten ändern dann nichts. Die Statuszeile nennt die Stelle, an der Schreiben, Einsetzen und Wiedergabe beginnen. Die erste Pfeiltaste wählt dort wieder. |
| Umschalt-Klick oder Umschalt + → | Auswahl bis zum letzten gewünschten Einsatz erweitern, samt aller Zeichen dazwischen |
| `⌘D` | Auswahl direkt dahinter noch einmal schreiben, ohne Texte, Liedtext, Dynamik, Gabeln, Tempi und Übemarken. Artikulationen, Bögen und Akkordsymbole kommen mit. Was dort steht, wird ersetzt, am Ende kommen Takte dazu. |
| `⇧⌘D` | Dasselbe mit wirklich allem, auch Übemarken, Tempi und Systemtexten. |
| ⌘C, Ziel anklicken, ⌘V | Noten und Pausen mit ihren Abständen in einen freien Bereich einer Hand kopieren |
| R | Auswahl direkt dahinter wiederholen. Erneut drücken wiederholt die Kopie. |
| Ausschneiden, verschieben, Bereich löschen | ⌘X, Auswahl ziehen oder ⌥ mit Pfeiltasten (↑ ↓ wechselt die Hand), Entf |
| Vorzeichnung in der Werkzeugleiste, Doppelklick auf die Vorzeichnung oder `/d-dur`, `/tonart` | Tonart ab einem Takt ändern. ↑ ↓ wandert im Quintenzirkel. „Klang bleibt“ ändert nur die Vorzeichnung, „Noten mitnehmen“ transponiert beide Hände in die neue Tonart. |
| ⇧⌘T, „Transponieren“ oder `/transponieren` | Akkord oder Bereich einer Hand versetzen. Im Dialog: ↑ ↓ Richtung, 1 bis 8 Intervall, ← → Qualität, T Tonstufen, S Schreibweise. Eingabe übernimmt, Esc verwirft. |
| Eigenschaften → Zwischenablage | Halb oder doppelt so lange einsetzen. Der Zielbereich muss frei sein und kein Wert darf kürzer als eine Vierundsechzigstel werden. |
| Rückschritt | Kopf entfernen, letzten Kopf in Pause verwandeln oder Pause löschen |
| / | Ausdruck öffnen. Beispiele sind mf, ff, tempo 120, rit 90, accel 140, a tempo, fermate 150% und takt 8. |
| Leertaste / Umschalt + Leertaste | Spielen ab Cursor oder pausieren / vom Anfang spielen. Beim Anhalten bleibt der Ausschnitt stehen. Nach einer Pause beginnt die Leertaste wieder an der letzten Startstelle. Esc stoppt. |
| Umschalt-Klick im Auswahlmodus, dann / | Gabelziel wählen und mit p < f oder f > p bestätigen. Bei einer Note ist deren Ende das Ziel. |
| /vorschlag, /vorschlag cis d, /vorschlag lang e+g, /nachschlag c h | Kurzer oder langer Vorschlag und Nachschlag an der gewählten Note, mit eigenen Tönen oder dem oberen Nachbarton. /ohne vorschlag entfernt ihn. |
| „Titel“ unten rechts | Werktitel und Namen direkt im Blatt bearbeiten |
| Ansicht unten rechts | Seite, Fortlaufend (alles in einer Zeile ohne Umbruch), Fokus oder Druckprobe wählen. Export und Druckprobe behalten die Seiten. Esc verlässt die Druckprobe. |
| Klick auf Titel, Namen, Schlüssel, Vorzeichnung, Taktart, Taktzahl, Bogen oder Text | Element wählen. Ziehen verschiebt es frei und rastet an der ursprünglichen Lage, der Blattmitte, den Rändern und gleichen Zeichen ein. ⌘ schaltet das Einrasten ab, ⇧ hält die Achse. Pfeiltasten rücken fein, mit ⇧ grob. Entf löscht oder setzt zurück, Esc hebt die Wahl auf. |
| Doppelklick oder Eingabe auf einem gewählten Element | Titel, Namen, Texte, Tempo und Dynamik direkt im Blatt schreiben. Tab wechselt zwischen Titel und Name. Schlüssel, Taktart und Tonart öffnen ihre Auswahl. |
| `/pedal`, `/pedalwechsel`, `/ohne pedal` | Haltepedal über der Auswahl, sonst bis zum Taktende |
| `/8va`, `/8vb`, `/15ma`, `/15mb`, `/loco` | Oktavlinie über der Auswahl. Vorhandene Noten behalten ihren Klang und rücken auf dem Blatt, neue klingen versetzt. |
| `/tempo Allegro`, `/Groovig 96`, `/4.=60`, `/4=4.`, `/tempo primo` | Tempo in Worten, mit Notenwert, als Verhältnis zweier Werte oder zurück zum Anfang |
| „Takte“ unten rechts, Umbruch, oder `/umbruch`, `/neue seite` | Zeile oder Seite ab dem Takt am Cursor beginnen, einen Takt in die Nachbarzeile schieben, eine Auswahl zusammenhalten oder alle Zeilen festhalten. Partitur und Auszüge brechen unabhängig um. |
| „Seite einrichten …“ im selben Menü oder `/papier a4 quer`, `/notengröße 87,5`, `/rand 12` | Papierformat, Notengröße und Rand der gezeigten Ansicht |
| ⌘F oder `/takt 23`, `/takte 4 bis 9`, `/seite 2`, `/suche D` | Zu Takt, Seite, Übemarke oder Text springen oder ganze Takte wählen |
| „Öffnen“ | Zeigt die letzten zehn Stücke mit ihrem Ordner. ⌘O öffnet direkt den Dateidialog. |
| J | Gewählte Note oder Bereich enharmonisch umschreiben, etwa Cis als Des |
| F | Zwischen Seite und Fortlaufend wechseln. Die gesehene Stelle und die Auswahl bleiben. Während Buchstaben Noten schreiben, ist F der Ton F. |
| P | Druckprobe ein und aus, zurück geht es in die vorige Ansicht samt offener Leisten. Die Wiedergabe hält dabei an. |
| Tab, ⇧Tab | Von der Partitur durch alle Einzelstimmen und zurück, auch in der Druckprobe und während der Wiedergabe |
| Klaviatur-Knopf links vom Papierkorb | Noten mit den Buchstaben C bis H schreiben oder nicht. Ausgeschaltet setzt nur die Maus Noten, und F wechselt die Ansicht. |
| „Takte“ unten rechts, Auftakt, oder `/auftakt 1/8`, `/ohne auftakt` | Auftakt setzen, in der Länge ändern oder entfernen. Takt 1 ist der erste volle Takt. |
| „Takte“ unten rechts, Taktstrich am Ende, oder `/taktstrich doppelt` | Einfach, doppelt, gestrichelt, gepunktet, Schlussstrich oder unsichtbar |
| MIDI-Tastatur | Im Schreibmodus setzen gemeinsam gespielte Tasten einen Akkord und gehen einen Schritt weiter. Sonst erklingen sie nur. Gerät und Schreibweise stehen im Tempomenü. |
| ⌘2 bis ⌘9 | Duole, Triole, Quartole, Quintole, Sextole, Septole und Nonole. In der Auswahl teilt derselbe Befehl den Einsatz neu, noch einmal gedrückt fasst er ihn zusammen. Freie Verhältnisse wie `7:5` gehen über `/`. Zahl, Verhältnis und Klammer stehen im Menü der Taste. |
| Schlagzeugzeile | Unter der Partitur liegen die Pads. „Anhören“ spielt nur, „Schreiben“ setzt den gewählten Notenwert, „Akkord“ bleibt an der Stelle bis „Weiter“. Beim Schreiben gehen auch die Buchstaben auf den Pads (B Bassdrum, S Snare, H und O Hi-Hat …), mit ⇧ kommt ein Schlag zum vorigen dazu. MIDI-Pads und Klicks ins System setzen dieselben Schläge. |
| `/set` | Set anpassen: Name, Klang, Taste, MIDI-Taste, Platz, Kopf, Stimme, Hals und Dämpfung je Schlag. Ziehen tauscht Pads. `/pads` blendet die Leiste ein und aus. |
| „Effekte“ im Mischer | Öffnet die Effektkette des Zugs mit bis zu 16 Plätzen. Equalizer, Kompressor und Echo bringt Vélin mit, „Audio Unit …“ sucht in den installierten Effekten. „An“ überbrückt, die Pfeile ändern die Reihenfolge, ein Doppelklick auf einen Regler stellt die Vorgabe her. Regler wirken beim Hören sofort. |
| `/limiter` | Öffnet die Effekte der Summe. Mit „+ Limiter“ als letzten Effekt einfügen. Für einen ersten Versuch die Schwelle auf −3 dB senken, die Obergrenze bei −1 dB und den Summenregler bei 0 dB lassen. Leise Passagen werden lauter. „Absenkung“ zeigt, wie stark der Limiter laute Stellen zurücknimmt. Ein größerer Rücklauf verlängert die Erholung. Die Grenze gilt für Samples vor dem Summenregler. |
| Zweiter Klick auf „Schreiben“ | Eingabeart wählen. „Dauer zuerst“ wie bisher. „Ton zuerst“ merkt Buchstaben oder MIDI-Tasten vor, 1–7 setzt sie als Akkord. „Nur Rhythmus“ setzt mit 1–7 sofort einen Ton. „Nur Tonhöhe“ ersetzt die nächsten Töne, Rhythmus, Dynamik und Zeichen bleiben. Auch als `/ton zuerst`, `/nur rhythmus`, `/nur tonhöhe`, `/dauer zuerst`. |
| `/doppelt`, `/halb`, `/krebs`, `/spiegeln`, `/halten` | Werkzeuge für die Auswahl: Dauern verdoppeln oder halbieren, von hinten nach vorn, Intervalle am ersten Ton umkehren (`/spiegeln tonart` bleibt leitereigen), Töne bis zum nächsten Einsatz halten. |
| `/terz`, `/quarte darunter` … | Ergänzt leitereigene Intervalle von der Sekunde bis zur Dezime über oder unter jedem Akkord der Auswahl. |
| Notenbild in den Eigenschaften | Kopfform, Hals, Balken, Vorzeichen, Farbe, Schrägstriche, Spiegeln und Ausblenden für die gewählte Note oder den Bereich. Ein Haken zeigt, was gilt. „Zurücksetzen“ macht alles wieder automatisch. |
| `/kopf kreuz`, `/hals ab`, `/balken verbinden`, `/vorzeichen klammer`, `/farbe blau` … | Dasselbe über die Tastatur. Dazu `/hals länger`, `/tonklassen` für zwölf Farben, `/ausblenden`, `/notenbild zurücksetzen`. |
| `/schrägstriche`, `/rhythmus` | Ein leerer Takt bekommt einen Schrägstrich je Schlag. Vorhandene Noten zeigen nur noch ihren Rhythmus und spielen das Akkordsymbol darüber, ihre Tonhöhen bleiben für `/ohne schrägstriche` erhalten. |
| `/arpeggio`, `/arpeggio auf`, `/arpeggio ab`, dahinter `beide` | Bricht den Akkord, auch als Knopf in den Eigenschaften. `beide` zieht die Welle durch alle Zeilen des Instruments. |
| `/glissando`, `/portamento` | Übergang zur nächsten Note: in Halbtönen mit Welle oder stufenlos mit gerader Linie. |
| `/wechseltremolo 3` | Die gewählte und die nächste Note wechseln einander ab, 1 bis 4 Balken. |
| `.` und `⇧.` | Ein Punkt oder zwei Punkte, noch einmal gedrückt weg damit. |
| Taktart `3/4`, `2+2+3/8`, `C`, `C\|` | Im Fenster wählbar: Noten im Takt lassen oder weiterlaufen lassen. Beim Weiterlaufen bleibt jede Note zu ihrer Zeit, Überhänge werden gebunden. |
| `Takte ▴`, dann `Takt entfernen` | Nimmt den Takt oder alle Takte der Auswahl aus allen Zeilen, auch mit Noten. |
| `Schreiben ▾`, dann `Einschieben` | Neue Töne schieben alles Folgende der Stimme weiter. `⌫` nimmt den letzten Einsatz samt seiner Zeit zurück. |
| `⇧⌘X`, `/zeit entfernen` | Schneidet die gewählte Zeit aus allen Zeilen, der Rest des Takts rückt vor. |
| `⌥⌘V`, `/tauschen` | Tauscht die Auswahl gegen eine gleich lange Phrase in der Zwischenablage. |
| `W`, `/wo` | Sagt Takt, Schlag, Stimme, Instrument und Noten an, auch über VoiceOver. |
| `⏎` während der Wiedergabe | Hält an und wählt die zuletzt gespielte Note der Zeile. |
| `/cresc.`, `/f dim p`, `/o < f` | Crescendo und Diminuendo als Wort mit Linie, `o` steht für das Nichts. |
| Doppelklick auf eine Gabel | Öffnung, Neigung, Kreis, Wort und Länge ändern. `⌥←/→` bewegt das Ende um Einsätze, mit `⇧` um Takte. |
| `/triller b`, `/triller #`, `/triller n` | Vorzeichen der Nebennote, ebenso für Praller und Mordent. |
| `/l.v.` | Laissez vibrer: offener Bogen, der Ton klingt aus. |
| `Seite ▴`, dann `Seite einrichten` | Taktzahlen je Zeile, jeden, alle 5 oder 10 Takte oder keine. Neue Tonart mit oder ohne Auflösungszeichen. |
| `Takte ▴`, dann `Zählung` | Einen Takt nicht mitzählen oder hier neu mit 1 beginnen. |
| `Seite ▴`, dann `Leere Zeilen ausblenden` | Schweigende Instrumente weichen ab dem zweiten System. `immer` in der Besetzung hält ein Instrument sichtbar. |
| `Titel` oder `/angaben` | Untertitel, Textdichter, Rechte und eigene Felder wie „Werkverzeichnis“. Alles steht auch in PDF und MusicXML. |
| `Öffnen`, dann `Frühere Fassungen dieser Datei` | Holt eine der letzten fünf gespeicherten Fassungen zurück. |
| `Besetzung`, dann `Als Vorlage …` | Eigene Vorlage für `Neu`, mit Namen, Klängen, Stimmen und Seite. |
| `Seite einrichten` | Dazu Linienstärke, Schrift und `Stil aus anderer Partitur …`. |
| `Partitur ▴`, dann `Stimmen als PDF …` | Partitur und Stimmen einzeln oder in einer gemeinsamen Datei. |
| Pause wählen, dann einen Notenwert | Ändert die Länge der Pause wie bei einer Note, auch mit Punkt. Die Pause eines leeren Takts muss dafür selbst angeklickt sein. |
| `Export` | Fenster für alles auf einmal. Die Tabelle hat je Musiker eine Zeile: Noten als PDF und Ton als „Vorn“, „Ohne mich“ oder „Allein“. Ein Klick auf Name oder Spalte wählt alles darin. Darunter weitere Formate, auch FLAC, AAC und Video. |
| Dort „Probenpaket“ | Partitur, Gesamtklang und für jeden Musiker ein Ordner mit seinen Noten und seiner Übefassung. |
| Dort über Kästchen fahren | Mit gedrückter Maustaste setzt oder löscht das Fenster alle überfahrenen Haken. Der erste bestimmt, was geschieht. |
| Während des Exports | Das Fenster ist sofort wieder frei. Eine kleine Karte zeigt den Fortschritt, sie lässt sich verschieben und klein machen. Exportiert wird der Stand beim Start, spätere Änderungen kommen nicht mit. `/abbrechen` beendet den Export, auch das Schließen des Fensters. |
| Ordner je Musiker | Entstehen nur, wenn jemand mehrere Dateien bekommt. Sonst liegt alles in einem Ordner. |
| Dort „Übefassung“ | „Vorn“ stellt die eigene Stimme in die Mitte, näher und klarer. Die anderen treten kurz vor ihrem Einsatz zurück und kommen in ihren Pausen wieder. Wählbar sind dezent, deutlich oder stark, das Tempo und ein Einzähler vor Einsätzen. |
| Dort „Einzelne Datei …“ | Wie bisher eine Datei mit eigenem Namen. |
| ⇧-Klick in eine andere Zeile, `⌥⇧↓`, `⌘A` | Wählt einen Bereich über mehrere Zeilen. Kopieren, Einsetzen, Löschen, Transponieren und Zeichen gelten für alles darin. |
| ⌘-Klick auf Noten oder Zeichen | Sammelt einzelne Noten und Zeichen für eine gemeinsame Änderung. |
| Mehreres gewählt, dann `/`, Palette oder Taste | Die Änderung gilt überall, wo sie passt: Zeichen, Dynamik, Vorzeichen, Haltebögen, Teilungen, Notenbild, Intervalle, Texte. Gabeln, Linien und Bögen spannen sich einmal über die Auswahl. |
| Kleine Meldung unten rechts | Nennt, was nicht ging oder nur an einem Teil der Stellen, mit Grund. Klick schließt sie, sonst geht sie von selbst. |
| ⌥-Klick | Erreicht der Reihe nach alle Elemente, die übereinander liegen. |
| `Eigenschaften`, `Auswahl ▾` | Ganzer Akkord, Ähnliche, Alles und Zeichen auf eine Höhe. |
| `Eigenschaften`, `Filter ▾` | Lässt beim Kopieren Stimmen, Liedtext, Dynamik oder Noten aus. `Nur Zeichen übertragen` kopiert Artikulationen allein. |
| `/faulenzer`, `/faulenzer 2`, `/faulenzer 4` | Schreibt über die gewählten Takte das Zeichen für einen, zwei oder vier Takte davor. `/faulenzer aus` entfernt es. |
| `8`, `9` | Brevis und Longa, sobald der Takt sie fasst. Takte dürfen bis zu vier Ganze lang sein. |
| `/ziel Refrain`, `/weiter bei Refrain` | Setzt ein benanntes Sprungziel am Taktbeginn und einen Sprung dorthin am Taktende. Fehlt das Ziel, nennt Vélin Takt und Namen. |
| Haltebogen vor Klammern | Der letzte Ton des Stammteils bindet in jede Klammer, die mit demselben Ton beginnt. |
| `velin-desktop --export stück.pdf stück.velin` | Arbeitet ohne Fenster. Dazu `--parts Ordner`, `--style`, `--transpose P5`, `--key G-Dur`, `--jobs liste.json`, `--info` und `--compare alt neu`. `--help` nennt alles. |
| `velin-desktop --diagnose protokoll.txt` | Schreibt Programmstand, Audioausgabe und eingehende MIDI-Töne mit. Ohne diese Angabe entsteht kein Protokoll. |
| `/auszug flöte + oboe`, „Stimmen zeigen oder als PDF …“ | Zeigt mehrere Instrumente als gemeinsamen Auszug mit eigenem Papier und eigenen Umbrüchen. `/auszug chor stimme 2` zeigt nur diese Stimme. |
| „Takte“ > „Teilen und Länge“ oder `/takt teilen`, `/takte verbinden`, `/taktlänge 2/4`, `/taktlänge aus` | Teilt einen Takt am Cursor, verbindet ihn mit dem nächsten oder gibt ihm eine andere tatsächliche Länge. Die Taktart bleibt. |
| „Fließend“ unten rechts oder `/fließend` | Zeilen folgen der Fensterbreite, ohne Seiten. Der Druck behält seine Umbrüche. |
| `/seiten nebeneinander`, `/doppelseiten`, `/seiten untereinander` | Ordnet die Seiten auf dem Bildschirm an. |
| Klick auf die Prozentzahl oder `/zoom 120`, `/zoom breite`, `/zoom seite`, `/zoom doppelseite` | Wählt eine Zoomstufe. |
| `⌃⌘F` oder `/vollbild` | Vollbild und zurück zum vorigen Fenstermaß. |
| `⌘I` oder `/eigenschaften` | Öffnet die Eigenschaften und springt hinein. `⎋` kehrt zur Note zurück und sagt sie an. |
| `/projektordner sichern`, `/projektordner öffnen` | Schreibt das Stück als offenen Ordner einzelner Dateien und liest ihn wieder. |
| `/klavier` | Zeigt ein Bildschirmklavier. Beim Schreiben setzt ein Klick den gewählten Notenwert, mit `⇧` wächst der Akkord. Die gewählte Note markiert ihre Tasten. |
| `⌘,` oder `/einstellungen` | Voreinstellungen: Farbschema hell, dunkel oder wie das System, weißes Papier im Dunkeln, Notennamen mit H und B oder B und B♭, Ton bei Eingabe, Animationen, Sicherungsabstand und Standardordner. „Zurücksetzen …“ stellt den Anfang her. |
| `/balken verbinden` am Taktanfang | Verbindet die letzten kurzen Werte eines Takts mit den ersten des nächsten. An einem Zeilenwechsel trennt sich der Balken von selbst. |
| „Balkenneigung“, `/balken steigend`, `/balken fallend`, `/balken waagerecht`, `/balkenneigung automatisch` | Neigt den ganzen Balken der gewählten Note. |
| „Fächer“, `/fächer auf`, `/fächer zu`, `/fächer aus` | Balken, die für ein Accelerando auseinander- oder für ein Ritardando zusammenlaufen. |
| „Zeile darunter“ und „Zeile darüber“, `/zeile darunter`, `/eigene zeile` | Zeigt Noten auf der anderen Klavierzeile. Der Balken liegt dann zwischen beiden Zeilen. |
| „Zählzeiten zeigen“ oder `/zählzeiten` | Teilt und bindet gewählte Werte so, dass die Zählzeiten der Taktart sichtbar sind. |
| „Text“ (⌘T) mit Formatleiste | ⌘I kursiv, ⌘B fett, ⌘U unterstrichen, ⌘. hochgestellt, ⌘J Musikzeichen, ⇧⏎ neue Zeile. Als Schreibweise gelten auch `*kursiv*`, `**fett**`, `^hoch^`, `{viertel}` und `{segno 150}`. Gerade Anführungszeichen werden typografisch, ⌘Z stellt sie zurück. |
| „Symbol …“ oder `/symbol coda` | Hängt eines von 80 Zeichen der Musikschrift an die Note, auch Akkordeonregister. „Zeichen suchen“ findet sie nach Namen. |
| „Linie“, `/linie gestrichelt rit. … a tempo`, `/pfeil zum Steg` | Linie mit Text am Anfang, in jeder weiteren Zeile und am Ende. Doppelklick öffnet Strich, Enden, Lage und Länge, ⌥← und ⌥→ ändern die Länge. |
| „( )“ und „[ :“, `/einklammern`, `/akkordklammer` | Klammern um oder vor dem ganzen Akkord. Später ergänzte Töne liegen mit darin. |
| „Stufe“ oder `/analyse V7` | Stufen und Funktionen unter dem System, die Leertaste führt zum nächsten Schlag. |
| `/generalbass 6 4_` | Ziffern übereinander, `_` hält eine Ziffer bis zum Taktende. Die Spalte bleibt an ihrem Basston. |
| `/akkord 4`, `/akkord b7` | Nashville-Zahlen. Sie bleiben beim Tonartwechsel stehen und klingen in der neuen Tonart. |
| `/handsatz R L`, `/wirbel`, `/diddle` | Handsatz über die Auswahl, ungemessener Wirbel und Doppelschläge. |
| `/zupfen p i m`, `/saite 3` | Zupfhand und Saitennummer, unabhängig vom Fingersatz. |
| `/pedale`, `/pedale fis b`, `/pedale text`, `/pedale diagramm` | Harfenpedale aus der Tonart oder nach Angabe, als Diagramm oder Text. |
| Rechtsklick auf freien Raum der Seite → „Layout bearbeiten …“, `/layout` oder „Seite ▴“ | Leiste neben dem Blatt für die Partitur oder eine Stimme, oben umschaltbar: Notengröße, Notenabstand, Takte je Zeile, Abstände, Ränder, Blattmaße. Ohne eigene Werte passt eine Zeile so viele Takte, wie die Noten erlauben, und eine fast volle Seite schließt unten ab. |
| Dort auf einen Wert klicken | Zahl eintippen, auch mit Komma wie `87,5`, Enter übernimmt. ↑ und ↓ ändern um 1, mit ⇧ um 0,1. Ränder gehen bis 0 mm, „Unter der letzten Zeile“ gibt den Raum am Seitenende frei. |
| Dort „Eine Seite weniger“ oder „Auf höchstens …“, auch `/seite sparen` oder `/seiten sparen 2` | Rückt Noten und Zeilen nur so weit zusammen wie nötig. Die Noten werden erst kleiner, wenn das nicht reicht. |
| Dort „Takte verteilen“ → „gleichmäßig“ | Kein einzelner Takt bleibt in der letzten Zeile übrig. |
| Dort „Dieses Layout für alle Stimmen“ oder `/layout für alle` | Papier, Größe und Abstände der gezeigten Ansicht für alle Auszüge. „Gilt für: alle Stimmen“ gibt jede weitere Änderung gleich an alle. |
| Dort „Fertige Layouts“ und „Merken“ | Standard, Kompakt, Sehr eng, Luftig und Groß, dazu eigene mit Namen für alle Partituren. |
| „Seite einrichten“, Reiter „Papier“ | Linker und rechter Rand getrennt. „beidseitig“ macht daraus innen und außen und spiegelt gerade Seiten. |
| „Seite einrichten“, Reiter „Abstände“ oder `/abstände` | Füllt die Seite mit gleichmäßigen Abständen bis zu einer Obergrenze. Dazu Akkoladentrenner mit eigener Größe, die sich auf dem Blatt verschieben lassen. |
| „Seite einrichten“, Reiter „Kolumnentitel“ oder `/kolumnentitel` | Je drei Texte für ungerade und gerade Seiten, mit `{titel}`, `{auszug}`, `{seite}` und `{seiten}`. Die erste Seite bleibt auf Wunsch frei. |
| „Abstand“ in den Eigenschaften, `/raum vor 2`, `/taktbreite 120`, `/raum über 3` | Raum vor einer Note, Breite eines Takts und Raum über einem System. Ein Klick auf den Wert setzt zurück. |
| „Drucken …“ (⌘P) | Wählt Seiten der gezeigten Ansicht für das Druckfenster oder ein eigenes PDF. |
| Silbenlinien ziehen | Trennstriche und Haltelinien des Liedtexts lassen sich einzeln anwählen und verschieben. |
| Textblöcke, `/textblock Zeile / Zeile`, `/textblock ende` | Mehrzeiliger Text über einer Zeile oder nach dem Ende, links, mittig, rechts oder als Spalte in der Mitte. Bleibt bei jeder Änderung der Noten stehen. |
| Freier Raum, `/rahmen 10`, `/lücke 6` | Raum über einer Zeile oder vor einem Takt in Linienabständen. Griff an der Ecke oder ⌥ mit Pfeiltasten ändern die Größe. |
| Bilder, `/bild` | PNG, JPEG und SVG im Rahmen oder an einer Note. Das Stück enthält die Datei selbst. „In die Palette“ merkt ein Bild samt Breite für andere Stücke. |
| Neuer Satz, `/satz II. Adagio` | Titel, Taktzahl 1, volle Namen und Pause beim Abspielen ab diesem Takt. Davor steht der Schlussstrich. |
| ⌘C in einem Fenster, ⌘V im anderen | Noten, ganze Takte, Bereiche über mehrere Zeilen und einzelne Zeichen wandern zwischen Fenstern und auch zwischen mehreren geöffneten Vélins. ⌘X geht genauso. |
| „Öffnen“ → „In neuem Fenster …“ (`⇧⌘O`), „Leeres neues Fenster“ (`⇧⌘N`) oder `/fenster` | Mehrere Werke nebeneinander. Jedes Fenster hat seinen eigenen Verlauf. Eine schon offene Datei kommt nach vorn, statt ein zweites Mal zu öffnen. |
| `⇧⌘M`, `/übersicht` oder „Seite ▴“ → „Seitenübersicht“ | Kleine Seiten am linken Rand. Ein Klick springt zur Seite, der graue Rahmen zeigt den sichtbaren Ausschnitt. |
| `/zeitachse` oder „Seite ▴“ → „Zeitachse“ | Alle Takte als Felder je Instrument, gefüllt mit Noten, leer nur mit Pausen. Darüber Tempo, Taktart, Tonart und Marken. Ziehen wählt Takte und Zeilen, `⌘` mit Scrollen ändert die Breite. |
| `⌥ Leertaste` | Spielt nach einer Pause genau an der angehaltenen Stelle weiter. |
| `/ausschnitt`, `/ausschnitt 25,4 x 40` oder „Export“ → „Ausschnitt als Bild …“ | Rahmen um die Auswahl, sonst um die Zeile. Ziehen verschiebt, Griffe und Maße in Millimetern ändern die Größe. `⏎` sichert als PNG mit 300 dpi, SVG oder PDF, `⌘C` kopiert. |
| `/bereinigen` oder „Seite ▴“ → „Satzbild bereinigen …“ | Setzt Hälse, Lagen, Abstände und Umbrüche einzeln zurück, im ganzen Stück oder in den gewählten Takten. |
| „Besetzung“ → „Umfang“ und „Zeilen“ | Ändert den klingenden Tonumfang eines Instruments und gibt ihm bis zu vier unabhängige Zeilen. |
| Tonart-Dialog → „Nur Oboe“ oder „Nur diese Zeile“ | Eigene Tonart für ein Instrument oder eine Zeile. Eine Folge von Tönen wie `fis b` ergibt eine frei zusammengesetzte Vorzeichnung, `atonal` eine offene. |
| „Besetzung“ → „mit Tempo“ | Tempo, Systemtexte und Übemarken stehen auch über diesem Instrument, etwa über den Streichern. Es bleibt ein einziges Zeichen. |
| Im Auszug ein Zeichen wählen → „Lage folgt der Partitur“ oder `K` | Löst die Lage im Auszug und koppelt sie wieder. Verschieben löst sie von selbst. |
| Im Auszug „Seite einrichten“ → „Gemeinsamer Stil“ | Auszüge mit demselben Stilnamen teilen Notengröße, Ränder, Schrift und Linien. |
| Bogen wählen, `⌥ ←` / `⌥ →` | Bewegt das Ende um eine Note, mit `⇧` um einen Takt. |
| Taktart-Dialog, Eingabe `5/8 als 3+2/8` oder `5/8 als 5` | Druckt den Text hinter „als“, der Takt bleibt ein 5/8. Gedruckte Gruppen bestimmen auch Zählung und Balken. |
| Taktart-Dialog, Eingabe `9/4 frei` | Takt ohne gedruckte Taktart, hier mit neun Vierteln. |
| „Seite einrichten“ → „Taktarten“ → „groß je Gruppe“ | Eine große Taktart je Zeilengruppe statt einer in jeder Zeile. |
| „Besetzung“ → „Taktart“ | Druckt in diesem Instrument keine Taktart, das Metrum gilt weiter. |
| „Seite einrichten“ → „Notenköpfe“ | Runde Köpfe, Formnoten nach der Stufe der Tonart oder Tonbuchstaben. |
| Zwei Noten verschiedener Zeilen oder Stimmen wählen, dann `S` oder „Legatobogen“ | Bogen über Zeilen und Stimmen eines Instruments, noch einmal entfernt ihn. |
| `/ambitus` | Tiefster und höchster Ton je Instrument, in der Auswahl oder im ganzen Stück. |
| „Paletten“ oben rechts, `⇧⌘P` | Leiste mit allen Zeichen. Klick wirkt auf die Auswahl, Ziehen auf die Note oder Pause unter dem Zeiger. Die Suche oben findet auch seltene Zeichen. |
| „+ Palette“, „+ Zeichen“ unten in der Leiste | Eigene Sammlungen mit eigener Reihenfolge. Ein eigenes Zeichen ist jede Eingabe, die das Befehlsfeld versteht. Rechtsklick nimmt ein Zeichen auf oder ordnet es. |
| `/tasten` oder Einstellungen → „Tasten“ | Jede Taste neu belegen. Eine vergebene Taste wird gemeldet, bevor etwas geändert wird. Export und Import als Datei. |
| Rechtsklick auf ein Werkzeug, `/werkzeuge` | Werkzeuge aus- und einblenden. |
| `/arbeitsbereich Eingeben`, `Mischen`, `sichern Name`, `löschen Name` | Leisten und Ansicht auf einmal wechseln, die Musik bleibt unberührt. |
| `F1` | Hilfe zur Auswahl, ohne Netz. |
| „Eigenschaften“ → „Größe“, `+` und `−` auf gewählten Zeichen | Größe einzelner Zeichen von 25 bis 400 %, bei verschiedenen Werten steht dort „gemischt“. |
| `/instrumentwechsel Piccolo`, Menü „Takte“ → „Instrument wechseln …“ | Ab dem gewählten Takt spielt die Zeile ein anderes Instrument. Die Noten klingen gleich hoch, Schreibweise, Umfang und Klang folgen dem neuen Instrument. Doppelklick auf den Namen ändert, Löschen entfernt. In Takt 1 tauscht das ganze Stück. |
| `pizz.`, `arco`, `con sord.`, `senza sord.` und deutsche Formen als Text | Ändern den Klang ab ihrer Stelle, auch beim Einstieg mittendrin. |
| „Eigenschaften“ → „Gedruckt“, „Klingt“ | Druck und Wirkung einer solchen Angabe getrennt abschalten. Ohne Druck bleibt sie am Bildschirm blass sichtbar. |
| Mischer → „Stimmung“, `/stimmung 442 werckmeister`, `/stimmung bach` | Kammerton von 380 bis 480 Hz, Versatz und 78 Stimmungen mit Grundton. Eigene Abweichungen in Cent oder als Verhältnis wie `3/2`, in Halbtönen oder im Quintenzirkel. „Merken“ sichert sie unter einem Namen. |
| `/tabulatur`, „Besetzung“ → „Dieselben Noten auch als“ | Stellt unter Gitarre, E-Bass oder Ukulele eine Zeile mit Bundzahlen, oder eine zweite Notenzeile. Beide zeigen dieselben Noten und klingen nur einmal. |
| In der Tabulatur: `N`, dann ↑ ↓ und Ziffern | Pfeile wählen die Saite, Ziffern den Bund, zwei kurz nacheinander ergeben 10 und mehr. ⇧↓ nimmt die nächste Saite zum letzten Griff, + und − ändern die Dauer. |
| In der Tabulatur: Zahl auf eine andere Saite ziehen, ⇧↑, ⇧↓ | Legt den gewählten Ton auf eine andere Saite, der Bund rechnet sich um. Er klingt gleich. Gibt es ihn dort nicht oder ist die Saite belegt, bleibt die Zahl auf der letzten möglichen Saite. |
| `/saiten`, `/kapodaster 2` | Stimmung jeder Saite, fünf fertige Stimmungen und Kapodaster. Beim Umstimmen bleibt der Klang oder der Bund. |
| `/notenlinien`, `/notenlinien 1`, Menü „Takte“ | Zahl und Abstand der Linien ab dem gewählten Takt oder nur in der Auswahl. Eigene Linienarten merkt sich die App mit Namen. |
| Gitarre: Hammer-on und Pull-off | `/hammer` oder Palette „Gitarre“, H oder P setzt Vélin selbst |
| Gitarre: Slide | `/slide`, über einen Bereich von Note zu Note |
| Gitarre: Bending und vorgezogener Ton | `/bend 1/2`, `/bend 1 zurück`, `/prebend 1 zurück` |
| Gitarre: Tremolohebel | `/dive 2`, `/dive 1 hinab`, `/symbol hebel` |
| Gitarre: Flageolett und Barré | `/flageolett natürlich`, `/flageolett künstlich`, `/barré 5` |
| `/griff`, dann klicken oder `V` | Griffbild an der gewählten Stelle: Punkte, leere und gedämpfte Saiten, Barré, Finger und Startbund. `V` schlägt Griffe zum Akkordsymbol vor. |
| `/griff x32010`, `/griff 133211 barré 1 finger 134211` | Setzt einen Griff direkt, von der tiefsten zur höchsten Saite. |
| `/griffe`, `/ohne griffe` | Ergänzt alle Akkordsymbole um ihr Griffbild oder entfernt die Bilder, auch nur in der Auswahl. |
| `/griffübersicht` | Zeigt am Anfang jeden verschiedenen Griff einmal. |
| Klick, ⌘-Klick oder Doppelklick auf einen Akkord | Wählt einen Ton, mehrere einzelne Töne oder den ganzen Akkord. Alles Gewählte leuchtet hellblau. |
| Note nach oben oder unten ziehen | Versetzt um Stufen der Tonart, seitwärts um Zeit. Mit `⇧` bleibt es bei einer Richtung. |
| `/bild mitlaufen`, `/bild springen`, `/bild aus` | Bestimmt, wie das Bild der Wiedergabe folgt, auch im Menü der Wiedergabe und in den Voreinstellungen. Wer selbst scrollt, bleibt dort, bis der Strich von allein im Bild ankommt, den Rand oder die Mitte erreicht. |
| Palette Tempo, zum Beispiel `♩ = …` | Setzt Notenwert = Schläge mit dem geltenden Tempo, die Zahl steht zum Überschreiben bereit. |
| Taktartdialog, `Nur` diese Zeile | Gibt einer Zeile zwischen denselben Taktstrichen eine eigene Taktart. |
| Teilungsmenü, `Nur diesen Wert teilen` | Setzt eine Teilung in eine Teilung. |
| Gehaltene Note mit `⌥` ziehen, `/ton allein höher`, `/ton allein tiefer` | Löst nur diesen Ton aus seiner Haltebindung und versetzt ihn. Ohne `⌥` wandert die ganze Kette. |
| Zweite Saite, die denselben Ton greift | Der Ton klingt auf beiden Saiten, in den Noten stehen zwei Köpfe nebeneinander. Ein Bending gilt der gewählten Saite. |
| Zwei Noten im Stammteil und in der zweiten Klammer mit `⌘` wählen, `S` | Setzt einen geteilten Bogen: ein Stück bis zum Ende des Stammteils, eines am Beginn der Klammer. |
| Seite einrichten, `Warnzeichen` | Zeigt oder verbirgt Tonart, Taktart und Schlüssel, die ein Sprung oder die nächste Zeile ändert. |
| `●` oder `⌥R`, spielen, `Leertaste` | Nimmt zum Klick auf, vorher zählt ein Takt vor. Das Raster von 1/4 bis 1/32 lässt sich danach noch wechseln. |
| Rechtsklick auf `●` | Vorzähler von 0 bis 4 Takten und Aufnahme mit eigenem Puls: Leertaste oder Haltepedal schaltet um den gewählten Notenwert weiter. |
| `/aufnahme`, `/aufnahme puls`, `/aufnahme vorzähler 2`, `/aufnahme raster 1/8` | Dasselbe im Befehlsfeld. |
| Note setzen | Sie ist sofort gewählt und blau. `↑` `↓` oder Ziehen ändert ihre Höhe, `⌫` entfernt sie wieder. |
| Beim Schreiben auf einen Schlag klicken | Jeder Notenwert darf auf jedem Schlag beginnen. Am Taktstrich wird er geteilt und gebunden. |
| Pause über Noten setzen | Ersetzt genau den Zeitraum ihres Werts. |
| `⌥E`, `/einklang` oder beim Schreiben `⇧`-Klick auf eine Note | Setzt denselben Ton noch einmal daneben, bis zu viermal, etwa für zwei Chorstimmen in einer Zeile. Auch Ziehen auf einen vorhandenen Ton ergibt einen Einklang. |
| Taktart-Dialog, `3/2 als o.` | Mensurzeichen statt Zahlen: Kreis und Halbkreis, mit Punkt, Strich oder umgekehrt. Gezählt wird wie eingegeben. |
| `/mensural`, `/mensurstriche` oder Seite → Noten | Rautenförmige Köpfe. Taktstriche nur zwischen den Zeilen, gehaltene Töne stehen als ein Wert über dem Strich. |
| Dynamik wählen, dann scrollen | Das Rädchen unter der Dynamik stellt sie um. Auch Ziehen, Klick auf eine Stufe oder `⌥↑` und `⌥↓`. |
| Gabel wählen, Punkte an den Enden ziehen | Verlängert oder kürzt sie. Blasse Vorschläge an freien Enden setzt ein Klick oder Drehen fest. |
| Dynamik am Rand einer Gabel seitwärts ziehen | Die Gabel streckt sich vom anderen Ende aus mit. |
| `rit.`, `rall.`, `accel.`, `poco a poco string.` … | Tempoverlauf mit gestrichelter Linie bis zum Ende der Auswahl, sonst bis zum Taktstrich. Beide Enden lassen sich ziehen, `⌥←` und `⌥→` verschieben das Ende. |
| Tempoverlauf wählen, dann scrollen | Das Rädchen stellt das Tempo am Ende ein, `⌥↑` und `⌥↓` um einen Schlag. Das blasse „a tempo“ setzt ein Klick fest. |
| Eigenschaften → Wiedergabe | Tempo am Ende in Prozent, Dauer einer Fermate in Prozent, Atempause und Zäsur in Sekunden. |
| Mischer → Instrument → „SoundFont laden …“ | Klänge aus einer SF2- oder SF3-Datei je Kanalzug. Geladene Dateien bleiben in der Auswahl, die Suche geht über Namen und Datei. |
| Blasser Klangname im Mischer | Die Klangdatei fehlt. Der Zug spielt mit dem Klang von Vélin weiter, beim Start steht ein Hinweis unten. |
| Exportieren → „MuseScore (*.mscz)“ oder „unkomprimiert (*.mscx)“ | Ein Stück zur Weiterarbeit in MuseScore 4. Bilder an Noten, Papierformat und Notengröße gehen mit. Auszüge bildet MuseScore selbst. |
| Besetzung mit mehr als 16 Zeilen | Die Noten der Partitur werden von selbst kleiner, Auszüge behalten die gewöhnliche Größe. Unter „Seite“ lässt sich beides ändern. |
| Klick auf eine Note | Sie klingt schon beim Drücken, im Akkord nur der gewählte Ton. Im Menü am Metronom lässt sich das abschalten. |
| Zwei gleiche Töne im Akkord | Gewählt ist immer nur ein Kopf. Er wandert mit den Pfeiltasten durch den anderen hindurch. Ein Klick trifft jeden einzeln. |
| Griffe am Pedal | Ein gewähltes Pedal, eine Oktavlinie oder eine freie Linie hat wie Gabeln an beiden Enden einen Griff zum Ziehen. An einem Pedalwechsel wandert die Kerbe für beide Pedale. |
| Jedes Zeichen, ⌘C, Noten wählen, ⌘V | Kopiert einzelne Zeichen: Arpeggio, Gabel, rit., Pedal, Dynamik, Bogen, Triller, Fingersatz und die übrigen. An mehreren gewählten Noten steht das Zeichen danach an jeder, Gabeln und Linien dehnen sich über den Bereich. Mit ⌘-Klick gehen mehrere Zeichen zusammen. ⌘X schneidet aus. |
| Klick auf Staccato, Akzent, Triller, Tremolo oder Fingersatz | Wählt nur dieses Zeichen, ⌫ entfernt es. |
| Wiedergabe in großer Ansicht | Das Bild bleibt beim Start stehen, solange das gespielte System zu sehen ist. Ist ein System höher als das Fenster, bleiben im nächsten dieselben Zeilen an derselben Stelle. |
| Export „Video, rollende Seiten“ oder „Video, laufende Zeile“ | Schreibt ein MP4 in 1920 × 1080 mit 60 Bildern je Sekunde, Ton und Wiedergabestrich. `/abbrechen` beendet den Export. Nur am Mac. Auch hier bleibt das Fenster frei. |
| Anfang der Zeile nicht im Bild | Am linken Rand stehen grau Schlüssel, Tonart, Taktart, Kurzname jeder Zeile und die Taktnummer. In den Einstellungen als „Zeilenanfang am Rand“ abschaltbar. Druck, Export und Druckansicht zeigen das nie. |
| 1 bis 9 oder `.` bei gewählten Noten | Ändert die Dauer jeder Note, auch eines ganzen Bereichs. Was im Weg steht, wird überschrieben. Der Wert bleibt beim Wechsel ins Schreiben gewählt. |
| `N` oder Esc mit gewählten Noten | Die Auswahl bleibt beim Wechsel zwischen Auswahl und Schreiben bestehen. Eine eben geschriebene Note ist danach gewählt, `N` setzt den Cursor wieder hinter sie. Ein zweites Esc löst die Auswahl. |
| Im Akkord ⇧-Klick und ⌥-Klick | ⇧ markiert alle Töne vom zuletzt gewählten bis zum angeklickten, ⌥ nimmt einzelne dazu oder weg. |
| Bearbeiten in großen Partituren | Die gewählte Zeile bleibt im Fenster, wo sie steht, auch beim Schritt ins nächste System, in der Ansicht „Fokus“ und wenn sich der Umbruch ändert. |
| Faulenzer aus der Palette | Ziehen auf einen Takt oder eine seiner Noten wiederholt den Takt davor, auch zwei- und vierfach. Blau markiert ist, welche Takte er füllt. `⌘D` setzt ihn fort. |
| Liedtext aus LilyPond einfügen, `/liedtext lilypond` | Das Liedtextfeld erkennt `\lyricmode`, ` -- `, ` __ ` und `\skip`. Jeder Block wird eine Strophe. Der Befehl kopiert den Text der Stimme oder des gewählten Bereichs in dieser Schreibweise. |
| Mischer: `Ablösen`, `/mischer ablösen`, `/mischer andocken` | Der Mischer liegt in einem eigenen Fenster, etwa auf einem zweiten Bildschirm. Ist der nicht mehr da, kommt das Fenster auf den Hauptschirm. |
| Voreinstellungen, Kontrast | `hoch` zeigt Knöpfe mit Umriss, Gewähltes gefüllt und gerahmt, nicht Verfügbares durchgestrichen. `System` folgt der Bedienungshilfe des Mac. |
| `/braille`, Musikbraille | Zeigt die Takte an der gewählten Stelle als Zellen. Links und rechts gehen Zelle für Zelle, hoch und runter durch die Zeilen. Note und Zelle folgen einander. |
| Musikbraille, `Return`, dann `F` `D` `S` `J` `K` `L` | Schreiben mit sechs Punkten. Leertaste beginnt den nächsten Takt, `⌫` nimmt ein Zeichen zurück. |
| Exportieren, `Musikbraille (*.brf)` | Schreibt Partitur oder Auszug mit 40 Zellen und 25 Zeilen je Seite, Takte aller Zeilen untereinander. Danach steht da, was fehlt. |
| `/abhören`, Audio oder Video abhören | Schreibt eine einstimmige Melodie aus WAV, FLAC, MP3, M4A, MP4 oder MOV ab dem Cursor. Unten stehen Raster, `½`, `×2` und `Tempo übernehmen`, `⌘Z` nimmt alles zurück. |
| `/erweiterungen` | Eigene Befehle aus einer JavaScript-Datei einrichten, einschalten, aktualisieren und entfernen. Eingeschaltete stehen in der Suche unter `/`. Ein Beispiel liegt in `resources/extensions/verdoppeln.js`. |
| `velin --extension velin.verdoppeln:oben --export neu.velin alt.velin` | Führt einen eingeschalteten Befehl ohne Fenster auf eine Kopie aus. |
| `/teilen` | Legt einen neuen Ordner mit PDF, Vorschaubild, MusicXML, Werkangaben und auf Wunsch Ton (M4A) an. `Senden …` zeigt danach die Ziele des Systems, vorher verlässt nichts diesen Mac. |
| Tempomenü, MIDI-Tastatur, `Maschinensteuerung (MMC) folgen` | Start, Stopp und Ortswechsel kommen von einem anderen Programm oder Gerät. |
| Exportieren → „MEI Basic (*.mei)“, Öffnen einer `.mei` | Austausch mit Notenforschung und Verovio. Nach dem Sichern steht in der Meldung, welche Zeichen MEI Basic nicht kennt. |
| Einstellungen → „Sprache“ Deutsch oder English | Gilt sofort in allen Fenstern. Befehle gehen im Englischen in beiden Sprachen, etwa `key Eb major` oder `stem down`. Neue Instrumente bekommen englische Namen, vorhandene Namen und Texte der Partitur bleiben. |
| Öffnen → Guitar Pro, Power Tab, Capella, Overture, Bagpipe, Band-in-a-Box, MuseData | Vélin erkennt `.gtp` bis `.gp`, `.ptb`, `.cap`, `.capx`, `.ove`, `.bww`, `.sgu`, `.mgu` und MuseData in `.md` am Inhalt und öffnet sie als neues Stück. Ein Bericht nennt, was fehlt. Geschrieben werden diese Formate nicht. |
| „Besetzung“ → Suchfeld | Findet 620 Instrumente mit deutschen und englischen Namen, dazu Umfang und Gruppe. „Holz“, „Blech“ oder „Schlagwerk“ zeigt eine ganze Gruppe. „Gitarre Tabulatur“ legt eine Tabulatur ohne Notenzeile an, „Triangel“ eine einzelne Linie. |
| „Besetzung“ → `≡`, ⌥↑ und ⌥↓ | Instrumente mit dem Griff oder der Tastatur ordnen. Beim Entfernen einer bespielten Zeile fragt Vélin, ob die Noten in eine andere Zeile wandern sollen. |
| „Besetzung“ → „Als Vorlage …“ → „Mit Musik“ | Neue Werke beginnen mit allen Noten, Takten und Tempi dieses Stücks. |
| Eigenschaften → „Tabulatur“, `/tabulatur rhythmus`, `/tabulatur bünde` | Hälse, Balken, Pausen und Bögen zu den Bundzahlen zeigen oder ausblenden. Instrumente nur mit Tabulatur zeigen den Rhythmus von Anfang an, unter einer Notenzeile bleibt es bei Zahlen. |
| X, Rechtsklick → „Umkehren“ | Hälse wechseln die Seite, unter einem Balken alle zusammen. Ein Crescendo wird ein Diminuendo, Legato- und Haltebögen wölben sich nach der anderen Seite. Gilt für eine Note, einen Bereich oder mehrere gewählte Zeichen. |
| Klick auf einen Haltebogen | Wählt ihn allein aus, X kehrt ihn um, ⌫ entfernt ihn. |
| Eigenschaften → „Gilt für“, `/zeile p`, `/stimme 2 p` | Eine Dynamik oder Gabel gilt für das Instrument, nur für eine Notenzeile oder nur für eine Stimme. |
| ⌘← und ⌘→, Pos1 und Ende, mit ⌘ an den Anfang und das Ende | Springt taktweise, zeilenweise oder durch das ganze Stück, mit ⇧ wird dabei ausgewählt. |
| ⌘+, ⌘− und ⌘0 | Größer, kleiner und Originalgröße. |
| Rechtsklick auf das Blatt | Ausschneiden, Kopieren, Einsetzen, Duplizieren, Umkehren, Löschen, Eigenschaften. |
| Symbole statt Wörter | Jedes Werkzeug trägt ein kleines Zeichen. Name und Taste erscheinen beim Zeigen. In Menüs steht das Zeichen links und die Taste rechts. |
| Paletten im Raster | Jede Zelle zeigt, was entsteht: Schlüssel, Tonarten und Taktarten auf Notenlinien, Tempo, Dynamik, Linien und Sprünge wie im Druck. „Mehr“ öffnet die ganze Gruppe, das Dreieck klappt sie zu. |
| Tonart oder Taktart aus der Palette | Gilt sofort, bei einer Auswahl für sie, sonst bis zum nächsten Wechsel. Passt der Inhalt nicht in die neue Taktart, fragt das Fenster nach. |
| Palette „Layout“ | Umbrüche, neuer Satz, Zeilen festhalten, Raum an Notenzeilen, Rahmen, Lücke, Textblock, Griffübersicht, Notenlinien, Takt davor und „Hier nicht umbrechen“ |
| `/raum unter 12`, `/raum oben 12`, `/raum genau 9` | Mindestens oder genau so viel Raum an einer Notenzeile. Die Marke im Notenbild lässt sich ziehen, ein Doppelklick entfernt sie. |
| ⌥⌘T oder `/systemtext` | Systemtext für alle: fett und größer nur über der obersten Zeile und in jedem Auszug. ⌘T setzt einen Stimmentext, Tab wechselt beim Schreiben. |
| Paletten nach MuseScore 4 | Alle Einträge der Paletten von MuseScore 4 sind da, neu etwa sf bis sffz, Portato, Pedalformen, Taktstriche, Metrikwechsel und die Gruppen „Tonhöhe“ und „Klavier“ |
| `/wiederholung anfang`, `/wiederholung ende` | Einzelne Wiederholungsstriche. Das jeweils andere Ende ergibt sich von selbst. |
| `/text distort`, `/text jazz tone`, `/text tremolo`, `/text normal` | Spielweisen mit eigenem Klang, sofern das Instrument ihn hat |
| Taktstrich anklicken | Wählt ihn. Ziehen, ← und → verschieben ihn, Doppelklick wechselt seine Art, ⌫ stellt den üblichen Strich und seine Lage her. |
| Zeichen aus der Palette ziehen | Steht beim Ziehen schon blass an seinem Platz. Striche und Wiederholungszeichen landen auf dem nächsten Taktstrich, Gabeln, Linien, Klammern und Wiederholungen auf der Auswahl. |
| Streichinstrument einsetzen | Violine, Viola, Violoncello und Kontrabass klingen solistisch, die Einträge „(Gruppe)“ als ganze Stimmgruppe. Bögen verbinden die Töne, Gabeln wirken auch in gehaltenen Noten, Staccato, `pizz.`, Akzente und Tremolo haben eigene Aufnahmen. |
| Klavier, Pianino, Harfe und Stabspiele | Klavier und Pianino verwenden dieselben Aufnahmen eines akustischen Pianinos. Die Dynamik wählt eine von drei Anschlagstärken. Auch Harfe, Marimba, Xylofon und Glockenspiel haben eigene Aufnahmen. Alle Klänge stehen nach der Installation offline bereit. |
| Zwölfsaitige Gitarre | Die vier tiefen Saitenpaare klingen in Oktaven, die beiden hohen im Einklang. Für die Tabulatur bleiben es sechs Linien. |
| Eigener Klang für Streicher und Bläser | Nichts einzustellen: Jedes Stück klingt nach seinen Instrumenten. „Violine“ oder „Horn“ spielt ein Einzelner, „Violinen (Gruppe)“ oder „Hörner in F (Gruppe)“ mehrere. Als Gruppe gibt es alle Streicher sowie Flöten, Klarinetten, Hörner, Trompeten und Posaunen. Bögen, Dynamik, Akzente, kurze Töne und Dämpfer werden mitgespielt, ein im Mischer gewählter Klang geht vor. |
| `V`, `/slash` oder der Knopf mit dem Schrägstrich | Schreibt beim Schreiben einen Schrägstrich mit dem gewählten Notenwert, auch in der Tabulatur. Sonst werden gewählte Noten zu Schrägstrichen und mit `V` wieder zu Noten. Steht darüber ein Akkordsymbol (`K`), greift die Gitarre diesen Akkord: ab auf dem Schlag, auf dazwischen. Er gilt bis zum nächsten Symbol, `N.C.` lässt schweigen. Ein eigenes Griffbild geht vor. Der Bass spielt den Basston, Tasteninstrumente greifen den Akkord eng. Hat ein Instrument keine eigenen Symbole, gelten die der Stimme darüber. „Spielt Akkord“ in den Eigenschaften schaltet einzelne Schläge stumm. |
| Akkordsymbol anklicken → Eigenschaften | Schreibweise wählen: `Cmaj7` oder `C△7`, `Cm` oder `C−`, `Cdim` oder `C°`, `Cm7♭5` oder `Cø`, `Caug` oder `C+`. Dazu Zusatz auf der Zeile oder hochgestellt und die Schrift. „Alle“ oder `/schreibweise` zeigt jede Akkordart. Die Wahl gilt für alle Symbole des Stücks und wird für das nächste gemerkt. |
| Eigenschaften eines Akkordsymbols → Griff | Bis zu 48 Griffe des Akkords als Bilder, die gebräuchlichen zuerst. Ein Klick wählt und spielt ihn vor, danach klingen Schrägstriche und Akkordsymbole genau mit diesen Saiten. „Griff anzeigen“ druckt das Bild über das Symbol, „Für alle C“ übernimmt den Griff für jedes gleiche Symbol, „Eigener …“ öffnet das Griffbrett, „Automatisch“ nimmt wieder den üblichen. |
| Gitarrennote oder Schrägstrich wählen, `⇧X` | Kreuz statt Notenkopf: Der ganze Schlag klingt gedämpft, etwa für Rhythmusgitarre. Nochmals `⇧X` lässt ihn wieder klingen. Einzelne Köpfe eines Akkords über „Kopf“ → „Kreuz“. In der Tabulatur steht ein X. |
| Text `P.M.` oder `palm mute` an einer Gitarre | Ab hier mit aufgelegtem Handballen, `offen` hebt es auf. |
| Tremolo ab drei Strichen an Vierteln und längeren Noten, zwei an Achteln, einem an Sechzehnteln | Klingt wie von Hand: so schnell wie möglich und leicht unregelmäßig. Am Klavier wiederholt ein Ton sich allein, ein Akkord schüttelt zwischen oberen und unteren Tönen. Streicher spielen ihre Tremolo-Aufnahmen. Mit weniger Strichen bleibt das Tremolo genau gemessen. |
| Neben Noten und Zeichen ziehen | Hellblaues Auswahlrechteck: Noten, Pausen, Vorschläge und Zeichen, die es berührt, sind gewählt. `⇧` oder `⌘` nimmt weitere dazu, am Fensterrand rollt das Blatt mit. Danach wirken `⌘C`, `⌘X`, `⌘D`, `⌫`, Punkte, Notenwerte und Pfeile auf genau diese Auswahl. |
| Note oder Pause anklicken | Der Notenwert oben folgt dem zuletzt Gewählten. Mit `N` füllt die nächste Note eine gewählte Pause in deren Wert. Ein leerer Takt ändert den Wert nur, wenn seine Pause selbst angeklickt wird. |
| Pause ziehen, `⇧↑` und `⇧↓` | Hoch und runter in Linienabständen, seitwärts tauscht sie den Platz mit den Noten dazwischen. |
| Vorschlag anklicken und ziehen | Einzeln wählen, in Stufen verschieben oder auf eine andere Note ziehen. Pfeile, Notenwerte und `⌫` wirken wie bei jeder Note. |
| `⌘V` | Überschreibt, was im Weg steht. Noten über einen Taktstrich hinaus werden gebunden, am Ende wächst das Stück. |
| `⇧⌘V`, `/vereinen` | Vereint die Zwischenablage mit den Noten: bei gleichem Rhythmus als Akkorde, sonst in der nächsten freien Stimme. |
| `S` halten und ziehen, oder `S` mitten im Ziehen eines blauen Rechtecks | Rotes Rechteck: Nur die berührten Zeilen klingen, Klavierhände zählen einzeln, die übrigen treten zurück. Ein kurzer Druck auf `S`, ein Klick auf eine andere Zeile, `⎋` oder `/alles hören` macht alles wieder hörbar. |
| `S` halten, während die Musik läuft | Taschenlampe: Nur die Zeile unter dem Zeiger klingt, zwischen zwei Zeilen klingen beide, etwa linke und rechte Hand. Die übrigen treten zurück. Loslassen macht alles wieder hörbar oder kehrt zum festen Solo zurück. Ziehen setzt von hier aus das rote Rechteck, das man schon beim Aufziehen hört und das danach stehen bleibt. |
| Akkordsymbol mit gewähltem Griff kopieren, ausschneiden oder löschen | Der Griff geht immer mit, auch wenn sein Bild nicht gedruckt wird. Am Ziel ersetzt er den alten. Auf Instrumenten mit anderer Saitenzahl kommt nur das Symbol an. |
| Einstellungen → „Animationen“ | Alles bewegt sich: Noten und Zeichen ploppen auf, Vorzeichen, Akzente und Punkte kommen aus dem Notenkopf, Texte erscheinen Buchstabe für Buchstabe, Fenster und Leisten federn. Bewegungen halten die Eingabe nie auf. Der Schalter stellt alles still. |
| Akkordsymbol anklicken oder eingeben | Der Akkord erklingt mit dem Instrument der Zeile, auf der Gitarre im gewählten Griff und in genau dieser Lage. Es gilt der Schalter „Ton bei Eingabe“. „N.C.“, Unbekanntes und Unverändertes bleiben still. |
| Wiedergabe | Die Linie beim Abspielen trägt die Farbe der Noten, auf dunklem Papier also Weiß, mit zartem, ruhigem Schein. Sie blendet beim Start ein und verblasst beim Stopp dort, wo sie zuletzt stand. |
| Vorschlag wählen, `⌘C`, andere Note wählen, `⌘V` | Die Note bekommt den Vorschlag mit denselben Tönen, ein vorhandener wird ersetzt. Mehrere gewählte kleine Noten kommen zusammen mit, ein gewählter Bereich bekommt sie an jeder Note. `⌘X` schneidet sie aus. |
| Oberste Leiste | Schließen, Minimieren und Vollbild stehen links neben „Neu“ und „Öffnen“, eine eigene Titelzeile gibt es nicht mehr. Freie Stellen der Leiste bewegen das Fenster, ein Doppelklick vergrößert es wie im System eingestellt. Der Dateiname steht in der Leiste, ein Punkt im roten Knopf zeigt ungesicherte Änderungen. |
| Kurze Haltebögen | Zwischen eng stehenden Noten reicht der Bogen von Kopfmitte zu Kopfmitte und bleibt immer sichtbar. An rhythmischen Schrägstrichen steht jetzt auch einer, in Noten und Tabulatur. |
| `/`, dann `⏎` | Das Menü öffnet sich direkt unter der Auswahl, bei wenig Platz darüber oder daneben. Der erste Treffer ist immer gewählt, `↑` `↓` oder `⇥` wechseln im Kreis, `⌘⏎` führt genau das Getippte aus. Ohne Text steht oben, was am häufigsten benutzt wurde, auch eigene Eingaben wie `rit 90`. Findet jeden Befehl der App, auch aus ausgeblendeten Werkzeugen. |
| Während der Wiedergabe | Alles geht weiter wie sonst: klicken, Rechteck ziehen, Solo, Noten, Texte und Zeichen ändern, auch mit `/`. Die Musik hält nicht an und spielt die Änderung kurz darauf mit. Ein Klick wählt nur, ein Doppelklick auf eine Note springt dorthin. Wer gerade etwas greift oder schreibt, dem läuft das Bild nicht weg. `⎋` hebt erst die Auswahl auf, dann stoppt es. |
| Vorschlag setzen oder einfügen | Er ist sofort gewählt, `↑` `↓`, Ziffern und `⌫` gelten gleich für ihn. |
| Besetzung | `/besetzung` öffnet ein großes Fenster: links alle Instrumente nach Gruppen, darunter die Angaben zum gewählten, rechts der Katalog mit Suche und Gruppen. Ziehen am Griff `≡` ordnet, am Rand läuft die Liste mit. |
| Überblick | `⌥⌘0`, `/zoom alles` oder „Ganze Partitur“ unten in der Zoomliste zeigt alle Seiten auf einmal, ein zweites Mal führt zurück. Der Zoom reicht von 5 % bis 400 %. Das Blatt lässt sich in jede Richtung über den Rand hinaus schieben, auch nach oben. |
| Trackpad | Zwei Finger verschieben frei in alle Richtungen, Spreizen oder ⌘ mit Scrollen zoomt unter dem Zeiger (30 bis 400 %). |
| ⌘Z / ⇧⌘Z | Rückgängig oder wiederholen |
| ⌘S / ⇧⌘S / ⌘O | Speichern, unter neuem Namen speichern oder öffnen |
| Anzeige beim Speichern | Der Kreis dreht sich, solange geschrieben wird. Der grüne Punkt heißt: Die Datei steht. Weiterschreiben geht solange. |
| Öffnen | Auch MusicXML (`.musicxml`, `.xml`, `.mxl`), MuseScore ab Fassung 3 (`.mscz`, `.mscx`), MEI (`.mei`) und MIDI (`.mid`, `.kar`). Gesangstext steht danach als Silben unter der passenden Stimme. Ein Bericht nennt, was nicht übernommen wurde. Die Quelldatei bleibt unverändert. |
| Mischer, Knopf unter dem Namen eines Zugs | Klang von Vélin oder ein installiertes Audio-Unit-Instrument wählen. „Fenster öffnen“ zeigt die Regler des Instruments. VST3 fehlt noch. |
| Mischer, Knopf „Vorn“ | Die anderen Instrumente machen diesem Platz, sobald es spielt, wie „Vorn“ im Export. Rechtsklick wählt dezent, deutlich oder stark. Vorn steht immer nur eines. In einer Einzelstimme ist ihr Instrument von selbst vorn. |
| Rand von Paletten, Eigenschaften oder Mischer ziehen | Macht die Leiste größer. Ein Doppelklick auf den Rand stellt die übliche Größe her. |
| Maus an den linken oder rechten Fensterrand | Paletten oder Eigenschaften lugen hervor, ein Klick fährt sie ganz aus |
| `⌘E` | Öffnet das Exportfenster. |
| Mischer, Regler „Hall“ | Anteil des Instruments am Hall. Der Zug „Hall“ regelt den Raum insgesamt. Doppelklick stellt bei jedem Regler die Vorgabe her. |
| Export | PDF, SVG, PNG mit 300 dpi und durchsichtigem Grund, WAV mit 24 oder 16 Bit, MusicXML, MXL und MIDI |

Darstellung, Ansicht, Zoom, Vorhören, Tempo, Metronom und offene Bereiche bleiben über das Beenden hinaus erhalten (`Einstellungen.ini` im Datenordner der App).

### Mit einem Beispiel beginnen

Nach dem lokalen Release-Build liegt die Anwendung unter `build/dist/Vélin.app`. Im Menü **Öffnen** die mitgelieferte lokale Testdatei `build/Beispiele/Morgenlicht.velin` auswählen. Umschalt + Leertaste spielt die 16 Takte vom Anfang. Das Beispiel ist über den in TESTING.md beschriebenen Test reproduzierbar.

## Voraussetzungen

- macOS 14 oder neuer auf Apple Silicon (Entwicklungsumgebung dieser Etappe),
- Xcode-/Apple-Clang-Werkzeuge mit C++20 und `clang-format`,
- Rustup; die Toolchain **Rust 1.99.0** wird lokal gepinnt,
- CMake 3.28 oder neuer, GNU Make,
- Python 3 für Bootstrap-/Prüfwerkzeuge,
- Netzwerk nur für den einmaligen Bootstrap von Rust-Toolchain und Qt.

Die Skripte installieren Rust und Qt projektlokal unter `.tools/` und verändern keine Systeminstallationen. `.tools/` und Build-Ausgaben sind nicht versioniert. Der gepinnte Qt-Stand ist **Qt 6.8.3 (macOS `clang_64`)**.

## Schnellstart

```bash
./scripts/bootstrap-macos.sh
./scripts/check.sh
```

`bootstrap-macos.sh` installiert Rust 1.99.0 sowie Qt 6.8.3 über eine lokal gepinnte `aqtinstall`-Umgebung. Der Qt-Bootstrap lädt etwa 4,8 GB. `check.sh` führt Formatprüfung, Clippy, Lizenz-, Schrift- und Registervalidierung, C++-Analyzer, QML-Lint, CMake-Build und CTest aus.

Für einzelne Entwicklerbefehle:

```bash
source scripts/env.sh
cargo test --workspace --locked
```

## Bauen und starten

```bash
./scripts/build-release.sh
open build/dist/Vélin.app
```

### Auf einen anderen Mac mitnehmen

`build/dist/Vélin.zip` kopieren und erst dort entpacken. Diese App enthält Qt und braucht den Projektordner nicht, anders als die im Bauordner `build/macos-release`. `scripts/package-macos.sh` erzeugt sie allein neu, prüft jede Bibliothek und startet sie ohne Zugriff auf das Projekt. Sie ist ohne Apple-Zertifikat signiert. Nach AirDrop oder Download verlangt macOS beim ersten Start die Freigabe unter Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“.

Der automatisierte Startnachweis:

```bash
build/macos-release/apps/velin-desktop/Vélin.app/Contents/MacOS/Vélin --smoke-test
```

`--smoke-test` lädt die QML-Oberfläche, verarbeitet ein Ereignis, beendet die Anwendung mit Code 0 und gibt `VELIN_SMOKE_OK` samt Rust-Kernversion und ABI-Version aus. Die Ausgabe ist ein technischer Diagnosepfad, keine Produktfunktion. Ohne Argument startet die Anwendung normal.

## Tests und Nachweise

```bash
./scripts/check.sh
./scripts/build-release.sh
./scripts/reproducibility-check.sh
```

`reproducibility-check.sh` vergleicht zwei getrennte Release-Buildverzeichnisse, zwei getrennte Cargo-Targets der Rust-Brücke und zwei unabhängige S/M/L-Generatorläufe. Der P03-Generator erzeugt die Belastungsszenarien aus [fixtures/P03_MANIFEST.tsv](fixtures/P03_MANIFEST.tsv); Details stehen in [fixtures/README.md](fixtures/README.md).

Aktueller Nachweisstand:

- Qt-Quick-Anwendung startet mit der nativen macOS-Plattform und mit `QT_QPA_PLATFORM=offscreen`.
- `velin.qt.integration` prüft, dass Werte aus dem Rust-Kern über die C-ABI und eine C++20-Fassade bis in QML sichtbar sind.
- Alle automatisierten Tests laufen über CTest; die drei gebündelten Schriften werden dabei über Hash, Familie, Version und OFL-Text geprüft.
- `velin-model` enthält 17 Unit-Tests, 47 Integrationstests und einen Dokumentationstest (65 Modelltests). Der Workspace kommt auf **123 bestandene Rust-Tests**; neu sind 25 Befehlstests (inklusive 100.000 Änderungen mit Undo/Redo, Takt-Einfügen/-Löschen, Taktart-/Taktlängenänderung, Taktteilung/-verbindung, konservativer Zeiterhalt-Umverteilung mit Ausgleichstakt und konservativem „Taktzahl halten“), 10 Formattests (Ordner/ZIP, Manifest/Prüfsummen, Fremdfassung, Sicherung, Journal, 53-Bit-Ganzzahlen, exklusive Neuanlage, Ausgleichstakt-Kennzeichen), 6 Sitzungstests (automatische Journalisierung, Fremdfassungsschutz, Neuanlage, Recovery-Kopie, Kopie ohne Zielwechsel, Recovery-Metadaten) und die Revisions-/Serde-Tests.
- Nach dem Etappe-3-Zwischenstand wurden `cargo test --workspace --locked`, gezieltes Clippy und die Lizenzprüfung (37 externe Cargo-Pakete) ausgeführt. Die vollständigen `./scripts/check.sh`-, Release- und Reproduzierbarkeitsläufe stehen nach Etappe 3 noch aus; die zuletzt bestandenen Läufe belegen Etappe 2.
- Die Modellbenchmarks `velin-model-bench` bauen und validieren die P03-Notenlast S/M/L (bis 442.368 Tonereignisse); Messwerte stehen in [PERFORMANCE.md](PERFORMANCE.md).
- 360/360 Matrixfälle sind im Register `MS-001`–`MS-360` erfasst und je genau einem finalen Modul zugeordnet.
- Zwei getrennte Cargo-Targets, zwei getrennte Release-Builds und zwei P03-Generatorläufe waren für Etappe 2 byteidentisch (siehe `scripts/reproducibility-check.sh`); der Etappe-3-Neulauf steht aus.

## Projektstruktur

| Pfad | Inhalt |
|---|---|
| `crates/velin-time` | Exakte rationale Zeit; Etappe-1-Kern mit Tests. |
| `crates/velin-model` | D01-Datenmodell mit D02-Modellkern, UUIDv4-Identitätstyp, Validierung und Modelltests. |
| `crates/velin-document`, `velin-command` | Revisionen/Snapshots sowie Befehlssitzung mit ersten Befehlen, Undo/Redo und Auswahl/Cursor; weitere D04-/D05-Befehle offen. |
| `crates/velin-instruments`, `velin-tuning`, `velin-notation` | Instrumente, Stimmung und Notationssemantik. |
| `crates/velin-layout`, `velin-render` | Notensatz/Layout und Renderer-Daten. |
| `crates/velin-playback`, `velin-audio`, `velin-midi` | Wiedergabeplanung, Audio und MIDI. |
| `crates/velin-format`, `velin-extensions` | Vorläufiges `.velin` (Ordner/ZIP64, Manifest/Prüfsummen, 32-Takt-Blöcke), atomare Sicherung mit Rotation, Journal/Recovery; weitere Austauschformate und Erweiterungslogik offen. |
| `crates/velin-session`, `velin-accessibility`, `velin-external` | Sitzungskoordination (`DocumentWorkspace` mit Datei, Journal, Speichern und Recovery-Inspektion), Barrierefreiheit und optionale externe Adapter. |
| `crates/velin-testkit`, `velin-bench` | P03-Fixtures und Entwicklungsbenchmarks. |
| `crates/velin-ui-bridge` | Versionierte C-ABI-Bibliothek. |
| `apps/velin-desktop` | Qt-Quick-Anwendung, C++20-Fassade und Klaviereditor. |
| `apps/velin-cli` | Kommandozeilengerüst; X03-Aufträge folgen später. |
| `tests` | Qt-Test und CTest-Verdrahtung. |
| `scripts` | Bootstrap, Prüfung, Release, Fixtures, Lizenz-, Schrift- und Registervalidierung. |
| `cmake` | Rust-Buildanbindung. |
| `resources/fonts` | Inter 4.001, Source Serif 4.004, Bravura 1.482 mit OFL-Lizenzen und Prüfsummen. |
| `REQUIREMENTS.tsv` | Vollständiges Anforderungsregister mit 1.699 Zeilen. |
| `ARCHITECTURE.md` | Verbindliche Modulgrenzen, Ownership, Threading und Kommunikationswege. |
| `Prompts` | Etappen-Prompts und Regeln für die Fortsetzung (Arbeitspakete 1–16). |

Die vollständige Modulverantwortung und die geplanten Abhängigkeitsrichtungen stehen in [ARCHITECTURE.md](ARCHITECTURE.md). Die dauerhaften Arbeitsregeln stehen in [AGENTS.md](AGENTS.md). Der aktuelle Stand und der nächste Schritt stehen in [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) und [SESSION_HANDOFF.md](SESSION_HANDOFF.md).

## Entscheidungen und Einschränkungen

- Die Anwendung verwendet **Qt 6.8.3 mit Qt Quick** und **Rust 2024**, verbunden über eine versionierte C-ABI und eine kleine C++20-Fassade.
- Der QML-Buildcache ist in Etappe 1 deaktiviert (`NO_CACHEGEN`), weil Qt sonst buildverzeichnisabhängige QML-Metadaten erzeugt. Mit dieser Einstellung sind zwei unabhängige Release-Builds bitgleich. Eine spätere Optimierung muss die Reproduzierbarkeit erhalten.
- Qt 6.8.3 deklariert `AGL.framework` noch als Link-Abhängigkeit. Das macOS-27-SDK liefert keinen Link-Stub mehr; CMake entfernt diesen veralteten Eintrag, während QtGui AGL zur Laufzeit aus dem Systemcache lädt. Details in [KNOWN_ISSUES.md](KNOWN_ISSUES.md).
- Die Schriften Inter 4.001, Source Serif 4.004 und Bravura 1.482 sind mit den in V04 geforderten SHA-256-Werten unter `resources/fonts/` gebündelt, unter OFL 1.1 lizenziert und werden von der Anwendung registriert. Details in [resources/fonts/README.md](resources/fonts/README.md).
- Die P03-Generatoren schreiben ein deterministisches Testkit-Format, noch keine nativen `.velin`-Dateien. Ein vorläufiger nativer Writer/Reader existiert in `velin-format` (DEC-0020); eine native P03-Fixturesuite und der eingefrorene X01-Feldvertrag stehen aus.
- P0 ist noch nicht abgeschlossen. Etappe 2 wurde auf ausdrücklichen Auftrag vor dem P0-Gate abgeschlossen und umfasst das vollständige D01-Datenmodell und den D02-Modellkern. Etappe 3 (Bearbeitung, Undo und Speicherung) ist ausdrücklich beauftragt und in Bearbeitung; D03–D05 und X01 sind noch nicht vollständig. Die offenen P0-Punkte sind in [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) geführt.
- Die D01-Pflichtfelder (Stil, Mixer, Ressourcen, Form-/Zeitspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte) sind im Modell umgesetzt und validiert (DEC-0019). Ihre fachliche Auswertung in Satz, Wiedergabe und Mischung folgt in den Fach-Etappen; Feld- und Formatvertrag bleiben P0.7.

## Lizenz

Der Quellcode steht unter **GPL-3.0-or-later**; der Lizenztext liegt in [LICENSE](LICENSE). Eine Übersicht der Abhängigkeiten und ihrer Lizenzen steht in [THIRD_PARTY.md](THIRD_PARTY.md).
