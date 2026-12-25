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
    ["save", "Speichern", "Datei", "Ctrl+S"],
    ["saveAs", "Speichern unter", "Datei", "Ctrl+Shift+S"],
    ["export", "Exportieren", "Datei", ""],
    ["share", "Freigabekopie", "Datei", "", "teilen"],
    ["hear", "Audio oder Video abhören", "Datei", "", "abhören"],
    ["cancelExport", "Videoexport abbrechen", "Datei", "", "abbrechen"],
    ["print", "Drucken", "Datei", "Ctrl+P"],
    ["settings", "Voreinstellungen", "Datei", "Ctrl+,"],
    ["extensions", "Erweiterungen", "Datei", "", "erweiterungen"],
    ["help", "Hilfe", "Datei", "F1"],

    ["undo", "Rückgängig", "Bearbeiten", "Ctrl+Z"],
    ["redo", "Wiederholen", "Bearbeiten", "Ctrl+Shift+Z"],
    ["cut", "Ausschneiden", "Bearbeiten", "Ctrl+X"],
    ["copy", "Kopieren", "Bearbeiten", "Ctrl+C"],
    ["paste", "Einsetzen", "Bearbeiten", "Ctrl+V"],
    ["trade", "Mit der Zwischenablage tauschen", "Bearbeiten", "Ctrl+Shift+V"],
    ["trim", "Zeit entfernen", "Bearbeiten", "Ctrl+Shift+X"],
    ["selectAll", "Alles wählen", "Bearbeiten", "Ctrl+A"],
    ["growUp", "Zeile darüber dazu", "Bearbeiten", "Alt+Shift+Up"],
    ["growDown", "Zeile darunter dazu", "Bearbeiten", "Alt+Shift+Down"],
    ["duplicate", "Duplizieren", "Bearbeiten", "Ctrl+D"],
    ["repeat", "Auswahl dahinter wiederholen", "Bearbeiten", "R"],
    ["erase", "Löschen", "Bearbeiten", ""],
    ["transpose", "Transponieren", "Bearbeiten", "Ctrl+Shift+T"],
    ["respell", "Enharmonisch umschreiben", "Bearbeiten", "J"],
    ["ton allein höher", "Gehaltenen Ton allein höher", "Bearbeiten", "", "ton allein höher"],
    ["ton allein tiefer", "Gehaltenen Ton allein tiefer", "Bearbeiten", "", "ton allein tiefer"],
    ["find", "Suchen", "Bearbeiten", "Ctrl+F"],
    ["commands", "Befehlsfeld", "Bearbeiten", "/"],

    ["write", "Schreiben", "Eingabe", "N"],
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
    ["unison", "Ton verdoppeln", "Eingabe", "Alt+E"],
    ["flat", "Erniedrigen", "Eingabe", "-"],
    ["natural", "Auflösen", "Eingabe", "="],
    ["sharp", "Erhöhen", "Eingabe", "+"],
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
    ["group9", "Nonole", "Eingabe", "Ctrl+9", "nonole"],
    ["lyric", "Liedtext", "Eingabe", "L"],
    ["chord", "Akkordsymbol", "Eingabe", "K"],
    ["text", "Text an der Zeile", "Eingabe", "X"],
    ["mark", "Probenmarke", "Eingabe", "M"],
    ["meter", "Taktart", "Eingabe", ""],
    ["key", "Tonart", "Eingabe", ""],

    ["play", "Wiedergabe oder Pause", "Wiedergabe", "Space"],
    ["resume", "Ab der letzten Stelle weiterspielen", "Wiedergabe", "Alt+Space"],
    ["record", "Aufnehmen", "Wiedergabe", "Alt+R"],
    ["pulse", "Mit eigenem Puls aufnehmen", "Wiedergabe", ""],
    ["click", "Metronom", "Wiedergabe", ""],
    ["loop", "Schleife", "Wiedergabe", ""],
    ["preview", "Ton bei Eingabe und Klick", "Wiedergabe", ""],
    ["place", "Ort ansagen", "Wiedergabe", "W"],

    ["properties", "Eigenschaften", "Ansicht", "Ctrl+I"],
    ["palettes", "Paletten", "Ansicht", "Ctrl+Shift+P"],
    ["mixer", "Mischer", "Ansicht", ""],
    ["mixerApart", "Mischer in eigenem Fenster", "Ansicht", "", "mischer ablösen"],
    ["mixerBack", "Mischer andocken", "Ansicht", "", "mischer andocken"],
    ["pages", "Seitenübersicht", "Ansicht", "Ctrl+Shift+M"],
    ["timeline", "Zeitachse", "Ansicht", ""],
    ["piano", "Klavier", "Ansicht", ""],
    ["braille", "Musikbraille", "Ansicht", ""],
    ["ensemble", "Besetzung", "Ansicht", ""],
    ["about", "Titel und Angaben", "Ansicht", ""],
    ["page", "Seite einrichten", "Ansicht", ""],
    ["animation", "Animationen", "Ansicht", ""],
    ["followGlide", "Bild läuft bei der Wiedergabe mit", "Ansicht", "", "bild mitlaufen"],
    ["followJump", "Bild springt bei der Wiedergabe am Rand", "Ansicht", "", "bild springen"],
    ["followOff", "Bild bleibt bei der Wiedergabe stehen", "Ansicht", "", "bild aus"],
    ["theme", "Hell oder dunkel", "Ansicht", ""],
    ["full", "Vollbild", "Ansicht", ""],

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
    ["allegro", "Allegro", "Tempo", "", "tempo Allegro"],
    ["andante", "Andante", "Tempo", "", "tempo Andante"],
    ["adagio", "Adagio", "Tempo", "", "tempo Adagio"],
    ["rit", "Ritardando", "Tempo", "", "rit."],
    ["rall", "Rallentando", "Tempo", "", "rall."],
    ["allarg", "Allargando", "Tempo", "", "allarg."],
    ["calando", "Calando", "Tempo", "", "calando"],
    ["accel", "Accelerando", "Tempo", "", "accel."],
    ["stringendo", "Stringendo", "Tempo", "", "string."],
    ["atempo", "A tempo", "Tempo", "", "a tempo"],

    ["pedal", "Pedal", "Linien", "", "pedal", "\ue650"],
    ["pedalChange", "Pedalwechsel", "Linien", "", "pedalwechsel"],
    ["8va", "Oktave höher", "Linien", "", "8va", "\ue511"],
    ["8vb", "Oktave tiefer", "Linien", "", "8vb", "\ue51c"],
    ["15ma", "Zwei Oktaven höher", "Linien", "", "15ma", "\ue515"],
    ["line", "Textlinie", "Linien", "", "linie"],
    ["arrow", "Pfeil", "Linien", "", "pfeil"],

    ["single", "Einfacher Taktstrich", "Takt und Form", "", "taktstrich einfach", "\ue030"],
    ["double", "Doppelstrich", "Takt und Form", "", "taktstrich doppelt", "\ue031"],
    ["final", "Schlussstrich", "Takt und Form", "", "taktstrich schluss", "\ue032"],
    ["dashed", "Gestrichelter Taktstrich", "Takt und Form", "", "taktstrich gestrichelt", "\ue036"],
    ["repeatBars", "Auswahl als Wiederholung", "Takt und Form", "", "wiederholung", "\ue040"],
    ["volta1", "Erste Klammer", "Takt und Form", "", "klammer 1"],
    ["volta2", "Zweite Klammer", "Takt und Form", "", "klammer 2"],
    ["segno", "Segno", "Takt und Form", "", "segno", "\ue047"],
    ["coda", "Coda", "Takt und Form", "", "coda", "\ue048"],
    ["fine", "Fine", "Takt und Form", "", "fine"],
    ["dacapo", "Da capo", "Takt und Form", "", "d.c."],
    ["dalsegno", "Dal segno", "Takt und Form", "", "d.s."],
    ["simile", "Faulenzer, ein Takt", "Takt und Form", "", "faulenzer", "\ue500"],
    ["simile2", "Faulenzer, zwei Takte", "Takt und Form", "", "faulenzer 2", "\ue501"],
    ["simile4", "Faulenzer, vier Takte", "Takt und Form", "", "faulenzer 4", "\ue502"],
    ["newLine", "Neue Zeile ab hier", "Takt und Form", "", "neue zeile"],
    ["newPage", "Neue Seite ab hier", "Takt und Form", "", "neue seite"],
    ["split", "Takt am Cursor teilen", "Takt und Form", "", "takt teilen"],
    ["join", "Mit dem nächsten Takt verbinden", "Takt und Form", "", "takte verbinden"],
    ["switch", "Instrument wechseln", "Takt und Form", "", "instrumentwechsel"],
    ["rules", "Notenlinien ändern", "Takt und Form", "", "notenlinien"],
    ["tab", "Tabulatur zeigen", "Takt und Form", "", "tabulatur"],
    ["strings", "Saiten und Kapodaster", "Werkzeuge", "", "saiten"],
    ["grip", "Griffbild", "Werkzeuge", "", "griff"],
    ["gripAll", "Griffe zu allen Akkordsymbolen", "Werkzeuge", "", "griffe"],
    ["gripLegend", "Griffübersicht am Anfang", "Werkzeuge", "", "griffübersicht"],

    ["treble", "Violinschlüssel", "Schlüssel", "", "schlüssel violin", "\ue050"],
    ["bass", "Bassschlüssel", "Schlüssel", "", "schlüssel bass", "\ue062"],
    ["alto", "Altschlüssel", "Schlüssel", "", "schlüssel alt", "\ue05c"],
    ["tenor", "Tenorschlüssel", "Schlüssel", "", "schlüssel tenor", "\ue05c"],
    ["drums", "Schlagzeugschlüssel", "Schlüssel", "", "schlüssel schlagzeug", "\ue069"],

    ["tuning", "Stimmung und Kammerton", "Werkzeuge", "", "stimmung"],
    ["ambitus", "Ambitus", "Werkzeuge", "", "ambitus"],
    ["clean", "Satzbild bereinigen", "Werkzeuge", "", "bereinigen"],
    ["snippet", "Ausschnitt als Bild", "Werkzeuge", "", "ausschnitt"],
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
    ["akkordklammer", "Eckige Klammer", "Verzierungen", "", ""],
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
const palettes = ["Dynamik", "Artikulation", "Verzierungen", "Gitarre", "Tempo", "Linien", "Takt und Form", "Schlüssel"]

function matches(list, text) {
    const words = text.trim().toLowerCase().split(/\s+/).filter(w => w)
    if (!words.length)
        return []
    const full = a => (a.name + " " + a.group + " " + a.go).toLowerCase()
    const found = list.filter(a => words.every(w => full(a).includes(w)))
    // Wer mit dem Gesuchten beginnt, steht oben.
    const rank = a => a.name.toLowerCase().startsWith(words[0]) ? 0 : 1
    return found.map((a, i) => [rank(a), i, a]).sort((l, r) => l[0] - r[0] || l[1] - r[1]).map(a => a[2])
}

// Werkzeuge, die sich aus den Leisten nehmen lassen.
const optional = ["rest", "flat", "dot", "doubleDot", "tie", "group3", "meter", "key", "transpose", "erase", "export", "record", "click", "preview", "animation", "theme", "mixer", "ensemble", "about"]
const toolNames = { flat: "Vorzeichen", group3: "Teilungen", click: "Übetempo und Metronom", preview: "Vorhören", about: "Titel" }
function toolName(id) { return toolNames[id] || byId[id].name }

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
    ["auswahl", "Auswählen und verschieben", "markieren kopieren ziehen bereich akkord einzelner ton höhe", ["Ein Klick wählt eine Note, ⇧-Klick alles bis zu einer anderen, samt Dynamik, Texten und den übrigen Zeichen dazwischen. Erste und letzte Note eines Takts wählen so seinen ganzen Inhalt. Über Zeilen hinweg entsteht ein Block. ⌘D schreibt die Auswahl direkt dahinter noch einmal, ⌘D erneut noch einmal. Was dort steht, wird ersetzt. ⌘-Klick nimmt einzelne Noten oder Zeichen dazu. Alles Gewählte leuchtet hellblau.", "Im Akkord wählt ein Klick genau den Ton unter dem Zeiger, ein Doppelklick den ganzen Akkord. ⇧-Klick markiert alle Töne vom zuletzt gewählten bis zu diesem, ⌥-Klick nimmt einzelne dazu oder weg. Tab geht von Ton zu Ton. ⌥E oder ⇧-Klick beim Schreiben setzt denselben Ton noch einmal daneben, bis zu viermal.", "Ziehen nach oben oder unten versetzt um Stufen der Tonart, Hals und Balken ziehen sofort mit und der Ton erklingt. Seitwärts verschiebt es die Zeit. Eine gerade gesetzte Note ist schon gewählt und lässt sich genauso ziehen. Mit ⇧ bleibt es bei einer Richtung. Zwischen den Linien einer anderen Zeile zieht die Note dorthin um.", "Jeder Teil der Seite lässt sich ziehen oder mit den Pfeiltasten schieben. Doppelklick bearbeitet Texte an Ort und Stelle.", "⌥ mit einem Klick wählt nacheinander, was übereinander liegt.", "⌘↑ und ⌘↓ versetzen gewählte Noten um eine Oktave.", "Auch einzelne Zeichen lassen sich kopieren: Zeichen anklicken, ⌘C, Noten wählen, ⌘V. Gabeln, Pedal und Linien dehnen sich über den gewählten Bereich."]],
    ["teilungen", "Triolen und andere Teilungen", "triole duole quintole verhältnis klammer n-tole", ["⌘3 macht aus der gewählten Note eine Triole, ⌘5 eine Quintole. Beim Schreiben gilt die Teilung für die nächsten Noten.", "Freie Verhältnisse schreibst du ins Befehlsfeld, zum Beispiel 7:5.", "Zahl, Verhältnis und Klammer lassen sich im Menü der Teilung zeigen oder verstecken. Derselbe Befehl auf einer Triole löst sie wieder auf.", "Nur diesen Wert teilen setzt im selben Menü eine Teilung in eine Teilung."]],
    ["boegen", "Bögen", "legato haltebogen bindung bogen", ["T hält den Ton bis zur nächsten gleichen Note. Beim Verschieben wandern alle gehaltenen Töne mit, mit ⌥ beim Ziehen löst sich nur der gewählte. S setzt einen Legatobogen über die Auswahl.", "Zwei gewählte Noten verschiedener Zeilen oder Stimmen verbindet S ebenfalls.", "Ein gewählter Bogen endet mit ⌥← oder ⌥→ eine Note früher oder später, mit ⇧ einen Takt."]],
    ["dynamik", "Dynamik und Gabeln", "piano forte crescendo laut leise lautstärke", ["Wähle eine Dynamik, darunter erscheint das Rädchen. Scrollen, Ziehen, ein Klick auf eine Stufe oder ⌥↑ und ⌥↓ stellen sie um.", "Eine Gabel aus der Palette reicht über die Auswahl und braucht keine Dynamik. An ihren Enden stehen blasse Vorschläge, ein Klick oder Drehen setzt sie fest.", "Zieh an den Punkten der Gabel, um sie zu verlängern oder zu kürzen. Eine Dynamik am Rand nimmt beim Ziehen zur Seite das Ende der Gabel mit.", "Im Befehlsfeld gehen auch mf, p < f oder cresc.", "Die Wiedergabe folgt der Dynamik. Zwischen zwei Stärken wächst oder fällt sie über die ganze Gabel.", "Doppelklick auf eine Gabel öffnet Neigung, Öffnung und Text."]],
    ["zeichen", "Artikulation und Verzierungen", "staccato akzent triller fermate palette symbol", ["⇧S setzt Staccato, ⇧N Tenuto, ⇧V Akzent, ⇧O Marcato. Alles Weitere steht in den Paletten und in den Eigenschaften.", "Ein Zeichen aus der Palette wirkt auf die Auswahl. Gezogen landet es dort, wo du es loslässt.", "Ein gewähltes Zeichen wird mit + und − größer oder kleiner."]],
    ["tempo", "Tempo", "allegro ritardando rallentando accelerando fermate atem prozent metronom schneller langsamer", ["Zum Beispiel tempo 96, tempo Allegro, poco rit. oder a tempo im Befehlsfeld.", "rit., rall., accel. und verwandte Worte tragen eine gestrichelte Linie. Ziehe ihre Enden, das blasse a tempo setzt ein Klick fest.", "Das Rädchen stellt das Tempo am Ende ein: scrollen, ziehen oder ⌥↑ und ⌥↓. Auto richtet sich nach dem Wort.", "Unter Eigenschaften steht die Wirkung in Prozent, ebenso die Dauer einer Fermate und die Sekunden eines Atemzeichens.", "Die Palette Tempo setzt Notenwert = Schläge ein. Tippe gleich die gewünschte Zahl.", "Das Übetempo oben ändert nur die Wiedergabe, nicht die Partitur."]],
    ["text", "Liedtext und Texte", "singen silbe strophe text ausdruck probenmarke", ["L schreibt Liedtext unter die Noten. Leertaste geht zur nächsten Note, ein Bindestrich trennt Silben, ein Unterstrich dehnt.", "Liedtext aus LilyPond fügst du genauso ein, jeder Block wird eine Strophe. Der Befehl „liedtext lilypond“ kopiert den Text der gewählten Stimme in dieser Schreibweise.", "X setzt einen Text an die Zeile, M eine Probenmarke an den Takt."]],
    ["akkorde", "Akkordsymbole", "harmonie changes griff", ["K öffnet die Eingabe über der Zeile, zum Beispiel Am7 oder C/E. Leertaste geht weiter.", "In den Eigenschaften lassen sich die Akkorde anhören oder als Noten ausschreiben."]],
    ["takte", "Takte und Taktarten", "taktstrich auftakt taktart einfügen löschen", ["Das Menü Takte unten rechts fügt Takte ein, entfernt, teilt und verbindet sie.", "Der Dialog der Taktart nimmt auch 7/8 2+2+3, 5/8 als 3+2/8 oder 9/4 frei.", "Darunter stehen Mensurzeichen wie Kreis und Halbkreis, getippt etwa 3/2 als o. Sie ändern nur das Bild.", "/mensurstriche zieht Taktstriche nur zwischen den Zeilen und schreibt gehaltene Töne als einen Wert darüber hinweg, /mensural setzt rautenförmige Köpfe.", "Nur eine Zeile kann im selben Dialog anders zählen als die übrigen, etwa 6/8 gegen 2/4. Die Taktstriche bleiben gemeinsam.", "auftakt 1/8 im Befehlsfeld verkürzt den ersten Takt.", "Reicht eine Note über den Taktstrich, teilt Vélin sie und bindet beide Teile."]],
    ["tonart", "Tonarten und Schlüssel", "vorzeichen kreuz be schlüssel", ["Die Tonart gilt ab dem gewählten Takt. Im Dialog wählst du, ob Noten bleiben oder mitwandern und ob nur ein Instrument betroffen ist.", "J schreibt eine Note enharmonisch um."]],
    ["form", "Wiederholungen und Sprünge", "klammer segno coda da capo", ["Wähle die Takte und schreibe wiederholung, klammer 1 oder segno ins Befehlsfeld. Die Wiedergabe folgt der Form.", "Eine unvollständige Form nennt die Wiedergabe mit dem Takt, an dem etwas fehlt."]],
    ["seite", "Seite und Umbrüche", "layout papier rand umbruch abstand", ["Das Menü Seite unten rechts richtet Papier, Ränder, Notengröße und Abstände ein. neue zeile und neue seite setzen Umbrüche.", "Die Druckprobe zeigt, was auf dem Papier steht."]],
    ["auszuege", "Partitur und Auszüge", "stimme stimmen transponierend", ["Unten rechts wechselst du zwischen Partitur und Auszug. Beide zeigen dieselben Noten, jede Änderung gilt für beide.", "Lagen von Zeichen folgen der Partitur, bis du sie im Auszug verschiebst. K koppelt sie wieder."]],
    ["klang", "Wiedergabe und Mischer", "abspielen lautstärke panorama audio unit instrument effekt pizzicato dämpfer stimmung hertz instrumentenwechsel", ["Leertaste spielt ab der gewählten Note, noch einmal hält an. ⌥ Leertaste spielt dort weiter, wo die Pause begann.", "Ob das Bild mitläuft, am Rand springt oder stehen bleibt, wählst du im Menü der Wiedergabe.", "Im Mischer hat jedes Instrument Pegel, Panorama, Stumm, Solo, Effekte und auf Wunsch eine Audio Unit als Klang.", "Texte wie pizz., arco, con sord. oder senza sord. ändern den Klang ab ihrer Stelle. In den Eigenschaften lässt sich ihr Druck oder ihre Wirkung abschalten.", "instrumentwechsel Piccolo im Befehlsfeld wechselt das Instrument ab dem gewählten Takt. stimmung 442 stellt den Kammerton."]],
    ["schlagzeug", "Schlagzeug", "drums set pads", ["In einer Schlagzeugzeile setzen Buchstaben und Pads die Schläge. Das Set mit Tasten, Köpfen und Plätzen öffnet set im Befehlsfeld."]],
    ["tabulatur", "Tabulatur und Griffbrett", "gitarre bass ukulele bund saite kapodaster scordatura stimmung notenlinien tab", ["tabulatur im Befehlsfeld stellt unter eine Gitarre, einen Bass oder eine Ukulele eine Zeile mit Bundzahlen. Beide Zeilen zeigen dieselben Noten.", "In der Tabulatur beginnt N das Schreiben. Pfeil hoch und runter wählt die Saite, Ziffern setzen den Bund, zwei Ziffern kurz nacheinander ergeben 10 und mehr. + und − ändern die Dauer.", "⇧ Pfeil hoch oder runter fügt beim Schreiben dem letzten Griff die nächste Saite hinzu. Ohne Schreiben legt es den gewählten Ton auf eine andere Saite.", "saiten öffnet Stimmung und Kapodaster, kapodaster 2 setzt ihn sofort. notenlinien ändert Zahl und Abstand der Linien ab dem gewählten Takt oder in der Auswahl."]],
    ["griffe", "Griffbilder", "akkord griff diagramm barré finger startbund griffübersicht legende gitarre ukulele", ["griff im Befehlsfeld öffnet das Griffbild an der gewählten Stelle. Klicke Punkte, leere und gedämpfte Saiten an oder nimm mit V einen Vorschlag zum Akkordsymbol.", "griff x32010 setzt ihn direkt, von der tiefsten zur höchsten Saite. Dahinter dürfen ab 5, barré 5 und finger 013421 stehen.", "griffe ergänzt alle Akkordsymbole. griffübersicht zeigt am Anfang jeden Griff einmal. Beim Transponieren wandern Symbole und Griffe mit."]],
    ["technik", "Spieltechniken der Gitarre", "hammer pull-off slide bending prebend dive tremolohebel flageolett barré", ["Wähle die Noten und schreibe hammer oder slide ins Befehlsfeld. Ohne Bereich geht es zur nächsten Note. Hammer-on und Pull-off unterscheidet Vélin selbst.", "bend 1/2 zieht einen Halbton hoch, bend 1 zurück einen Ganzton und wieder zurück. prebend beginnt oben, dive 2 senkt den Ton mit dem Hebel. Alle Kurven sind hörbar.", "flageolett natürlich und flageolett künstlich klingen höher als gegriffen. barré 5 zeichnet über die gewählten Griffe eine Linie."]],
    ["austausch", "Import und Export", "musicxml midi pdf audio datei", ["Öffnen liest Vélin, MusicXML und MIDI. Ein Bericht nennt, was nicht übernommen wurde.", "Export schreibt PDF, SVG, PNG, WAV, FLAC, AAC, MusicXML und MIDI."]],
    ["braille", "Musikbraille", "blind punktschrift brf braillezeile sechs punkte eingabe", ["/braille zeigt die Takte an der gewählten Stelle als Zellen, bei einer Auswahl genau deren Takte. Links und rechts gehen Zelle für Zelle, hoch und runter durch die Zeilen. Die gewählte Note wandert im Notenbild mit, umgekehrt ebenso.", "Return schaltet die Eingabe ein. F D S sind die Punkte 1 2 3, J K L die Punkte 4 5 6, gemeinsam gedrückt ergeben sie eine Zelle. Die Leertaste beginnt den nächsten Takt, ⌫ nimmt ein Zeichen zurück.", "Vorzeichen, Oktave, Artikulation und Dynamik stehen vor der Note, Punkt, Intervalle, Bögen und Fermate dahinter.", "Exportieren schreibt die ganze Partitur als BRF mit 40 Zellen und 25 Zeilen. Was keine Entsprechung hat, wird danach genannt."]],
    ["anpassen", "Paletten, Tasten und Arbeitsbereiche", "einstellungen tastenkürzel werkzeugleiste anpassen", ["Eigene Paletten sammeln, was du oft brauchst, auch eigene Zeichen aus einem Befehl. Rechtsklick auf ein Zeichen nimmt es auf.", "Unter Voreinstellungen, Tasten belegst du jeden Befehl neu. Eine vergebene Taste wird vorher genannt.", "Rechtsklick auf ein Werkzeug blendet es aus. arbeitsbereich sichern Probe merkt sich die geöffneten Leisten."]]
].map(h => ({ id: h[0], title: h[1], words: h[2], text: h[3] }))
function article(id) { return help.find(h => h.id === id) || help[0] }
function helpFor(text) {
    const words = text.trim().toLowerCase().split(/\s+/).filter(w => w)
    return help.filter(h => words.every(w => (h.title + " " + h.words + " " + h.text.join(" ")).toLowerCase().includes(w)))
}
// Artikel zu einem gewählten Zeichen.
const topics = { slur: "boegen", dynamic: "dynamik", hairpin: "dynamik", tempo: "tempo", gradual: "tempo", fermata: "tempo", lyric: "text", text: "text", expression: "text", score: "text", mark: "text", chord: "akkorde", switch: "klang", volta: "form", segno: "form", coda: "form", jump: "form", place: "form", meter: "takte", key: "tonart", clef: "tonart", turn: "tonart" }
