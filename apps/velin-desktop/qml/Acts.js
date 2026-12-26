.pragma library
// Befehle mit Name und Vorgabetaste, mitgelieferte Paletten und Hilfetexte.
// Suche, Paletten, Tastenbelegung und Werkzeugleiste greifen hierauf zu.

// Kennung, Name, Gruppe, Taste, Wortlaut für das Befehlsfeld, Zeichen.
// Ohne Wortlaut kennt die Oberfläche die Handlung unter ihrer Kennung.
const doing = [
    ["new", "Neue Partitur", "Datei", "Ctrl+N"],
    ["open", "Öffnen", "Datei", "Ctrl+O"],
    ["openWindow", "In neuem Fenster öffnen", "Datei", "Ctrl+Shift+O"],
    ["window", "Neues Fenster", "Datei", "Ctrl+Shift+N"],
    ["close", "Fenster schließen", "Datei", "Ctrl+W"],
    ["save", "Speichern", "Datei", "Ctrl+S"],
    ["saveAs", "Speichern unter", "Datei", "Ctrl+Shift+S"],
    ["export", "Exportieren", "Datei", "Ctrl+E"],
    ["share", "Freigabekopie", "Datei", "", "teilen"],
    ["hear", "Audio oder Video abhören", "Datei", "", "abhören"],
    ["cancelExport", "Export abbrechen", "Datei", "", "abbrechen"],
    ["print", "Drucken", "Datei", "Ctrl+P"],
    ["settings", "Voreinstellungen", "Datei", "Ctrl+,"],
    ["extensions", "Erweiterungen", "Datei", "", "erweiterungen"],
    ["help", "Hilfe", "Datei", "F1"],

    ["undo", "Rückgängig", "Bearbeiten", "Ctrl+Z"],
    ["redo", "Wiederholen", "Bearbeiten", "Ctrl+Shift+Z"],
    ["cut", "Ausschneiden", "Bearbeiten", "Ctrl+X"],
    ["copy", "Kopieren", "Bearbeiten", "Ctrl+C"],
    ["paste", "Einsetzen", "Bearbeiten", "Ctrl+V"],
    ["merge", "Einsetzen und vereinen", "Bearbeiten", "Ctrl+Shift+V"],
    ["trade", "Mit der Zwischenablage tauschen", "Bearbeiten", "Ctrl+Alt+V"],
    ["trim", "Zeit entfernen", "Bearbeiten", "Ctrl+Shift+X"],
    ["selectAll", "Alles wählen", "Bearbeiten", "Ctrl+A"],
    ["growUp", "Zeile darüber dazu", "Bearbeiten", "Alt+Shift+Up"],
    ["growDown", "Zeile darunter dazu", "Bearbeiten", "Alt+Shift+Down"],
    ["duplicate", "Duplizieren", "Bearbeiten", "Ctrl+D"],
    ["duplicateAll", "Mit allen Zeichen duplizieren", "Bearbeiten", "Ctrl+Shift+D"],
    ["repeat", "Auswahl dahinter wiederholen", "Bearbeiten", "R"],
    ["erase", "Löschen", "Bearbeiten", ""],
    ["transpose", "Transponieren", "Bearbeiten", "Ctrl+Shift+T"],
    ["flip", "Hals, Gabel oder Bogen umkehren", "Bearbeiten", "X"],
    ["muffle", "Saiten gedämpft anschlagen", "Bearbeiten", "Shift+X"],
    ["respell", "Enharmonisch umschreiben", "Bearbeiten", "J"],
    ["ton allein höher", "Gehaltenen Ton allein höher", "Bearbeiten", "", "ton allein höher"],
    ["ton allein tiefer", "Gehaltenen Ton allein tiefer", "Bearbeiten", "", "ton allein tiefer"],
    ["find", "Suchen", "Bearbeiten", "Ctrl+F"],
    ["commands", "Befehlsfeld", "Bearbeiten", "/"],

    ["write", "Schreiben", "Eingabe", "N"],
    ["letters", "Noten tippen", "Eingabe", ""],
    ["rest", "Pause schreiben", "Eingabe", ""],
    ["long9", "Longa", "Eingabe", "9"],
    ["long8", "Brevis", "Eingabe", "8"],
    ["long7", "Ganze", "Eingabe", "7"],
    ["long6", "Halbe", "Eingabe", "6"],
    ["long5", "Viertel", "Eingabe", "5"],
    ["long4", "Achtel", "Eingabe", "4"],
    ["long3", "Sechzehntel", "Eingabe", "3"],
    ["long2", "Zweiunddreißigstel", "Eingabe", "2"],
    ["long1", "Vierundsechzigstel", "Eingabe", "1"],
    ["dot", "Punktierung", "Eingabe", "."],
    ["doubleDot", "Zwei Punkte", "Eingabe", ":"],
    ["tie", "Haltebogen", "Eingabe", "T"],
    ["slash", "Schrägstrich schreiben", "Eingabe", "V"],
    ["unison", "Ton verdoppeln", "Eingabe", "Alt+E"],
    ["setFlat", "Be ♭", "Vorzeichen", ""],
    ["setNatural", "Auflösungszeichen ♮", "Vorzeichen", ""],
    ["setSharp", "Kreuz ♯", "Vorzeichen", ""],
    ["setDoubleFlat", "Doppel-Be", "Vorzeichen", ""],
    ["setDoubleSharp", "Doppelkreuz", "Vorzeichen", ""],
    ["flat", "Erniedrigen", "Tonhöhe", "-"],
    ["natural", "Auflösen", "Tonhöhe", "="],
    ["sharp", "Erhöhen", "Tonhöhe", "+"],
    ["doubleFlat", "Doppelt erniedrigen", "Tonhöhe", ""],
    ["doubleSharp", "Doppelt erhöhen", "Tonhöhe", ""],
    ["cue", "Stichnoten", "Bearbeiten", "", "stichnoten"],
    ["shown", "Vorzeichen immer zeigen", "Vorzeichen", "", "vorzeichen zeigen"],
    ["cautious", "Vorzeichen in Klammern", "Vorzeichen", "", "vorzeichen klammer"],
    ["unshown", "Vorzeichen ausblenden", "Vorzeichen", "", "vorzeichen aus"],
    ["voice1", "Stimme 1", "Eingabe", "Alt+1"],
    ["voice2", "Stimme 2", "Eingabe", "Alt+2"],
    ["voice3", "Stimme 3", "Eingabe", "Alt+3"],
    ["voice4", "Stimme 4", "Eingabe", "Alt+4"],
    ["group2", "Duole", "Eingabe", "Ctrl+2", "duole"],
    ["group3", "Triole", "Eingabe", "Ctrl+3", "triole"],
    ["group4", "Quartole", "Eingabe", "Ctrl+4", "quartole"],
    ["group5", "Quintole", "Eingabe", "Ctrl+5", "quintole"],
    ["group6", "Sextole", "Eingabe", "Ctrl+6", "sextole"],
    ["group7", "Septole", "Eingabe", "Ctrl+7", "septole"],
    ["group8", "Oktole", "Eingabe", "Ctrl+8", "oktole"],
    ["group9", "Nonole", "Eingabe", "Ctrl+9", "nonole"],
    ["byLength", "Dauer zuerst schreiben", "Eingabe", ""],
    ["byPitch", "Ton zuerst schreiben", "Eingabe", ""],
    ["byRhythm", "Nur Rhythmus schreiben", "Eingabe", ""],
    ["byChange", "Nur Tonhöhe ändern", "Eingabe", ""],
    ["byPush", "Einschieben statt überschreiben", "Eingabe", ""],
    ["mark", "Übemarke", "Text", "M"],
    ["lyric", "Liedtext", "Text", "L"],
    ["chord", "Akkordsymbol", "Text", "K"],
    ["chordStyle", "Schreibweise der Akkordsymbole", "Text", ""],
    ["text", "Stimmentext", "Text", "Ctrl+T"],
    ["systemText", "Systemtext", "Text", "Ctrl+Alt+T"],
    ["expressionText", "Vortragsbezeichnung", "Text", ""],
    ["pizz", "Pizzicato", "Text", "", "text pizz."],
    ["arco", "Arco", "Text", "", "text arco"],
    ["legato", "Legato", "Text", "", "text legato"],
    ["muted", "Mit Dämpfer", "Text", "", "text con sord."],
    ["unmuted", "Ohne Dämpfer", "Text", "", "text senza sord."],
    ["playTremolo", "Tremolo spielen", "Text", "", "text tremolo"],
    ["playMute", "Gedämpft spielen", "Text", "", "text mute"],
    ["playOpen", "Offen spielen", "Text", "", "text open"],
    ["playDistort", "Verzerrt spielen", "Text", "", "text distort"],
    ["playOverdrive", "Mit Overdrive spielen", "Text", "", "text overdrive"],
    ["playHarmonics", "Flageoletts spielen", "Text", "", "text harmonics"],
    ["playJazz", "Mit Jazzklang spielen", "Text", "", "text jazz tone"],
    ["playNormal", "Wieder gewöhnlich spielen", "Text", "", "text normal"],
    ["meter", "Taktart", "Eingabe", ""],
    ["key", "Tonart", "Eingabe", ""],

    ["barBack", "Einen Takt zurück", "Bewegen", "Ctrl+Left"],
    ["barNext", "Einen Takt weiter", "Bewegen", "Ctrl+Right"],
    ["lineStart", "Zum Anfang der Zeile", "Bewegen", "Home"],
    ["lineEnd", "Zum Ende der Zeile", "Bewegen", "End"],
    ["pieceStart", "Zum Anfang des Stücks", "Bewegen", "Ctrl+Home"],
    ["pieceEnd", "Zum Ende des Stücks", "Bewegen", "Ctrl+End"],
    ["barBackAdd", "Einen Takt davor dazunehmen", "Bewegen", "Ctrl+Shift+Left"],
    ["barNextAdd", "Einen Takt dahinter dazunehmen", "Bewegen", "Ctrl+Shift+Right"],
    ["lineStartAdd", "Bis zum Anfang der Zeile wählen", "Bewegen", "Shift+Home"],
    ["lineEndAdd", "Bis zum Ende der Zeile wählen", "Bewegen", "Shift+End"],
    ["pieceStartAdd", "Bis zum Anfang des Stücks wählen", "Bewegen", "Ctrl+Shift+Home"],
    ["pieceEndAdd", "Bis zum Ende des Stücks wählen", "Bewegen", "Ctrl+Shift+End"],
    ["pageBack", "Eine Seite zurück", "Bewegen", ""],
    ["pageNext", "Eine Seite weiter", "Bewegen", ""],

    ["sekundeUp", "Sekunde darüber", "Intervalle", "", "sekunde darüber"],
    ["sekundeDown", "Sekunde darunter", "Intervalle", "", "sekunde darunter"],
    ["terzUp", "Terz darüber", "Intervalle", "", "terz darüber"],
    ["terzDown", "Terz darunter", "Intervalle", "", "terz darunter"],
    ["quarteUp", "Quarte darüber", "Intervalle", "", "quarte darüber"],
    ["quarteDown", "Quarte darunter", "Intervalle", "", "quarte darunter"],
    ["quinteUp", "Quinte darüber", "Intervalle", "", "quinte darüber"],
    ["quinteDown", "Quinte darunter", "Intervalle", "", "quinte darunter"],
    ["sexteUp", "Sexte darüber", "Intervalle", "", "sexte darüber"],
    ["sexteDown", "Sexte darunter", "Intervalle", "", "sexte darunter"],
    ["septimeUp", "Septime darüber", "Intervalle", "", "septime darüber"],
    ["septimeDown", "Septime darunter", "Intervalle", "", "septime darunter"],
    ["oktaveUp", "Oktave darüber", "Intervalle", "", "oktave darüber"],
    ["oktaveDown", "Oktave darunter", "Intervalle", "", "oktave darunter"],
    ["noneUp", "None darüber", "Intervalle", "", "none darüber"],
    ["noneDown", "None darunter", "Intervalle", "", "none darunter"],
    ["dezimeUp", "Dezime darüber", "Intervalle", "", "dezime darüber"],
    ["dezimeDown", "Dezime darunter", "Intervalle", "", "dezime darunter"],

    ["play", "Wiedergabe oder Pause", "Wiedergabe", "Space"],
    ["resume", "Ab der letzten Stelle weiterspielen", "Wiedergabe", "Alt+Space"],
    ["record", "Aufnehmen", "Wiedergabe", "Alt+R"],
    ["pulse", "Mit eigenem Puls aufnehmen", "Wiedergabe", ""],
    ["click", "Metronom", "Wiedergabe", ""],
    ["loop", "Schleife", "Wiedergabe", ""],
    ["preview", "Ton bei Eingabe und Klick", "Wiedergabe", ""],
    ["place", "Ort ansagen", "Wiedergabe", "W"],

    ["viewFlow", "Zwischen Seite und Fortlaufend wechseln", "Ansicht", "F"],
    ["viewPrint", "Druckprobe ein oder aus", "Ansicht", "P"],
    ["lensNext", "Nächste Stimme zeigen", "Ansicht", "Tab"],
    ["lensBack", "Vorige Stimme zeigen", "Ansicht", "Shift+Tab"],
    ["properties", "Eigenschaften", "Ansicht", "Ctrl+I"],
    ["palettes", "Paletten", "Ansicht", "Ctrl+Shift+P"],
    ["mixer", "Mischer", "Ansicht", ""],
    ["limiter", "Limiter", "Wiedergabe", "", "limiter"],
    ["mixerApart", "Mischer in eigenem Fenster", "Ansicht", "", "mischer ablösen"],
    ["mixerBack", "Mischer andocken", "Ansicht", "", "mischer andocken"],
    ["pages", "Seitenübersicht", "Ansicht", "Ctrl+Shift+M"],
    ["timeline", "Zeitachse", "Ansicht", ""],
    ["piano", "Klavier", "Ansicht", ""],
    ["braille", "Musikbraille", "Ansicht", ""],
    ["ensemble", "Besetzung", "Ansicht", ""],
    ["about", "Titel und Angaben", "Ansicht", ""],
    ["page", "Seite einrichten", "Ansicht", ""],
    ["layout", "Layout bearbeiten", "Ansicht", "", "layout"],
    ["pageLess", "Eine Seite sparen", "Ansicht", "", "seite sparen"],
    ["layoutAll", "Layout für alle Stimmen übernehmen", "Ansicht", "", "layout für alle"],
    ["animation", "Animationen", "Ansicht", ""],
    ["followGlide", "Bild läuft bei der Wiedergabe mit", "Ansicht", "", "bild mitlaufen"],
    ["followJump", "Bild springt bei der Wiedergabe am Rand", "Ansicht", "", "bild springen"],
    ["followOff", "Bild bleibt bei der Wiedergabe stehen", "Ansicht", "", "bild aus"],
    ["hopNow", "Klick beim Abspielen springt sofort", "Wiedergabe", "", "sprung sofort"],
    ["hopBeat", "Klick beim Abspielen springt im Takt", "Wiedergabe", "", "sprung im takt"],
    ["theme", "Hell oder dunkel", "Ansicht", ""],
    ["full", "Vollbild", "Ansicht", ""],
    ["zoomIn", "Vergrößern", "Ansicht", "Ctrl++"],
    ["zoomOut", "Verkleinern", "Ansicht", "Ctrl+-"],
    ["zoomFull", "Originalgröße", "Ansicht", "Ctrl+0"],
    ["zoomWide", "Auf Seitenbreite", "Ansicht", "", "zoom breite"],
    ["zoomPage", "Ganze Seite zeigen", "Ansicht", "", "zoom seite"],
    ["zoomAll", "Ganze Partitur zeigen", "Ansicht", "Ctrl+Alt+0", "zoom alles"],
    ["pads", "Schlagzeugpads", "Ansicht", "", "pads"],
    ["restsTogether", "Leere Takte im Auszug zusammenfassen", "Ansicht", ""],

    ["ppp", "Pianissimo possibile", "Dynamik", "", "ppp", "\ue52a"],
    ["pp", "Pianissimo", "Dynamik", "", "pp", "\ue52b"],
    ["p", "Piano", "Dynamik", "", "p", "\ue520"],
    ["mp", "Mezzopiano", "Dynamik", "", "mp", "\ue52c"],
    ["mf", "Mezzoforte", "Dynamik", "", "mf", "\ue52d"],
    ["f", "Forte", "Dynamik", "", "f", "\ue522"],
    ["ff", "Fortissimo", "Dynamik", "", "ff", "\ue52f"],
    ["fff", "Forte fortissimo", "Dynamik", "", "fff", "\ue530"],
    ["sfz", "Sforzato", "Dynamik", "", "sfz", "\ue539"],
    ["fp", "Fortepiano", "Dynamik", "", "fp", "\ue534"],
    ["sf", "Sforzando", "Dynamik", "", "sf", "\ue536"],
    ["fz", "Forzando", "Dynamik", "", "fz", "\ue535"],
    ["rf", "Rinforzando", "Dynamik", "", "rf", "\ue53c"],
    ["rfz", "Rinforzato", "Dynamik", "", "rfz", "\ue53d"],
    ["sff", "Starkes Sforzando", "Dynamik", "", "sff", ""],
    ["sffz", "Starkes Sforzato", "Dynamik", "", "sffz", "\ue53b"],
    ["sfp", "Sforzando, dann piano", "Dynamik", "", "sfp", "\ue537"],
    ["pf", "Piano, dann sofort forte", "Dynamik", "", "pf", "\ue52e"],
    ["cresc", "Crescendo als Gabel", "Dynamik", "", "<", "\ue53e"],
    ["decresc", "Decrescendo als Gabel", "Dynamik", "", ">", "\ue53f"],
    ["crescWord", "Crescendo als Wort", "Dynamik", "", "cresc."],
    ["dimWord", "Diminuendo als Wort", "Dynamik", "", "dim."],

    ["fermata", "Fermate", "Tempo", "", "fermate 150%", "\ue4c0"],
    ["beat4", "Viertel = Schläge pro Minute", "Tempo", "", "tempo 4=120", "\ue1d5"],
    ["beat2", "Halbe = Schläge pro Minute", "Tempo", "", "tempo 2=60", "\ue1d3"],
    ["beat8", "Achtel = Schläge pro Minute", "Tempo", "", "tempo 8=240", "\ue1d7"],
    ["beat4dot", "Punktierte Viertel = Schläge pro Minute", "Tempo", "", "tempo 4.=80", "\ue1d5\u2009\ue1e7"],
    ["beat2dot", "Punktierte Halbe = Schläge pro Minute", "Tempo", "", "tempo 2.=40", "\ue1d3\u2009\ue1e7"],
    ["beat8dot", "Punktierte Achtel = Schläge pro Minute", "Tempo", "", "tempo 8.=160", "\ue1d7\u2009\ue1e7"],
    ["beat1", "Ganze = Schläge pro Minute", "Tempo", "", "tempo 1=30", "\ue1d2"],
    ["beat16", "Sechzehntel = Schläge pro Minute", "Tempo", "", "tempo 16=480", "\ue1d9"],
    ["mod1", "Viertel wie punktierte Viertel", "Tempo", "", "tempo 4=4."],
    ["mod2", "Punktierte Viertel wie Viertel", "Tempo", "", "tempo 4.=4"],
    ["mod3", "Halbe wie Viertel", "Tempo", "", "tempo 2=4"],
    ["mod4", "Viertel wie Halbe", "Tempo", "", "tempo 4=2"],
    ["mod5", "Achtel wie Achtel", "Tempo", "", "tempo 8=8"],
    ["mod6", "Viertel wie Viertel", "Tempo", "", "tempo 4=4"],
    ["mod7", "Punktierte Achtel wie Viertel", "Tempo", "", "tempo 8.=4"],
    ["grave", "Grave", "Tempo", "", "tempo Grave"],
    ["largo", "Largo", "Tempo", "", "tempo Largo"],
    ["lento", "Lento", "Tempo", "", "tempo Lento"],
    ["larghetto", "Larghetto", "Tempo", "", "tempo Larghetto"],
    ["adagio", "Adagio", "Tempo", "", "tempo Adagio"],
    ["andante", "Andante", "Tempo", "", "tempo Andante"],
    ["andantino", "Andantino", "Tempo", "", "tempo Andantino"],
    ["moderato", "Moderato", "Tempo", "", "tempo Moderato"],
    ["allegretto", "Allegretto", "Tempo", "", "tempo Allegretto"],
    ["allegro", "Allegro", "Tempo", "", "tempo Allegro"],
    ["vivace", "Vivace", "Tempo", "", "tempo Vivace"],
    ["presto", "Presto", "Tempo", "", "tempo Presto"],
    ["prestissimo", "Prestissimo", "Tempo", "", "tempo Prestissimo"],
    ["rit", "Ritardando", "Tempo", "", "rit."],
    ["rall", "Rallentando", "Tempo", "", "rall."],
    ["allarg", "Allargando", "Tempo", "", "allarg."],
    ["calando", "Calando", "Tempo", "", "calando"],
    ["accel", "Accelerando", "Tempo", "", "accel."],
    ["stringendo", "Stringendo", "Tempo", "", "string."],
    ["atempo", "A tempo", "Tempo", "", "a tempo"],
    ["primo", "Tempo primo", "Tempo", "", "tempo Tempo I"],
    ["swing", "Swing", "Tempo", "", "swing"],
    ["straight", "Gerade Achtel", "Tempo", "", "gerade"],

    ["pedalStar", "Pedal mit Stern", "Klavier", "", "pedal stern"],
    ["pedal", "Pedal", "Klavier", "", "pedal", "\ue650"],
    ["pedalHooks", "Pedal als Linie", "Klavier", "", "pedal eckig"],
    ["pedalSlopeEnd", "Pedal, Ende schräg", "Klavier", "", "pedal ende schräg"],
    ["pedalSlopes", "Pedal, beide Enden schräg", "Klavier", "", "pedal schräg"],
    ["pedalSlopeStart", "Pedal, Anfang schräg", "Klavier", "", "pedal anfang schräg"],
    ["pedalChange", "Pedalwechsel", "Klavier", "", "pedalwechsel"],
    ["8va", "Oktave höher", "Tonhöhe", "", "8va", "\ue511"],
    ["8vb", "Oktave tiefer", "Tonhöhe", "", "8vb", "\ue51c"],
    ["15ma", "Zwei Oktaven höher", "Tonhöhe", "", "15ma", "\ue515"],
    ["15mb", "Zwei Oktaven tiefer", "Tonhöhe", "", "15mb"],
    ["line", "Textlinie", "Linien", "", "linie"],
    ["lineAll", "Textlinie für alle Stimmen", "Linien", "", "linie alle"],
    ["arrow", "Pfeil", "Linien", "", "pfeil"],

    ["single", "Einfacher Taktstrich", "Taktstriche", "", "taktstrich einfach", "\ue030"],
    ["double", "Doppelstrich", "Taktstriche", "", "taktstrich doppelt", "\ue031"],
    ["final", "Schlussstrich", "Taktstriche", "", "taktstrich schluss", "\ue032"],
    ["barReverse", "Umgekehrter Schlussstrich", "Taktstriche", "", "taktstrich umgekehrt"],
    ["barHeavy", "Dicker Taktstrich", "Taktstriche", "", "taktstrich dick"],
    ["barHeavies", "Doppelter dicker Taktstrich", "Taktstriche", "", "taktstrich doppelt dick"],
    ["dashed", "Gestrichelter Taktstrich", "Taktstriche", "", "taktstrich gestrichelt", "\ue036"],
    ["dotted", "Gepunkteter Taktstrich", "Taktstriche", "", "taktstrich gepunktet"],
    ["barNone", "Unsichtbarer Taktstrich", "Taktstriche", "", "taktstrich unsichtbar"],
    ["repeatBars", "Auswahl als Wiederholung", "Wiederholungen", "", "wiederholung", "\ue040"],
    ["repeatStart", "Wiederholung, Anfang", "Wiederholungen", "", "wiederholung anfang"],
    ["repeatEnd", "Wiederholung, Ende", "Wiederholungen", "", "wiederholung ende"],
    ["repeatBoth", "Wiederholung, Ende und Anfang", "Wiederholungen", "", "wiederholung ende und anfang"],
    ["simile", "Faulenzer, ein Takt", "Wiederholungen", "", "faulenzer", "\ue500"],
    ["simile2", "Faulenzer, zwei Takte", "Wiederholungen", "", "faulenzer 2", "\ue501"],
    ["simile4", "Faulenzer, vier Takte", "Wiederholungen", "", "faulenzer 4", "\ue502"],
    ["volta1", "Erste Klammer", "Wiederholungen", "", "klammer 1"],
    ["volta2", "Zweite Klammer", "Wiederholungen", "", "klammer 2"],
    ["volta2closed", "Zweite Klammer, geschlossen", "Wiederholungen", "", "klammer 2 zu"],
    ["volta3", "Dritte Klammer", "Wiederholungen", "", "klammer 3"],
    ["segno", "Segno", "Wiederholungen", "", "segno", "\ue047"],
    ["coda", "Coda", "Wiederholungen", "", "coda", "\ue048"],
    ["fine", "Fine", "Wiederholungen", "", "fine"],
    ["tocoda", "Zur Coda", "Wiederholungen", "", "zur coda"],
    ["tocodaSign", "Zur Coda als Zeichen", "Wiederholungen", "", "zur coda zeichen"],
    ["dacapo", "Da capo", "Wiederholungen", "", "d.c."],
    ["dcfine", "D.C. al Fine", "Wiederholungen", "", "d.c. al fine"],
    ["dccoda", "D.C. al Coda", "Wiederholungen", "", "d.c. al coda"],
    ["dalsegno", "Dal segno", "Wiederholungen", "", "d.s."],
    ["dsfine", "D.S. al Fine", "Wiederholungen", "", "d.s. al fine"],
    ["dscoda", "D.S. al Coda", "Wiederholungen", "", "d.s. al coda"],
    ["newLine", "Neue Zeile ab hier", "Layout", "", "neue zeile"],
    ["newPage", "Neue Seite ab hier", "Layout", "", "neue seite"],
    ["newSection", "Neuer Satz ab hier", "Layout", ""],
    ["rowKeep", "Auswahl in einer Zeile halten", "Layout", ""],
    ["roomUnder", "Mindestraum unter der Zeile", "Layout", "", "raum unter"],
    ["roomOver", "Mindestraum über der Zeile", "Layout", "", "raum oben"],
    ["roomExact", "Genauer Raum unter der Zeile", "Layout", "", "raum genau"],
    ["frameAbove", "Freier Raum als Rahmen", "Layout", ""],
    ["frameBeside", "Lücke vor dem Takt", "Layout", ""],
    ["frameText", "Textblock über der Zeile", "Layout", ""],
    ["gripLegend", "Griffübersicht am Anfang", "Layout", "", "griffübersicht"],
    ["rules", "Notenlinien ändern", "Layout", "", "notenlinien"],
    ["barBefore", "Takt davor einfügen", "Layout", ""],
    ["noBreak", "Hier nicht umbrechen", "Layout", ""],
    ["rowDown", "Takt in die nächste Zeile", "Layout", ""],
    ["rowUp", "Takt in die vorige Zeile", "Layout", ""],
    ["rowsLock", "Alle Zeilen festhalten", "Layout", ""],
    ["rowsFree", "Alle Umbrüche freigeben", "Layout", ""],
    ["barAdd", "Takt danach einfügen", "Takt und Form", ""],
    ["barsAppend", "Acht Takte anhängen", "Takt und Form", ""],
    ["barRemove", "Takte entfernen", "Takt und Form", ""],
    ["barEmpty", "Takte leeren, Pause bleibt", "Takt und Form", ""],
    ["split", "Takt am Cursor teilen", "Takt und Form", "", "takt teilen"],
    ["join", "Mit dem nächsten Takt verbinden", "Takt und Form", "", "takte verbinden"],
    ["switch", "Instrument wechseln", "Takt und Form", "", "instrumentwechsel"],
    ["tab", "Tabulatur zeigen", "Takt und Form", "", "tabulatur"],
    ["tabRhythm", "Tabulatur mit Rhythmus", "Takt und Form", "", "tabulatur rhythmus"],
    ["tabFrets", "Tabulatur nur mit Bünden", "Takt und Form", "", "tabulatur bünde"],
    ["strings", "Saiten und Kapodaster", "Werkzeuge", "", "saiten"],
    ["grip", "Griffbild", "Werkzeuge", "", "griff"],
    ["gripAll", "Griffe zu allen Akkordsymbolen", "Werkzeuge", "", "griffe"],

    ["treble", "Violinschlüssel", "Schlüssel", "", "schlüssel violin", "\ue050"],
    ["treble8down", "Violinschlüssel, 8 tiefer", "Schlüssel", "", "schlüssel violin 8 tiefer", "\ue052"],
    ["treble8up", "Violinschlüssel, 8 höher", "Schlüssel", "", "schlüssel violin 8 höher", "\ue053"],
    ["treble15up", "Violinschlüssel, 15 höher", "Schlüssel", "", "schlüssel violin 15 höher", "\ue054"],
    ["bass", "Bassschlüssel", "Schlüssel", "", "schlüssel bass", "\ue062"],
    ["alto", "Altschlüssel", "Schlüssel", "", "schlüssel alt", "\ue05c"],
    ["tenor", "Tenorschlüssel", "Schlüssel", "", "schlüssel tenor", "\ue05c"],
    ["bass8down", "Bassschlüssel, 8 tiefer", "Schlüssel", "", "schlüssel bass 8 tiefer", "\ue064"],
    ["bass8up", "Bassschlüssel, 8 höher", "Schlüssel", "", "schlüssel bass 8 höher", "\ue065"],
    ["drums", "Schlagzeugschlüssel", "Schlüssel", "", "schlüssel schlagzeug", "\ue069"],

    ["soprano", "Sopranschlüssel", "Schlüssel", "", "schlüssel sopran", "\ue05c"],
    ["mezzo", "Mezzosopranschlüssel", "Schlüssel", "", "schlüssel mezzosopran", "\ue05c"],
    ["baritone", "Baritonschlüssel", "Schlüssel", "", "schlüssel bariton", "\ue062"],
    ["french", "Französischer Violinschlüssel", "Schlüssel", "", "schlüssel französisch", "\ue050"],
    ["clefTab", "Tabulaturschlüssel", "Schlüssel", "", "schlüssel tabulatur"],
    ["clefTab4", "Tabulaturschlüssel für vier Saiten", "Schlüssel", "", "schlüssel tabulatur 4 saiten"],
    ["key0", "C-Dur oder a-Moll", "Tonarten", ""],
    ["keyNone", "Ohne feste Tonart", "Tonarten", ""],
    ["key1", "G-Dur oder e-Moll", "Tonarten", ""],
    ["key2", "D-Dur oder h-Moll", "Tonarten", ""],
    ["key3", "A-Dur oder fis-Moll", "Tonarten", ""],
    ["key4", "E-Dur oder cis-Moll", "Tonarten", ""],
    ["key5", "H-Dur oder gis-Moll", "Tonarten", ""],
    ["key6", "Fis-Dur oder dis-Moll", "Tonarten", ""],
    ["key7", "Cis-Dur oder ais-Moll", "Tonarten", ""],
    ["key-1", "F-Dur oder d-Moll", "Tonarten", ""],
    ["key-2", "B-Dur oder g-Moll", "Tonarten", ""],
    ["key-3", "Es-Dur oder c-Moll", "Tonarten", ""],
    ["key-4", "As-Dur oder f-Moll", "Tonarten", ""],
    ["key-5", "Des-Dur oder b-Moll", "Tonarten", ""],
    ["key-6", "Ges-Dur oder es-Moll", "Tonarten", ""],
    ["key-7", "Ces-Dur oder as-Moll", "Tonarten", ""],

    ["meter4/4", "Taktart 4/4", "Taktarten", ""],
    ["meter3/4", "Taktart 3/4", "Taktarten", ""],
    ["meter2/4", "Taktart 2/4", "Taktarten", ""],
    ["meter6/8", "Taktart 6/8", "Taktarten", ""],
    ["meterC", "Taktart C", "Taktarten", ""],
    ["meterC|", "Taktart alla breve", "Taktarten", ""],
    ["meter2/2", "Taktart 2/2", "Taktarten", ""],
    ["meter3/8", "Taktart 3/8", "Taktarten", ""],
    ["meter9/8", "Taktart 9/8", "Taktarten", ""],
    ["meter12/8", "Taktart 12/8", "Taktarten", ""],
    ["meter5/4", "Taktart 5/4", "Taktarten", ""],
    ["meter6/4", "Taktart 6/4", "Taktarten", ""],
    ["meter3/2", "Taktart 3/2", "Taktarten", ""],
    ["meter4/2", "Taktart 4/2", "Taktarten", ""],
    ["meter5/8", "Taktart 5/8", "Taktarten", ""],
    ["meter7/8", "Taktart 7/8", "Taktarten", ""],

    ["tuning", "Stimmung und Kammerton", "Werkzeuge", "", "stimmung"],
    ["ambitus", "Ambitus", "Tonhöhe", "", "ambitus"],
    ["clean", "Satzbild bereinigen", "Werkzeuge", "", "bereinigen"],
    ["snippet", "Ausschnitt als Bild", "Werkzeuge", "", "ausschnitt"],
    ["pasteDouble", "Mit doppelter Dauer einsetzen", "Bearbeiten", ""],
    ["pasteHalf", "Mit halber Dauer einsetzen", "Bearbeiten", ""],
    ["double2", "Dauern verdoppeln", "Werkzeuge", "", "doppelt"],
    ["halve", "Dauern halbieren", "Werkzeuge", "", "halb"],
    ["reverse", "Krebs", "Werkzeuge", "", "krebs"],
    ["mirror", "Umkehrung", "Werkzeuge", "", "spiegeln"],
    ["distribute", "Takte auf Zeilen verteilen", "Werkzeuge", "", "verteilen"],
    ["gather", "Zeilen zusammenfassen", "Werkzeuge", "", "zusammenfassen"],
    ["lilypond", "Liedtext für LilyPond kopieren", "Werkzeuge", "", "liedtext lilypond"]
]
// Zeichen an der Note: Wortlaut, Name, Gruppe, Taste, Zeichen.
const signs = [
    ["staccato", "Staccato", "Artikulation", "Shift+S", "\ue4a2"],
    ["tenuto", "Tenuto", "Artikulation", "Shift+N", "\ue4a4"],
    ["accent", "Akzent", "Artikulation", "Shift+V", "\ue4a0"],
    ["marcato", "Marcato", "Artikulation", "Shift+O", "\ue4ac"],
    ["staccatissimo", "Staccatissimo", "Artikulation", "", "\ue4a8"],
    ["staccatissimo-drop", "Staccatissimo als Tropfen", "Artikulation", "", "\ue4a6"],
    ["staccatissimo-stroke", "Staccatissimo als Strich", "Artikulation", "", "\ue4aa"],
    ["stress", "Betonung", "Artikulation", "", "\ue4b6"],
    ["portato", "Portato", "Artikulation", "", "\ue4b2"],
    ["accent staccato", "Akzent mit Staccato", "Artikulation", "", "\ue4b0"],
    ["marcato staccato", "Marcato mit Staccato", "Artikulation", "", "\ue4ae"],
    ["accent tenuto", "Akzent mit Tenuto", "Artikulation", "", "\ue4b4"],
    ["marcato tenuto", "Marcato mit Tenuto", "Artikulation", "", "\ue4bc"],
    ["open", "Offen", "Artikulation", "", "\ue5e7"],
    ["stopped", "Gestopft", "Artikulation", "", "\ue5e5"],
    ["harmonic", "Flageolett", "Artikulation", "", "\ue614"],
    ["snap", "Bartók-Pizzicato", "Artikulation", "", "\ue631"],
    ["down-bow", "Abstrich", "Artikulation", "", "\ue610"],
    ["up-bow", "Aufstrich", "Artikulation", "", "\ue612"],
    ["breath", "Atemzeichen", "Artikulation", "", "\ue4ce"],
    ["caesura", "Zäsur", "Artikulation", "", "\ue4d1"],
    ["laissez-vibrer", "Laissez vibrer", "Artikulation", "", "\ue4ba"],
    ["bogen", "Legatobogen", "Artikulation", "S", ""],
    ["trill", "Triller", "Verzierungen", "", "\ue566"],
    ["short-trill", "Praller", "Verzierungen", "", "\ue56c"],
    ["mordent", "Mordent", "Verzierungen", "", "\ue56d"],
    ["turn", "Doppelschlag", "Verzierungen", "", "\ue567"],
    ["vorschlag", "Vorschlag", "Verzierungen", "", "\ue560"],
    ["vorschlag lang", "Langer Vorschlag", "Verzierungen", "", "\ue562"],
    ["tremolo 1", "Tremolo mit einem Strich", "Verzierungen", "", "\ue220"],
    ["tremolo 2", "Tremolo mit zwei Strichen", "Verzierungen", "", "\ue221"],
    ["tremolo 3", "Tremolo mit drei Strichen", "Verzierungen", "", "\ue222"],
    ["arpeggio", "Arpeggio", "Verzierungen", "", ""],
    ["glissando", "Glissando", "Verzierungen", "", ""],
    ["portamento", "Portamento", "Verzierungen", "", ""],
    ["einklammern", "Runde Klammern", "Verzierungen", "", ""],
    ["akkordklammer", "Eckige Klammer", "Klavier", "", ""],
    ["akkordklammer oben", "Eckige Klammer, nur oberer Haken", "Klavier", "", ""],
    ["akkordklammer unten", "Eckige Klammer, nur unterer Haken", "Klavier", "", ""],
    ["hammer", "Hammer-on und Pull-off", "Gitarre", "", ""],
    ["slide", "Slide", "Gitarre", "", ""],
    ["bend 1/2", "Bending Halbton", "Gitarre", "", ""],
    ["bend 1", "Bending Ganzton", "Gitarre", "", ""],
    ["bend 1/2 zurück", "Bending Halbton und zurück", "Gitarre", "", ""],
    ["bend 1 zurück", "Bending Ganzton und zurück", "Gitarre", "", ""],
    ["prebend 1", "Vorgezogener Ganzton", "Gitarre", "", ""],
    ["prebend 1 zurück", "Vorgezogener Ganzton und zurück", "Gitarre", "", ""],
    ["flageolett natürlich", "Natürliches Flageolett", "Gitarre", "", ""],
    ["flageolett künstlich", "Künstliches Flageolett", "Gitarre", "", ""],
    ["dive 1", "Dive um einen Ganzton", "Gitarre", "", ""],
    ["symbol hebel", "Tremolohebel nachgeben", "Gitarre", "", "\ue831"],
    ["symbol scoop", "Tremolohebel anheben", "Gitarre", "", "\ue830"]
]
const all = doing.map(a => ({ id: a[0], name: a[1], group: a[2], key: a[3], go: a[4] || "", glyph: a[5] || "", sign: false }))
    .concat(signs.map(s => ({ id: s[0], name: s[1], group: s[2], key: s[3], go: s[0], glyph: s[4], sign: true })))
const byId = all.reduce((found, a) => { found[a.id] = a; return found }, {})
// Gruppen, die als fertige Paletten erscheinen.
const palettes = ["Schlüssel", "Tonarten", "Taktarten", "Vorzeichen", "Dynamik", "Artikulation", "Verzierungen", "Tempo", "Tonhöhe", "Linien", "Klavier", "Taktstriche", "Wiederholungen", "Text", "Gitarre", "Layout", "Takt und Form"]

// Einträge, die auch in einer zweiten Gruppe gesucht werden.
const also = {
    "Linien": ["pedal", "8va", "8vb"], "Taktstriche": ["repeatStart", "repeatEnd", "repeatBoth"], "Text": ["lineAll", "switch"],
    "Verzierungen": ["akkordklammer"]
}
const members = group => all.filter(a => a.group === group).concat((also[group] || []).map(id => byId[id]))
// Zeichen, die aus mehreren Artikulationen bestehen.
const pairs = {
    "portato": ["staccato", "tenuto"], "accent staccato": ["accent", "staccato"], "marcato staccato": ["marcato", "staccato"],
    "accent tenuto": ["accent", "tenuto"], "marcato tenuto": ["marcato", "tenuto"]
}

// Andere Namen, unter denen ein Eintrag zu finden ist.
const aliases = { limiter: "Master Summe Obergrenze Ceiling Threshold Schwelle", mark: "Probenmarke Studierbuchstabe Orientierungszeichen Marke", cue: "kleine Noten klein Cue" }
// Kurze Namen, die genau getippt ganz vorn stehen.
const exact = { setFlat: ["b", "be"], setNatural: ["n", "auflösung", "natural"], setSharp: ["#", "kreuz", "sharp"], setDoubleFlat: ["bb"], setDoubleSharp: ["x", "##"] }

function matches(list, text) {
    const words = text.trim().toLowerCase().split(/\s+/).filter(w => w)
    if (!words.length)
        return []
    // Gefunden wird in beiden Sprachen.
    const full = a => [a.name, qsTr(a.name), a.group, qsTr(a.group), a.go, aliases[a.id]].concat(exact[a.id] || []).join(" ").toLowerCase()
    const found = list.filter(a => words.every(w => full(a).includes(w)))
    // Wer mit dem Gesuchten beginnt, steht oben.
    const rank = a => [a.name, qsTr(a.name)].some(n => n.toLowerCase().startsWith(words[0])) ? 0 : 1
    return found.map((a, i) => [rank(a), i, a]).sort((l, r) => l[0] - r[0] || l[1] - r[1]).map(a => a[2])
}

// Was nur als Befehl entfernt wird.
const removing = [["Dynamik", "Dynamik"], ["Fermate", "Tempo"], ["Tempo", "Tempo"], ["Gabel", "Dynamik"], ["Pedal", "Klavier"], ["Oktave", "Linien"]]
    .map(r => ({ id: "", name: "Ohne " + r[0], group: r[1], key: "", go: "ohne " + r[0], glyph: "", sign: false }))

// Suche im Menü auf „/“: Suchworte einmal vorbereiten, dann nach Nähe und
// Gewohnheit ordnen.
const keyOf = a => a.id ? "#" + a.id : a.key || a.go
function prepare(list) {
    return list.map(a => {
        const names = [a.name, qsTr(a.name), a.go].concat(exact[a.id] || []).filter(n => n).map(n => n.toLowerCase())
        return { item: a, key: a.id ? "#" + a.id : a.go, names: names, full: names.concat(a.group, qsTr(a.group), aliases[a.id] || []).join(" ").toLowerCase() }
    })
}
function near(names, low) {
    if (names.includes(low)) return 0
    if (names.some(n => n.startsWith(low))) return 1
    if (names.some(n => n.includes(" " + low))) return 2
    return names.some(n => n.includes(low)) ? 3 : 4
}
function search(shelf, text, used) {
    const low = text.trim().toLowerCase(), words = low.split(/\s+/).filter(w => w)
    if (!words.length)
        return []
    // Genau Getipptes bleibt vorn. Danach hebt jede Benutzung den Eintrag, bis
    // er auch vor unbenutzten mit passenderem Anfang steht.
    const score = a => {
        const own = near(a.names, low), often = used[a.key] || 0
        return own === 0 ? -1000 : own * 100 - (often ? Math.min(240, 120 + 40 * often) : 0)
    }
    return shelf.filter(a => words.every(w => a.full.includes(w))).map((a, i) => [score(a), i, a.item])
        .sort((l, r) => l[0] - r[0] || l[1] - r[1]).map(a => a[2])
}
// Befehle, auf die eigene Worte folgen, und solche ohne gleichnamigen Eintrag.
const asking = /^(akkord|text|stimmentext|systemtext|liedtext|silben|alle|ausdruck|marke|übemarke|probenmarke|analyse|stufe|generalbass|hilfe|suche|zu|auszug|linie|textlinie|pfeil|vorschlag|tempo|instrument(en)?wechsel|stimmung|arbeitsbereich|symbol|ziel|weiter bei|springe zu|sprung zu|rahmen|textblock|chord|staff text|system text|lyrics?|expression|find|search|go to|help|part|line|arrow|grace( notes?)?|instrument change|tuning|workspace)\s+\S/
const plain = "abbrechen|abhören|abstände|ambitus|angaben|bereinigen|besetzung|bild|braille|braillezeile|doppelseiten|drucken|druckprobe|eigenschaften|einklang|einstellungen|erweiterungen|export abbrechen|fassungen|fenster|fließend|fokus|fortlaufend|geschrieben|griff|griffbild|haltebogen|hilfe|instrumente|kapodaster|klavier|klingend|kolumnentitel|layout|layout für alle|linien|mensural|mensurale köpfe|mensurstrich|mensurstriche|mischer|mixer|musikbraille|pads|paletten|partitur|pause teilen|plugins|projektordner sichern|projektordner öffnen|rhythmus|saiten|schreibweise|seite|seite einrichten|seite sparen|seiten|seiten nebeneinander|seiten untereinander|set|stil|stimmen|stimmung|symbol|symbole|tab|tabulatur|takt teilen|takte verbinden|tasten|teilen|text|ton allein höher|ton allein tiefer|tonart|umfang|unison|verteilen|vollbild|vorlage|werkzeuge|werkzeugleiste|zeichen|zeitachse|zusammenfassen|übersicht".split("|")
function literal(text, first) {
    const low = text.trim().toLowerCase(), own = near([first.name, qsTr(first.name), first.go || ""].map(n => n.toLowerCase()), low)
    if (own === 0)
        return false
    if (/[<>=:/+]/.test(low) || asking.test(low) || plain.includes(low))
        return true
    return /\d/.test(low) && (own > 1 || low.includes(" "))
}
// Eigener Text, Sprünge und Suchen sind beim nächsten Mal andere.
const lasting = text => text.trim().length <= 40 && !/^(text|stimmentext|systemtext|liedtext|silben|alle|ausdruck|suche|zu|hilfe|\?|takte?|seite|arbeitsbereich|staff text|system text|lyrics?|expression|find|search|go to|help|measures?|page|workspace)( |$)/i.test(text.trim())
// Name mit dem Gesuchten in Fett.
function marked(name, text) {
    const safe = t => t.replace(/&/g, "&amp;").replace(/</g, "&lt;"), low = text.trim().toLowerCase(), at = low ? name.toLowerCase().indexOf(low) : -1
    return at < 0 ? safe(name) : safe(name.slice(0, at)) + "<b>" + safe(name.slice(at, at + low.length)) + "</b>" + safe(name.slice(at + low.length))
}

// Werkzeuge, die sich aus den Leisten nehmen lassen.
const optional = ["rest", "flat", "dot", "doubleDot", "tie", "slash", "group3", "meter", "key", "transpose", "letters", "erase", "export", "record", "click", "theme", "mixer", "ensemble", "about"]
const toolNames = { flat: "Vorzeichen", group3: "Teilungen", click: "Übetempo und Metronom", preview: "Vorhören", about: "Titel" }
function toolName(id) { return qsTr(toolNames[id] || byId[id].name) }

// Mitgelieferte Arbeitsbereiche.
const spaces = [
    { name: "Eingeben", look: { properties: false, mixer: false, overview: false, timeline: false, palettes: true, view: 0, tucked: [] } },
    { name: "Mischen", look: { properties: false, mixer: true, overview: false, timeline: true, palettes: false, view: 0, tucked: ["rest", "flat", "dot", "doubleDot", "tie", "group3"] } }
]

// Hilfe: Kennung, Titel, Suchwörter, Absätze.
const help = [
    ["start", "Erste Schritte", "anfang neu grundlagen", ["Neu legt eine Partitur mit Besetzung, Taktart und Tonart an. N beginnt das Schreiben, Esc kehrt zur Auswahl zurück.", "Beim Schreiben wählt eine Ziffer den Notenwert: 5 ist eine Viertel, 4 eine Achtel, 6 eine Halbe. C D E F G A H setzen den Ton, 0 setzt eine Pause.", "Das Befehlsfeld öffnet sich mit /. Dort findest du jeden Befehl nach seinem Namen."]],
    ["schreiben", "Noten schreiben", "eingabe note pause wert dauer tippen", ["Ziffern 1 bis 9 wählen den Wert, ein Punkt punktiert. Der Ton landet in der Oktave, die am nächsten liegt.", "Dieselben Ziffern ändern bei gewählten Noten die Dauer. Was im Weg steht, wird überschrieben.", "⇧ mit einem Buchstaben ergänzt den vorigen Akkord. Pfeil hoch und runter verschieben um einen Halbton, mit ⇧ um eine Stufe.", "Ein zweiter Klick auf Schreiben wählt eine andere Eingabeart, etwa erst die Tonhöhe und dann den Wert."]],
    ["aufnahme", "In Echtzeit einspielen", "aufnahme aufnehmen midi keyboard klick puls pedal einzähler quantisieren raster", ["● oder ⌥R nimmt ab dem Cursor auf, erst mit einem Takt Vorzähler, dann zum Klick. Gespielt wird mit einem MIDI-Klavier, dem Bildschirmklavier oder den Pads. Leertaste oder Esc beendet.", "Danach lässt sich das Raster von 1/4 bis 1/32 noch wechseln, die gespielten Zeiten bleiben bis zur nächsten Änderung erhalten. Die ganze Aufnahme ist ein Schritt für Rückgängig.", "Mit eigenem Puls: Rechtsklick auf ● oder aufnahme puls. Halte Töne und schalte mit der Leertaste oder dem Haltepedal um den gewählten Notenwert weiter. Ein Ton über zwei Viertel wird eine Halbe.", "aufnahme vorzähler 2 und aufnahme raster 1/8 stellen beides im Befehlsfeld ein."]],
    ["abhoeren", "Melodie aus Audio oder Video", "umschrift transkription transkribieren aufnahme wav mp3 flac mp4 gesang singen", ["/abhören liest eine Datei mit einer einstimmigen Melodie und schreibt sie ab dem Cursor. Alles bleibt auf diesem Mac.", "Danach stehen unten Raster und Tempo. ½ und ×2 lesen dieselben Töne halb oder doppelt so schnell, ⌘Z nimmt alles zurück.", "Klingen mehrere Töne zugleich oder viele Geräusche, wird das Ergebnis unsicher. Vélin sagt es dann."]],
    ["erweiterungen", "Erweiterungen", "plugin skript javascript eigene befehle automatisieren", ["/erweiterungen fügt eigene Befehle aus einer Datei hinzu. Eine neue Erweiterung ist aus, bis du sie einschaltest, und nennt vorher, was sie ändern darf.", "Eingeschaltete Befehle stehen in der Suche unter /. Jeder Aufruf ist ein Schritt, den ⌘Z zurücknimmt.", "Erweiterungen sehen nur die Noten, keine Dateien und kein Netz. Dauert eine länger als zwei Sekunden, bricht Vélin sie ab.", "Ohne Fenster: velin --extension velin.verdoppeln:oben --export neu.velin alt.velin"]],
    ["teilen", "Weitergeben", "freigabe kopie teilen senden veröffentlichen musescore.com audio.com", ["/teilen legt einen neuen Ordner mit PDF, Vorschaubild, Noten als MusicXML und auf Wunsch dem Ton an, jeweils mit Titel, Komponist und Rechten.", "Dabei verlässt nichts diesen Mac. Senden zeigt danach die Ziele des Systems, übertragen wird erst in deren eigenem Fenster. Seiten wie MuseScore.com und Audio.com nehmen die Dateien im Browser an."]],
    ["auswahl", "Auswählen und verschieben", "markieren kopieren ziehen bereich akkord einzelner ton höhe", ["Ein Klick wählt eine Note, ⇧-Klick alles bis zu einer anderen, samt Dynamik, Texten und den übrigen Zeichen dazwischen. Erste und letzte Note eines Takts wählen so seinen ganzen Inhalt. Über Zeilen hinweg entsteht ein Block. ⌘D schreibt die Auswahl direkt dahinter noch einmal, ⌘D erneut noch einmal. Texte, Dynamik und Übemarken bleiben dabei weg, ⇧⌘D nimmt wirklich alles mit. Was dort steht, wird ersetzt. ⌘-Klick nimmt einzelne Noten oder Zeichen dazu. Alles Gewählte leuchtet hellblau.", "Im Akkord wählt ein Klick genau den Ton unter dem Zeiger, ein Doppelklick den ganzen Akkord. ⇧-Klick markiert alle Töne vom zuletzt gewählten bis zu diesem, ⌥-Klick nimmt einzelne dazu oder weg. ⌥E oder ⇧-Klick beim Schreiben setzt denselben Ton noch einmal daneben, bis zu viermal.", "Ziehen nach oben oder unten versetzt um Stufen der Tonart, Hals und Balken ziehen sofort mit und der Ton erklingt. Seitwärts verschiebt es die Zeit. Eine gerade gesetzte Note ist schon gewählt und lässt sich genauso ziehen. Mit ⇧ bleibt es bei einer Richtung. Zwischen den Linien einer anderen Zeile zieht die Note dorthin um.", "Jeder Teil der Seite lässt sich ziehen oder mit den Pfeiltasten schieben. Doppelklick bearbeitet Texte an Ort und Stelle.", "⌥ mit einem Klick wählt nacheinander, was übereinander liegt.", "⌘↑ und ⌘↓ versetzen gewählte Noten um eine Oktave.", "Auch einzelne Zeichen lassen sich kopieren: Zeichen anklicken, ⌘C, Noten wählen, ⌘V. Gabeln, Pedal und Linien dehnen sich über den gewählten Bereich."]],
    ["teilungen", "Triolen und andere Teilungen", "triole duole quintole verhältnis klammer n-tole", ["⌘3 macht aus der gewählten Note eine Triole, ⌘5 eine Quintole. Beim Schreiben gilt die Teilung für die nächsten Noten.", "Freie Verhältnisse schreibst du ins Befehlsfeld, zum Beispiel 7:5.", "Zahl, Verhältnis und Klammer lassen sich im Menü der Teilung zeigen oder verstecken. Derselbe Befehl auf einer Triole löst sie wieder auf.", "Nur diesen Wert teilen setzt im selben Menü eine Teilung in eine Teilung."]],
    ["boegen", "Bögen", "legato haltebogen bindung bogen", ["T hält den Ton bis zur nächsten gleichen Note. Beim Verschieben wandern alle gehaltenen Töne mit, mit ⌥ beim Ziehen löst sich nur der gewählte. S setzt einen Legatobogen über die Auswahl.", "Zwei gewählte Noten verschiedener Zeilen oder Stimmen verbindet S ebenfalls.", "Ein gewählter Bogen endet mit ⌥← oder ⌥→ eine Note früher oder später, mit ⇧ einen Takt."]],
    ["dynamik", "Dynamik und Gabeln", "piano forte crescendo laut leise lautstärke", ["Wähle eine Dynamik, darunter erscheint das Rädchen. Scrollen, Ziehen, ein Klick auf eine Stufe oder ⌥↑ und ⌥↓ stellen sie um.", "Eine Gabel aus der Palette reicht über die Auswahl und braucht keine Dynamik. An ihren Enden stehen blasse Vorschläge, ein Klick oder Drehen setzt sie fest.", "Zieh an den Punkten der Gabel, um sie zu verlängern oder zu kürzen. Eine Dynamik am Rand nimmt beim Ziehen zur Seite das Ende der Gabel mit.", "Im Befehlsfeld gehen auch mf, p < f oder cresc.", "Die Wiedergabe folgt der Dynamik. Zwischen zwei Stärken wächst oder fällt sie über die ganze Gabel.", "Doppelklick auf eine Gabel öffnet Neigung, Öffnung und Text."]],
    ["zeichen", "Artikulation und Verzierungen", "staccato akzent triller fermate palette symbol", ["⇧S setzt Staccato, ⇧N Tenuto, ⇧V Akzent, ⇧O Marcato. Alles Weitere steht in den Paletten und in den Eigenschaften.", "Ein Zeichen aus der Palette wirkt auf die Auswahl. Gezogen landet es dort, wo du es loslässt.", "Ein gewähltes Zeichen wird mit + und − größer oder kleiner.", "Ansagen wie text pizz., text tremolo, text distort oder text jazz tone ändern den Klang bis text normal, sofern das Instrument ihn hat."]],
    ["tempo", "Tempo", "allegro ritardando rallentando accelerando fermate atem prozent metronom schneller langsamer", ["Zum Beispiel tempo 96, tempo Allegro, poco rit. oder a tempo im Befehlsfeld.", "rit., rall., accel. und verwandte Worte tragen eine gestrichelte Linie. Ziehe ihre Enden, das blasse a tempo setzt ein Klick fest.", "Das Rädchen stellt das Tempo am Ende ein: scrollen, ziehen oder ⌥↑ und ⌥↓. Auto richtet sich nach dem Wort.", "Unter Eigenschaften steht die Wirkung in Prozent, ebenso die Dauer einer Fermate und die Sekunden eines Atemzeichens.", "Die Palette Tempo setzt Notenwert = Schläge ein. Tippe gleich die gewünschte Zahl.", "Das Übetempo oben ändert nur die Wiedergabe, nicht die Partitur."]],
    ["text", "Liedtext und Texte", "singen silbe strophe text ausdruck probenmarke", ["L schreibt Liedtext unter die Noten. Leertaste geht zur nächsten Note, ein Bindestrich trennt Silben, ein Unterstrich dehnt.", "Liedtext aus LilyPond fügst du genauso ein, jeder Block wird eine Strophe. Der Befehl „liedtext lilypond“ kopiert den Text der gewählten Stimme in dieser Schreibweise.", "⌘T setzt einen Stimmentext. Er steht kursiv über dem gewählten Instrument und nur in dessen Auszug. M setzt eine Übemarke an den Takt.", "⌥⌘T setzt einen Systemtext. Er gilt allen, steht fett und größer nur über der obersten Zeile und erscheint in jedem Auszug. Tab wechselt beim Schreiben zwischen beiden."]],
    ["akkorde", "Akkordsymbole", "harmonie changes griff", ["K öffnet die Eingabe über der Zeile, zum Beispiel Am7 oder C/E. Leertaste geht weiter.", "In den Eigenschaften lassen sich die Akkorde anhören oder als Noten ausschreiben."]],
    ["takte", "Takte und Taktarten", "taktstrich auftakt taktart einfügen löschen", ["Das Menü Takte unten rechts fügt Takte ein, entfernt, teilt und verbindet sie.", "Der Dialog der Taktart nimmt auch 7/8 2+2+3, 5/8 als 3+2/8 oder 9/4 frei.", "Darunter stehen Mensurzeichen wie Kreis und Halbkreis, getippt etwa 3/2 als o. Sie ändern nur das Bild.", "/mensurstriche zieht Taktstriche nur zwischen den Zeilen und schreibt gehaltene Töne als einen Wert darüber hinweg, /mensural setzt rautenförmige Köpfe.", "Nur eine Zeile kann im selben Dialog anders zählen als die übrigen, etwa 6/8 gegen 2/4. Die Taktstriche bleiben gemeinsam.", "auftakt 1/8 im Befehlsfeld verkürzt den ersten Takt.", "Reicht eine Note über den Taktstrich, teilt Vélin sie und bindet beide Teile."]],
    ["tonart", "Tonarten und Schlüssel", "vorzeichen kreuz be schlüssel", ["Die Tonart gilt ab dem gewählten Takt. Im Dialog wählst du, ob Noten bleiben oder mitwandern und ob nur ein Instrument betroffen ist.", "J schreibt eine Note enharmonisch um."]],
    ["form", "Wiederholungen und Sprünge", "klammer segno coda da capo", ["Wähle die Takte und schreibe wiederholung, klammer 1 oder segno ins Befehlsfeld. Die Wiedergabe folgt der Form.", "Ein einzelner Strich aus der Palette genügt: wiederholung anfang gilt bis zum Schluss oder zur nächsten Wiederholung, wiederholung ende kürzt sie dort. klammer 2 zu schließt eine Klammer rechts, klammer 2 offen öffnet sie.", "Ein Klick wählt einen Taktstrich. Ziehen oder ← und → verschieben ihn, die übrigen bleiben stehen. Ein Doppelklick bietet andere Striche an, ⌫ stellt den üblichen her. Striche und Wiederholungszeichen aus der Palette lassen sich direkt auf einen Taktstrich ziehen.", "Eine unvollständige Form nennt die Wiedergabe mit dem Takt, an dem etwas fehlt."]],
    ["seite", "Seite und Umbrüche", "layout papier rand umbruch abstand stil seiten sparen notengröße", ["Ein Rechtsklick auf freien Raum der Seite öffnet Layout bearbeiten. Dort stellst du für die Partitur und jede Stimme einzeln Größe, Notenabstand, Takte je Zeile und alle Abstände ein, sparst Seiten und gibst ein Layout an alle Stimmen.", "Das Menü Seite unten rechts richtet Papier, Ränder, Notengröße und Abstände ein. neue zeile und neue seite setzen Umbrüche.", "Die Palette Layout hält Zeilen zusammen, fügt Rahmen und Lücken ein und gibt einer Notenzeile Raum: mindestens so viel darunter oder darüber oder genau so viel. Ziehe an der blauen Marke, ein Doppelklick entfernt sie.", "Vélin hält Zeichen benachbarter Zeilen von selbst auseinander. Passt ein System nicht mehr auf die Seite, werden die Noten so viel kleiner wie nötig.", "Die Druckprobe zeigt, was auf dem Papier steht."]],
    ["auszuege", "Partitur und Auszüge", "stimme stimmen transponierend", ["Unten rechts wechselst du zwischen Partitur und Auszug. Beide zeigen dieselben Noten, jede Änderung gilt für beide.", "Lagen von Zeichen folgen der Partitur, bis du sie im Auszug verschiebst. K koppelt sie wieder."]],
    ["klang", "Wiedergabe und Mischer", "abspielen lautstärke panorama audio unit instrument effekt limiter summe master pizzicato dämpfer stimmung hertz instrumentenwechsel", ["Leertaste spielt ab der gewählten Note, noch einmal hält an. ⌥ Leertaste spielt dort weiter, wo die Pause begann.", "Ob das Bild mitläuft, am Rand springt oder stehen bleibt, wählst du im Menü der Wiedergabe.", "Im Mischer hat jedes Instrument Pegel, Panorama, Stumm, Solo, Effekte und auf Wunsch eine Audio Unit als Klang.", "Mit /limiter öffnest du die Effekte der Summe. Füge den Limiter zuletzt ein und senke die Schwelle für mehr Lautheit.", "Texte wie pizz., arco, con sord. oder senza sord. ändern den Klang ab ihrer Stelle. In den Eigenschaften lässt sich ihr Druck oder ihre Wirkung abschalten.", "instrumentwechsel Piccolo im Befehlsfeld wechselt das Instrument ab dem gewählten Takt. stimmung 442 stellt den Kammerton."]],
    ["schlagzeug", "Schlagzeug", "drums set pads", ["In einer Schlagzeugzeile setzen Buchstaben und Pads die Schläge. Das Set mit Tasten, Köpfen und Plätzen öffnet set im Befehlsfeld."]],
    ["tabulatur", "Tabulatur und Griffbrett", "gitarre bass ukulele bund saite kapodaster scordatura stimmung notenlinien tab", ["tabulatur im Befehlsfeld stellt unter eine Gitarre, einen Bass oder eine Ukulele eine Zeile mit Bundzahlen. Beide Zeilen zeigen dieselben Noten.", "In der Tabulatur beginnt N das Schreiben. Pfeil hoch und runter wählt die Saite, Ziffern setzen den Bund, zwei Ziffern kurz nacheinander ergeben 10 und mehr. + und − ändern die Dauer.", "⇧ Pfeil hoch oder runter fügt beim Schreiben dem letzten Griff die nächste Saite hinzu. Ohne Schreiben legt es den gewählten Ton auf eine andere Saite.", "saiten öffnet Stimmung und Kapodaster, kapodaster 2 setzt ihn sofort. notenlinien ändert Zahl und Abstand der Linien ab dem gewählten Takt oder in der Auswahl."]],
    ["griffe", "Griffbilder", "akkord griff diagramm barré finger startbund griffübersicht legende gitarre ukulele", ["griff im Befehlsfeld öffnet das Griffbild an der gewählten Stelle. Klicke Punkte, leere und gedämpfte Saiten an oder nimm mit V einen Vorschlag zum Akkordsymbol.", "griff x32010 setzt ihn direkt, von der tiefsten zur höchsten Saite. Dahinter dürfen ab 5, barré 5 und finger 013421 stehen.", "griffe ergänzt alle Akkordsymbole. griffübersicht zeigt am Anfang jeden Griff einmal. Beim Transponieren wandern Symbole und Griffe mit."]],
    ["technik", "Spieltechniken der Gitarre", "hammer pull-off slide bending prebend dive tremolohebel flageolett barré", ["Wähle die Noten und schreibe hammer oder slide ins Befehlsfeld. Ohne Bereich geht es zur nächsten Note. Hammer-on und Pull-off unterscheidet Vélin selbst.", "bend 1/2 zieht einen Halbton hoch, bend 1 zurück einen Ganzton und wieder zurück. prebend beginnt oben, dive 2 senkt den Ton mit dem Hebel. Alle Kurven sind hörbar.", "flageolett natürlich und flageolett künstlich klingen höher als gegriffen. barré 5 zeichnet über die gewählten Griffe eine Linie."]],
    ["austausch", "Import und Export", "musicxml midi pdf audio datei übefassung probenpaket mitspielen playalong üben", ["Öffnen liest Vélin, MusicXML und MIDI. Ein Bericht nennt, was nicht übernommen wurde.", "Export schreibt PDF, SVG, PNG, WAV, FLAC, AAC, MusicXML und MIDI.", "Export erzeugt vieles auf einmal: Noten, Klang und für jeden Musiker eine Übefassung, in der die eigene Stimme vorn steht, fehlt oder allein spielt."]],
    ["braille", "Musikbraille", "blind punktschrift brf braillezeile sechs punkte eingabe", ["/braille zeigt die Takte an der gewählten Stelle als Zellen, bei einer Auswahl genau deren Takte. Links und rechts gehen Zelle für Zelle, hoch und runter durch die Zeilen. Die gewählte Note wandert im Notenbild mit, umgekehrt ebenso.", "Return schaltet die Eingabe ein. F D S sind die Punkte 1 2 3, J K L die Punkte 4 5 6, gemeinsam gedrückt ergeben sie eine Zelle. Die Leertaste beginnt den nächsten Takt, ⌫ nimmt ein Zeichen zurück.", "Vorzeichen, Oktave, Artikulation und Dynamik stehen vor der Note, Punkt, Intervalle, Bögen und Fermate dahinter.", "Exportieren schreibt die ganze Partitur als BRF mit 40 Zellen und 25 Zeilen. Was keine Entsprechung hat, wird danach genannt."]],
    ["anpassen", "Paletten, Tasten und Arbeitsbereiche", "einstellungen tastenkürzel werkzeugleiste anpassen", ["Eigene Paletten sammeln, was du oft brauchst, auch eigene Zeichen aus einem Befehl. Rechtsklick auf ein Zeichen nimmt es auf.", "Unter Voreinstellungen, Tasten belegst du jeden Befehl neu. Eine vergebene Taste wird vorher genannt.", "Rechtsklick auf ein Werkzeug blendet es aus. arbeitsbereich sichern Probe merkt sich die geöffneten Leisten."]]
].map(h => ({ id: h[0], title: h[1], words: h[2], text: h[3] }))
function article(id) { return help.find(h => h.id === id) || help[0] }
function helpFor(text) {
    const words = text.trim().toLowerCase().split(/\s+/).filter(w => w)
    return help.filter(h => words.every(w => [h.title, h.words].concat(h.text).map(t => t + " " + qsTr(t)).join(" ").toLowerCase().includes(w)))
}
// Artikel zu einem gewählten Zeichen.
const topics = { slur: "boegen", dynamic: "dynamik", hairpin: "dynamik", tempo: "tempo", gradual: "tempo", fermata: "tempo", lyric: "text", text: "text", expression: "text", score: "text", mark: "text", chord: "akkorde", switch: "klang", volta: "form", segno: "form", coda: "form", jump: "form", place: "form", meter: "takte", key: "tonart", clef: "tonart", turn: "tonart" }

// Englische Befehle und ihr deutscher Wortlaut. Es gilt immer der längste
// Anfang, alles dahinter bleibt stehen. Deutsche Befehle gehen weiterhin.
const phrases = `
mixer undock=mischer ablösen|mixer dock=mischer andocken|mixer window=mischer fenster|mixer=mischer
change instrument=instrumentwechsel|instrument change=instrumentwechsel|instruments=besetzung
tuning=stimmung|staff lines=notenlinien|tablature=tabulatur|shapes=griffe|shape=griff|chord diagrams=griffe|chord diagram=griff
no shapes=ohne griffe|no shape=ohne griff|chord overview=griffübersicht|no chord overview=ohne griffübersicht
strings=saiten|capo=kapodaster|snippet=ausschnitt|help=hilfe|cancel=abbrechen
jump at once=sprung sofort|jump in time=sprung im takt|view scrolls=bild folgt|view follows=bild folgt|view jumps=bild springt|view stays=bild bleibt|view off=bild aus
palettes=paletten|keys=tasten|shortcuts=tasten|tools=werkzeuge|toolbar=werkzeugleiste
workspace save=arbeitsbereich sichern|workspace delete=arbeitsbereich löschen|workspace=arbeitsbereich
range=ambitus|clean up=bereinigen|overview=übersicht|page overview=übersicht|timeline=zeitachse|window=fenster
share=teilen|extensions=erweiterungen|transcribe=abhören|piano=klavier|preferences=einstellungen|settings=einstellungen|kit=set
clef treble 8 below=schlüssel violin 8 tiefer|clef treble 8 above=schlüssel violin 8 höher|clef bass 8 below=schlüssel bass 8 tiefer
clef treble=schlüssel violin|clef alto=schlüssel alt|clef percussion=schlüssel schlagzeug|clef soprano=schlüssel sopran|clef=schlüssel
new system=neue zeile|system break=neue zeile|new page=neue seite|page break=neue seite|lock systems=zeilen festhalten|release breaks=umbrüche freigeben
picture=bild|frame=rahmen|text block end=textblock ende|text block=textblock|gap=lücke|movement end=satz ende|movement=satz
print preview=druckprobe|print=drucken|running heads=kolumnentitel|running head=kolumnentitel|spacing=abstände
space before=raum vor|space above=raum über|space below staff=raum unter|space above staff=raum oben|exact space=raum genau|measure width=taktbreite|staff size=notengröße|margin=rand|paper=papier
layout for all parts=layout für alle|save a page=seite sparen|save page=seite sparen|note spacing=notenabstand|system spacing=systemabstand|bars per system=takte je zeile|select chord=akkord wählen|select similar=ähnliche|similar=ähnliche|align=ausrichten|select all=alles wählen|filter off=filter aus
details=angaben|about=angaben|parts=stimmen|template=vorlage|style=stil|versions=fassungen|page setup=seite einrichten
focus=fokus|continuous=fortlaufend|flowing=fließend|pages stacked=seiten untereinander|pages side by side=seiten nebeneinander|spreads=doppelseiten
properties=eigenschaften|full screen=vollbild|zoom width=zoom breite|zoom page=zoom seite|zoom spread=zoom doppelseite|zoom all=zoom alles
split measure=takt teilen|join measures=takte verbinden|measure length off=taktlänge aus|measure length=taktlänge
save project folder=projektordner sichern|open project folder=projektordner öffnen|no pickup=ohne auftakt|pickup=auftakt
barline final=taktstrich end|barline reversed=taktstrich umgekehrt|barline double heavy=taktstrich doppelt dick|barline heavy=taktstrich dick|barline invisible=taktstrich none|barline=taktstrich
respell flat=umschreiben be|respell sharp=umschreiben kreuz|respell=umschreiben|swap voices=stimmen|swap=tauschen|remove time=zeit entfernen|where=wo
measure repeat off=faulenzer aus|measure repeat=faulenzer|split rest=pause teilen|mensural heads=mensurale köpfe
loop off=schleife aus|loop=schleife|click off=klick aus|click=klick|metronome off=metronom aus|metronome=metronom|count-in off=einzähler aus|count-in=einzähler
record pulse=aufnahme puls|record click=aufnahme klick|record count-in=aufnahme vorzähler|record grid=aufnahme raster|record=aufnahme
target=ziel|go to=weiter bei|jump to=springe zu|repeat end and start=wiederholung ende und anfang|repeat start=wiederholung anfang|repeat end=wiederholung ende|repeat=wiederholung|ending 2 closed=klammer 2 zu|ending 2 open=klammer 2 offen|ending=klammer|to coda sign=zur coda zeichen|to coda=zur coda|no form=ohne form
symbols=symbole|line none=linie ohne|line=linie|arrow=pfeil|no line=ohne linie
staff only=zeile|close window=fenster schließen|lyrics for lilypond=liedtext lilypond|lyrics lilypond=liedtext lilypond|lyrics=liedtext|chords hear=akkorde hören|chords mute=akkorde stumm|chords write out=akkorde ausschreiben
chord bracket top=akkordklammer oben|chord bracket bottom=akkordklammer unten|chord bracket=akkordklammer|chord=akkord|for all=alle|system text=systemtext|staff text=stimmentext|expression=ausdruck|mark=marke|rehearsal mark=marke|analysis=analyse|figured bass=generalbass
restore=wiederherstellen|backup=sicherung|transpose=transponieren|interval=intervall|voice=stimme|explode=verteilen|reduce=zusammenfassen
score=partitur|sounding=klingend|written=geschrieben|part=auszug
tablature rhythm=tabulatur rhythmus|tab rhythm=tabulatur rhythmus|tab frets=tabulatur bünde|octuplet=oktole|duplet=duole|triplet=triole|quadruplet=quartole|quintuplet=quintole|sextuplet=sextole|septuplet=septole|nonuplet=nonole
only pitch up=ton allein höher|only pitch down=ton allein tiefer|tie=haltebogen|slur=bogen|key=tonart|no key signature=ohne vorzeichnung
cue notes=stichnoten|cue notes silent=stichnoten stumm|cue notes sound=stichnoten klingen|hide=ausblenden|unhide=einblenden|flip head=kopf spiegeln|reset look=notenbild zurücksetzen|pitch colors=tonklassen|slashes=schrägstriche|slash=slash|chord style=schreibweise|rhythm=rhythmus|no slashes=ohne schrägstriche
stem longer=hals länger|stem shorter=hals kürzer|stem auto=hals auto|stem up=hals auf|stem down=hals ab|stem none=hals ohne|stem=hals
feather open=fächer auf|feather closed=fächer zu|feather off=fächer aus
beam rising=balken steigend|beam falling=balken fallend|beam flat=balken waagerecht|beam slope auto=balkenneigung automatisch|beam auto=balken auto|beam break=balken trennen|beam join=balken verbinden|beam inner=balken innen|beam=balken
staff below=zeile darunter|staff above=zeile darüber|own staff=eigene zeile
head none=kopf ohne|head=kopf|accidental auto=vorzeichen auto|accidental show=vorzeichen zeigen|accidental bracket=vorzeichen klammer|accidental off=vorzeichen aus|accidental=vorzeichen
color none=farbe ohne|color=farbe
double=doppelt|halve=halb|retrograde=krebs|invert in key=spiegeln tonart|invert=spiegeln|sustain=halten|until next note=bis folgeton|beats=zählzeiten
second above=sekunde darüber|third above=terz darüber|fourth above=quarte darüber|fifth above=quinte darüber|sixth above=sexte darüber|seventh above=septime darüber|octave above=oktave darüber|ninth above=none darüber|tenth above=dezime darüber
second below=sekunde darunter|third below=terz darunter|fourth below=quarte darunter|fifth below=quinte darunter|sixth below=sexte darunter|seventh below=septime darunter|octave below=oktave darunter|ninth below=none darunter|tenth below=dezime darunter
second=sekunde|third=terz|fourth=quarte|fifth=quinte|sixth=sexte|seventh=septime|octave=oktave|ninth=none|tenth=dezime
page=seite|no tempo=ohne tempo|fermata=fermate|no fermata=ohne fermate|no pedal=ohne pedal|pedal change=pedalwechsel|no octave=ohne oktave
pedals diagram=pedale diagramm|pedals text=pedale text|no pedals=ohne pedale
parentheses=einklammern|sticking=handsatz|pluck=zupfen|string=saite
no bend=ohne bend|no harmonic=ohne flageolett|natural harmonic=flageolett natürlich|artificial harmonic=flageolett künstlich|no dive=ohne dive|barre=barré
arpeggio up=arpeggio auf|arpeggio down=arpeggio ab|arpeggio both=arpeggio beide|no arpeggio=ohne arpeggio|two-note tremolo=wechseltremolo|no tremolo=ohne tremolo
no grace=ohne vorschlag|accent=akzent|down-bow=abstrich|up-bow=aufstrich|breath=atem|caesura=zäsur|trill=triller|short trill=praller|turn=doppelschlag`
    .trim().split(/[|\n]/).map(p => p.split("=")).sort((a, b) => b[0].length - a[0].length)
// Englische Tonnamen, etwa f# und bb, werden zu fis und b.
function tones(text) {
    return text.replace(/(^|[\s+,(])([a-g])(##|#|♯|bb|b|♭)?(?=$|[\s+,)\d])/gi, (whole, before, letter, sign) => {
        const own = letter.toLowerCase(), by = { "#": "is", "♯": "is", "##": "isis", "b": "es", "♭": "es", "bb": "eses" }[(sign || "").toLowerCase()] || ""
        if (own === "b") return before + (by === "es" ? "b" : by === "eses" ? "heses" : "h" + by)
        return before + (by.startsWith("es") && (own === "a" || own === "e") ? own + by.slice(1) : own + by)
    })
}
function german(text) {
    const plain = text.trim(), low = plain.toLowerCase()
    const bars = /^measures? +(\d+)(?: *(?:-|–|to) *(\d+))?$/.exec(low)
    if (bars) return "takt" + (bars[2] ? "e " + bars[1] + "-" + bars[2] : " " + bars[1])
    const key = /^(?:key +)?([a-g])(?: ?(sharp|flat|#|♯|b|♭))?[ -]+(harmonic minor|melodic minor|major|minor|ionian|dorian|phrygian|lydian|mixolydian|aeolian|locrian)$/.exec(low)
    if (key) {
        const kinds = { major: "-dur", minor: "-moll", "harmonic minor": "-moll harmonisch", "melodic minor": "-moll melodisch", aeolian: " äolisch", locrian: " lokrisch" }
        const sign = !key[2] ? "" : /sharp|#|♯/.test(key[2]) ? "#" : "b"
        return "tonart " + tones(key[1] + sign) + (kinds[key[3]] || " " + key[3].replace(/ian$/, "isch"))
    }
    const pitched = /^(long grace|grace notes?|grace|pedals|no accidentals|accidentals)(?: +(.+))?$/.exec(low)
    if (pitched && !/^(diagram|text)$/.test(pitched[2] || ""))
        return { "long grace": "vorschlag lang", pedals: "pedale", accidentals: "vorzeichen", "no accidentals": "ohne vorzeichnung" }[pitched[1]] || "vorschlag" + (pitched[2] ? " " + tones(pitched[2]) : "")
    const own = phrases.find(p => low === p[0] || low.startsWith(p[0] + " "))
    return own ? own[1] + plain.slice(own[0].length) : plain
}
