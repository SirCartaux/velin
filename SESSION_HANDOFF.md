# SESSION_HANDOFF.md — Wiedereinstieg in die nächste Sitzung

## Aktueller Stand · Automatische Sicherung · 24. Dezember 2026

Maßgeblicher Einstieg. Ältere Abschnitte sind historisch.

- Einstellen beim Abspielen, Speichern nebenher, ruhiger Stimmwechsel (DEC-0162): `retune`, `toggleRepeats`, `stale`, `store`, `savePoll`, `saveLabel`, `Brink`, `Lip`, `snapIn`, `anchor`, `seatAgain`, `lastSeat`, `scoreSeat`, `slideRide` in `Main.qml`, `Top::brink`, `editor/saving.rs`, `click.rs` in `velin-audio`, `Click` in `velin-playback`. Tests `staysInPlaceBetweenParts`, `retunesWhilePlaying`, `savesAside`, `peeksPanels`. Geprüft am 2026-12-26: 707 Rust-Tests, 174 Oberflächentests (2 übersprungen, brauchen Gerät oder Zwischenablage), 8 CTests; Stimmwechsel im Test 3–13 ms. Offen: Befunde R1–R21 zu `velin-format` in `KNOWN_ISSUES.md`, erst auf Wunsch.
- Ansichten auf Vorrat (DEC-0161): `editor/ahead.rs` (`Ahead`, `put_by`, `foresee`, `hand_over`), `deliver` in `editor/view.rs` mit `held`, `again` und `stand`, `ScorePage::foresee`/`putBy`/`fetch`/`draft`, in `Main.qml` `foresee`, `fetching`, `former`, `trackOf`. Neue Felder einer gezeichneten Ansicht in `ScorePage` gehören auch in `Kept`, `pack` und `fetch`. Test `readiesViewsAhead`.
- Stichnoten, Vorzeichen von Hand, Klammern mit Griffen, Wechsel und „a tempo“ aus MuseScore (DEC-0160): `small` in `velin-model/src/look.rs`, `CUE` in `velin-layout`, `ScorePage::sizeOf`, `setSign`, `chosenGrace`, `trillAt`, `edgeAt` in `Main.qml`, `form::stretch`, `Reader::players` in `editor/muse.rs`. Test `setsSignsCuesAndEndings`.
- Selbst blättern beim Abspielen (DEC-0159): `roaming`, `watch`, `steady`, `drift` in `Main.qml`. Test `letsTheViewRoam`.
- Springen per Klick beim Abspielen (DEC-0158): `hopLine`, `hopMark`, `hopTo`, `hopTime`, `checkHop`, `sheet.freeAt` in `Main.qml`, `VelinBridge::leap`, `PianoOutput::leap`/`await`/`due`/`cross`, `Player::travelled`. Tests `hopsWhilePlaying`, `leapsInTime`. Scheitert Cargo mit „failed to link or copy … Operation not permitted“, liegt es an alten Dateien in `build/cargo/*/build`: die genannten Ordner beiseitelegen, Cargo baut sie neu.
- „Vorn“ im Mischer (DEC-0157): `staged`, `lean`, `sound` in `editor/mixer.rs`, `Desk::put`, `front.rs`. Leistengrößen: `Edge`, `paletteWide`, `propertiesWide`, `mixerHigh` in `Main.qml`.
- Bläser (DEC-0156): Ende gestoßener Töne mit `close`, `shut`, `tongued` in `velin-audio/src/strings.rs`. Loslassen ohne Bewegung: `still` in `Main.qml`, `ScorePage::hush`.
- Ansichten und Stimmen mit `F`, `P`, `Tab` wechseln (DEC-0155): `swap`, `sight`, `settle`, `showView`, `nextLens`, `viewKey`, Übergang `formerSheet` und Schild `viewLabel` in `Main.qml`. Noten tippen: `keyed`, `spelt`. Test `switchesViewsByKey`.
- Satz und PDF nach dem Vorbild von MuseScore (DEC-0154): Maße als Konstanten oben in `velin-layout/src/lib.rs` (`STEM`, `BEAM`, `MARGIN`, `TAIL`, `HEADER`, `NATURAL`, `EMPTY`), dazu `stem_length`, `slant`, `settle_beam`, `count_width`, `BETWEEN` in `place.rs`. Zeichnung in `ScorePage.cpp` (`swell`, `kLine`, `kThin`, `kThick`), Schrift und Striche im PDF in `Plate.cpp`. Tests, die feste Zeilen brauchen, setzen `paging` mit `bars`.
- Export im eigenen Prozess (DEC-0152): `Pack.cpp`, `VelinBridge::pack`, Karte `exportCard`. Pausen ändern ihre Länge (DEC-0153). Der Wiedergabestrich friert beim Ansichtswechsel nicht mehr ein: `track` in `Main.qml` merkt sich auch die Zeilen, Test `keepsThePlayheadMoving`.
- Export für viele Dateien (DEC-0151): `exportPanel` und `ExportStave` in `Main.qml`, `record`, `freshPath` in `VelinBridge`, Übefassungen in `editor/practice.rs` und `velin-audio/src/front.rs`. Das alte Dateifenster ist „Einzelne Datei …“.
- Layoutwerte zum Eintippen mit Nachkommastellen und weiten Grenzen, freie Blattmaße, „Unter der letzten Zeile“ (DEC-0150): `decimal`, `hundredths`, `TAIL_GAP` in `editor/place.rs`, `Page::below` in `velin-layout`, `NumberField` in `Main.qml`. Die Grenzen stehen in `paging()`, `format()` und den Listen in `Main.qml`.
- Pause und Stopp verschieben den Ausschnitt nicht mehr (Tastenbehandlung der Notenfläche). Test `pausesFollowsAndRestarts`.
- Texte und Textlinien trennen keine Mehrtaktpause mehr (Nachtrag in DEC-0045): `gather` in `editor/rests.rs`, Test `words_stay_above_the_block`.
- Layout je Ansicht (DEC-0149): Werte in `editor/place.rs` (`FILLING`, `outfit`, `store`), Seiten sparen in `editor/squeeze.rs`, Umbruch `balanced` in `velin-layout`, in `Main.qml` `layoutPanel`, `pageMenu`, `openLayout`, `ownLayouts`. Tests in `squeeze.rs` und `laysOutEveryPart`.
- Taschenlampe und sofortiges Solo (DEC-0148): `velin-audio/src/light.rs`, `Desk::light`, Anfrage `hear`, in `Main.qml` `torch`, `heard`, `sheet.linesNear`, `sheet.loud`. Test `lightsStavesWhilePlaying`.
- Zwischenablage für alle Fenster und laufenden Programme (DEC-0147): `editor/held.rs`, `VelinBridge::lendClip`/`takeClip`, `takeClip` in `Main.qml`. Tests in `held.rs`, `copiesBetweenWindows` und auf der echten Zwischenablage `QT_QPA_PLATFORM=cocoa VELIN_PASTEBOARD=1 velin_qt_integration_test copiesBetweenPrograms`. Er ersetzt deren Inhalt und läuft deshalb nur auf Wunsch.
- Werkzeuge: `~/.cargo` und Homebrews CMake gibt es auf diesem Mac nicht mehr. Zum Bauen `.tools/rustup/toolchains/1.99.0-aarch64-apple-darwin/bin` und `.tools/cmake/cmake/data/bin` in den `PATH` nehmen.
- Mehrfachbearbeitung: `editor/spread.rs`, in `Main.qml` `sendAll(list,true)`, `utter`, `inscribe`, `chosenEvents`, `chosenRuns`. Meldung: `fail()` und `alertCard`. Tests `many_places_change_at_once_and_the_rest_is_told` und `editsEverythingChosen`.
- Leere Auswahl: `idle`, `nothing`, `letGo`, `takeUp`, `noteOps` und `sheet.bare` in `Main.qml`. Test `clicksIntoNothing`.
- Duplizieren: Filter `words` und Feld `whole` in `block.rs`, `doubleUp(whole)` in `Main.qml`. Test `duplicating_leaves_words_behind_unless_all_is_wanted`.
- Notenabstand: `leaning`, `demand` und `calm` in `velin-layout`. Der Test `close_chords_leave_their_neighbours_alone` prüft enge Akkorde in beiden Halsrichtungen.
- Veröffentlicht unter github.com/SirCartaux/velin, Release v0.1.0 aus `84abfad`, Version 0.2.0 vom 26.12.2026 mit Klangbibliothek, Limiter und `playback-and-panels`. Der öffentliche Verlauf entsteht mit `.tools/publish/mirror.py` und trägt eine anonyme Adresse. Nie direkt aus diesem Repository pushen, neue Stände nur auf ausdrücklichen Wunsch.
- Wiedergabestart: `repeats::kept`, `resolve_for`, `apart`, `DocumentSession::draft`. Gemessen mit dem optimierten Kern an einer Partitur mit 168 Takten, 12 Instrumenten und 163 Faulenzern: 2110 ms → 21 ms, direkt nach einer Änderung 133 ms, Vorhören 6 ms. Alle 8289 Noten gleich wie auf dem alten Weg. Mit `VELIN_SCORE=Datei` vergleicht `a_given_score_resolves_alike` eine eigene Partitur.
- Ein einzeiliges Instrument auf zwei Zeilen bleibt beim Einlesen, was es ist, vorher wurde etwa ein E-Bass zum Klavier.
- Besetzungsfenster neu (`ensembleDialog`, `opens`, `topOf`, `rowAt`, `pull`, `find` mit Gruppen), `instruments` liefert `family`. Überblick `fit("all")`, `gridFrom`, `leastZoom`, Ränder der Notenfläche 70 %. Tests `seesTheWholeScore`, `keepsLargeEnsemblesClear`.
- Bearbeiten im laufenden Spiel: `carryOn`, `renew`, `jumpTo`, `meddle`, `afloat` in `Main.qml`, `VelinBridge::renew`, `PianoOutput::change`/`join`/`cross`, `Player::seek`. Tests `editsWhilePlaying`, `a_player_takes_over_in_the_middle`.
- Neue und eingefügte Vorschläge sind sofort gewählt (`freshGraces`, `chooseGraces`), außer beim Schreiben.
- Tabulatur: Saitenlinien wachsen und schrumpfen nicht mehr bei jeder Eingabe (`Stage.cpp`, `Role::String`). Test `movesTablature`.
- Endet oder beginnt ein Bereich auf einer Pause, zählt deren Dauer (`spanAt`), nicht der gewählte Notenwert. Test `rangesEndWithTheirRest`.
- Menü auf `/` neu: bei der Auswahl, erster Treffer gewählt, Gewohnheit in `used` (Einstellungen). Suche in `Acts.js` (`prepare`, `search`, `literal`). Test `offersCommandsWhereNeeded`.
- Die Linie beim Abspielen hat wieder die Farbe der Noten und einen stillen, zarten Schein.
- Ein angeklicktes Akkordsymbol lädt die Aufnahmen seines eigenen Instruments (`Order::only`), vorher immer die des ersten.
- Fehler behoben: Haltebögen an Schrägstrichen wurden nicht gezeichnet, enge Haltebögen waren kaum zu sehen (DEC-0137). Test `short_ties_stay_visible`.
- Titelzeile und Werkzeugleiste sind eins (DEC-0136): `Top.mm`, Fenstertest `mergesTheTitleBar`.
- Fehler behoben: Mit Pfeiltasten bewegte Vorschläge verloren ihre Auswahl, weil `renamed()` sie wie Notenköpfe umbenannte. Vorschläge lassen sich kopieren, ausschneiden und an andere Noten einsetzen (DEC-0135). Tests `grace_notes_go_to_another_note` und `movesRestsAndGraces`.
- Animationen auf dem Blatt und in der Oberfläche (DEC-0133): `Motion.cpp`, `Stage.cpp`, Fenstertest `movesWithLife`. Gemessen auf Metal (M1 Pro, 3024 × 1964, nur die Bewegungsschicht, -O2): 700 Teile im Mittel 2,6 bis 2,8 ms je Bild, 95 % unter 6 ms, einzelne Ausreißer bis 16 ms.
- Akkordsymbole klingen beim Anklicken und nach der Eingabe (DEC-0134): Kerntest `a_symbol_sounds_alone_as_in_the_accompaniment`, Fenstertest `hearsChordSymbols`.
- Fehler behoben: Beim Kopieren eines Akkordsymbols ging der gewählte Griff verloren (DEC-0132). Test `a_grip_travels_with_its_symbol` in `editor/look.rs`.
- Auswahlrechteck, wählbare Pausen und Vorschläge, überschreibendes Einsetzen, Vereinen und Solo mit gehaltenem `S` (DEC-0131). Treffer liefert `ScorePage::within`, die Auswahl geht mit `only` an `editor/block.rs`. MEI kennt den Versatz einer Pause noch nicht.
- Vorhören transponierender Instrumente: Jeder Einsatz bringt mit `heard` seinen Abstand zum klingenden Ton mit. Das Fenster rechnet nicht mehr mit einem Wert je Zeile.
- Griffbilder stehen über den Akkordsymbolen, `labels.rs`.
- Freie Tremolos ab Zweiunddreißigsteln (DEC-0130), `crates/velin-playback/src/tremolo.rs`. Der Test `two_notes_alternate_within_their_time` prüft jetzt zwei Balken gemessen und drei frei.
- MusicXML-Import: Eine Stimme „Klavier“, „Harfe“ und dergleichen mit nur einer Zeile wurde zur Violine. Sie behält jetzt ihr Instrument und ihre eine Zeile.
- Gitarren mit eigenen Klängen, Griffauswahl in den Eigenschaften, gedämpfte Schläge mit ⇧X (DEC-0129). Quellen laden mit `scripts/strings/fetch_guitars.py`, bauen mit `scripts/strings/build_guitars.py`. Gemessen, nicht mit dem Ohr beurteilt: höchste Spitze einer Hörprobe in fortissimo 0,83 (E-Gitarre), 0,71 (Western), 0,64 (Konzert), Klangspektrum der E-Gitarre höchstens 3 dB neben der bearbeiteten FreePats-Fassung zwischen 60 Hz und 7 kHz.
- Hänger beim Anklicken von Noten beseitigt (DEC-0128). Messung am 25.12.2026 mit Release-Build, acht Instrumenten, 32 Takten, echtem Audiogerät, Fenster 1200×850 ohne Bildschirm, 45 s zufällige Gesten, Median vorher und nachher: Klick 31,4 und 6,7 ms, Doppelklick 48,6 und 10,4 ms, Ziehen über sieben Schritte 229 und 46 ms, Leertaste 29,4 und 5,6 ms, Gabel 23,0 und 15,3 ms. Ein Stillstand über mehrere Sekunden ließ sich nicht nachstellen.
- Schrägstriche in Tabulatur und Notenzeile (Taste `V`, `editor/look.rs`), ihre Wiedergabe als Griff in `velin-playback/src/strum.rs`, neuer Satz und wählbare Schreibweise der Akkordsymbole in `editor/chords.rs` und `velin-notation/src/spelling.rs` (DEC-0126, DEC-0127). Fenstertest `strumsChordsInTablature`.
- Summen-Limiter (DEC-0129b, 26.12.2026, `codex/klangbibliothek`, Basis `14efab0`). `/limiter` öffnet die Kette der Summe. Rust in `effect/limiter.rs`, `effect.rs`, `desk.rs`, `lib.rs`, Anbindung über `editor.rs`, `editor/mixer.rs`, `Main.qml`, `Acts.js` und `english.tsv`. Keine Änderung am Dateiformat. Tests in TESTING.md unter VT-W08-01. Lokale App, Vergleich und Messdaten unter `build/Klangprobe-20261226` im Hauptarbeitsbaum. Auch dessen lokale Banken sind aktualisiert, die frühere Gitarrenbank ist dort unter `Nachweise` gesichert. Weitere Hörtests an anderem Material und eine separate True-Peak-Option sind offen. Keine vollständige W08- oder P03-Abnahme.
- Klangbibliothek (DEC-0129a, 26.12.2026, Branch `codex/klangbibliothek`, Basis `fe6a074`). Aktualisiert sind `velin-audio/src/strings.rs`, `strings/{keys,picked}.rs`, `lib.rs`, `editor/sounds.rs`, Bau und Paketierung. Die Gitarrenbank muss neu gebaut werden, die vierte Bank `velin-keys.bank` kommt hinzu. Alte Builds spielen ohne vierte Bank die bisherigen Ersatzklänge. Befehle in README.md, Nachweise in TESTING.md. Die separat gebaute App enthält alle vier Banken. Nach Übernahme des Branches kann man sie aus `build/Klangprobe-20261226/Vélin.app/Contents/Resources/` beziehen. Die Quellen und Banken gehören weiterhin nicht in Git. Hörvergleich an kurzen Tonfolgen und Dynamikverläufen, keine P03- oder P5-Abnahme. Offen bleiben bei REQ-W04-01 und REQ-W07-01 insbesondere zusätzliche aufgenommene Dynamikstufen für Harfe und Stabspiele, ein separater Flügelklang und unabhängige Hörtests an größeren Besetzungen.
- Eigene Bläserbibliothek mit 17 Instrumenten und fünf Gruppen aus einzelnen Spielern (DEC-0125), geprüft mit den Tests in `velin-audio/src/strings.rs` und `editor/sounds.rs`. Quellen lädt `scripts/strings/fetch_winds.py`, `build_winds.py` baut `velin-winds.bank`. Englischhorn, Blockflöten und historische Bläser klingen noch aus der Bank des Systems. Das Urteil nach Gehör steht aus.
- Eigene Streicherbibliothek, solistisch und als Gruppe (DEC-0124), geprüft mit den Tests in `velin-audio/src/strings.rs` und `strings_tests.rs`. Hörproben schreibt `VELIN_LISTEN=Ordner cargo test -p velin-ui-bridge --lib strings_tests`. Der Klang ist gemessen, das Urteil nach Gehör steht aus.
- Auswahl nach gezeichneten Köpfen, greifbare Taktstriche, Vorschau beim Ziehen und die Wiederholung auf jeder Auswahl sind fertig (DEC-0123), geprüft mit `picksFarAndCrowdedHeads`, `movesBarlines` und `showsWhatADragWillDo`.
- Alle Palettengruppen von MuseScore 4 sind nachgezogen (DEC-0122), geprüft mit `muse-palette.mscx` und dem Fenstertest `completesThePalettes`. Verzerrte und andere Gitarrenklänge brauchen eine Klangbank, die diese Programme enthält. Über MEI gehen schräge Pedalenden, einseitige Akkordklammern und Tropfen-Staccatissimo in ihre gewöhnliche Form über.
- Layout-Palette, Raum an Notenzeilen, MuseScore-Layout in beide Richtungen, automatische Notengröße für große Besetzungen, Systemtext und ruhigeres Leuchten sind fertig (DEC-0121). Nicht übernommen wird ein Wechsel zwischen Noten und Tabulatur mitten in einer Zeile. Mehrere verschieden ausgerichtete Texte in einem Rahmen erhalten eine gemeinsame Ausrichtung.
- **Oberfläche neu gezeichnet (DEC-0120):** `Sketch.h/.cpp`, `Signs.js`, `apps/velin-desktop/lint` für qmllint, neue Bausteine `Tool`, `List`, `Command`, `Gap` in `Main.qml`. Neue Palettengruppen Tonarten, Taktarten, Vorzeichen, Wiederholungen. Neue Zeichen gehören in `Signs.js` (`icons` oder `plans`).
- **0119 · Umkehren und Referenzaktionen:** `signs::turn`, `look::Step::Turn` mit `Editor::stems`, `velin_layout::Bow`, Tests `flips_stems_wedges_and_bows`, `a_level_reaches_one_staff`, `every_reference_action_has_a_way`, `turnsSignsOver`.
- **0118 · Rhythmus der Tabulatur:** `STRING_GAP` und `group` in `velin-layout`, `fret::dress` mit `coupled`, Tests `a_lone_tablature_shows_its_rhythm` und `showsTheRhythmOfTablature`. Auf Wunsch zurückgestellt: VST3 und Windows.
- **0117 · Neu, Vorlagen, Stimmungen:** `templates.tsv`, `tunings.tsv`, Fenstertests `startsFromTemplates`, `ordersAndHandsOver`, `findsTunings`. `Seat` beschreibt einen Platz einer Vorlage (`piano:T`, `pipe-organ:2`, `guitar-nylon+tab`). Offen: Stimmungen für Abschnitte, einzelne Instrumente oder eine Auswahl.
- **0116 · Instrumentenkatalog:** Tabelle `catalog.tsv`, Nachweis `proof.tsv`, Prüfungen in `velin-instruments`, `every_instrument_survives_musicxml` und `offersEveryInstrument`. Neue Instrumente nur in der Tabelle ergänzen und `proof.tsv` mitführen. Offen: Namen fachlich gegenlesen, eigene Klänge für seltene Instrumente.
- **0115 · Fremde Formate:** `velin-format/src/foreign`, Prüfungen `foreign_tests` und `readsForeignFiles`. Mit fremden Beispielen verglichen: Guitar Pro 236 von 239 gelesen (3 absichtlich ungültig), davon 196 tongleich mit MuseScore und 38 mit Abweichungen; Overture 155 von 157, 138 von 142 tongleich; Capella 29 von 33, 25 von 27 tongleich; Power Tab 20 von 20 ohne Vergleichsprogramm; Bagpipe 15 von 15; Band-in-a-Box 6 von 7. GTP und MuseData sind nur mit selbst gebauten Dateien geprüft. Offen: `.scw`, 11er- und 13er-Gruppen aus Capella, Schlüsselwechsel mitten im Takt gelten erst ab dem nächsten.
- **0114 · Sprache:** `src/Tongue.*`, `qml/english.tsv`, `Acts.german`, `Profile::names`, `key::parse_english`. Prüfungen `speaksEnglish`, `namesEveryTextInEnglish`, `names_follow_the_language`. Die Übersetzung hat noch niemand mit Englisch als Muttersprache gelesen.
- **0113 · MEI Basic:** `editor/mei.rs`, `mei/read.rs`, `mei/write.rs`, `exportMei`. Prüfungen `mei::tests::*`, `exchangesMei`. Gegenprobe mit MuseScore 4.7.8 in beide Richtungen von Hand. Offen: Prüfung gegen das Schema, dafür fehlt die Datei `mei-basic.rng`.
- **0112 · Freigabekopie und MMC:** `Share.mm`, `shareCopy`, `sharePanel`, `moment`, `machine`. Prüfungen `preparesASharedCopy`, `followsMachineControl`, `outside_times_find_their_place`.
- **0111 · Erweiterungen:** `Extensions.{h,cpp}`, `extensionPanel`, `extend`, `--extension`. Prüfung `runsExtensions`.
- **0110 · Abhören:** `velin-audio::listen`, `Listen.mm`, `hearFile`, `heardAll`, `paceHeard`. Prüfungen `listen::tests`, `hearsMelodies`.
- **0109 · Musikbraille:** `velin-accessibility::braille`, `editor/braille.rs`, `Braille.js`, `braillePanel`. Prüfungen `ms024_…`, `ms306_…`, `readsAlongInBraille`, `writesWithSixDots`.
- **0108 · Mischerfenster und Kontrast:** `mixerWindow`, `seated`, `strong`, `ScorePage::frameChoice`. Prüfungen `undocksTheMixer`, `showsStatesWithoutColour`.
- **0107 · LilyPond-Liedtext:** `lily.rs` liest und schreibt, `lyrics.rs` mit `export` und `melismata`. Prüfungen `ms334_lilypond_lyrics_come_and_go`, `pastesLilypondLyrics`.
- **0106 · Duplizieren und Faulenzer:** `block` mit `double`, `reachTo`, `doubleUp`, `barItem`. Prüfungen `duplicatesWithSigns`, `dropsBarRepeats`, `duplicating_brings_every_sign_along`. Dabei behoben: Der Schlussstrich blieb nach dem Anhängen von Takten in der alten letzten Zeile stehen.
- **0105 · Ruhiges Bearbeiten:** `keepVisible` hält die Zeile an ihrer Stelle. Prüfung `staysInLowerStaves` mit zehn Spuren in Seite, Fokus und umbrechender Ansicht.
- **0104 · KAR:** Der MIDI-Import übernimmt Gesangstext als Silben, auch aus `.kar`. Erkennung in `velin-midi/src/karaoke.rs`, Zuordnung in `editor/midi.rs` (`sing`).
- **0103 · Rand, Dauer, Akkordtöne:** `Lead.{h,cpp}` zeigt Schlüssel, Taktart und Namen am linken Rand. Längere Werte überschreiben, was im Weg steht. ⇧- und ⌥-Klick wählen Töne im Akkord.
- **0102 · Bild, Griffe, Zeichen kopieren, Video:** Das Bild springt beim Start der Wiedergabe nicht mehr weg. Pedal und Linien haben Griffe, jedes Zeichen lässt sich kopieren (`loan.rs`), ⌘↑/⌘↓ versetzt um Oktaven. MP4-Export in `Film.{h,cpp,mm}`, Prüfung mit `tests/film_reader.mm`.
- **0101 · Klang, Auswahl, Name:** Noten klingen beim Anklicken, gleiche Töne bleiben einzeln gewählt, bis zu 1000 Takte. Die App heißt `Vélin.app` und hat ein Symbol (`resources/icon/`). Ein älteres `velin-desktop.app` im Bauordner ist überholt.
- **0100 · MuseScore und große Besetzungen:** `.mscz` und `.mscx` lesen und schreiben (`velin-format/src/muse.rs`, `editor/muse.rs`, `editor/muse/`), Rundweg mit installiertem MuseScore über `scripts/check-musescore.sh`. Die Bezugstücke `tests/fixtures/muse-*.mscx` hat MuseScore 4.7.8 aus eigenen Vorlagen geschrieben. Bis zu 64 Notenzeilen.
- **0099 · SoundFonts:** SF2 und SF3 je Kanalzug (`velin-audio/src/font.rs`, `editor/banks.rs`), Auswahl im Mischer mit Suche und Dateien, Ersatzklang mit Hinweis. Die Probe `tests/fixtures/probe.sf2` schreibt `VELIN_WRITE_PROBE=1 cargo test -p velin-audio probe` neu. Der SF3-Test nutzt die Datei eines installierten MuseScore und entfällt ohne sie.
- 0098: Tempoverläufe (`gradual.rs`, `tempo::gradual`, `clock::Ramp`), Rädchen auch für Tempo (`crown.pace`), Wiedergabewerte unter Eigenschaften (`Dose`).
- 0097: Dynamikrädchen (`crown` in Main.qml), Vorschläge (`wedges::suggest`), Enden und Randdynamiken ziehen (`wedges::level`, `pull`), haptischer Rastschritt (`Touch.mm`), helleres Blau mit breiterem Schein.
- 0096: Mensurzeichen, mensurale Köpfe und Mensurstriche (`mensural.rs`, `Face::Mensural`, `between` im Rahmen).
- 0095: Einklänge im Akkord (`notes::unison`, `clash`, `columns` im Satz) und schnellere Aktualisierung (`Demands`, `quick.rs`).
- 0094: Echtzeitaufnahme (`editor/recording.rs`, `Desk::press`, MS-035, MS-036). Gesetzte Note gewählt, nur Köpfe blau, Ziehen setzt live (`live` in `editor/block.rs`), jeder Wert auf jedem Schlag, Pausen ersetzen ihren Zeitraum (`matrix/entry.rs`).
- 0093: Geteilte Bögen und Silbenlinien an Klammern, Warnzeichen an Sprüngen und Zeilenenden (MS-170, MS-171).
- 0092: Verbindliche Abnahmefälle NT und W10 als Tests, derselbe Ton auf zwei Saiten, einzelne Töne aus Halteketten lösen, Begleitung ohne ausgeschriebene Noten.
- 0090: Lokale Taktarten und Teilungen in Teilungen (MS-094, MS-106). 0091: Teilen am Taktstrich, einzelne Töne wählen und in die Höhe ziehen, hellblaue Auswahl, drei Arten des Bildlaufs, Zoom ohne Neuzeichnen und Tempozeichen in der Palette.
- 0089: Griffbilder, Griffübersicht und mitwandernde Akkordsymbole (MS-190, MS-191, MS-123). Damit ist der Abschnitt Gitarre und Tabulatur vollständig.
- 0088: Gitarrentechniken (MS-192 bis MS-198) mit hörbaren Kurven, Tabulatur, MIDI und MusicXML. Offen bleibt die Kurve für fremde AU-Instrumente. Nächstes Paket sind Griffbilder (MS-190, MS-191, MS-123).
- Notenlinien, Kopplung und Tabulatur (DEC-0087): `editor/rules.rs`, `editor/fret.rs`, `velin-model/src/strings.rs`, `StaffType::styled`, `Staff::type_at`, `velin_tuning::places`, `velin_layout::Rule`, `Face::Fret`, Anfragen `rule`, `strings`, `fret`, `string`, `ensemble` mit `couple`, `Main.qml` `rulePanel`, `stringPanel`, `fretKey`. Tests `writesTablatureAndStaffLines`, Matrix `ms067`, `ms071`, `ms182`, `ms183` bis `ms189`.
- Instrumentenwechsel, Spielweisen und Stimmung (DEC-0086): `editor/switch.rs`, `velin-playback/src/color.rs`, `velin-model/src/tuning.rs`, `velin-tuning`, `Score::{change_at,transposition_at}`, Anfragen `switch`, `voicing`, `tuning`, `ScorePage::setGuides`, `Main.qml` `switchPanel` und `tuningPanel`. Tests `changesInstrumentsAndTuning`, Matrix `ms070`, `ms272`, `ms273`, `ms279`.
- Paletten, Befehlssuche, Tastenbelegung, Werkzeugauswahl, Arbeitsbereiche, Hilfe und Zeichengrößen (DEC-0085): neue Datei `qml/Acts.js`, `Main.qml` `palettePanel`, `keysDialog`, `toolsDialog`, `helpDialog`, `sized`, `VelinBridge::{keyName,keyLabel,storeSetup,readSetup}`, `Placement::size`, `Sheet::silence`. Tests `collectsPalettes`, `rebindsKeys`, `tailorsTheWorkspace`, Matrix `ms059`, `ms060`.
- Druckbild der Taktart, freie Takte, große und ausgeblendete Taktarten, Formnoten und Buchstabenköpfe, Ambitus, Bögen über Zeilen (DEC-0084): `TimeSignature::{shown_as,face}`, `velin_layout::{Bar::face,Page::large,Face::Printed}`, neue Datei `editor/heads.rs`, `signs::{span,crossings}`, `place::{meterless,Keep.meterless}`, `ScorePage` `meterPath`, `Main.qml` `ambitusPanel`, `meterShown`. Test `printsMetersAndHeads`, Matrix `ms090`, `ms093`, `ms096`, `ms126`, `ms127`, `ms143`. Offen: MS-094.
- Lokale und freie Tonarten, Tempo über Gruppen, gekoppelte Lagen, gemeinsame Stile, Bogenende (DEC-0083): `velin_layout::{Signature,Own}`, `key::{written,moved,custom,apply_to_bars}`, `SetKeyCommand::plan_lines`, `velin_notation::custom_key`, `place::{share,above,unlinked,inherited,resolved}`, `signs::bow`, in `Main.qml` `keyDialog.only`, `linkPart`, `pageDialog.share`. Tests `setsLocalKeys`, `linksPartsToTheScore`, Matrix `ms064`, `ms081`, `ms082`, `ms083`, `ms117`, `ms118`. Offen: MIDI-Export schreibt lokale Tonarten nicht.
- Ausschnitt, Importumfang, Bereinigen, Umfang, Zusatzzeilen (DEC-0082): `ScorePage::{snippet,saveSnippet,tighten}`, `snip`, `snipBox`, `cleanPanel`, `midiOf` in `Main.qml`, `editor/clean.rs`, `musicxml::{Take,import_with,arranged,shifted}`, `place::{broken,wishes}`, `ensemble::Change::{Range,Staff,Unstaff}`. Tests `cutsPicturesFromThePage`, `cleansAndExtendsInstruments`, Matrix `ms065`, `ms066`, `ms289`, `ms290`. Offen: Der Export nach MusicXML schreibt keine verschobenen Lagen.
- Mehrere Werke, Übersicht, Zeitachse (DEC-0081): `Works.{h,cpp}`, `VelinBridge::{openWork,showWork,works,hearSilently,advance}`, `PageImages` in `VelinBridge.cpp`, `pagesPanel`, `timePanel`, `timeFacts`, `selectCells` in `Main.qml`, `Timeline::pedals` und `Options::keys` in `velin-playback`. Tests `opensSeveralWorks`, `jumpsInThePageOverview`, `showsTheTimeline`, `pausesFollowsAndRestarts`, Matrix `ms280`, `ms287`, `ms293`. Offen: MIDI-Import übernimmt das Pedal weiterhin nicht, sondern meldet es.
- Rahmen (DEC-0080): `velin-model/src/{frame,base64}.rs`, `Resource.content`, `SetFramesCommand`, `editor/{frames,pictures}.rs`, `velin_layout::{Bar.gap, Bar.opens, Bar.fresh, Frames}`, Paketordner `media/`. Anfragen `frame`, `pin`, `movement`, `pictures`, `palette`. Oberfläche: `framePanel`, `picturePicker`, `movementPanel`, `partSizer`. Fenstertest `framesPicturesAndMovements`. Der Dateidialog für Bilder ist nicht automatisch geprüft.
- Seite (DEC-0079): `editor/spaces.rs`, `place.rs` (Ränder, Kolumnentitel, Verteilung, Trenner), `velin_layout::place::fill`, `Printer.{h,mm}`, `PrinterNone.cpp`, `ScorePage::rebuildHeads`. Oberfläche: `pageDialog` mit drei Reitern, `printDialog`, `makeRoom`. Fenstertests `setsUpPages` und `keepsSignsApart`. Das Druckfenster selbst ist nicht automatisch geprüft.
- Texte und Linien (DEC-0078): `editor/{rich, symbols, near, lines, harp, figures}.rs`, Anfragen `symbols` und `line`, in der Oberfläche `symbolPicker`, `linePanel` und `formatBar`. Fenstertest `writesRichTexts`. Knöpfe im Panel rollt `Bench::click` vorher ins Bild.
- Balken (DEC-0077): `velin_layout::{beams, crosses, Side, Cross}`, `MeasureCache::update_joined`, `editor/beams.rs`, `EventLook::{tilt, fan, staff}`, `Editor::gaps`, Werkzeug `regroup` in `phrase.rs`. Fenstertest `shapesBeams`.
- Bildschirmklavier und Voreinstellungen (DEC-0076): `pianoPanel`, `settingsDialog`, `habits`/`recall`/`resetHabits` in `Main.qml`, Anfrage `prefer`, `velin_notation::pitch_name`, `AutoSave::delay`. Fenstertests `playsTheScreenPiano`, `keepsPreferences`.
- Ansichten und Takte (DEC-0075): `editor/lens.rs` (`parts`, `voice`, `flow`), `editor/bars.rs` (`splitbar`, `joinbars`, `lasting`), Anfrage `folder`, `ScorePage::setViewport` mit `across`. Fenstertests `arrangesPagesAndZoom`, `showsChosenInstruments`, `dividesBars`, `worksWithoutAMouse`, `writesByClicking`, `survivesBeingKilled`, `printsWhatItShows`.
- Ohne Fenster (DEC-0074): `apps/velin-desktop/src/Batch.cpp`, Kernanfrage `compare` in `editor/compare.rs`. `VelinBridge::diagnose` schreibt das Protokoll. Fenstertests `runsJobsWithoutAWindow`, `logsOnlyOnRequest`.
- Lange Werte und Form (DEC-0073): `TickGrid::LONGEST`, `MAX_BAR` = 4 Ganze, Satzzeiten als `u32`. `FormLinkKind::Place`/`GoTo` mit `name`, `MarkKind::TieIn`, `velin_playback::entering`, `form::later`/`others`. Fenstertest `writesLongValuesAndTargets`.
- Taktwiederholungen (DEC-0072): `editor/repeats.rs`, Anfrage `again` mit `bars` 1, 2, 4 oder 0. Wer die Partitur hören will, nimmt `repeats::resolve(document)` statt des Dokuments. `Bar.again` unterdrückt die Ganztaktpause, `ScorePage` zeichnet `kind:"again"`.
- Auswahl (DEC-0071): `editor/block.rs`, `velin-command/src/joined.rs`, Anfragen `block` und `each`. Im Fenster `block`, `picked`, `skip`, `lanes()` und `sendAll()`. `ScorePage::partsAt` nennt alle Teile einer Stelle. Fenstertest `selectsAcrossStaves`.
- Dateien (DEC-0070): `editor/files.rs` mit `about`, `details`, `versions`, `restore`, `template`, `templates`, `create.template`, `place::adopt` für `style`. Fenster `aboutDialog`, `versionsDialog`, `templateDialog`, `partsDialog`. `VelinBridge::exportParts` schaltet die Ansicht um, der Aufrufer stellt sie wieder her. `PianoOutput::save` schreibt WAV, FLAC und AAC.
- Leere Zeilen (DEC-0069): `ensemble::silent`, `place::sparing/keep`, `Sheet::hide/host`, dritte Angabe in `System` nur bei ausgeblendeten Zeilen, `ScorePage::isHidden`. Anfragen `paging` mit `sparing` und `keep`. Fenstertest `hidesSilentStaves`.
- Gabeln, Nebennoten, Zählung (DEC-0068): `velin-playback/src/wedge.rs`, `editor/wedges.rs`, `labels::hairpin`, `signs::relative/neighbour/distance`, `place::count/numbers/recount`. Anfragen `wedge` und `count`, `paging` mit `every` und `bare`, `tupletnumber` mit `side`. Fenstertest `shapesHairpinsAndNumbers`.
- Zeitwerkzeuge (DEC-0067): `editor/time.rs` (`open`, `trim`), `Work.gone`, Anfragen `trim` und `trade`, Feld `push` an `insert` und `enter`. Oberfläche: `tradeNotes`, `trimTime`, `closeUp`, `tellPlace`, `stopAndSelect`. Fenstertest `movesTime`.
- Takte und Punkte (DEC-0066): `meter.rs` (`Wanted.flow`, `flowing`), `bars.rs` (`remove_range`), `DocumentSession::rehearse`, `TimeSignature::classic`, `TickGrid::value(exponent, dots)`. Matrixfälle liegen in `editor/matrix.rs`, Fenstertest `changesBarsAndDots`.
- Verbindungen (DEC-0065): `editor/links.rs`, Wiedergabe in `realize.rs` (`rolls`, `glides`, `pairs`), `Note.glide`. Zeichnung über `waves` in `ScorePage`. Fenstertest `linksNotes`.
- Notenbild (DEC-0064): `velin-model/look.rs`, `editor/look.rs`, im Notensatz `Entry.beam`, `shows`, `ghost`, `tinted`. Fenstertest `dressesSingleNotes`. Offen: Balkenneigung und Fächer (MS-102), Balken über Taktstriche (MS-101), Balken in MusicXML. Der C++-Analyzer prüft vier Dateien zugleich.
- Phrasen und Eingabearten (DEC-0063): `editor/phrase.rs`, in `Main.qml` `entry`, `waiting`, `phrase()`. Fenstertest `entersByPitchAndRhythm`. Offen: Echtzeitaufnahme mit Puls (MS-035, MS-036), Einfügemodus (MS-349), Zeit entfernen (MS-347).
- Effekte (DEC-0062): `velin-audio/src/effect.rs` und `desk.rs`, Bearbeitung `editor/mixer.rs::rack`, Audio Units `Instruments.mm::change`. Prüfung in `mixesInstruments` und `hostsAudioUnits`. Offen: Latenzausgleich, Aux 2, eigener Hilfsprozess für Plugins, VST3 (SDK-Zustimmung nötig).
- Schlagwerk (DEC-0061): Modell `velin-model/src/kit.rs`, Katalog `velin_instruments::beats`, Bearbeitung `editor/kit.rs` und `notes::strike`, MusicXML `editor/strokes.rs`, Klang `velin_playback::drums` und `Bank` mit Programm 128. Fenstertest `writesDrums`. Offen: Handsatz R/L, Pressewirbel, eigenes Profil speichern, einlinige Zeilen.
- Teilungen (DEC-0060): `TickGrid::WHOLE = 20160`, `notes::divide`, `start_tuplet`, `shrink`, `Entry.share`, `clock.rs`. Beispiele in Tests rechnen mit `U = WHOLE / 192`. Test `dividesValues`.
- MIDI-Tastatur (DEC-0059): `MidiInput.mm`, `notes::enter`, `Timeline::strike`, Fenster `enterKeys`. Tests `entersPlayedChords`, `readsMidiDevices` (virtuelle Geräte).
- Auftakt, Taktstriche, Umschreiben, Suche, zuletzt geöffnet (DEC-0058): `editor/bars.rs`, `SetMeasuresCommand`, `TickGrid::beats_of`, `Bar::into_pickup`, `notes::respelled`, Fenster `find`, `barTitle`, `lead`, `recent`. Test `findsPlacesAndRecentFiles`.
- Pedal, Oktavlinien, Tempoworte (DEC-0057): `editor/spans.rs`, `velin_playback::tempo`, `Context::hold`, Zeichnung in `labels.rs` (`octaves`, `pedals`, `tempo`). Test `drawsPedalsAndOctaves`.
- Seite und Umbrüche (DEC-0056): `editor/place.rs` (`breaks`, `lock`, `paging`), `SetViewsCommand`, `velin_layout::{Page, Wrap, layout_page}`, Fenster `breakAt`, `shiftBar`, `keepTogether`, `pageDialog`. Test `arrangesThePage`.
- Freie Lagen (DEC-0055): Kern `editor/place.rs` (`place`, `remove`), Befehl `SetPlacementsCommand`, Zeichnung `ScorePage::place/partAt/part/lift`, Fenster `choosePart`, `settle`, `inlineEdit`, `textEntry`. Test `movesAndEditsEveryPart`.
- Fortlaufende Ansicht, Trackpad, Einstellungen (DEC-0054): `layout_endless` in `velin-layout`, `Lens::endless`, `ScorePage::setViewport` mit Ausschnitt in beiden Achsen, `zoomAt`, `push`, `habits`, `recall` in `Main.qml`. Leertaste beginnt nach einer Pause wieder bei `playedFrom`. Test `flowsZoomsAndRemembers`. Offen: Prüfung mit echten Fingern auf dem Trackpad.
- Fertig: Der Desktop sichert ungespeicherte Änderungen im Hintergrund und bietet sie beim Start als Kopie an (DEC-0033). Schreiber und Suche in `crates/velin-session/src/autosave.rs`, Journal in `crates/velin-format/src/journal.rs`, Anbindung in `crates/velin-ui-bridge/src/editor/recovery.rs`, Dialog `recoveryDialog` und Warnleiste `backupWarning` in `Main.qml`.
- Ablage: `AppLocalDataLocation/Recovery`. Smoke-Test und Tests nutzen diesen Ordner nie. Tests rufen `VelinBridge::enableRecovery` mit einem temporären Ordner auf.
- Offen in X01-03: „Vergleichen“ bei Fremdfassungen, Lesemodus für einen zweiten Schreiber, Aktualisierung des Ordnerformats, Prüfung mit echtem vollem Datenträger, Windows und Ubuntu.
- Ausschneiden, Bereich löschen und Verschieben (D05): `move_range` und `remove_range` in `crates/velin-command/src/clipboard.rs`, Anfragen in `crates/velin-ui-bridge/src/editor/range.rs`. IDs bleiben beim Verschieben erhalten, jeder Vorgang ist ein Undo-Schritt. Ausdruckszeichen wandern nicht mit.
- Tonarten (DEC-0034): Lehre in `crates/velin-notation/src/key.rs`, Befehl `SetKeyCommand`, Ansicht in `crates/velin-ui-bridge/src/editor/key.rs`, Vorzeichnung und Platzbedarf in `velin-layout`, Dialog `keyDialog`. Eingabe, Versetzungszeichen, Tonstufen und Schreibweise folgen der Tonart am Ort.
- Offen bei Tonarten: lokale Tonart je Zeile oder Instrument, eigene Vorzeichnungen, Wechsel mitten im Takt, Vorankündigung am Systemende, Anzeigeregel „Nur neue Vorzeichnung“.
- Feiner Rhythmus (DEC-0035): `TickGrid` in `velin-model` (192 Schritte je Ganze) ersetzt das Achtelraster in Editor, Satz und Wiedergabe. `VoiceEdit` und `VoiceCommand` in `crates/velin-command/src/voice.rs` tauschen Takte einer Stimme samt Haltebögen und Teilungen in einem Schritt. Eingabe in `crates/velin-ui-bridge/src/editor/notes.rs`. `layout_systems` in `velin-layout` bestimmt Spalten und Umbruch, die Oberfläche liest `row`, `first` und `columns` je Takt.
- Alle Positionen der JSON-Schnittstelle (`slot`, `last`, `target`, `end`, `ticks`) zählen in diesen Schritten, eine Achtel sind 24.
- Schnittstelle (DEC-0036): `crates/velin-ui-bridge/src/editor/view.rs` sendet nach einer Änderung nur neue Takte, Ereignisse und Notenbilder. `since` nennt den bekannten Stand, ohne ihn kommt alles. `ScorePage::apply` und `patched` in `Main.qml` setzen die Änderungen ein.
- Messung vom 24. Dezember 2026, Release-Build, Qt offscreen, Apple Silicon, `QElapsedTimer` in einem vorübergehenden Qt-Test, 256 Takte, 60 Eingaben, Median bis zum fertigen Fensterbild: Klavier mit 4096 Sechzehnteln 12,3 ms (langsamster Wert 47,7 ms), Streichquartett mit 12 288 Sechzehnteln 21,5 ms (26,3 ms). Der Kern braucht davon 4,5 und 11,3 ms. Ältere Angaben (24,7 ms) enthielten bei jeder Eingabe ein vollständiges Neuladen, das der Messaufbau auslöste. Kein Nachweis für P03, weil Bildschirm und Zielgeräte fehlen.
- Takte einfügen und längere Taktarten lösen Haltebögen, hinter denen eine Lücke entsteht, im selben Undo-Schritt (`release_ties` in `notes.rs`).
- Offen beim Rhythmus: andere Teilungen, mehrfache Punkte, Rhythmen neu gruppieren, Freigabe gebundener und freier Noten nach W10.09, getrennte Haltekette, offene Bögen.
- Stimmen (DEC-0037): `Lane` in `velin-model` benennt Zeile und Stimme und ersetzt in Befehlen und Anfragen die feste erste Stimme. JSON-Anfragen tragen `voice` ab null, ohne Angabe gilt Stimme 1. `arrange` in `velin-layout` ordnet Köpfe, Pausen und Vorzeichen je Einsatz über alle Stimmen. `swap_voices` tauscht zwei Stimmen, `shift` mit `into` wechselt die Stimme.
- Offen bei Stimmen: Zeichen für nur eine Stimme (MS-135), Auswahl über mehrere Stimmen, Ausweichen von Balken und Pausen bei drei und vier Stimmen, Hals von Hand wenden (X).
- Besetzung (DEC-0038): Katalog und Vorlagen in `crates/velin-instruments/src/lib.rs`, klingende Schreibweise in `crates/velin-notation/src/concert.rs`, `SetEnsembleCommand` in `velin-command`, Anfragen `ensemble`, `instruments`, `catalog` und das Zeilenbild in `crates/velin-ui-bridge/src/editor/ensemble.rs`. Der Zustand enthält `frame`, bei Folgeantworten nur nach einer Änderung. Ereignisse tragen `beyond` (0 bequem, 1 erweitert, 2 außerhalb des Umfangs). Dialog `ensembleDialog` in `Main.qml`.
- Offen bei der Besetzung: übrige Profile, Schlagzeug, geschriebene Ansicht, Schlüsselwechsel, Zusatzzeilen, Instrumentenwechsel, eigene Klammern, Klänge je Instrument.
- Verteilen und Zusammenfassen (DEC-0039): Kern in `crates/velin-command/src/arrange.rs`, Anfrage `arrange`, Dialog `arrangeDialog`. `execute_visible` in `editor.rs` lehnt Schritte ab, die Noten aus der darstellbaren Höhe schieben würden.
- Auszüge und geschriebene Ansicht (DEC-0040): `crates/velin-ui-bridge/src/editor/lens.rs`, Anfrage `lens`, Funktion `look` in `Main.qml`. `Bar::staves` in `velin-layout` trägt die Vorzeichnung je Zeile.
- Zeichen an Noten (DEC-0041): Befehle in `editor/signs.rs`, Satz in `velin-layout/src/sign.rs`, Bögen und freie Höhen in `velin-layout/src/place.rs`, Ausführung in `velin-playback/src/realize.rs`.
- Zeilenabstände, Liedtext, Akkorde und Texte (DEC-0042): `Sheet::stack` in `velin-layout/src/place.rs`, Parser `velin-notation/src/chord.rs`, Begleitung `velin-playback/src/chords.rs`, Anfragen `lyrics`, `text`, `listen`, `realize` in `editor/lyrics.rs` und `editor/texts.rs`, Lage in `editor/labels.rs`, Eingabefeld `textEntry` in `Main.qml`.
- Offen dabei: Silbenlinien von Hand verschieben (MS-218), Griffbilder, Stufen und Generalbass (MS-225 bis 227), Akkorde bei der Transposition einer Auswahl mitführen, Kolumnentitel (MS-229).
- Form (DEC-0043): Planer in `velin-playback/src/form.rs`, Abschnitte in `Timeline::play`, Befehl `SetFormCommand`, Anfragen `form` und `repeats` in `editor/form.rs`, Menü unter „Takte“ und `formCommand` in `Main.qml`.
- Offen bei der Form: Haltebögen in mehrere Klammern (MS-169), Wiederholungen nach einem Sprung, Fine mit „Immer beenden“, Taktwiederholungszeichen, mehrere Sätze.
- Messung vom 24. Dezember 2026 nach DEC-0042, gleiches Verfahren wie oben: Median bis zum fertigen Fensterbild 12,1 ms im Klavierstück (langsamster Wert 14,3 ms) und 22,1 ms im Quartett (26,8 ms), Kern 4,8 und 12,9 ms.
- Transport (DEC-0044): `editor/transport.rs`, `velin_playback::Options` und `swing.rs`, Rundenlogik in `velin-audio`, Pausenblende in `PianoOutput::render`. Bedienung im Tempomenü und über `transportCommand` in `Main.qml`.
- Offen beim Transport: Unterteilungen und eigener Pegel des Klicks, Schleife über Sprünge hinweg, Swing je System oder Stimme, Auswahl solo.
- Mehrtaktpausen (DEC-0045): `editor/rests.rs`, `layout_systems` mit `Bar::block` und `Bar::gathered`, Zeichnung in `ScorePage.cpp`. Offen sind Stichnoten und Mehrtaktpausen in der Partitur.
- Mischer (DEC-0046): `editor/mixer.rs`, `velin-audio/src/desk.rs`, `SetMixerCommand`, Panel in `Main.qml` (`Channel`, `Control`). Anfragen `mixer`, `mix` und `meters`.
- Klänge (DEC-0049): `velin-audio/src/bank.rs` liest die Systembank, `editor/sounds.rs` lädt sie einmal. `VelinBridge::useRecordedSounds` schaltet sie in `main.cpp` ein, Tests laufen ohne.
- Audio Units (DEC-0050): `apps/velin-desktop/src/Instruments.mm` lädt, spielt und zeigt sie, `velin_editor_instrument` verbindet sie mit einem Zug. Anfragen `voices` und `voice`, Auswahl `voicePicker` in `Main.qml`. Tests nutzen nur Apples DLSMusicDevice.
- Halbtöne, Pause und Wiedergabelinie (DEC-0051): `nudge` in `editor/notes.rs`, `velin_player_place`, `PianoOutput::place` und `flow` in `Main.qml`.
- Hall (DEC-0052): `velin-audio/src/hall.rs`, `Desk::with_hall`, `MixerTrack::hall_decibels`, Feld `hall` in der Anfrage `mix`. Rechenzeit 0,17 % eines Kerns (Release-Build, Apple Silicon, 20 s Signal, ein Lauf).
- Messung der Wiedergabelinie am 24. Dezember 2026, Debug-Build, eingebauter Ausgang, Summe stumm, zweimal 5 s, Abfrage etwa alle 9 ms: Abweichung vom gleichmäßigen Lauf im Mittel 0,05 ms, höchstens 1,1 ms, nie rückwärts. Ganze Rasterschritte lagen bei 4,4 und 10,9 ms.
- Offen beim Mischer: VST3, Hilfsprozess, Latenzausgleich, Klangwahl innerhalb der Bank, Inserts, Aux 2, Profile, Spurfilter und eigene Züge je Klangwechsel.
- Schlüssel (DEC-0047): `editor/clefs.rs`, `SetClefCommand`, `Bar::clefs` und `Bar::turns`. Offen sind Tabulatur und Wechsel innerhalb eines Takts.
- Austausch (DEC-0048): `velin-format/src/xml.rs`, `velin-midi`, `editor/musicxml.rs`, `editor/midi.rs`. Anfragen `import`, `musicxml` und `midi`, Dialog `importReport` in `Main.qml`. PNG in `ScorePage::exportFile`, Bittiefe in `PianoOutput::wave`.
- Messung am 24. Dezember 2026, Release-Build, Apple Silicon, ein Lauf, erzeugtes Quartett mit 256 Takten und 16.384 Noten: MusicXML lesen und aufbauen 0,34 s, schreiben 0,26 s, MIDI schreiben 2 ms, MIDI einlesen 0,52 s. Nur der Kern, ohne Fensteraufbau.
- Release-Build und Rauchtest nach `1a57472` bestanden. Eingabe bis zum fertigen Fensterbild, gleiches Verfahren wie oben (256 Takte, 60 Eingaben, Qt offscreen): Median 12,3 ms im Klavierstück (Höchstwert 13,7 ms) und 22,5 ms im Quartett (25,9 ms).
- Vorschläge (DEC-0053): `editor/grace.rs`, `velin-layout/src/grace.rs`, `lead` und `grace` in `velin-playback/src/realize.rs`, `copy_grace` in `velin-command/src/voice.rs`. Offen sind Vorlagen, freie Werte und das Anklicken kleiner Noten.
- Offen beim Austausch: Quintolen und andere Teilungen, Oktavierungslinien, Pedal, Schlagzeug, Umbrüche, isolierter Parserprozess, Prüfung gegen Schema und fremdes Korpus, Karaoke, MEI, FLAC, MP3, Auszugspakete, PNG-Auswahl.
- Nächster Schritt: Quintolen und andere Teilungen, dafür braucht `TickGrid` ein feineres Raster. Danach Inserts im Mischer.

## Transponieren mit Vorschau · 24. Dezember 2026

- Fertig: Akkord oder Bereich einer Hand transponieren, mit Vorschau, genau einem Undo-Schritt und Schutz vor veralteter Vorschau (DEC-0031). Kern in `crates/velin-notation/src/transpose.rs`, Befehl in `crates/velin-command/src/commands/transpose.rs`, Ansichtsgrenzen in `crates/velin-ui-bridge/src/editor/transpose.rs`, Dialog `transposeDialog` in `Main.qml`.
- Offen dazu: Doppelte Vorzeichen, beide Hände zugleich, Eingabe als reine Halbtonzahl und das Mitführen von Akkordsymbolen fehlen.
- Arbeitsweise: Der Nutzer erlaubt Abweichungen vom Projektplan, wenn sie deutlich schneller zum Bauplan führen (DEC-0032).

## Noten kopieren und skaliert einsetzen · 24. Dezember 2026

D05 im Klaviereditor. PianoClip in velin-command übernimmt eine Auswahl einer Hand samt Pausen, Abständen, Tonhöhen und Punktierung in die interne Zwischenablage. Einsetzen skaliert wahlweise 1:2 oder 2:1, prüft freie Zeit und Taktgrenzen und erhält die Zwischenablage auch bei Dokumentwechsel. R wiederholt unabhängig davon. Die Oberfläche unterstützt Umschalt-Klick, Umschalt-Pfeile und den Inspektor. Ausdruck, Beziehungen, mehrere Stimmen und Systemzwischenablage bleiben offen. Keine Leistungsmessung. Nächster Schritt ist Transposition mit Vorschau.

## Mehrseitige Klavierpartituren · 24. Dezember 2026

Neu führt durch Titel, Länge und Taktart. Die Qt-Oberfläche und die Rust-Fassade verarbeiten 1–256 Takte. Mehrere Takte einfügen ist ein einzelner CommandGroup-Schritt. Leere Takte ab dem zweiten sind entfernbar. ScorePage zeichnet vier Systeme pro Seite, hält die Textur auf Fensterhöhe plus Reserve und exportiert alle Seiten als PDF oder ein vertikales SVG. Feste Umbrüche, ein System mit maximal vier Takten, keine P03-Messung. Nächster Schritt ist D05 mit Kopieren und skaliertem Einsetzen.

## Taktwechsel und Punktierung · 24. Dezember 2026

Gemeinsames Achtelraster für Editor, Notensatz und Wiedergabe. Die Taktvorschau deckt „Taktzahl halten“ ab. Unterstützt sind Nenner 2, 4 und 8 bis zwölf Achtel sowie additive Gruppen mit gleichem Nenner. Die Oberfläche blockiert Überhänge und bietet „Zeiten erhalten“ noch nicht an. Punktierte Ganze, Halbe und Viertel sind möglich.

## Arbeitsstand vom 23. Dezember 2026

Etappen 3 bis 7 in Arbeit. Erste Teilfunktionen aus 9, 10 und 12 für den Klaviereditor integriert. Ausdruckszeichen sind im Editor über / erreichbar. Dynamik gilt für beide Hände, Tempo global und Fermaten je Zeile. P0 bleibt offen. Der Qt-Editor arbeitet über ABI 3 mit derselben Rust-Befehlssitzung wie die Kerntests. Auf macOS gibt es eine synthetische Vorschau, Wiedergabe mit Zeitplan, Pausieren und WAV-Ausgabe. Die erste bearbeitbare Ansicht zeigt Klavier mit 16 Takten in 4/4. Bedienung siehe README. D04 teilt überhängende Akkorde und Pausen bei darstellbaren Grenzen und bindet jeden Kopf. Angeschnittene Teilungsgruppen bleiben gesperrt.

Titel und Komponist lassen sich unabhängig vom Dateinamen bearbeiten. Die Ansichten Seite, Fokus und Druckprobe greifen auf dieselbe Sitzung zu. Das Beispiel `build/Beispiele/Morgenlicht.velin` entstand im Qt-Integrationstest. Es lässt sich über Öffnen laden. Die Beispielausgaben gehören zu den lokalen Build-Artefakten. Hinweise zur Reproduktion stehen in TESTING.md.

Nächste Schritte sind variable Taktbreiten, vollständige Eingabe nach B02 und die Wiederherstellung im Fenster. Die erste Ansicht verwendet noch ein festes Achtelraster, synchrone Dateizugriffe und einen gemeinsamen Vektorzeichenweg für Bildschirm, PDF und SVG. velin-layout plant pro Zeilentakt Köpfe, Vorzeichen, Hälse, Balken und sichtbare Pausen. Qt puffert die Glyphenpfade. Reine Zeigerbewegung aktualisiert nur die Vorschau. Die Bildschirmtests ersetzen keine Abnahme nach V04.

## Historische Zwischenstände vor dem Klaviereditor

## Nachprüfung · 473e58a

Etappe 1 und Modellkern von Etappe 2 nachgeprüft und verbessert. Umgebungsauflösung, Fixturevergleich, Validierung beim Einlesen und Berechnung verschachtelter N-tolen korrigiert. 9/9 CTest-Gruppen bestanden. Vollständiger Prüflauf in separater Kopie erfolgreich, im Arbeitsbaum vier Clippy-Befunde im angefangenen D04-Paket. Siehe TESTING.md. P0 bleibt offen. Nächster Arbeitsschritt bleibt Etappe 3, D04-01 im vorhandenen Entwurf fortsetzen.

## 1. Wichtigste Aussage

Etappe 2 ist abgeschlossen (D01 vollständig, D02-Modellkern). In Etappe 3 wurden bisher vier Pakete umgesetzt:

1. **Dokumentrevision**: `velin-document` liefert `Revision` und `DocumentSnapshot`.
2. **Befehlssitzung**: `velin-command` führt validierte Befehle atomar aus, verwaltet Revisionen, Undo/Redo, Auswahl/Cursor, Dirty-Zustand und Wiederholungszweige. Fünfundzwanzig Integrationstests beinhalten 100.000 Änderungen mit vollständigem Undo und Redo sowie Takt-Einfügen/-Löschen, Taktart-/Taktlängenänderungen, Taktteilung/-verbindung, Zeiterhalt-Umverteilung und „Taktzahl halten“.
3. **Natives Format und Sicherung**: `velin-format` schreibt und liest `.velin` als ZIP64- oder Ordnerpaket, trennt Manifest, Score-Skelett, Musikblöcke (32 Takte), Styles, Views und Mixer, prüft SHA-256, speichert atomar mit rotierenden Sicherungen, legt neue Dateien exklusiv an und führt ein wiederherstellbares Journal.
4. **Sitzungskoordination**: `velin-session` verbindet eine Befehlssitzung mit Datei und Journal und journalisiert erfolgreiche Änderungen, Undo und Redo automatisch; Speichern und Fremdfassungsschutz laufen über `velin-format`. Neue Dokumente und wiederhergestellte Journalstände können exklusiv unter einem neuen Namen gespeichert werden.

Der Workspace hat aktuell **123 bestandene Rust-Tests**. Die Qt-Anwendung bindet die neuen Schichten noch nicht an. Es ist weiterhin keine Produktoberfläche und keine P-Abnahme erreicht.

**Etappe 3 ist nicht abgeschlossen.** Es fehlen unter anderem Taktartdialog/Gültigkeitsmodi, automatische Noten-/Pausenteilung mit Haltebögen und Fragmentierung alter Teilungen, die Pausenauffüllung/UI für „Taktzahl halten“, Zwischenablage/Transposition, Ressourcen- und Fremdblöcke im Paket, Feldregister/Migrationen, read-only Öffnen, Wiederherstellungs-UI und Schreibabbruch-/Datenträgervollpfade. Eine einfache Taktteilung/-verbindung, eine konservative Zeiterhalt-Umverteilung mit Ausgleichstakt und ein konservativer Bereichsbefehl „Taktzahl halten“ sind vorhanden. **P0 ist nicht abgeschlossen, P1 ist nicht begonnen.**

## 2. In dieser Sitzung tatsächlich umgesetzt

### 2.1 Befehlskern und Undo/Redo

- `velin-document`: Monotone `Revision` mit Überlaufschutz; `DocumentSnapshot` mit `Arc<Document>` für billige, unveränderliche Lesestände.
- `velin-command`: `DocumentSession` mit genau einem Schreiber je Dokument, Revisionsprüfung, Validierung vor der Veröffentlichung, Rollback einer ausgeführten Änderung bei nachfolgender Validierungsverletzung, Vergiftung bei fehlgeschlagenem Rollback.
- Undo/Redo über inverse Befehle mit Auswahl- und Cursorwiederherstellung; neue Änderung verwirft den Wiederholungszweig. Fehler ändern Revision, Auswahl und Cursor nicht.
- Dirty-Zustand wird aus der Inhaltsgleichheit zur zuletzt gespeicherten Fassung abgeleitet; `from_saved` übernimmt eine geladene Revision und markiert das Dokument als sauber.
- Fünfundzwanzig Integrationstests in `crates/velin-command/tests/commands.rs`, darunter:
  - Einfügen, Löschen, Wert-/Kopfhöhenänderungen und Akkordkopf-Verwaltung,
  - ungültige Befehle ohne Veröffentlichung,
  - Undo-/Redo-Wiederherstellung von Auswahl und Cursor,
  - Wiederholungszweig-Verwerfung,
  - veraltete Revision und Dirty-Nachführung,
  - Taktart-/Taktlängenänderung (Nominaltaktart allein oder mit wirksamer Dauer) sowie Rücknahme einer Kürzung, die ein Ereignis abschneiden würde,
  - Taktteilung/-verbindung mit Wiederherstellung der Zeitfolge, Ankerumzug, Auswahl-/Cursorfolge und Undo/Redo; Ablehnung überquerender Ereignisse und inkompatibler Verbindungen,
  - Zeiterhalt-Umverteilung für 4/4+4/4 → 3/4, 3/4, 2/4, Takt-ID-Wiederverwendung, Ausgleichstakt, Anker-/Auswahl-/Cursorfolge, Vorschau und Konfliktfälle,
  - „Taktzahl halten“ mit erhaltener Taktzahl/IDs/Ereignissen, entferntem Ausgleichsflag und Sperren für Überhänge, Anker und Auftakte,
  - **100.000 Änderungen** mit Undo/Redo-Rundlauf.
- Neu hinzugekommen sind `InsertMeasureCommand` und `DeleteMeasureCommand`: Sie fügen leere Zeilentaktspuren ein, leeren den letzten verbliebenen Takt statt ihn zu entfernen, bereinigen Auswahl/Cursor und lehnen das Entfernen referenzierter Takte durch Validierung/Rollback ab.
- `ChangeMeasureSignatureCommand` setzt die nominelle Taktart allein („Nur Aussehen“ auf Taktebene) oder zusammen mit einer wirksamen Länge. Es gibt keine Umverteilung; die Sitzung nimmt den Schritt zurück, wenn ein Ereignis oder eine Beziehung die neue Taktgrenze überragt.
- `SplitMeasureCommand`/`JoinMeasureCommand` teilen einen Takt an einer expliziten rationalen Grenze und verbinden passende Folgetakte wieder. Die Summe der wirksamen Dauern bleibt erhalten; Ereignisse, Zeitanker, Sichtumbrüche, Auswahl und Cursor werden umgezogen. Ereignisse, die die Teilungsgrenze überqueren, werden nicht zerteilt, sondern vor der Änderung abgelehnt (DEC-0023).
- `RedistributeMeasuresCommand` implementiert die konservative Kernform von „Zeiten erhalten“ (DEC-0024): exakte neue Taktfolge mit Ausgleichstakt, Takt-ID-Wiederverwendung bei identischen Startzeiten, Ereignis- und Ankerumzug sowie Vorschau. Überquerende Ereignisse, geschnittene Teilungen, Abschnitte und nicht an neuen Grenzen liegende Form-/Sichtanker werden abgelehnt; automatische Noten-/Pausenteilung mit Haltebögen fehlen. Das Modellfeld `Measure.compensation` wird im Format rundgeführt.
- `SetTimeSignatureKeepCountCommand` implementiert „Taktzahl halten“ als konservativen Bereichsbefehl (DEC-0025): Taktzahl, IDs, Inhalte und Randdaten bleiben; die neue Signaturlänge wird gesetzt, Ausgleichsflags werden entfernt. Überhängende Ereignisse, Zeitanker oder Sichtumbrüche sowie Auftakt-/Ungemessen-/Verborgene-Dauer-Takte sperren vor der Änderung. Lücken werden nicht mit synthetischen Pausen gefüllt.
- Die Befehle validieren und übernehmen Änderungen atomar; Musikdaten gehen bei einem Fehler nicht verloren. Die vollständige D04-/D05-Befehlsoberfläche ist noch nicht umgesetzt.

### 2.2 Modellserialisierung

- `velin-time`: exakte Serialisierung von `Rational64` als Zähler-/Nennerzeichenketten.
- `velin-model`: Serde-Derivate für die öffentlichen Modelltypen und eine String-Repräsentation für `ObjectId`.
- Die Format-Rundlauftests belegen die verlustfreie Rekonstruktion eines vollständigen Dokuments mit 33 Takten, Ereignissen, Stil, Mixer, Ressourcen, Ansichten und Markierungen.
- Das Taktmodell führt das persistierte Ausgleichstakt-Kennzeichen `Measure.compensation`; der Formatrundlauf erhält es (eigener Test).

### 2.3 Natives `.velin`-Format

- `velin-format` schreibt und liest ZIP64-Container mit UTF-8-Namen, Deflate Stufe 3 und zusätzlich denselben Ordneraufbau.
- Manifest mit Formatname `Vélin`, Version `1.0`, Dokument-ID, Revision, Satzreihenfolge sowie Pfad, Länge und SHA-256 aller Nutzdateien außer dem Manifest.
- Ganzzahlen über der sicheren 53-Bit-Grenze werden in Manifest, Journal und den u64-Modellfeldern als Dezimalzeichenketten geschrieben und beim Lesen akzeptiert; kleinere Werte bleiben JSON-Zahlen. Tests prüfen den Grenzwert sowie Manifest-, Modell- und Journalfelder.
- Kanonisches JSON: Objektfelder nach UTF-8-Bytes sortiert, Texte NFC, LF-Zeilenenden, kompakte Ausgabe.
- `score.json`, `music/<satz-id>/<erste-takt-id>.json` mit 32-Takt-Blöcken, `styles/<id>.json`, `views/<id>.json`, `mixer.json`.
- Musikblöcke enthalten Ereignisse, Köpfe, Teilungen und Zeichen; übergreifende Markierungen liegen im Startblock. Das Score-Skelett enthält keine Ereignisse.
- Manifestversion und Pflichtmerkmale werden geprüft; unbekannte Versionen und Merkmale enden mit einem Formatfehler.
- **Noch nicht umgesetzt:** `assets/` und `foreign/` (Ressourcen stehen derzeit in `score.json`), `preview.png`, Erhaltung unbekannter optionaler Felder, Feldregister/Minimal-/Vollbeispiele.

### 2.4 Atomares Speichern und Sicherung

- `save_velin` schreibt in eine temporäre Datei im Zielordner, synchronisiert, liest und validiert das Paket erneut und ersetzt erst dann die Zieldatei atomar.
- Optionale Prüfung der erwarteten Vorfassung per SHA-256; abweichende Fremdfassungen werden nicht überschrieben.
- Fünf lokale Sicherungen werden rotiert; die Zieldatei bleibt bis zum erfolgreichen Austausch lesbar. Die Sicherungsübernahme wird vor dem Austausch gegen die erwartete Vorfassung geprüft.
- `save_velin` ist der sichere Ersetzungspfad mit optionaler Prüfung der erwarteten Vorfassung; `write_velin` nutzt ihn ohne diese Prüfung. `write_folder` schreibt ausschließlich neue Ziele; eine bestehende Ordnerstruktur wird nicht ersetzt.
- Journal (`Journal::begin`/`append`, `recover_journal`) mit Kanonischer Dokumentprüfung, fortlaufender Sequenz, Basis-Prüfsumme, Länge, Prüfsumme und Synchronisierung je Eintrag. Recovery verwendet nur vollständige gültige Blöcke bis zum ersten ungültigen oder unvollständigen Block.
- **Noch nicht umgesetzt:** separate 60-s-/200-Änderungen-Kadenz (jede Änderung ist derzeit ein vollständiger Journalstand), Schreibabbruchsimulation an jedem einzelnen Schritt, Voll-Datenträger-/Zielwechselpfad, Ordneraktualisierung mit Manifestwechsel zuletzt, Wiederherstellungs-UI und read-only Öffnen unbekannter Versionen. Die automatische Sitzungsanbindung ist in Abschnitt 2.5 beschrieben.

### 2.5 Sitzungskoordination

- `velin-session::DocumentWorkspace` besitzt genau eine `DocumentSession`, das `.velin`-Dateiziel mit erwarteter SHA-256-Prüfsumme und höchstens ein Journal. Es entsteht keine zweite Musikkopie; Musik wird ausschließlich über die Befehlssitzung verändert.
- Jede erfolgreiche Ausführung, jedes Undo und jedes Redo hängt einen kanonischen Dokumentstand ans Journal an und synchronisiert sofort. Scheitert der Journal-Schreibvorgang, bleibt die Musik im Speicher erhalten; das Journal wird abgehängt, der Fehler im `JournalOutcome` gemeldet und die Journaldatei bleibt für eine ausdrückliche Recovery/Verwerfung adressierbar.
- `DocumentWorkspace::save` nutzt die atomare Sicherung mit erwarteter Vorfassung; bei einer veränderten Fremdfassung wird nicht überschrieben. Nach Erfolg markiert die Sitzung den Stand als gespeichert und übernimmt die neue Dateiprüfsumme.
- `discard_journal` verwirft die Journaldatei nur auf ausdrücklichen Aufruf. `pending_recovery` liest eine vorhandene Journaldatei über die Format-Recovery aus, ohne sie zu verändern.
- 6 Integrationstests in `crates/velin-session/tests/workspace.rs`: (1) Execute/Undo/Redo-Journalisierung, Wiedergabe der drei Journalstände, Sicherung mit Vorfassung und erneutes Öffnen; (2) Fremdfassungsschutz, Sitzungsspeicher trotz Speicherfehler, Journal-Verwerfen und deaktivierte Journalisierung; (3) Neuanlage mit Revision 0 und exklusivem Speichern unter neuem Namen; (4) Recovery eines Journalstands und Speichern als neue Kopie bei unverändertem Original; (5) Kopie ohne Wechsel von Dateiziel und Ungespeichert-Zustand; (6) Recovery-Info mit Dateiname, Änderungszeit und Zählerständen.
- `velin-format::create_velin` legt neue Pakete exklusiv an. `DocumentWorkspace::new`, `from_recovered` und `save_as_new` bilden die Bibliotheksgrundlage für Neuanlage und die Wahl einer wiederhergestellten Kopie, ohne das Original zu überschreiben. `save_copy` sichert eine Kopie, ohne Dateiziel, erwartete Prüfsumme oder Gespeichert-Zustand zu wechseln; `inspect_recovery` liefert Journal-Dateiname, Änderungszeit, gültige Einträge und ersten ungültigen Block.
- **Noch nicht umgesetzt:** Oberflächen-/C-ABI-Auswahl zwischen Original und wiederhergestellter Kopie, sichtbare Anzeige der von `inspect_recovery` gelieferten Daten, separate 60-s-/200-Änderungen-Kadenz, Voll-Datenträger-/Zielwechselpfad und Schreibabbruchsimulation an jedem Schritt.

### 2.6 Tests, Lizenzen und Nachweise

- Neue externe Abhängigkeiten: `flate2`, `unicode-normalization`, `zip` (sowie die transitiven Deflate-/ZIP-/Unicode-Pakete). Lizenzprüfung und `THIRD_PARTY.md` nachgeführt.
- `velin-format`: 1 Unit-Test und 8 Integrationstests (Ordner-/ZIP-Rundlauf, Korruptions-/Versionsmerkmale, bestehende Ordner, Fremdfassung/Sicherung, Journalrecovery, 53-Bit-sichere Ganzzahlen, exklusive Neuanlage).
- `velin-command`: 25 Integrationstests; `velin-document`: 1 Unit-Test; `velin-session`: 6 Integrationstests; `velin-time`: zusätzlicher Serde-Test.
- `cargo test --workspace --locked`: **123 Tests bestanden, 0 fehlgeschlagen**.
- Clippy für `velin-time`, `velin-model`, `velin-document`, `velin-command`, `velin-format` und `velin-session` mit `--all-targets --all-features --locked -- -D warnings`: bestanden (`build/clippy-stage3-15.log`).
- Lizenzprüfung: 21 Workspace-Pakete, 37 externe Cargo-Pakete zulässig.
- **Noch nicht erneut ausgeführt:** `./scripts/check.sh`, `./scripts/build-release.sh` und `./scripts/reproducibility-check.sh` nach den Etappe-3-Änderungen. Die letzten vollständigen Läufe belegen Etappe 2 und sind nicht als Etappe-3-Nachweis zu verwenden.
- Keine neue P03-/UI-/Audioleistungsmessung. Gemessen wurde lediglich die Testlaufzeit des 100.000-Änderungen-Debugtests (ca. 5,5 s im Test-Harness, kein Benchmark).

## 3. Wichtige Dateien

| Datei | Zweck |
|---|---|
| `crates/velin-document/src/lib.rs` | `Revision`, `DocumentSnapshot`. |
| `crates/velin-command/src/session.rs` | Sitzung, atomarer Befehl, Undo/Redo, Revisions-/Dirty-Logik, `from_saved`. |
| `crates/velin-command/src/commands/` | Befehlsobjekte für Ereignisse, Werte, Kopfhöhen, Akkordköpfe sowie Takt-, Taktart-, Taktteilungs- und Taktverbindungsbefehle. |
| `crates/velin-command/tests/commands.rs` | 25 Integrationstests, darunter 100.000 Änderungen, Takt-, Taktart-, Taktteilungs-, Taktverbindungs-, Zeiterhalt-Umverteilungs- und Taktzahl-halten-Befehle. |
| `crates/velin-format/src/json.rs` | Kanonisches JSON, NFC, SHA-256-Hilfen. |
| `crates/velin-format/src/package.rs` | Manifest, Ordner-/ZIP64-Paketierung, Paketprüfung, atomare Sicherung, Rotation, Fremdfassungsschutz. |
| `crates/velin-format/src/journal.rs` | Journal, Synchronisierung, Recovery. |
| `crates/velin-format/tests/native.rs` | 8 Integrationstests für Format, Sicherung, Journal, große Ganzzahlen und exklusive Neuanlage. |
| `crates/velin-session/src/workspace.rs` | `DocumentWorkspace` mit automatischer Journalisierung, geprüftem Speichern, Journal-Verwerfen und Recovery-Inspektion. |
| `crates/velin-session/tests/workspace.rs` | 6 Integrationstests für Sitzung, Journalrecovery, Neuanlage, Kopie und Fremdfassungsschutz. |
| `crates/velin-time/src/lib.rs`, `crates/velin-model/src/*.rs` | Serde-Unterstützung der Modell- und Zeittypen. |
| `Cargo.toml`, `crates/velin-format/Cargo.toml`, `Cargo.lock` | Neue Formatabhängigkeiten. |
| `build/workspace-tests-stage3-12.log`, `build/command-keep-count-tests-2.log`, `build/clippy-stage3-15.log`, `build/format-tests-9.log` | Lokale, nicht versionierte Nachweise des Zwischenstands. |
| `REQUIREMENTS.tsv`, `DEVELOPMENT_STATUS.md`, `ARCHITECTURE.md`, `KNOWN_ISSUES.md`, `TESTING.md`, `PERFORMANCE.md` | Nachzuführender Projektstand. |

Die Spezifikationsdateien `Velin-Bauplan.md`, `Velin-Bauplan.pdf`, `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, `00-Start.md`, V01–V03 und `Kapitel/*` wurden nicht verändert. `Prompts/` bleibt unverändert.

## 4. Tatsächlich ausgeführte Tests und Nachweise

| Prüfung | Ergebnis |
|---|---|
| `cargo test --workspace --locked` | **123 bestanden, 0 fehlgeschlagen**; Format-, Befehls- und Sitzungstests enthalten |
| `cargo test -p velin-command` | 25 Integrationstests bestanden, darunter 100.000 Änderungen mit Undo/Redo (Debug ca. 5,5 s) |
| `cargo test -p velin-format` | 1 Unit-Test und 9 Integrationstests bestanden |
| `cargo test -p velin-session` | 6 Integrationstests bestanden |
| `cargo clippy -p velin-time -p velin-model -p velin-document -p velin-command -p velin-format -p velin-session --all-targets --all-features --locked -- -D warnings` | bestanden |
| `./scripts/audit-licenses.py` | 21 Workspace-Pakete, 37 externe Cargo-Pakete zulässig |
| `./scripts/check.sh` nach Etappe 3 | **nicht ausgeführt**; letzter Lauf belegt Etappe 2 |
| `./scripts/build-release.sh` nach Etappe 3 | **nicht ausgeführt** |
| `./scripts/reproducibility-check.sh` nach Etappe 3 | **nicht ausgeführt** |
| Produkttests | **0**; 360 MS-, 15 NT- und 14 W10-Fälle offen |

Die oben genannten Etappe-3-Logs liegen lokal unter `build/` und sind nicht versioniert. `scripts/validate-requirements.py` wurde nach der Registeränderung ausgeführt und akzeptierte den Stand (1.699 Zeilen, 15 `IN_PROGRESS`, 1.682 `OPEN`, 2 `VERIFIED`).

## 5. Gemessene Leistungswerte

- Etappe 1 und Etappe 2: unverändert (siehe `PERFORMANCE.md` und die früheren Handoffs).
- Etappe 3: kein neuer P03-Benchmark, keine Speicher-/Speicherplatzmessung der Sitzung. Der 100.000-Änderungen-Test ist ein Korrektheitsnachweis, kein Leistungsbenchmark; die Debug-Laufzeit des Testprozesses lag bei etwa 5,5 s und darf nicht als Produktleistung gelesen werden. Die Sitzungstests belegen Journalisierung und Fremdfassungsschutz, nicht die 60-s-/200-Änderungen-Kadenz oder einen vollständigen Datenträger.

## 6. Bekannte Lücken, Risiken und Blockaden

- Etappe 3 ist unvollständig: Taktart-/Taktbefehlsoberfläche, Gültigkeits-/Achsenmodi, automatische Noten-/Pausenteilung mit Haltebögen, Pausenauffüllung/UI für „Taktzahl halten“, Überschreiben, vollständige Taktoperationen, Zwischenablage, Transposition und Skalierung fehlen.
- Die vorhandenen Befehle decken nur einen Teil von D04/D05 ab; Taktart/Gültigkeit, automatische Notenteilung, Pausenauffüllung/UI für „Taktzahl halten“, Zwischenablage und Transposition fehlen. Taktteilung und Zeiterhalt-Umverteilung verarbeiten keine überquerenden Ereignisse; die Taktverbindung ist auf kompatible Randdaten beschränkt (DEC-0023 bis DEC-0025).
- X01: `assets/`/`foreign/` und `preview.png` fehlen; Ressourcen liegen in `score.json`. Der Feldregister-/Formatvertrag ist nicht eingefroren (P0.7/OPEN-008). Unbekannte Hauptversionen und Pflichtmerkmale werden abgelehnt, aber nicht schreibgeschützt geöffnet. Es gibt keine Migration und keine Erhaltung unbekannter optionaler Felder.
- Das Journal ist über `velin-session::DocumentWorkspace` automatisch an Execute/Undo/Redo angebunden und synchronisiert jeden Eintrag. Es speichert weiterhin vollständige Dokumentstände. `inspect_recovery` liefert Dateiname, Änderungszeit, gültige Einträge und ersten ungültigen Block; die UI-Auswahl Original/wiederhergestellte Kopie, deren sichtbare Anzeige, die 60-s-/200-Änderungen-Kadenz sowie Schreibabbruch- und Datenträgervolltests sind offen.
- Für das Speichern fehlen Abbruch-/Fault-Injection-Tests an jedem einzelnen Schreibschritt, ein Voll-Datenträger-/Zielwechselpfad und die Aktualisierung bestehender Ordnerpakete.
- `velin-command`, `velin-format` und `velin-session` sind nicht an die C-ABI/Qt-Fassade angebunden. Die sichtbare Anwendung ist weiterhin die Diagnosehülle.
- Die vollständigen `check.sh`-, Release- und Reproduzierbarkeitsläufe stehen nach den Etappe-3-Änderungen aus. Neue Abhängigkeiten sind lizenziert, aber der freigegebene Build-/SBOM-Nachweis ist noch nicht erneuert.
- Windows-/Ubuntu-Toolchains, P03-Referenzhardware, Referenzartefakte, native Testdaten und unabhängiger Review fehlen weiterhin.

## 7. Offene Anforderungen und Entscheidungen

- Register: **1.682 `OPEN`, 15 `IN_PROGRESS`, 2 `VERIFIED`, 0 `IMPLEMENTED`, 0 `BLOCKED`**.
- `IN_PROGRESS`: `STAGE-P0`, `MS-087`, `MS-088`, `MS-091`, `REQ-P01-01`, `REQ-D01-02`, `REQ-D02-01`, `REQ-D02-02`, `REQ-D04-01`, `REQ-D04-02`, `REQ-D05-02`, `REQ-D05-03`, `REQ-X01-01`, `REQ-X01-02`, `REQ-X01-03`.
- Offen für Etappe 3: `REQ-D03-01`, `REQ-D03-02`, `REQ-D05-01` und die fehlenden Teile der bereits begonnenen Anforderungen.
- Offene Entscheidungen: OPEN-002 (ABI-Handle-/Puffervertrag), OPEN-003 (Qt-Rendererintegration/Textshaping), OPEN-005 (VST3), OPEN-008 (Feld-/Befehlsregister), OPEN-009 (Test-/Nachweismapping), OPEN-013 (QML-Cache/Performance), OPEN-015 (nativer P03-Writer). Neu zu prüfen: Journaldarstellung (Vollschnappschüsse vs. Änderungen), Fehlervertrag für read-only Öffnen und Paketpfadregeln.

## 8. Verbindliche nächste Schritte

1. Zu Sitzungsbeginn `AGENTS.md`, `Prompts/README.md`, `DEVELOPMENT_STATUS.md`, `SESSION_HANDOFF.md`, `Prompts/03-Bearbeitung-und-Speicherung.md` und die betroffenen D03–D05-/X01-Kapitel lesen.
2. `git status` und `git log` prüfen; laufende Änderungen und `Prompts/` erhalten.
3. Etappe 3 fortsetzen. Die konservative „Zeiten erhalten“-Kernumverteilung und der konservative Bereichsbefehl „Taktzahl halten“ sind vorhanden. Nächstes Einzelpaket ist der D04-01-Rest: automatische Teilung überhängender Noten/Pausen mit Haltebögen, Fragmentierung alter Teilungen und erzwungene Zusatzgrenzen; danach Pausenauffüllung/UI für „Taktzahl halten“. Danach die folgenden Pakete:
   - D03/D04: Taktartdialog/Gültigkeitsmodi, vollständige Umverteilung und Bindungsregeln; die erste Taktart-/Taktlängenänderung ist vorhanden,
   - D05: Zwischenablage, Verschieben/Skalieren/Transponieren und ID-/Zeitabschnittsregeln; die einfache Taktteilung/-verbindung ist vorhanden,
   - X01: `assets/`/`foreign/`, Feldregister/Minimal-/Vollbeispiele, optionale Felder, Migrationen/read-only, Wiederherstellungsauswahl, Schreibabbruch- und Datenträgervolltests.
4. Vor dem Etappenabschluss `./scripts/check.sh`, `./scripts/build-release.sh` und `./scripts/reproducibility-check.sh` erneut ausführen und die Nachweise nachführen.
5. Keine P-Stufe als abgeschlossen, keine Produktanforderung als verifiziert markieren, solange der jeweilige Nachweis fehlt. Etappe 4 nur auf ausdrücklichen neuen Auftrag.

**Nicht als Nächstes tun:** Etappe 4 automatisch starten, Etappe 3 als fertig bezeichnen, Produkttests aus Unit-/Integrationstests ableiten, Spezifikationswerte abschwächen, `Prompts/` überschreiben, veröffentlichen oder ein Remote anlegen.

## 9. Schnellprüfung

```bash
cargo test --workspace --locked
cargo clippy -p velin-time -p velin-model -p velin-document -p velin-command -p velin-format -p velin-session --all-targets --all-features --locked -- -D warnings
./scripts/validate-requirements.py
./scripts/audit-licenses.py
```

Die vollständige Etappenprüfung bleibt `./scripts/check.sh`, ergänzt um Release- und Reproduzierbarkeitslauf.

## 10. Git-Zustand

- Lokales Repository, Branch `main`, **kein Remote**.
- Frühere Commits: `f42cf0b` (Spezifikation und Projektgedächtnis), `c42ec92` (Handoff-Nachführung), `83a1a51` (Etappen-Prompts und Kurzaufträge; extern hinzugekommen), `149ec46` (Etappe 1), `8aeca6a` (Etappe-1-Handoff), `712fce1` (Etappe-2-Kerndatenmodell), `5eaf9bd` (Etappe-2-Handoff), `59f6472` (D01-Abschluss), `5920677` (D01-Handoff), `bd8fce4` (Revisionssitzung mit Undo).
- Der native Format-/Sicherungszwischenstand wurde als lokaler Commit `d6feaa7` (`feat: add native persistence and journal recovery`) gesichert; die zugehörige Gedächtnisnachführung ist `e63da85`.
- Die Taktbefehle wurden als lokaler Commit `7534433` (`feat: add measure insert and delete commands`) gesichert; die Gedächtnisnachführung dazu ist `678c368`.
- Die 53-Bit-sicheren JSON-Ganzzahlen wurden als lokaler Commit `eaa0c43` (`feat: serialize large integers safely in JSON`) gesichert; die Gedächtnisnachführung dazu ist `f6fee57`.
- Die automatische Sitzungsjournalisierung wurde als lokaler Commit `8bc0577` (`feat: coordinate sessions with automatic journaling`) gesichert; die zusätzliche Sitzungstestprüfung ist `a50241d`. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- Die Taktart-/Taktlängenänderung wurde als lokaler Commit `c85de29` (`feat: add safe measure signature changes`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- Die exklusive Neuanlage und das Speichern wiederhergestellter Kopien wurden als lokaler Commit `0e9f0bc` (`feat: add exclusive creation and recovered-copy workspaces`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- Taktteilung und Taktverbindung wurden als lokaler Commit `06435d6` (`feat: add safe measure split and join commands`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- `save_copy` und `inspect_recovery` wurden als lokaler Commit `9cc3a46` (`feat: expose recovery info and save-copy operations`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- `RedistributeMeasuresCommand`, `Measure.compensation` und die zugehörigen Tests wurden als lokaler Commit `3bf7578` (`feat: add time-preserving measure redistribution`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- `SetTimeSignatureKeepCountCommand` wurde als lokaler Commit `372e5cb` (`feat: add keep-measure-count time signature changes`) gesichert. Die Nachführung dieses Handoffs folgt als weiterer Dokumentationscommit; `git log` ist maßgeblich.
- Die Spezifikationsdateien sind unverändert. `Prompts/` ist extern hinzugekommen, versioniert und bleibt inhaltlich unverändert.
