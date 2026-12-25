.pragma library
// Liest Musikbraille Zelle für Zelle und macht daraus Befehle an den Kern.
// Zeichen stehen als Braille-ASCII, Punkt 1 ist das niedrigste Bit.

const ASCII = " A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)="
const WHOLE = 20160
// Je Zeile C bis H für Ganze, Halbe, Viertel und Achtel, dahinter die Pause.
// Dieselben Zellen gelten auch für die sechzehnmal kleineren Werte.
const NOTES = ["YZ&=(!)M", "NOPQRSTU", "?:$]\\[WV", "DEFGHIJX"]
const NAMES = ["Longa", "Brevis", "Ganze", "Halbe", "Viertel", "Achtel", "Sechzehntel", "Zweiunddreißigstel", "Vierundsechzigstel"]
const OCTAVES = { "@@": -4, "@": -3, "^": -2, "_": -1, "\"": 0, ".": 1, ";": 2, ",": 3, ",,": 4 }
const SHARPS = { "%": 1, "%%": 2, "<": -1, "<<": -2, "*": 0 }
const INTERVALS = { "/": 1, "+": 2, "#": 3, "9": 4, "0": 5, "3": 6, "-": 7 }
const SIGNS = {
    "8": ["staccato"], "_8": ["tenuto"], ",8": ["staccatissimo"], "\"8": ["staccato", "tenuto"], ".8": ["accent"], ";8": ["marcato"],
    "6": ["trill"], "\"6": ["short-trill"], "\"6L": ["mordent"], ",4": ["turn"], ",4L": ["turn-inverted"], "<B": ["down-bow"], "<'": ["up-bow"]
}
const DYNAMICS = ["PPP", "PP", "P", "MP", "MF", "F", "FF", "FFF", "SFZ", "FP"]
// Zeichen, die für sich stehen, und was sie bedeuten.
const OTHERS = {
    "'": "dot", "C": "slur", "@C": "tie", ".C": "tie", ";B": "long", "^2": "longEnd", "<L": "fermata",
    "2": "triplet", "<>": "voice", "^<1": "large", ",<1": "small", "<K": "end", "<K'": "end"
}
const TOKENS = Object.keys(OTHERS).concat(Object.keys(OCTAVES), Object.keys(SHARPS), Object.keys(INTERVALS), Object.keys(SIGNS), NOTES.join("").split(""))
    .sort((a, b) => b.length - a.length)

function ascii(cell) { return ASCII[cell & 63] }
function shown(text) { return text.split("").map(c => String.fromCharCode(0x2800 + ASCII.indexOf(c))).join("") }
function mod(a, b) { return (a % b + b) % b }
function ticks(length, dots) { return WHOLE * Math.pow(2, length) * (2 - Math.pow(2, -dots)) }

// Neuer Stand an einer Stelle. `step` ist der Ton, von dem aus die Oktave zählt.
function fresh(slot, bar, voice, step) {
    return { pend: "", slot: slot, bar: bar, voice: voice, step: step, octave: null, sharp: null, signs: [], dynamic: "", small: false,
        shape: null, left: 0, last: null, linked: false, chain: -1, tie: false, opens: false, long: -1 }
}
// Das nächste fertige Zeichen vom Anfang: Länge, `null` heißt noch warten.
function cut(text) {
    if (text[0] === ">") {
        const word = /^>([A-Z]*)(.?)/.exec(text), letters = word[1]
        if (!word[2] && DYNAMICS.some(d => d.startsWith(letters))) return null
        const known = DYNAMICS.filter(d => letters.startsWith(d)).sort((a, b) => b.length - a.length)[0]
        if (!known) return text.length
        return 1 + known.length + (text[1 + known.length] === "'" ? 1 : 0)
    }
    if (/^_\d+$/.test(text)) return null
    const group = /^_\d+'/.exec(text)
    if (group) return group[0].length
    if (TOKENS.some(t => t.length > text.length && t.startsWith(text))) return null
    const own = TOKENS.find(t => text.startsWith(t))
    return own ? own.length : 1
}
// Liest eine Zelle. `view` kennt Takte (`start`, `bars`) und die Leserichtung
// (`upward`). Zurück kommen Schritte: Jeder ist ein Stand, seine Befehle und
// ein Satz dazu. Ein Schritt mit `problem` ändert nichts.
function feed(state, cell, view) {
    const steps = []
    let now = Object.assign({}, state), text = now.pend + (cell ? ascii(cell) : "")
    now.pend = ""
    while (text.length) {
        let size = cut(text)
        // Der Leerraum beendet auch, was sonst noch wachsen könnte.
        if (size === null && cell) break
        if (size === null) {
            const own = TOKENS.find(t => text.startsWith(t)), word = DYNAMICS.filter(d => text.slice(1).startsWith(d)).pop()
            size = text[0] === ">" && word ? 1 + word.length : own ? own.length : text.length
        }
        const step = act(now, text.slice(0, size), view)
        text = text.slice(size)
        steps.push(step)
        if (step.problem) { step.state = now = Object.assign({}, now, { sharp: null, octave: null }); text = ""; break }
        now = Object.assign({}, step.state)
    }
    if (!cell && !(steps.length && steps[steps.length - 1].problem)) { steps.push(turn(now, view)); return steps }
    if (text.length) steps.push({ state: Object.assign({}, now, { pend: text }), list: [], say: "" })
    return steps
}
// Der Leerraum schließt den Takt.
function turn(state, view) {
    const next = Object.assign({}, state, { bar: state.bar + 1, voice: state.home === undefined ? state.voice : state.home, shape: null, left: 0 })
    delete next.home
    const list = []
    if (next.bar >= view.bars) list.push({ op: "extend", after: view.bars - 1, count: 1 })
    next.slot = view.start(next.bar)
    return { state: next, list: list, say: "Nächster Takt" }
}
// Schließt einen offenen Bogen aus einzelnen Bogenzeichen.
function closed(state, lane) {
    if (state.chain < 0 || !state.last || state.last.slot <= state.chain) return []
    return [Object.assign({ op: "expression", slot: state.chain, end: state.last.slot, text: "bogen" }, lane)]
}
function finish(state, view) { return closed(state, { staff: view.staff, voice: state.voice }) }
function problem(state, why) { return { state: state, list: [], problem: why } }
// Schreibt den letzten Einsatz mit einem anderen Wert.
function resized(last, length, dots, lane) { return Object.assign({ op: "resize", slot: last.slot, length: length, dotted: dots }, lane) }

function act(state, token, view) {
    const lane = { staff: view.staff, voice: state.voice }, next = Object.assign({}, state), last = state.last
    const row = token.length === 1 ? NOTES.findIndex(n => n.includes(token)) : -1
    const end = view.start(state.bar + 1)
    const plain = (say) => ({ state: next, list: [], say: say })
    if (row >= 0) return written(state, row, NOTES[row].indexOf(token), view)
    if (token in SHARPS) { next.sharp = SHARPS[token]; return plain("Vorzeichen") }
    if (token in OCTAVES) { next.octave = OCTAVES[token]; return plain("Oktave " + (OCTAVES[token] + 4)) }
    if (token in SIGNS) { next.signs = state.signs.concat(SIGNS[token]); return plain("Zeichen für die nächste Note") }
    const word = /^>([A-Z]+)'?$/.exec(token)
    if (word && DYNAMICS.includes(word[1])) { next.dynamic = word[1].toLowerCase(); return plain(next.dynamic) }
    const group = /^_(\d+)'$/.exec(token), count = group ? Number(group[1]) : token === "2" ? 3 : 0
    if (count) {
        if (count < 2 || count > 32) return problem(state, "Diese Teilung kenne ich nicht.")
        // Die Zahl steht gegen die nächstkleinere Zweierpotenz, zwei gegen drei.
        next.shape = [count, count === 2 ? 3 : Math.pow(2, Math.ceil(Math.log2(count)) - 1)]
        next.left = -1
        return plain(count === 3 ? "Triole" : count + " im Verhältnis")
    }
    const what = OTHERS[token]
    if (what === "large" || what === "small") { next.small = what === "small"; return plain(next.small ? "Kleine Werte" : "Große Werte") }
    if (what === "long") { next.opens = true; return plain("Bogen beginnt") }
    if (what === "end") return { state: Object.assign(next, { chain: -1, linked: false }), list: closed(state, lane), say: "Schlussstrich" }
    if (what === "voice") {
        if (state.voice >= 3) return problem(state, "Mehr als vier Stimmen hat keine Zeile.")
        if (next.home === undefined) next.home = state.voice
        Object.assign(next, { voice: state.voice + 1, slot: view.start(state.bar), last: null, linked: false, chain: -1, tie: false, shape: null, left: 0 })
        return { state: next, list: closed(state, lane), say: "Stimme " + (next.voice + 1) }
    }
    if (!last || last.rest && what !== "dot" || !what && !(token in INTERVALS))
        return problem(state, what || token in INTERVALS ? "Dafür fehlt eine Note davor." : "Dieses Zeichen lässt sich hier nicht eingeben.")
    if (token in INTERVALS) {
        const way = view.upward ? 1 : -1
        let pitch = last.pitch + way * INTERVALS[token]
        // Eine eigene Oktave gilt für den Ton des Intervalls.
        if (state.octave !== null) pitch = 7 * state.octave + mod(pitch, 7)
        next.octave = null; next.sharp = null
        return { state: next, say: "Ton im Akkord", list: [Object.assign({ op: "insert", slot: last.slot, pitch: pitch, length: last.length, dotted: last.dots, alter: state.sharp }, lane)] }
    }
    if (what === "dot") {
        if (last.shape) return problem(state, "Punkte in einer Teilung setzt du im Notenbild.")
        const dots = last.dots + 1
        if (dots > 2) return problem(state, "Mehr als zwei Punkte gibt es nicht.")
        let length = last.length
        // Eine punktierte Ganze, die nicht passt, war eine Sechzehntel.
        if (last.slot + ticks(length, dots) > end && length === 0) length = -4
        if (last.slot + ticks(length, dots) > end) return problem(state, "Der Punkt passt nicht mehr in den Takt.")
        next.last = Object.assign({}, last, { length: length, dots: dots })
        next.slot = last.slot + ticks(length, dots)
        return { state: next, say: "punktiert", list: [resized(last, length, dots, lane)] }
    }
    if (what === "slur") {
        next.linked = true
        if (state.chain < 0) next.chain = last.slot
        return plain("Bogen zur nächsten Note")
    }
    if (what === "tie") { next.tie = true; return plain("Haltebogen zur nächsten Note") }
    if (what === "longEnd") {
        if (state.long < 0 || last.slot <= state.long) return problem(state, "Hier endet kein langer Bogen.")
        next.long = -1
        return { state: next, say: "Bogen endet", list: [Object.assign({ op: "expression", slot: state.long, end: last.slot, text: "bogen" }, lane)] }
    }
    return { state: next, say: "Fermate", list: [Object.assign({ op: "expression", slot: last.slot, text: "fermate" }, lane)] }
}
// Eine Note oder Pause der Zeile `row`. `place` ist die Stufe, 7 die Pause.
function written(state, row, place, view) {
    const lane = { staff: view.staff, voice: state.voice }, next = Object.assign({}, state), list = []
    const start = view.start(state.bar), end = view.start(state.bar + 1), rest = place === 7
    let slot = state.slot, last = state.last
    // Stand in diesem Takt nur eine Ganze und es geht weiter, war sie eine Sechzehntel.
    if (slot >= end && last && last.length === 0 && last.slot === start && !last.shape) {
        last = Object.assign({}, last, { length: -4 })
        slot = start + ticks(-4, last.dots)
        list.push(last.whole ? Object.assign({ op: "insert", slot: start, pitch: null, length: -4, dotted: 0 }, lane) : resized(last, -4, last.dots, lane))
    }
    let length = -row - (state.small ? 4 : 0)
    const shape = state.shape, scale = shape ? shape[1] / shape[0] : 1
    const whole = rest && row === 0 && !state.small && slot === start && !shape
    if (!whole && row === 0 && !state.small && slot + ticks(0, 0) * scale > end) length = -4
    if (length < -6) return problem(state, "Kleiner als Vierundsechzigstel geht es nicht.")
    const long = whole ? end - start : ticks(length, 0) * scale
    if (slot >= end || slot + long > end + 0.5) return problem(state, "Im Takt ist kein Platz mehr. Die Leertaste beginnt den nächsten.")
    // Was dort steht, weicht dem Neuen.
    if (whole && !view.empty(slot, end, state.voice)) list.push(Object.assign({ op: "cut", slot: slot, last: end - 1 }, lane))
    else if (!whole && !shape) list.push(Object.assign({ op: "insert", slot: slot, pitch: null, length: length, dotted: 0 }, lane))
    else if (shape && state.left < 0) list.push(Object.assign({ op: "insert", slot: slot, pitch: null, length: length + Math.floor(Math.log2(shape[1])), dotted: shape[1] === 3 ? 1 : 0 }, lane))
    let pitch = state.step
    if (!rest) {
        if (state.octave !== null) pitch = 7 * state.octave + place
        else {
            // Sekunde und Terz gehen den kurzen Weg, sonst bleibt die Oktave.
            pitch = 7 * Math.floor(state.step / 7) + place
            const near = pitch - 7 * Math.round((pitch - state.step) / 7)
            if (Math.abs(near - state.step) <= 2) pitch = near
        }
    }
    if (shape && (state.left < 0 || !rest) || !rest)
        list.push(Object.assign({ op: "insert", slot: slot, pitch: rest ? null : pitch, length: length, dotted: 0, alter: rest ? null : state.sharp, tuplet: shape }, lane))
    if (!rest) {
        for (const sign of state.signs) list.push(Object.assign({ op: "expression", slot: slot, text: sign }, lane))
        if (state.tie && last) list.push(Object.assign({ op: "tie", slot: last.slot, length: last.length, dotted: last.dots }, lane))
        // Ein Bogen endet an der ersten Note ohne weiteres Bogenzeichen.
        if (state.chain >= 0 && !state.linked) { list.push(...closed(state, lane)); next.chain = -1 }
        if (state.opens) next.long = slot
        Object.assign(next, { step: pitch, octave: null, sharp: null, signs: [], tie: false, linked: false, opens: false })
    }
    if (state.dynamic) { list.push(Object.assign({ op: "expression", slot: slot, text: state.dynamic }, lane)); next.dynamic = "" }
    if (shape) {
        next.left = (state.left < 0 ? shape[1] * ticks(length, 0) : state.left) - long
        if (next.left < 0.5) { next.shape = null; next.left = 0 }
    }
    next.last = { slot: slot, length: length, dots: 0, rest: rest, pitch: pitch, shape: shape, whole: whole }
    next.slot = Math.round(slot + long)
    return { state: next, list: list, say: whole ? "Ganztaktpause" : NAMES[2 - length] + (rest ? "pause" : "") }
}
