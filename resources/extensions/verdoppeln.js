// Beispiel für eine Vélin-Erweiterung.
//
// `manifest` beschreibt, was sie heißt und was sie ändern darf: "noten",
// "zeichen", "takte" oder "tonart". `run` bekommt den gewählten Befehl und
// einen unveränderlichen Stand des Stücks. Zurück gibt sie Änderungen, die
// Vélin prüft und als einen Schritt ausführt. Dateien und Netz gibt es nicht.
const manifest = {
    id: "velin.verdoppeln",
    version: "1.0",
    api: 1,
    name: "Verdoppeln",
    about: "Legt zu jeder Note der Auswahl ihre Oktave.",
    needs: ["noten"],
    commands: [
        { id: "oben", name: "Oktave darüber ergänzen" },
        { id: "unten", name: "Oktave darunter ergänzen" }
    ]
}

function run(command, score) {
    const chosen = score.selection, step = command === "oben" ? 7 : -7
    const inside = e => chosen.all || e.staff === chosen.staff && e.voice === chosen.voice && e.slot >= chosen.slot && e.slot <= chosen.last
    const changes = []
    for (const e of score.events.filter(inside)) {
        e.pitches.forEach((pitch, i) => {
            if (!e.pitches.includes(pitch + step))
                changes.push({ op: "insert", staff: e.staff, voice: e.voice, slot: e.slot, pitch: pitch + step, alter: e.alterations[i], length: e.length, dotted: e.dotted })
        })
    }
    return { changes: changes, message: changes.length + (changes.length === 1 ? " Ton ergänzt." : " Töne ergänzt.") }
}
