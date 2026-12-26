// SPDX-License-Identifier: GPL-3.0-or-later
// Eigene Zeichnungen für Werkzeuge, Menüs und Paletten. Die Schreibweise der
// Schritte erklärt Sketch.h. Werkzeuge liegen in einem Raster von 24 × 24.
.pragma library

const icons = {
    // Datei
    new: ["s M6 3.8 L13.8 3.8 L18 8 L18 20.2 L6 20.2 Z", "s M12 10.6 L12 16.6 M9 13.6 L15 13.6"],
    open: ["s M3.8 18.2 L3.8 6 Q3.8 5 4.8 5 L9.2 5 L11.4 7.6 L19.2 7.6 Q20.2 7.6 20.2 8.6 L20.2 18 Q20.2 19 19.2 19 L4.8 19 Q3.8 19 3.8 18"],
    save: ["s M4.2 5.7 Q4.2 4.2 5.7 4.2 L16.2 4.2 L19.8 7.8 L19.8 18.3 Q19.8 19.8 18.3 19.8 L5.7 19.8 Q4.2 19.8 4.2 18.3 Z", "s M8 4.4 L8 8.8 L14.6 8.8 L14.6 4.4 M7.6 19.6 L7.6 13.4 L16.4 13.4 L16.4 19.6"],
    export: ["s M12 14.6 L12 4 M8.2 7.6 L12 3.8 L15.8 7.6", "s M8.4 10.6 L5.6 10.6 L5.6 20 L18.4 20 L18.4 10.6 L15.6 10.6"],
    import: ["s M12 4 L12 14.4 M8.2 10.8 L12 14.6 L15.8 10.8", "s M4.6 15.6 L4.6 19.8 L19.4 19.8 L19.4 15.6"],
    window: ["s R3.8 5 16.4 14 2", "s M3.8 9 L20.2 9"],
    history: ["s M5 8.2 C6.4 5.6 9 4 12 4 C16.4 4 20 7.6 20 12 C20 16.4 16.4 20 12 20 C7.6 20 4 16.4 4 12", "s M4.6 4.4 L4.6 8.6 L8.8 8.6 M12 8 L12 12.4 L15 14.2"],
    print: ["s M7.4 9 L7.4 4 L16.6 4 L16.6 9", "s M7.4 16.6 L4 16.6 L4 9 L20 9 L20 16.6 L16.6 16.6", "s M7.4 13.8 L16.6 13.8 L16.6 20 L7.4 20 Z"],
    // Bearbeiten
    undo: ["s M8.6 5.2 L4.8 9 L8.6 12.8 M4.8 9 L14.6 9 C17.6 9 19.8 11 19.8 13.9 C19.8 16.8 17.6 18.8 14.6 18.8 L9.4 18.8"],
    redo: ["s M15.4 5.2 L19.2 9 L15.4 12.8 M19.2 9 L9.4 9 C6.4 9 4.2 11 4.2 13.9 C4.2 16.8 6.4 18.8 9.4 18.8 L14.6 18.8"],
    cut: ["s O7 17.6 2.6 O17 17.6 2.6 M8.4 15.4 L16 4.2 M15.6 15.4 L8 4.2"],
    copy: ["s R8.6 8.6 11.4 11.4 2", "s M15.4 8.4 L15.4 5.6 Q15.4 4 13.8 4 L5.6 4 Q4 4 4 5.6 L4 13.8 Q4 15.4 5.6 15.4 L8.4 15.4"],
    paste: ["s M9 5.4 L6.6 5.4 Q5.2 5.4 5.2 6.8 L5.2 18.8 Q5.2 20.2 6.6 20.2 L17.4 20.2 Q18.8 20.2 18.8 18.8 L18.8 6.8 Q18.8 5.4 17.4 5.4 L15 5.4", "s R9 3.6 6 3.6 1.2"],
    duplicate: ["s R4 6 6.6 12 1.6 R13.4 6 6.6 12 1.6", "s1.4 M16.7 9.8 L16.7 14.2 M14.9 12 L18.5 12"],
    duplicateAll: ["s R4 6 6.6 12 1.6 R13.4 6 6.6 12 1.6", "s1.4 M16.7 9.8 L16.7 14.2 M14.9 12 L18.5 12 M5.8 10 L8.8 10 M5.8 13 L8.8 13"],
    trash: ["s M4.6 7 L19.4 7 M9.4 7 L9.4 4.4 L14.6 4.4 L14.6 7", "s M6.4 7 L7.3 20 L16.7 20 L17.6 7 M10.3 10.6 L10.3 16.4 M13.7 10.6 L13.7 16.4"],
    muffle: ["s2 M5.5 13 L12.5 20 M12.5 13 L5.5 20", "s1.6 M14.2 15.5 L14.2 3.8"],
    flip: ["s M12 4 L12 20", "s M8.6 7 L4 17 L8.6 17 Z", "f M15.4 7 L20 17 L15.4 17 Z"],
    transpose: ["s M8 19 L8 5 M4.6 8.4 L8 5 L11.4 8.4", "s M16 5 L16 19 M12.6 15.6 L16 19 L19.4 15.6"],
    search: ["s1.7 O10.6 10.6 6 M15.2 15.2 L20 20"],
    command: ["s R4 4 16 16 4", "s1.8 M13.9 8 L10.1 16"],
    // Schreiben
    cursor: ["s M6.4 4 L6.4 17.4 L9.8 14.3 L12.2 19.8 L14.7 18.7 L12.3 13.3 L16.9 13 Z"],
    pen: ["s M4.4 19.6 L5.4 15.2 L15.8 4.8 Q17 3.7 18.2 4.8 L19.2 5.8 Q20.3 7 19.2 8.2 L8.8 18.6 Z", "s M13.9 6.8 L17.2 10.1"],
    rest: ["g19 9.6 12.4 \ue4e5"],
    tie: ["f O5.4 9.4 2 O18.6 9.4 2", "s1.8 M6 13.6 Q12 18.4 18 13.6"],
    slur: ["s1.8 M4 15.6 Q12 6.4 20 15.6"],
    dot: ["g19 5 14 \ue0a4", "f O17 13.6 1.4"],
    dots: ["g19 2.6 14 \ue0a4", "f O14.2 13.6 1.4 O18.8 13.6 1.4"],
    // Wiedergabe
    start: ["f M18.4 6.2 L18.4 17.8 L8.8 12 Z", "s1.8 M5.8 6 L5.8 18"],
    play: ["f1.6 M8 5.6 L18.6 12 L8 18.4 Z"],
    pause: ["f R7 5.4 3.4 13.2 1 R13.6 5.4 3.4 13.2 1"],
    stop: ["f R6.8 6.8 10.4 10.4 1.4"],
    record: ["f O12 12 5.6"],
    metronome: ["s M9.4 3.8 L14.6 3.8 L18.4 20.2 L5.6 20.2 Z", "s M6.7 15.6 L17.3 15.6 M12 15.4 L18.4 6"],
    listen: ["s M4.6 14.6 L4.6 12 C4.6 7.8 7.8 4.6 12 4.6 C16.2 4.6 19.4 7.8 19.4 12 L19.4 14.6", "f0.8 R3.8 13.4 3.6 6 1.4 R16.6 13.4 3.6 6 1.4"],
    loop: ["s M7.4 7.4 L16 7.4 C18.4 7.4 20 9.2 20 11.4 M16.6 16.6 L8 16.6 C5.6 16.6 4 14.8 4 12.6", "s M14 4.6 L16.8 7.4 L14 10.2 M10 13.8 L7.2 16.6 L10 19.4"],
    speaker: ["f0.8 M4.4 9.6 L7.6 9.6 L11.8 6 L11.8 18 L7.6 14.4 L4.4 14.4 Z", "s M14.8 9.4 Q16.8 12 14.8 14.6 M17.4 7 Q21 12 17.4 17"],
    mute: ["f0.8 M4.4 9.6 L7.6 9.6 L11.8 6 L11.8 18 L7.6 14.4 L4.4 14.4 Z", "s M15 9.6 L19.8 14.4 M19.8 9.6 L15 14.4"],
    // Bereiche
    palettes: ["s R4 4 6.6 6.6 1.5 R13.4 4 6.6 6.6 1.5 R4 13.4 6.6 6.6 1.5 R13.4 13.4 6.6 6.6 1.5"],
    properties: ["s M4 7.4 L12.4 7.4 M17.2 7.4 L20 7.4 M4 16.6 L6.8 16.6 M11.6 16.6 L20 16.6", "s O14.8 7.4 2.3 O9.2 16.6 2.3"],
    mixer: ["s M6 4 L6 12.2 M6 16.8 L6 20 M12 4 L12 6.6 M12 11.2 L12 20 M18 4 L18 11 M18 15.6 L18 20", "s O6 14.5 2.2 O12 8.9 2.2 O18 13.3 2.2"],
    bars: ["s1.2 M3.6 8 L20.4 8 M3.6 12 L20.4 12 M3.6 16 L20.4 16", "s1.7 M9.2 8 L9.2 16 M14.8 8 L14.8 16"],
    ensemble: ["s2 M6.6 4.4 L4.8 4.4 L4.8 19.6 L6.6 19.6", "s M9.4 7 L20 7 M9.4 12 L20 12 M9.4 17 L20 17"],
    score: ["s R5 3.6 14 16.8 1.6", "s1.3 M8 8 L16 8 M8 10.6 L16 10.6 M8 14.6 L16 14.6 M8 17.2 L16 17.2"],
    title: ["s1.8 M5.6 7.6 L5.6 5 L18.4 5 L18.4 7.6 M12 5 L12 19 M9.4 19 L14.6 19"],
    pages: ["s R3.8 5 7.2 14 1.2 R13 5 7.2 14 1.2"],
    page: ["s R6 3.6 12 16.8 1.6"],
    flow: ["s M3.6 6 L20.4 6 M3.6 18 L20.4 18", "s1.3 M3.6 10.4 L20.4 10.4 M3.6 13.6 L20.4 13.6"],
    focus: ["s M4.4 8.8 L4.4 4.4 L8.8 4.4 M15.2 4.4 L19.6 4.4 L19.6 8.8 M19.6 15.2 L19.6 19.6 L15.2 19.6 M8.8 19.6 L4.4 19.6 L4.4 15.2"],
    timeline: ["s M4 6 L4 18 M4 8.6 L11 8.6 M8 12.2 L16 12.2 M13 15.8 L20 15.8"],
    piano: ["s R3.8 5 16.4 14 1.6", "s M9.3 13 L9.3 19 M14.7 13 L14.7 19", "f0.4 R7.7 5 3.2 8 0.4 R13.1 5 3.2 8 0.4"],
    braille: ["f O9 6 1.7 O15 6 1.7 O9 12 1.7 O9 18 1.7 O15 18 1.7", "s1.2 O15 12 1.5"],
    camera: ["s M4 8.4 L7.6 8.4 L9 5.8 L15 5.8 L16.4 8.4 L20 8.4 L20 18.6 L4 18.6 Z", "s O12 13.2 3"],
    gear: ["s O12 12 3 M12 3.8 L12 6.2 M12 17.8 L12 20.2 M3.8 12 L6.2 12 M17.8 12 L20.2 12 M6.2 6.2 L7.9 7.9 M16.1 16.1 L17.8 17.8 M17.8 6.2 L16.1 7.9 M7.9 16.1 L6.2 17.8"],
    fork: ["s1.8 M8 3.8 L8 10 C8 12.6 9.6 14 12 14 C14.4 14 16 12.6 16 10 L16 3.8 M12 14 L12 20.4"],
    help: ["s O12 12 8.2 M9.6 9.6 C9.8 6.8 14.4 6.8 14.4 9.8 C14.4 11.8 12 11.8 12 13.8", "f O12 16.8 0.5"],
    sun: ["s O12 12 3.7 M12 3.6 L12 5.2 M12 18.8 L12 20.4 M3.6 12 L5.2 12 M18.8 12 L20.4 12 M6.1 6.1 L7.2 7.2 M16.8 16.8 L17.9 17.9 M17.9 6.1 L16.8 7.2 M7.2 16.8 L6.1 17.9"],
    moon: ["s M19.4 14.4 C18.4 14.9 17.3 15.1 16.2 15.1 C12 15.1 8.9 12 8.9 7.8 C8.9 6.5 9.1 5.3 9.6 4.3 C6.3 5.3 4.1 8.3 4.1 11.8 C4.1 16.4 7.7 20 12.2 20 C15.6 20 18.4 17.7 19.4 14.4 Z"],
    animation: ["s M4 15 C6.6 15 6.6 8 9.4 8 C12.2 8 12.2 16 15 16 C17.4 16 17.6 11 20 11"],
    // Allgemein
    close: ["s1.7 M7.4 7.4 L16.6 16.6 M16.6 7.4 L7.4 16.6"],
    minus: ["s1.7 M6.6 12 L17.4 12"],
    plus: ["s1.7 M6.6 12 L17.4 12 M12 6.6 L12 17.4"],
    more: ["f O6.4 12 1 O12 12 1 O17.6 12 1"],
    check: ["s1.9 M5.6 12.6 L10 17 L18.6 7.4"],
    up: ["s1.7 M12 19 L12 5.4 M6.6 10.8 L12 5.4 L17.4 10.8"],
    down: ["s1.7 M12 5 L12 18.6 M6.6 13.2 L12 18.6 L17.4 13.2"],
    left: ["s1.7 M19 12 L5.4 12 M10.8 6.6 L5.4 12 L10.8 17.4"],
    right: ["s1.7 M5 12 L18.6 12 M13.2 6.6 L18.6 12 L13.2 17.4"],
    back: ["s1.8 M14.2 6.6 L8.8 12 L14.2 17.4"],
    next: ["s1.8 M9.8 6.6 L15.2 12 L9.8 17.4"],
    fold: ["s1.8 M9.8 7.6 L14.2 12 L9.8 16.4"],
    open_: ["s1.8 M7.6 9.8 L12 14.2 L16.4 9.8"],
    reset: ["s M18.6 7.6 C17 5.4 14.6 4.2 12 4.2 C7.7 4.2 4.2 7.7 4.2 12 C4.2 16.3 7.7 19.8 12 19.8 C16.3 19.8 19.8 16.3 19.8 12", "s M19 3.8 L19 8 L14.8 8"],
    link: ["s1.7 M10.4 13.6 C8.8 12 8.8 10 10.4 8.4 L13.4 5.4 C15 3.8 17.2 3.8 18.6 5.4 C20.2 6.8 20.2 9 18.6 10.6 L17 12.2", "s1.7 M13.6 10.4 C15.2 12 15.2 14 13.6 15.6 L10.6 18.6 C9 20.2 6.8 20.2 5.4 18.6 C3.8 17.2 3.8 15 5.4 13.4 L7 11.8"],
    eye: ["s M3.6 12 C5.6 8 8.6 6 12 6 C15.4 6 18.4 8 20.4 12 C18.4 16 15.4 18 12 18 C8.6 18 5.6 16 3.6 12 Z O12 12 2.6"],
    hide: ["s M3.6 12 C5.6 8 8.6 6 12 6 C15.4 6 18.4 8 20.4 12 C18.4 16 15.4 18 12 18 C8.6 18 5.6 16 3.6 12 Z M5 19.4 L19 4.6"],
    picture: ["s R4 5 16 14 1.8 O9 10 1.6 M5 17 L10.4 13 L13 15 L16.4 11.6 L19.6 15"],
    swap: ["s M4.6 8.4 L19 8.4 M15.6 5 L19 8.4 L15.6 11.8 M19.4 15.6 L5 15.6 M8.4 12.2 L5 15.6 L8.4 19"],
    filter: ["s M4.4 5.4 L19.6 5.4 L13.8 12.4 L13.8 19.2 L10.2 17.2 L10.2 12.4 Z"],
    pick: ["d1.6 M5 5 L19 5 L19 19 L5 19 Z", "f O12 12 2"],
    // Noten in den Eigenschaften
    octaveUp: ["t13b 3.6 17.4 8", "s1.6 M17 19 L17 6 M13.4 9.6 L17 6 L20.6 9.6"],
    octaveDown: ["t13b 3.6 17.4 8", "s1.6 M17 5.4 L17 18.4 M13.4 14.8 L17 18.4 L20.6 14.8"],
    tuplet: ["s1.4 M4 13.4 L4 8.4 L8 8.4 M16 8.4 L20 8.4 L20 13.4", "g17 9.6 11.4 \ue883"],
    arpeggio: ["s1.7 M8 4 Q11.4 6.3 8 8 Q4.6 9.7 8 12 Q11.4 14.3 8 16 Q4.6 17.7 8 20", "f O16 6 2 O16 12 2 O16 18 2"],
    round: ["s1.7 M7.6 4.6 Q3.4 12 7.6 19.4 M16.4 4.6 Q20.6 12 16.4 19.4", "f O12 12 2.4"],
    bracket: ["s1.7 M8.6 5 L5.4 5 L5.4 19 L8.6 19", "f O14.6 8.6 2.2 O14.6 15.4 2.2"],
    glissando: ["s1.6 M4.6 18.4 Q6 13.8 8.4 15 Q10.8 16.2 11.8 12.2 Q12.8 8.2 15.2 9.4 Q17.6 10.4 19.4 5.6"],
    portamento: ["s1.7 M8 15.4 L16 8.6", "f O5.6 17.4 2.1 O18.4 6.6 2.1"],
    line: ["d1.7 M3.8 12 L17 12", "s1.7 M19.8 8.6 L19.8 12 L17.6 12"],
    symbol: ["g15 5.4 17.4 \ue047"],
    pair: ["s1.5 M6 17 L6 6 M18 17 L18 6", "s2.2 M8.8 8 L15.2 7 M8.8 11.6 L15.2 10.6", "f O4.4 17.4 2 O16.4 17.4 2"],
    head: ["g20 8 16 \ue0a4", "s1.2 M4 19.6 L20 19.6"],
    cross: ["g22 6.4 12 \ue0a9"],
    stem: ["g19 7.2 17.4 \ue0a4", "s1.6 M12.6 16.6 L12.6 4"],
    beam: ["s1.4 M8.2 17 L8.2 6 M19.2 17 L19.2 6", "f0.4 M8.2 5.4 L19.2 5.4 L19.2 8.2 L8.2 8.2 Z", "f O6.4 17.4 2 O17.4 17.4 2"],
    tilt: ["s1.4 M8.2 18 L8.2 9.4 M19.2 15 L19.2 5", "f0.4 M8.2 8.2 L19.2 4 L19.2 6.8 L8.2 11 Z", "f O6.4 18.4 2 O17.4 15.4 2"],
    fan: ["s1.5 M4.4 12 L19.6 6 M4.4 12 L19.6 12 M4.4 12 L19.6 18"],
    staves: ["s1.2 M4 5 L20 5 M4 8 L20 8 M4 16 L20 16 M4 19 L20 19", "s1.6 M12 9.6 L12 14.4"],
    accidental: ["g21 8.6 12.4 \ue262"],
    color: ["s M12 4 C15.4 8 17.6 11 17.6 14 C17.6 17.4 15.2 19.8 12 19.8 C8.8 19.8 6.4 17.4 6.4 14 C6.4 11 8.6 8 12 4 Z", "f0.4 M12 4.6 L12 19.4 C15 19.4 17.2 17.2 17.2 14 C17.2 11.2 15.2 8.4 12 4.6 Z"],
    slash: ["s3 M7.4 17 L16.6 7"],
    lyric: ["f O8 7 2.1 O16 6 2.1", "t10i 4.4 19 la la"],
    chord: ["t13b 3.2 16.6 Am"],
    text: ["t18i 7 17.6 a", "s1.3 M4 20.4 L20 20.4"],
    stage: ["t14b 4.4 17 V", "t9b 15 11 7"],
    mark: ["s1.5 R4.6 4.6 14.8 14.8 0.6", "t14b 7.4 17 A"],
    ink: ["s M4.6 18.8 L19.4 18.8", "g15 8.4 15.6 \ue1d5"],
    voices: ["s1.4 M9.8 11 L9.8 4 M14.2 13 L14.2 20", "f O8 11.4 2 O16 12.6 2"],
    spacing: ["s M4.6 5 L4.6 19 M19.4 5 L19.4 19 M7.6 12 L16.4 12 M10 9.6 L7.6 12 L10 14.4 M14 9.6 L16.4 12 L14 14.4"],
    double: ["g15 2.6 17 \ue1d5", "s1.5 M11 12 L14.4 12", "g15 16 17 \ue1d3"],
    halve: ["g15 2.6 17 \ue1d3", "s1.5 M11 12 L14.4 12", "g15 16 17 \ue1d5"],
    reverse: ["s1.6 M20 12 L4.6 12 M9 7.6 L4.6 12 L9 16.4", "f O18 6 1.6 O13 7.6 1.6"],
    mirror: ["d1.4 M4 12 L20 12", "f O6 7 1.7 O12 5 1.7 O18 9 1.7", "s1.3 O6 17 1.6 O12 19 1.6 O18 15 1.6"],
    regroup: ["s1.4 M5 9 L5 5 L11 5 L11 9 M13 9 L13 5 L19 5 L19 9", "f O5 15 1.7 O8 15 1.7 O11 15 1.7 O13.6 18 1.7 O19 15 1.7"],
    hold: ["f O5.6 14 2.2", "s1.8 M9.4 14 L18.4 14", "s1.6 M19.8 8 L19.8 20"],
    interval: ["f O9 16.4 2.4 O9 8.6 2.4", "s1.6 M17 12 L17 6 M14.4 8.4 L17 6 L19.6 8.4"],
    distribute: ["s M4 12 L9 12 M9 12 L15 6 L20 6 M9 12 L20 12 M9 12 L15 18 L20 18"],
    gather: ["s M20 12 L15 12 M15 12 L9 6 L4 6 M15 12 L4 12 M15 12 L9 18 L4 18"],
    trim: ["s M4.6 5 L4.6 19 M19.4 5 L19.4 19 M7.4 12 L16.6 12 M9.8 12 L7.4 9.6 M9.8 12 L7.4 14.4 M14.2 12 L16.6 9.6 M14.2 12 L16.6 14.4"],
    zoom: ["s1.6 O10.6 10.6 6 M15.2 15.2 L20 20 M7.8 10.6 L13.4 10.6 M10.6 7.8 L10.6 13.4"]
}
// Beschriftungen aus einem Zeichen und die Zeichnung, die sie ersetzt.
const marks = {
    "×": "close", "−": "minus", "+": "plus", "+ ": "plus", "⋯": "more", "↺": "reset",
    "↑": "up", "↓": "down", "←": "left", "→": "right", "‹": "back", "›": "next",
    "■": "stop", "●": "record", "▶": "play", "Ⅱ": "pause", "|◀": "start"
}
// Griffbild in einem Feld von 48 mal 48, Saiten von der tiefsten zur höchsten.
function grip(own) {
    const count = own.strings.length, rows = Math.max(4, own.rows), wide = 30 / Math.max(1, count - 1), high = 33 / rows
    const n = v => String(Math.round(v * 100) / 100)
    const x = i => 4.5 + i * wide, y = fret => 12 + (fret - own.start + 0.5) * high
    const dots = []
    let net = "", marks = ""
    for (let i = 0; i < count; ++i) net += " M" + n(x(i)) + " 12 L" + n(x(i)) + " 45"
    for (let i = 0; i <= rows; ++i) net += " M4.5 " + n(12 + i * high) + " L34.5 " + n(12 + i * high)
    const all = ["s0.7" + net]
    if (own.start === 1) all.push("S2.4 M4.1 11.4 L34.9 11.4")
    own.strings.forEach((fret, i) => {
        if (fret === null) marks += " M" + n(x(i) - 1.7) + " 5 L" + n(x(i) + 1.7) + " 8.4 M" + n(x(i) + 1.7) + " 5 L" + n(x(i) - 1.7) + " 8.4"
        else if (fret === 0) marks += " O" + n(x(i)) + " 6.7 1.8"
        else dots.push("f0 O" + n(x(i)) + " " + n(y(fret)) + " 2.6")
    })
    own.barres.forEach((fret, i) => {
        const reach = own.reach[i]
        if (reach) dots.push("f0 R" + n(x(reach[0]) - 2.2) + " " + n(y(fret) - 2.2) + " " + n(x(reach[1]) - x(reach[0]) + 4.4) + " 4.4 2.2")
    })
    if (marks) all.push("s1" + marks)
    // Einzeln gefüllt, sonst höbe sich auf, was übereinander liegt.
    all.push(...dots)
    if (own.start > 1) all.push("t9b 38.6 " + n(y(own.start) + 3) + " " + own.start)
    return all
}
function icon(name) { return icons[name] || [] }

// Zeichnung eines Taktnenners oder der Tonart für die Werkzeugleiste.
const digits = n => String(n).split("").map(d => String.fromCharCode(0xe080 + Number(d))).join("")
const heads = { sharp: [-4, -1, -5, -2, 1, -3, 0], flat: [0, -3, 1, -2, 2, -1, 3] }

// Takt: Ziffern übereinander oder C, ab der Mitte der Notenlinien.
function meter(text, sp) {
    const own = /^(\d+(?:\+\d+)*)\/(\d+)/.exec(text)
    if (!own)
        return ["g" + 4 * sp + " 0 0 " + (text === "C|" ? "\ue08b" : "\ue08a")]
    const wide = t => t.length, over = own[1].split("+").map(digits).join("\ue08c"), under = digits(own[2])
    const shift = (wide(over) - wide(under)) * sp * 0.9
    return ["g" + 4 * sp + " " + Math.max(0, -shift) + " " + -sp + " " + over, "g" + 4 * sp + " " + Math.max(0, shift) + " " + sp + " " + under]
}
// Zahl einer Teilung unter ihrer Klammer.
function tuplet(n) {
    const own = String(n).split("").map(d => String.fromCharCode(0xe880 + Number(d))).join("")
    return ["s1.4 M4 13.4 L4 8.4 L" + (9.4 - 2 * own.length) + " 8.4 M" + (14.6 + 2 * own.length) + " 8.4 L20 8.4 L20 13.4", "g17 " + (12 - 2.6 * own.length) + " 11.4 " + own]
}
// Tonart: Kreuze positiv, Be negativ.
function key(fifths, sp) {
    const own = fifths > 0 ? heads.sharp : heads.flat
    return own.slice(0, Math.abs(fifths)).map((step, i) => "g" + 4 * sp + " " + i * sp * 1.05 + " " + step * sp / 2 + " " + (fifths > 0 ? "\ue262" : "\ue260"))
}
const staff = sp => ["= " + sp]
const S = 5.5, G = 4 * S
const at = (glyph, y) => "g" + G + " 0 " + y * S + " " + glyph
const wall = (x, wide, top, end) => "S" + wide + " M" + x + " " + (top ?? -2) * S + " L" + x + " " + (end ?? 2) * S
const dots = x => "f0 O" + x + " " + -S / 2 + " 1.5 O" + x + " " + S / 2 + " 1.5"
const word = (text, look) => ["t" + (look || "15b") + " 0 0 " + text]
// Note = Zahl.
const beat = (glyph, dot) => ["g21 0 0 " + glyph].concat(dot ? ["f0 O11.5 -1.6 1.5"] : [], ["t15b " + (dot ? 17 : 13) + " 0 = " + 80])
const volta = (n, open) => ["s1.2 M0 13 L0 0 L44 0" + (open ? "" : " L44 13"), "t12b 4 12 " + n + "."]
const rate = (one, two) => ["g21 0 0 " + one[0]].concat(one[1] ? ["f0 O11.5 -1.6 1.5"] : [], ["t15b " + (one[1] ? 17 : 13) + " 0 =", "g21 " + (one[1] ? 31 : 27) + " 0 " + two[0]], two[1] ? ["f0 O" + (one[1] ? 42.5 : 38.5) + " -1.6 1.5"] : [])
const quarter = "\ue1d5", half = "\ue1d3", eighth = "\ue1d7"
const hooks = (from, to) => ["s1.3 M" + (from ? 0 : 5) + " " + (from ? -8 : 0) + " M" + (from ? "0 -8 L6 0" : "0 -8 L0 0") + " L" + (to ? 50 : 56) + " 0 L56 -8"]
const bar = (...steps) => staff(S).concat(...steps)
const octave = (glyph, below) => ["g19 0 0 " + glyph, below ? "d1.2 M20 -1 L64 -1" : "d1.2 M20 -11 L64 -11", below ? "s1.2 M64 -1 L64 -6" : "s1.2 M64 -11 L64 -6"]
const bow = "s1.7 M0 0 Q17 -13 34 0"
const curve = more => ["s1.5 M0 12 Q12 12 14 -4 M10.6 -0.4 L14 -4 L17 0", "t11b 10 -8 " + more]
const back = more => ["s1.5 M0 12 Q9 12 11 -4 Q13 12 22 12 M18.6 9 L22 12 L18.6 15", "t11b 5 -8 " + more]
const early = more => ["s1.5 M0 12 L0 -4 M-3.2 -0.6 L0 -4 L3.2 -0.6", "t11b -7 -8 " + more]

// Zeichnung eines Eintrags nach seiner Kennung.
const plans = {
    treble: staff(S).concat(at("\ue050", 1)), treble8up: staff(S).concat(at("\ue053", 1)), treble8down: staff(S).concat(at("\ue052", 1)),
    alto: staff(S).concat(at("\ue05c", 0)), tenor: staff(S).concat(at("\ue05c", -1)),
    treble15up: bar(at("\ue054", 1)), soprano: bar(at("\ue05c", 2)), mezzo: bar(at("\ue05c", 1)), baritone: bar(at("\ue062", 0)), french: bar(at("\ue050", 2)),
    clefTab: bar("g22 0 0 \ue06d"), clefTab4: bar("g22 0 0 \ue06e"), keyNone: staff(S).concat("s1.4 M-4 -4 L4 4 M4 -4 L-4 4"),
    bass: staff(S).concat(at("\ue062", -1)), bass8down: staff(S).concat(at("\ue064", -1)), bass8up: staff(S).concat(at("\ue065", -1)), drums: staff(S).concat(at("\ue069", 0)),
    single: staff(S).concat(wall(0, 1.3)), double: staff(S).concat(wall(0, 1.3), wall(4, 1.3)), final: staff(S).concat(wall(0, 1.3), wall(5, 3.4)),
    dashed: staff(S).concat("d1.3 M0 " + -2 * S + " L0 " + 2 * S), dotted: staff(S).concat("f0 " + [-1.5, -0.5, 0.5, 1.5].map(y => "O0 " + y * S + " 1").join(" ")),
    barNone: staff(S).concat("s1.3 M-4 -4 L4 4 M4 -4 L-4 4"),
    repeatBars: staff(S).concat(wall(0, 3.4), wall(5, 1.3), dots(9.5), dots(26.5), wall(31, 1.3), wall(36, 3.4)),
    volta1: volta(1), volta2: volta(2, true), volta2closed: volta(2), volta3: volta(3, true),
    repeatStart: bar(wall(0, 3.4), wall(5, 1.3), dots(9.5)), repeatEnd: bar(dots(0), wall(4.5, 1.3), wall(9.5, 3.4)), repeatBoth: bar(dots(0), wall(4.5, 1.3), wall(9.5, 3.4), wall(14.5, 1.3), dots(19)),
    barReverse: bar(wall(0, 3.4), wall(5, 1.3)), barHeavy: bar(wall(0, 3.4)), barHeavies: bar(wall(0, 3.4), wall(6, 3.4)),
    segno: ["g19 0 0 \ue047"], coda: ["g19 0 0 \ue048"], tocoda: word("To Coda", "14b"), tocodaSign: ["t13b 0 0 To", "g15 21 -1 \ue048"],
    fine: word("Fine", "14b"), dacapo: word("D.C.", "14b"), dalsegno: word("D.S.", "14b"),
    dcfine: word("D.C. al Fine", "13b"), dccoda: word("D.C. al Coda", "13b"), dsfine: word("D.S. al Fine", "13b"), dscoda: word("D.S. al Coda", "13b"),
    simile: staff(S).concat(at("\ue500", 0)), simile2: staff(S).concat(at("\ue501", 0)), simile4: staff(S).concat(at("\ue502", 0)),
    cresc: ["s1.3 M46 -5 L0 0 L46 5"], decresc: ["s1.3 M0 -5 L46 0 L0 5"],
    crescWord: ["t14i 0 0 cresc.", "d1.2 M44 -1 L56 -1"], dimWord: ["t14i 0 0 dim.", "d1.2 M30 -1 L42 -1"],
    allegro: word("Allegro"), andante: word("Andante"), adagio: word("Adagio"), grave: word("Grave"), largo: word("Largo"), lento: word("Lento"),
    larghetto: word("Larghetto"), andantino: word("Andantino"), moderato: word("Moderato"), allegretto: word("Allegretto"), vivace: word("Vivace"),
    presto: word("Presto"), prestissimo: word("Prestissimo"), atempo: word("a tempo"), primo: word("Tempo I"), calando: word("calando", "14i"),
    rit: ["t15b 0 0 rit.", "d1.2 M26 -1 L46 -1"], rall: ["t15b 0 0 rall.", "d1.2 M32 -1 L52 -1"], allarg: word("allarg."), accel: ["t15b 0 0 accel.", "d1.2 M44 -1 L60 -1"], stringendo: word("string."),
    swing: word("Swing"), straight: word("Straight"),
    mod1: rate([quarter], [quarter, 1]), mod2: rate([quarter, 1], [quarter]), mod3: rate([half], [quarter]), mod4: rate([quarter], [half]), mod5: rate([eighth], [eighth]), mod6: rate([quarter], [quarter]), mod7: rate([eighth, 1], [quarter]),
    sff: ["g24 0 0 \ue524\ue522\ue522"],
    beat4: beat("\ue1d5"), beat2: beat("\ue1d3"), beat8: beat("\ue1d7"), beat4dot: beat("\ue1d5", true), beat2dot: beat("\ue1d3", true), beat8dot: beat("\ue1d7", true), beat1: beat("\ue1d2"), beat16: beat("\ue1d9"),
    pedalStar: ["g19 0 0 \ue650", "g19 52 0 \ue655"], pedalHooks: hooks(false, false), pedalSlopeEnd: hooks(false, true), pedalSlopes: hooks(true, true), pedalSlopeStart: hooks(true, false),
    pedal: ["g19 0 0 \ue650", "s1.2 M34 0 L64 0 L64 -7"], pedalChange: ["s1.2 M0 0 L22 0 L27 -7 L32 0 L54 0"],
    "8va": octave("\ue511", false), "8vb": octave("\ue51c", true), "15ma": octave("\ue515", false), "15mb": octave("\ue51d", true),
    line: ["t12i 0 0 Text", "s1.2 M30 -4 L62 -4 L62 2"], lineAll: ["t13b 0 0 Alle", "s1.2 M32 -4 L62 -4 L62 2"], arrow: ["s1.4 M0 0 L52 0 M46 -4.4 L52 0 L46 4.4"],
    newLine: ["s1.6 M30 -8 L30 2 L2 2 M7 -3 L2 2 L7 7"], newPage: ["s1.4 M0 -10 L10 -10 L15 -5 L15 10 L0 10 Z", "s1.4 M7.5 -3 L7.5 6 M4 2.6 L7.5 6 L11 2.6"],
    rowDown: ["s1.3 M0 -6 L30 -6 M0 6 L30 6", "s1.5 M38 -7 L38 7 M34 3 L38 7 L42 3"], rowUp: ["s1.3 M0 -6 L30 -6 M0 6 L30 6", "s1.5 M38 7 L38 -7 M34 -3 L38 -7 L42 -3"],
    rowKeep: ["s1.5 M0 -7 L-4 -7 L-4 7 L0 7 M36 -7 L40 -7 L40 7 L36 7", "s1.3 M3 0 L33 0"], rowsLock: ["s1.5 R0 -1 15 11 2 M3.4 -1 L3.4 -5 Q3.4 -9 7.5 -9 Q11.6 -9 11.6 -5 L11.6 -1"],
    newSection: ["s1.3 M2 -8 L2 8 M6 -8 L6 8", "t13b 13 5 II."],
    roomUnder: ["s1.3 M0 -9 L36 -9 M0 -6 L36 -6", "s1.5 M18 -2 L18 9 M14 5 L18 9 L22 5", "d1.2 M8 11 L28 11"],
    roomOver: ["s1.3 M0 9 L36 9 M0 6 L36 6", "s1.5 M18 2 L18 -9 M14 -5 L18 -9 L22 -5", "d1.2 M8 -11 L28 -11"],
    roomExact: ["s1.3 M0 -10 L36 -10 M0 10 L36 10", "s1.5 M18 -7 L18 7 M14 -3 L18 -7 L22 -3 M14 3 L18 7 L22 3"],
    frameAbove: ["d1.3 R0 -10 36 9 1.5", "s1.3 M0 4 L36 4 M0 7 L36 7 M0 10 L36 10"], frameBeside: ["s1.3 M0 -6 L11 -6 M0 0 L11 0 M0 6 L11 6 M29 -6 L40 -6 M29 0 L40 0 M29 6 L40 6", "d1.3 R13 -9 14 18 1.5"],
    frameText: ["d1.3 R0 -10 36 20 1.5", "t15b 13 5 T"], gripLegend: ["s1.2 M0 -7 L12 -7 L12 8 L0 8 Z M4 -7 L4 8 M8 -7 L8 8 M0 -2 L12 -2 M0 3 L12 3", "s1.2 M20 -7 L32 -7 L32 8 L20 8 Z M24 -7 L24 8 M28 -7 L28 8 M20 -2 L32 -2 M20 3 L32 3", "f0 O4 0.5 1.8 O28 -4.5 1.8"],
    rules: ["s1.3 M0 -8 L16 -8 M0 -4 L16 -4 M0 0 L38 0 M0 4 L16 4 M0 8 L16 8"], barBefore: ["s1.6 M0 0 L10 0 M5 -5 L5 5", "s1.2 M18 -7 L44 -7 L44 7 L18 7 Z"],
    noBreak: ["s1.6 M30 -8 L30 2 L2 2 M7 -3 L2 2 L7 7", "s1.7 M8 -10 L26 11"], systemText: ["t18b 0 0 Solo"],
    rowsFree: ["s1.5 R0 -1 15 11 2 M3.4 -1 L3.4 -5 Q3.4 -9 7.5 -9 Q11.6 -9 11.6 -5"],
    barAdd: ["s1.2 M0 -7 L26 -7 L26 7 L0 7 Z", "s1.6 M34 0 L44 0 M39 -5 L39 5"], barsAppend: ["s1.2 M0 -7 L26 -7 L26 7 L0 7 Z M13 -7 L13 7", "t12b 32 4 +8"],
    barRemove: ["s1.2 M0 -7 L26 -7 L26 7 L0 7 Z", "s1.6 M34 0 L44 0"], barEmpty: staff(S).concat("g" + G + " 0 " + -S + " \ue4e3"),
    split: ["s1.2 M0 -7 L36 -7 L36 7 L0 7 Z", "d1.4 M18 -11 L18 11"], join: ["s1.2 M0 -7 L13 -7 M0 7 L13 7 M0 -7 L0 7 M36 -7 L23 -7 M36 7 L23 7 M36 -7 L36 7", "s1.4 M9 0 L27 0 M13 -4 L9 0 L13 4 M23 -4 L27 0 L23 4"],
    switch: word("Instr.", "13b"), 
    tab: staff(S).concat("g22 0 0 \ue06d"), tabRhythm: ["t12b 0 0 7", "s1.3 M4 4 L4 14 M20 4 L20 14", "f0 M4 12 L20 12 L20 14.6 L4 14.6 Z", "t12b 16 0 9"], tabFrets: ["t12b 0 0 7", "t12b 16 0 9"],
    setFlat: ["g26 0 0 \ue260"], setNatural: ["g26 0 0 \ue261"], setSharp: ["g26 0 0 \ue262"], setDoubleFlat: ["g26 0 0 \ue264"], setDoubleSharp: ["g26 0 0 \ue263"],
    flat: ["g26 0 0 \ue260", "s1.4 M14 -5 L14 7 M10.8 3.8 L14 7 L17.2 3.8"], natural: ["g26 0 0 \ue261", "s1.4 M12 0 L20 0"], sharp: ["g26 0 0 \ue262", "s1.4 M16 7 L16 -5 M12.8 -1.8 L16 -5 L19.2 -1.8"],
    doubleFlat: ["g26 0 0 \ue264", "s1.4 M20 -5 L20 7 M16.8 3.8 L20 7 L23.2 3.8"], doubleSharp: ["g26 0 0 \ue263", "s1.4 M16 7 L16 -5 M12.8 -1.8 L16 -5 L19.2 -1.8"],
    cue: ["g18 0 4 \ue1d5", "g18 13 4 \ue1d5"],
    shown: ["g26 0 0 \ue262", "s1.4 M13 -3.4 L16.6 0.4 L23 -7"], cautious: ["g26 0 0 \ue26a", "g26 5.4 0 \ue262", "g26 13 0 \ue26b"], unshown: ["g26 4 0 \ue262", "s1.4 M0 9 L16 -9"],
    lyric: ["t14 0 0 Lied-text"], chord: word("Am7", "15"), chordStyle: ["t17b 0 6 C", "s1.5 M14.5 6 L19.5 -3 L24.5 6 Z", "t13b 26 6 7"], text: ["t14i 0 0 dolce"], mark: ["s1.3 R0 -14 19 19 0", "t14b 4.4 0.4 A"],
    pizz: ["t14i 0 0 pizz."], arco: ["t14i 0 0 arco"], legato: ["t14i 0 0 legato"], muted: ["t14i 0 0 con sord."], unmuted: ["t14i 0 0 senza sord."],
    expressionText: ["t14i 0 0 espressivo"], playTremolo: ["t14 0 0 tremolo"], playMute: ["t14 0 0 mute"], playOpen: ["t14 0 0 open"], playDistort: ["t14 0 0 distort"], playOverdrive: ["t14 0 0 overdrive"],
    playHarmonics: ["t14 0 0 harmonics"], playJazz: ["t14 0 0 jazz tone"], playNormal: ["t14 0 0 normal"], ambitus: bar("g22 0 " + S + " \ue0a4", "g22 0 " + -S + " \ue0a4", "s1.3 M3.2 " + S * 0.4 + " L3.2 " + -S * 0.4),
    bogen: [bow], arpeggio: ["g24 0 0 \ue63c"], glissando: ["s1.4 M0 8 Q3 2 7 4 Q11 6 14 0 Q17 -6 21 -4 Q25 -2 28 -8"], portamento: ["s1.5 M0 7 L28 -7"],
    einklammern: ["s1.5 M4 -9 Q-1 0 4 9 M18 -9 Q23 0 18 9", "g22 6.4 0 \ue0a4"], akkordklammer: ["s1.5 M5 -9 L0 -9 L0 9 L5 9", "g18 9 -4 \ue0a4", "g18 9 5 \ue0a4"],
    "akkordklammer oben": ["s1.5 M5 -9 L0 -9 L0 9", "g18 9 -4 \ue0a4", "g18 9 5 \ue0a4"], "akkordklammer unten": ["s1.5 M0 -9 L0 9 L5 9", "g18 9 -4 \ue0a4", "g18 9 5 \ue0a4"],
    hammer: [bow, "t11b 12 -10 H"], slide: ["s1.6 M8 4 L26 -5", "t12b 0 8 5", "t12b 28 0 7"],
    "bend 1/2": curve("½"), "bend 1": curve("1"), "bend 1/2 zurück": back("½"), "bend 1 zurück": back("1"),
    "prebend 1": early("1"), "prebend 1 zurück": ["s1.5 M0 12 L0 -4 M-3.2 -0.6 L0 -4 L3.2 -0.6 M0 -4 Q12 -4 14 12 M10.4 8.6 L14 12 L16.6 8", "t11b -7 -8 1"],
    "flageolett natürlich": ["g24 0 0 \ue0d9"], "flageolett künstlich": ["g24 0 0 \ue0d9", "t10b 14 4 A.H."],
    "dive 1": ["s1.5 M0 -6 L9 8 L18 -6", "t10b 5 -8 1"],
    fermata: ["g24 0 0 \ue4c0"]
}
// Alle Schritte, mit denen eine Palette ihren Eintrag zeichnet. Ohne eigene
// Zeichnung steht das Notenzeichen, sonst der Name.
function plan(item) {
    if (!item)
        return []
    const k = /^key([+-]?\d)$/.exec(item.id || ""), m = /^meter(.+)$/.exec(item.id || "")
    if (k)
        return staff(S).concat(key(Number(k[1]), S))
    if (m)
        return staff(S).concat(meter(m[1], S))
    if (item.id && plans[item.id])
        return plans[item.id]
    return item.glyph ? [(item.sign ? "g30":"g24") + " 0 0 " + item.glyph] : []
}
// Spalten je Gruppe und wie viele Einträge ohne „Mehr“ zu sehen sind.
const shape = {
    "Schlüssel": [5, 10], "Tonarten": [4, 16], "Taktarten": [5, 9], "Vorzeichen": [5, 10], "Dynamik": [5, 22], "Artikulation": [6, 24], "Verzierungen": [6, 14],
    "Tempo": [3, 21], "Tonhöhe": [3, 5], "Linien": [3, 9], "Klavier": [3, 10], "Taktstriche": [5, 13], "Wiederholungen": [3, 23], "Text": [3, 20], "Gitarre": [5, 14], "Layout": [4, 14], "Takt und Form": [4, 7]
}
