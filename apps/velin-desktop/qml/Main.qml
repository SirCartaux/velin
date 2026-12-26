// SPDX-License-Identifier: GPL-3.0-or-later
// qmllint disable unqualified
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Templates as T
import Velin.Ui
import "Acts.js" as Acts
import "Signs.js" as Draw
import "Braille.js" as Braille

Window {
    id: root
    width: Math.min(1440, Screen.desktopAvailableWidth)
    height: Math.min(900, Screen.desktopAvailableHeight - 40)
    minimumWidth: 760
    minimumHeight: 520
    visible: true
    title: root.fill(qsTr("%1 — Vélin"),name + (stateData.dirty ? " •" : ""))
    color: strong ? (dark ? "#1e1e1e":"#d4d4d4"):dark ? "#181818" : "#e9e9e9"
    // Hinweise tragen die Farben der Oberfläche, nicht die des Systems.
    palette.toolTipBase: surface
    palette.toolTipText: ink
    // Das Farbschema folgt auf Wunsch dem System.
    property string scheme: "light"
    readonly property bool systemDark: Application.styleHints.colorScheme===Qt.ColorScheme.Dark
    property bool dark: false
    function settleScheme() { if(scheme==="system")dark=systemDark }
    onSystemDarkChanged: settleScheme()
    onSchemeChanged: { if(scheme==="system")settleScheme(); else dark=scheme==="dark" }
    /// Weißes Papier auch in der dunklen Oberfläche.
    property bool whitePaper: false
    readonly property bool darkPaper: dark && !proof && !whitePaper
    onDarkPaperChanged: refreshPaper()
    /// Hoher Kontrast: normal, strong oder system.
    property string contrast: "system"
    property bool systemStrong: false
    readonly property bool strong: contrast==="strong" || contrast==="system" && systemStrong
    onStrongChanged: {velinBridge.frameChoice(strong);paintChoice()}
    property bool english: false
    /// Sprache der Oberfläche. Die Notennamen lassen sich danach frei wählen.
    property string language: velinBridge.language
    onLanguageChanged: if(ready && language!==velinBridge.language){velinBridge.language=language;english=language==="en"}
    Connections { target:velinBridge; function onLanguageChanged() { root.language=velinBridge.language; root.prefer() } }
    property int saveDelay: 500
    /// Was aus MusicXML außer der Musik mitkommt: music, breaks oder look.
    property string taking: "breaks"
    property string folder: ""
    property bool reduce: false
    onReduceChanged: velinBridge.animate(!reduce)
    property int viewMode: 0
    readonly property bool proof: viewMode===2
    readonly property int activeRow: rowOf(playing ? playingSlot:slot)
    // Zeilenbild einer Akkolade: Lage, Schlüssel und Namen aller Zeilen.
    readonly property var frame: stateData.frame
    // Maße des Blatts in Einheiten der Zeichnung.
    readonly property var sheetPage: frame.page
    readonly property real pageMiddle: (sheetPage.left+sheetPage.right)/2
    readonly property var line: frame.staves[Math.min(staff,frame.staves.length-1)]
    function lineName(l) {
        const s=frame.staves[Math.min(l,frame.staves.length-1)]
        if(s.parts===1)return s.name
        const hand=s.hands ? [qsTr("Rechte Hand"),qsTr("Linke Hand"),qsTr("Pedal"),qsTr("Zeile 4")][s.part]:root.fill(qsTr("Zeile %1"),(s.part+1))
        return s.parts===frame.staves.length ? hand:s.name+", "+(s.part<2 ? hand.replace(qsTr("Rechte"),qsTr("rechte")).replace(qsTr("Linke"),qsTr("linke")):hand)
    }
    function selectLine(l) {
        idle=false
        rangeEnd=-1; voice=0
        // Ausgeblendete Zeilen dieses Systems werden übersprungen.
        const last=frame.staves.length-1, hidden=placeOf(rowOf(slot)).hidden, way=l<staff ? -1:1
        let next=Math.max(0,Math.min(last,l))
        while(hidden.includes(next) && next+way>=0 && next+way<=last)next+=way
        if(!hidden.includes(next))staff=next
        step=line.home
    }
    // Der Blick zeigt die Partitur oder einen Auszug, klingend oder geschrieben.
    // Höhe der Mittellinie, nach einem Schlüsselwechsel je Takt verschieden.
    // Linien einer Zeile in einem Takt, Abstände in Zwischenräumen.
    function ruleOf(l,bar) {
        const own=((stateData.bars[bar] || {}).rules || [])[l], rows=own ? own[2]:[-2,-1,0,1,2]
        return {lines:rows.length,gap:rows.length>1 ? rows[1]-rows[0]:1,rhythm:!!own && own[3]>1}
    }
    // Halbe Höhe des Auswahlrahmens.
    function reachOf(l,tick) {
        const own=ruleOf(l,barOf(Math.max(0,Math.min(tick,stateData.end-1))))
        return Math.max(32,(own.lines-1)*own.gap*14/3+14)
    }
    // Griffbrett: Saiten der gewählten Tabulatur oder ihrer Quelle.
    readonly property var strung: line.tab || null
    readonly property var board: strung || line.board || null
    property int stringAt: 1
    property var fretted: null
    readonly property var chosenPlace: selected && selected.strings && chosenPitch!==null ? fretOf(selected,chosenPitch,stringAt):null
    // Derselbe Ton auf zwei Saiten: die zuletzt gewählte Saite zählt.
    function fretOf(own,pitch,string) {
        const all=own.strings.filter((s,i)=>own.pitches[i]===pitch)
        return all.find(s=>s && s[0]===string) || all[0] || null
    }
    // Ein Bending im Akkord gilt der gewählten Saite.
    readonly property var bentString: chosenPlace && selected.pitches.length>1 && rangeEnd<=slot ? chosenPlace[0]:null
    // Höhe einer Saite gegen die Zeilenmitte.
    function stringY(l,bar,number) { const own=ruleOf(l,bar); return ((number-1)-(own.lines-1)/2)*own.gap*28/3 }
    /// Notenwerte unter den Bundzahlen, für das ganze Stück.
    function tabRhythm(on) { send({op:"rule",staff:staff,slot:0,last:stateData.end-1,rhythm:on}) }
    function pickString(by) { stringAt=Math.max(1,Math.min(strung.open.length,stringAt+by)) }
    function pressFret(tick,number,length_,dots) {
        if(tick>=stateData.end){fail(qsTr("Ende des Stücks"));return false}
        const own=eventAt(staff,voice,tick)
        if(!send({op:"fret",staff:staff,voice:voice,slot:tick,string:number,length:own ? own.length:length,dotted:own ? own.dotted:dotted,tuplet:!own && triplet ? ratio:null,fret:length_}))return false
        if(preview)warning=velinBridge.play(tick,1,staff)
        const now=eventAt(staff,voice,tick), at=now && now.strings ? now.strings.findIndex(s=>s && s[0]===number):-1
        if(at>=0)step=now.pitches[at]
        return true
    }
    // Zwei Ziffern kurz nacheinander ergeben einen Bund ab 10.
    function typeFret(digit) {
        const now=Date.now(), old=fretted
        if(old && now-old.time<900 && old.fret>0 && old.staff===staff && old.fret*10+digit<=strung.frets){
            const next=slot
            if(pressFret(old.slot,old.string,old.fret*10+digit))fretted=null
            slot=next
            return
        }
        const tick=slot, number=!writing && chosenPlace ? chosenPlace[0]:stringAt
        if(!writing && !selected){fail(qsTr("Mit N beginnst du zu schreiben. Ziffern sind Bünde."));return}
        if(writing && rest){writeAt(staff,slot,0,true,true);return}
        if(!pressFret(tick,number,digit))return
        stringAt=number
        fretted={staff:staff,slot:tick,string:number,fret:digit,time:now}
        if(writing){const own=eventAt(staff,voice,tick);slot=Math.min(stateData.end,tick+(own ? own.ticks:stride))}
    }
    readonly property bool slashed: !!selected && lookOf("slash")!=="none"
    // Der zuletzt vorgehörte Einsatz ist ein eben geschriebener Schrägstrich.
    property bool muteSlash: false
    readonly property string muteText: board ? qsTr("Noch stumm. Mit K setzt du ein Akkordsymbol darüber, dann klingt der Schlag."):""
    // Schreibt einen Schrägstrich mit dem gewählten Wert. Ohne Schreibmodus
    // werden gewählte Noten zu Schrägstrichen und wieder zu Noten.
    function strum() {
        if(proof)return
        if(kit){fail(qsTr("Schrägstriche stehen in Zeilen mit Tonhöhen."));return}
        const own=eventAt(staff,voice,slot), notes=!!own && own.pitches.length>0
        if(!writing && (notes || many || rangeEnd>slot)){dress("slash",{slash:lookOf("slash")==="none" ? "rhythm":"none"});return}
        if(slot>=stateData.end){fail(qsTr("Ende des Stücks"));return}
        const tick=slot, keep=notes || !!own && own.triplet
        if(!send({op:"strum",staff:staff,voice:voice,slot:tick,length:keep ? own.length:length,dotted:keep ? own.dotted:dotted,tuplet:!keep && triplet ? ratio:null}))return
        muteSlash=preview
        if(preview && velinBridge.play(tick,1,staff))warning=muteText
        if(writing){const now=eventAt(staff,voice,tick);slot=Math.min(stateData.end,tick+(now ? now.ticks:stride))}
        keepVisible()
    }
    function shiftString(by) {
        if(chosenPitch===null){fail(qsTr("Wähle zuerst eine Note."));return}
        if(send({op:"string",staff:staff,voice:voice,slot:slot,pitch:chosenPitch,by:by}) && chosenPlace)stringAt=chosenPlace[0]
    }
    // Tasten einer Tabulatur. Was hier nicht steht, wirkt wie überall.
    function fretKey(event) {
        const key=event.key, shift=event.modifiers & Qt.ShiftModifier
        if(key>=Qt.Key_0 && key<=Qt.Key_9 && !shift)typeFret(key-Qt.Key_0)
        else if(key===Qt.Key_Up || key===Qt.Key_Down){
            const by=key===Qt.Key_Up ? -1:1
            if(writing){
                // Mit der Umschalttaste kommt die nächste Saite zum selben Griff.
                if(shift && fretted){slot=fretted.slot;stringAt=fretted.string;fretted=null}
                pickString(by)
            } else if(shift)shiftString(by)
            else return false
        }
        else if(writing && (key===Qt.Key_Plus || key===Qt.Key_Minus))length=Math.max(-6,Math.min(0,length+(key===Qt.Key_Plus ? 1:-1)))
        else return false
        return true
    }
    // Eigene Linienarten, in allen Stücken verfügbar.
    property var ownRules: []
    // Eigene Layouts mit Namen, sie gelten für alle Partituren.
    property var ownLayouts: []
    function middleOf(l,bar) {
        const own=(stateData.bars[bar].clefs || [])[l]
        return own ? own.middle:frame.staves[l].middle
    }
    readonly property var clefs: [[qsTr("Violinschlüssel"),"violin"],[qsTr("Violinschlüssel, 8 tiefer"),"violin 8 tiefer"],[qsTr("Violinschlüssel, 8 höher"),"violin 8 höher"],[qsTr("Violinschlüssel, 15 höher"),"violin 15 höher"],
        [qsTr("Bassschlüssel"),"bass"],[qsTr("Bassschlüssel, 8 tiefer"),"bass 8 tiefer"],[qsTr("Bassschlüssel, 8 höher"),"bass 8 höher"],[qsTr("Altschlüssel"),"alt"],[qsTr("Tenorschlüssel"),"tenor"],
        [qsTr("Sopranschlüssel"),"sopran"],[qsTr("Mezzosopranschlüssel"),"mezzosopran"],[qsTr("Baritonschlüssel"),"bariton"],[qsTr("Französischer Violinschlüssel"),"französisch"],[qsTr("Schlagzeugschlüssel"),"schlagzeug"]]
    function setClef(name) {
        // Ein Tabulaturschlüssel braucht eine Tabulatur, die er gleich mitbringt.
        if(/^ *tabulatur/.test(name) && !strung){
            command("tabulatur")
            if(!strung || name.trim()==="tabulatur")return !warning
        }
        if(many){
            const first={}
            for(const l of lanes(false))first[l.staff]=Math.min(first[l.staff] ?? l.slot,l.slot)
            const list=Object.keys(first).map(l=>({op:"clef",staff:Number(l),slot:first[l],text:name}))
            if(list.length)return sendAll(list,true)
        }
        return send({op:"clef",staff:staff,slot:slot,text:name})
    }
    // Ein Auszug fasst leere Takte zusammen, beim Schreiben stehen sie einzeln.
    property bool restsSingle: false
    readonly property bool gathers: !!frame.gathers && !restsSingle
    function unfold(change) { if(gathers)send(Object.assign({op:"unfold"},change)) }
    // Schreibt über die gewählten Takte das Zeichen für ihre Vorgänger.
    function repeatBars(bars) {
        const own=picked.length && pickedRegion() || region(), hold=slot
        if(!send({op:"again",staff:own.staff,to:own.to,slot:own.slot,end:own.end,bars:bars}))return false
        slot=hold
        warning=bars===0 ? qsTr("Taktwiederholung entfernt."):bars===1 ? qsTr("Wiederholt den Takt davor."):root.fill(qsTr("Wiederholt die %1 Takte davor."),(bars===2 ? qsTr("zwei"):qsTr("vier")))
        return true
    }
    function breakRest() {
        if(!gathers){fail(qsTr("Mehrtaktpausen gibt es nur im Auszug."));return false}
        return send({op:"restbreak",staff:staff,slot:slot})
    }
    // Ansichten ohne Seiten: eine Endloszeile oder fließende Zeilen.
    readonly property bool seamless: !!frame.endless || !!frame.flow
    // Breite fließender Zeilen in Einheiten, sie folgt Fenster und Größe.
    readonly property int flowWidth: viewMode===4 ? Math.max(600,Math.floor((area.width-48)/(zoom*sheetPage.size/100))):0
    onFlowWidthChanged: if(flowWidth && frame.flow && frame.flow!==flowWidth)flowTimer.restart()
    Timer { id:flowTimer; interval:40; onTriggered:if(root.flowWidth && root.frame.flow!==root.flowWidth){
        // Nach dem neuen Umbruch steht die gewählte Stelle, wo sie stand.
        const at=Math.min(root.stateData.end-1,root.slot), y=root.seatOf(at,root.staff)
        root.send(root.lensOf(root.frame.part,root.frame.written))
        if(y>=0 && y<=area.height)root.seat(at,root.staff,y)
        Qt.callLater(root.keepVisible)
    } }
    // Seiten nebeneinander, 0 stellt alle in eine Reihe.
    property int pagesAcross: 1
    // Anordnung vor dem Überblick über alle Seiten, sonst -1.
    property int gridFrom: -1
    property bool gridding: false
    readonly property real leastZoom: 0.05
    onPagesAcrossChanged: {if(!gridding)gridFrom=-1;Qt.callLater(keepVisible)}
    // Eine gesperrte Zeile, für die der Platz nicht reicht.
    readonly property int brokenLock: seamless ? -1:stateData.bars.findIndex((b,i)=>i>0 && b.wrap==="keep" && b.first)
    onBrokenLockChanged: if(brokenLock>0)Qt.callLater(()=>{if(brokenLock>0)warning=root.fill(qsTr("Die gesperrte Zeile ist zu eng und bricht vor Takt %1 um. Kleinere Noten schaffen Platz (/seite)."),(stateData.bars[brokenLock].number || brokenLock+1))})
    function lensOf(part,written) { return {op:"lens",part:part,written:written,single:restsSingle,endless:viewMode===3,flow:viewMode===4 ? flowWidth:null} }
    // Die Fensterknöpfe stehen in der obersten Leiste. Im Vollbild gibt es
    // keine, dann rückt sie wieder an den Rand.
    property real knobs: 0
    readonly property real knobsShown: visibility===Window.FullScreen ? 0:knobs
    readonly property bool unsaved: !!stateData.dirty
    onUnsavedChanged: velinBridge.edited(root,unsaved)
    // Vollbild und zurück zum vorigen Fenstermaß.
    property var windowed: null
    function toggleFull() {
        if(visibility===Window.FullScreen){visibility=windowed.maximized ? Window.Maximized:Window.Windowed;return}
        windowed={x:x,y:y,width:width,height:height,maximized:visibility===Window.Maximized}
        visibility=Window.FullScreen
    }
    onVisibilityChanged: root.settleWindow()
    function settleWindow() {
        if(visibility===Window.Windowed && windowed && !windowed.maximized && (width!==windowed.width || height!==windowed.height)){
            x=windowed.x; y=windowed.y; width=windowed.width; height=windowed.height
        }
        Qt.callLater(keepVisible)
    }
    function look(part,written) {
        const from=line, others=frame.part===null
        if(!send(lensOf(part,written)))return false
        const here=frame.staves.findIndex(s=>s.instrument===from.instrument && s.part===from.part)
        if(here>=0){if(here!==staff)staff=here}
        else {staff=0;step=line.home}
        if(frame.part?.voice)voice=0
        if(others!==(frame.part===null))area.contentY=0
        Qt.callLater(keepVisible)
        return true
    }
    // Die Zeile am Cursor fehlt in diesem System.
    readonly property bool veiled: placeOf(activeRow).hidden.includes(staff)
    function toggleSparing() { return send({op:"paging",sparing:sheetPage.sparing ? 0:1}) }
    function partNames() { return JSON.parse(velinBridge.request('{"op":"instruments"}')).instruments.map(i=>i.name) }
    // Erster Takt jedes Systems.
    readonly property var systems: stateData.bars.reduce((list,bar,i)=>{if(bar.first)list.push(i);return list},[])
    readonly property int pages: 1+placeOf(stateData.systems.length-1).page
    // Seite, erste und letzte Mittellinie eines Systems, wie der Kern sie setzt.
    function placeOf(row) {
        const list=stateData.systems, s=list[Math.max(0,Math.min(row,list.length-1))]
        return {page:s[0],lines:s[1],top:s[1][0],height:s[1][s[1].length-1]-s[1][0],hidden:s[2] || []}
    }
    // Nächstgelegenes System einer Seite.
    function rowNear(page,y) {
        let best=-1, least=Infinity
        stateData.systems.forEach((s,row)=>{
            if(s[0]!==page)return
            const away=Math.max(s[1][0]-y,y-s[1][s[1].length-1],0)
            if(away<least){best=row;least=away}
        })
        return best
    }
    function rowStart(row) { return row<systems.length ? barStart(systems[row]):stateData.end }
    function refreshPaper() {velinBridge.appearance(stateData.title,stateData.author,darkPaper)}
    onViewModeChanged: {
        if(proof) {propertiesOpen=false; layoutOpen=false; writing=false; stopPlayback()}
        if(!!frame.endless!==(viewMode===3) || !!frame.flow!==(viewMode===4))send(lensOf(frame.part,frame.written))
        refreshPaper()
        area.forceActiveFocus()
        Qt.callLater(keepVisible)
    }
    onActiveRowChanged: if(viewMode===1)Qt.callLater(keepVisible)
    // Ansicht vor der Druckprobe und vor der Endloszeile, dorthin geht es zurück.
    property var proofFrom: ({view:0})
    property int flowFrom: 0
    /// Ob die Partitur zuletzt geschrieben oder klingend zu sehen war.
    property bool scoreWritten: false
    /// Während eines Wechsels bleibt die gesehene Stelle, wo sie ist.
    property bool holding: false
    // Was gerade zu sehen ist: die gespielte oder gewählte Stelle, sonst die
    // Mitte des Fensters.
    function sight() {
        const at=(t,l)=>({slot:t,staff:l,id:frame.staves[l].id,x:sheet.x+sheet.unit*sheet.xPos(t)-area.contentX,y:seatOf(t,l)})
        const own=at(playing ? Math.max(0,playingSlot):Math.min(stateData.end-1,slot),Math.min(staff,frame.staves.length-1))
        if(own.x>=0 && own.x<=area.width && own.y>=0 && own.y<=area.height)return own
        const x=area.contentX+area.width/2-sheet.x, y=area.contentY+area.height/2-sheet.y
        const mid=sheet.slotAt(x,y,-1)
        if(mid<0)return own
        const t=Math.min(stateData.end-1,mid)
        let line=0
        for(let l=1;l<frame.staves.length;++l)if(Math.abs(sheet.yPos(t,l)*sheet.unit-y)<Math.abs(sheet.yPos(t,line)*sheet.unit-y))line=l
        return at(t,line)
    }
    function settle(seen) {
        if(area.width<=0 || area.height<=0)return
        const line=Math.max(0,frame.staves.findIndex(l=>l.id===seen.id))
        const inside=(v,size)=>Math.max(60,Math.min(Math.max(60,size-90),v))
        area.contentX=Math.max(0,Math.min(area.contentWidth-area.width,sheet.x+sheet.unit*sheet.xPos(seen.slot)-inside(seen.x,area.width)))
        seat(seen.slot,line,inside(seen.y,area.height))
        area.updateViewport()
    }
    // Zwischen Partitur und Stimmen bleiben Zoom und Stelle: Der Strich, sonst
    // die gewählte oder mittlere Stelle, steht danach genau dort, wo er war.
    /// Wie der letzte Wechsel das Blatt hinterließ.
    property var lastSeat: null
    /// Lage der Partitur, als sie ging. Gilt, bis jemand selbst weiterblättert.
    property var scoreSeat: null
    function untouched() {
        if(!lastSeat || lastSeat.playing!==playing)return false
        if(playing)return !roaming
        return lastSeat.slot===slot && Math.abs(lastSeat.left-area.contentX)<1 && Math.abs(lastSeat.top-area.contentY)<1 && Math.abs(sheet.unit/lastSeat.unit-1)<0.003
    }
    function anchor() {
        const calm=untouched(), last=Math.min(staff,frame.staves.length-1)
        let own=null
        if(playing){
            const at=Math.max(0,playingAt), x=sheet.x+sheet.unit*sheet.flow(at)-area.contentX, top=seatOf(at,0), high=placeOf(rowOf(Math.floor(at))).height*sheet.unit
            if(x>=0 && x<=area.width && top+high>=0 && top<=area.height)own={slot:at,x:x,flow:true}
        }
        else if(calm)own={slot:lastSeat.at,x:lastSeat.x}
        if(!own){const seen=sight();own={slot:seen.slot,x:seen.x,staff:seen.staff}}
        const lines={}
        frame.staves.forEach((l,i)=>{if(!(l.id in lines))lines[l.id]=seatOf(own.slot,i)})
        own.y=seatOf(own.slot,own.staff ?? last)
        own.lines=lines; own.score=frame.part===null
        own.unit=calm && Math.abs(sheet.unit/lastSeat.unit-1)<0.003 ? lastSeat.unit:sheet.unit
        if(own.score)scoreSeat={y:seatOf(own.slot,0),zoom:zoom}
        else if(!calm)scoreSeat=null
        return own
    }
    function seatAgain(own) {
        if(area.width<=0 || area.height<=0)return
        // Gleich große Noten, auch wenn die Stimme größer gesetzt ist.
        const share=own.unit/sheet.unit, back=frame.part===null && !own.score ? scoreSeat:null
        if(Math.abs(share-1)>0.003)zoom=Math.max(leastZoom,Math.min(4,zoom*share))
        if(back && Math.abs(back.zoom/zoom-1)<0.003)zoom=back.zoom
        const at=Math.floor(own.slot), unit=sheet.unit
        const clamp=(v,size,span,before,after)=>Math.max(-before,Math.min(Math.max(0,size-span)+after,v))
        let line=frame.staves.findIndex(l=>l.id in own.lines), y=line<0 ? own.y:own.lines[frame.staves[line].id]
        if(line<0)line=0
        if(back){line=0;y=back.y}
        else y=Math.max(70,Math.min(Math.max(70,area.height-110),y))
        // Beim Abspielen gehört das ganze System ins Bild, wenn es passt.
        if(playing && !roaming){
            const high=placeOf(rowOf(at)).height*unit, top=y-(seatOf(at,line)-seatOf(at,0)), edge=40*unit
            if(high+2*edge<=area.height)y+=Math.max(edge,Math.min(area.height-high-edge,top))-top
        }
        area.contentX=clamp(sheet.x+unit*(own.flow ? sheet.flow(own.slot):sheet.xPos(at))-own.x,area.contentWidth,area.width,area.leftMargin,area.rightMargin)
        area.contentY=clamp(area.contentY+seatOf(at,line)-y,area.contentHeight,area.height,area.topMargin,area.bottomMargin)
        if(playing){followedRow=rowOf(at);steady(own.slot)}
        lastSeat={at:own.slot,x:own.x,y:seatOf(at,line),slot:slot,left:area.contentX,top:area.contentY,unit:own.unit,playing:playing}
        area.updateViewport()
    }
    // Wechselt, was das Blatt zeigt. Das alte Bild geht, das neue kommt.
    // `kind`: flow, print oder part, `way` die Richtung. Stimmen wechseln ohne
    // altes Bild.
    // Bis das alte Bild da ist, wartet der Wechsel. Die nächste Taste zieht ihn
    // vor, damit sie schon die neue Ansicht trifft.
    property var awaited: null
    function hasten() { const own=awaited; awaited=null; if(own)own() }
    function swap(kind,way,change) {
        hasten()
        const now=()=>{
            slideRide.stop()
            const part=kind==="part", seen=part ? anchor():sight(), free=idle
            const put=()=>{if(part)seatAgain(seen);else settle(seen)}
            holding=true
            change()
            idle=free
            put()
            // Leisten und Umbruch melden sich erst danach.
            Qt.callLater(()=>Qt.callLater(()=>{put();holding=false}))
            area.forceActiveFocus()
        }
        turning.complete()
        // Zwischen den Stimmen wartet nichts auf ein Bild: Das neue Blatt ist
        // sofort da und rastet um die gehaltene Stelle ein.
        if(kind==="part"){now();if(!reduce && ready)snapIn.restart();return}
        awaited=now
        if(reduce || !ready || !area.grabToImage(shot=>{
            if(awaited!==now)return
            formerSheet.kind=kind; formerSheet.way=way
            formerSheet.x=area.x; formerSheet.y=area.y; formerSheet.width=area.width; formerSheet.height=area.height
            turnShot.source=shot.url; formerSheet.shot=shot
            hasten()
            turning.restart()
        }))hasten()
    }
    function sayView(text) { viewLabel.say(text); area.tell(text) }
    function showView(mode) {
        if(mode===viewMode)return
        swap(mode===2 || viewMode===2 ? "print":"flow",mode===2 || mode===3 ? 1:-1,()=>{
            if(mode===viewMode)return
            // Der Umbruch löst sonst die Auswahl.
            const own={block:block,picked:picked,end:rangeEnd,part:chosenPart}
            if(mode===2)proofFrom={view:viewMode,properties:propertiesOpen,layout:layoutOpen}
            else if(mode===3){if(viewMode!==2)flowFrom=viewMode;layoutOpen=false}
            const back=viewMode===2 && mode===proofFrom.view ? proofFrom:null
            viewMode=mode
            rangeEnd=own.end;block=own.block;picked=own.picked;chosenPart=own.part
            if(back){propertiesOpen=!!back.properties;layoutOpen=!!back.layout}
            sayView([qsTr("Seite"),qsTr("Fokus"),qsTr("Druckprobe"),qsTr("Fortlaufend"),qsTr("Fließend")][mode])
        })
    }
    function toggleFlow() { showView(viewMode===3 ? flowFrom:3) }
    function toggleProof() { showView(proof ? proofFrom.view:2) }
    // Partitur, erste bis letzte Stimme und wieder von vorn.
    function nextLens(by) {
        swap("part",by,()=>{
            const names=partNames(), many=names.length+1, part=frame.part
            if(part===null)scoreWritten=frame.written
            const at=part===null ? -1:typeof part==="number" ? part:by>0 ? Math.max(...part.parts):Math.min(...part.parts)
            const next=(at+1+by+many)%many-1
            chosenPart=""
            if(look(next<0 ? null:next,next<0 ? scoreWritten:true))sayView(next<0 ? qsTr("Partitur"):names[next]+"   ·   "+root.fill(qsTr("%1 von %2"),next+1,names.length))
        })
    }
    // Was `F` und `Tab` als Nächstes zeigen dürften, setzt der Kern schon
    // einmal, kurz nach dem letzten Wechsel oder der letzten Änderung.
    function foresee() {
        if(!ready || writing || recording)return
        const many=partNames().length+1, part=frame.part, written=part===null ? frame.written:scoreWritten
        const at=part===null ? -1:typeof part==="number" ? part:Math.max(...part.parts)
        const other=by=>{const next=(at+1+by+many)%many-1;return lensOf(next<0 ? null:next,next<0 ? written:true)}
        const turned=Object.assign(lensOf(part,frame.written),{endless:viewMode!==3,flow:viewMode===3 && flowFrom===4 ? flowWidth:null})
        velinBridge.request(JSON.stringify({op:"foresee",views:[other(1),turned,other(-1),other(2)]}))
        fetching.start()
    }
    Timer { id: aheadTimer; objectName: "aheadTimer"; interval: 700; onTriggered: root.foresee() }
    // Fertiges kommt in kleinen Schritten herüber, nie mitten im Übergang.
    property var brewing: null
    Timer {
        id: fetching
        objectName: "fetching"
        interval: 30; repeat: true
        onTriggered: {
            if(turning.running)return
            const own=root.brewing
            if(own){
                const key=["","bars","events"][own.step]
                if(key)own.state[key]=JSON.parse(own.texts[own.step])
                else own.state=JSON.parse(own.texts[0])
                if(++own.step<3)return
                root.brewing=null
                root.former=root.former.concat([own.state]).slice(-12)
                return
            }
            const got=velinBridge.foreseen()
            if(got.length===4)root.brewing={step:0,state:null,texts:got.slice(1)}
            else if(!JSON.parse(got[0]).pending)stop()
        }
    }
    // Tasten, die zwischen Ansichten und Stimmen wechseln.
    function viewKey(event) {
        const id={[Qt.Key_F]:"viewFlow",[Qt.Key_P]:"viewPrint",[Qt.Key_Tab]:"lensNext",[Qt.Key_Backtab]:"lensBack"}[event.key]
        if(!id || !keeps(id) || spelt && (event.key===Qt.Key_F || kit && event.key===Qt.Key_P && kit.pads.some(p=>p.letter==="P")))return false
        if((event.modifiers & Qt.ShiftModifier) && event.key!==Qt.Key_Backtab)return false
        // Eine Aufnahme behält ihr Blatt.
        if(!event.isAutoRepeat && !recording)perform(id)
        return true
    }
    onPropertiesOpenChanged: Qt.callLater(keepVisible)
    readonly property color ink: strong ? (dark ? "#ffffff":"#000000"):dark ? "#f6f6f6" : "#191919"
    readonly property color muted: strong ? (dark ? "#ededed":"#2b2b2b"):dark ? "#c6c6c6" : "#575757"
    readonly property color surface: strong ? (dark ? "#000000":"#ffffff"):dark ? "#222222" : "#f8f8f8"
    readonly property color separator: strong ? (dark ? "#dcdcdc":"#3c3c3c"):dark ? "#404040" : "#dadada"
    readonly property color paper: strong ? surface:dark ? "#303030" : "#ffffff"
    // Fläche hinter Schrift, etwa für den gewählten Eintrag einer Liste.
    readonly property color band: strong ? (dark ? "#4a4a4a":"#c4c4c4"):separator
    // Farben auf dem Blatt richten sich nach dem Papier.
    readonly property color sheetInk: darkPaper ? "#f6f6f6" : "#191919"
    readonly property color sheetPaper: darkPaper ? "#303030" : "#ffffff"
    property var stateData: ({events:[],marks:[],bars:[],end:1536,author:"", title:qsTr("Ohne Titel"),
        systems:[[0,[205]]],frame:{page:{width:1120,height:1584,right:1040,mm:[210,297],paper:"A4",size:100,margin:15},part:null,written:false,left:[80,80],staves:[{y:0,middle:6,home:0,part:0,parts:1,name:"",instrument:0}]}})
    readonly property string name: stateData.path ? fileName(stateData.path) : stateData.title
    function fileName(path) { return path.split("/").pop().replace(/\.velin$/i,"") }
    // Zuletzt geöffnete oder gesicherte Stücke, das neueste zuerst.
    property var recent: []
    readonly property string filePath: stateData.path || ""
    onFilePathChanged: if(filePath)recent=[filePath].concat(recent.filter(p=>p!==filePath)).slice(0,10)
    property bool writing: false
    property bool propertiesOpen: false
    property bool layoutOpen: false
    readonly property var selected: nothing ? undefined:eventAt(staff,voice,slot)
    readonly property var chosenPitch: selected && selected.pitches.length
        ? selected.pitches.reduce((a,b)=>Math.abs(a-step)<=Math.abs(b-step)?a:b) : null
    // Platz des gewählten Tons im Akkord. Er unterscheidet gleiche Töne.
    property int headAt: -1
    function headOf(e,goal) {
        const near=e.pitches.reduce((a,b)=>Math.abs(b-goal)<Math.abs(a-goal) ? b:a)
        return e.pitches[headAt]===near ? headAt:e.pitches.indexOf(near)
    }
    readonly property int chosenHead: chosenPitch===null ? -1:headOf(selected,chosenPitch)
    // Der wievielte gleiche Kopf auf dem Blatt gemeint ist, -1 ohne gleiche.
    function rankOf(e,i) {
        const own=stepOf(e,i), equal=e.pitches.map((p,j)=>j).filter(j=>stepOf(e,j)===own)
        return own===127 || equal.length<2 ? -1:equal.indexOf(i)
    }
    function moveNote(delta) { nudge(delta<0,false,delta) }
    // Derselbe Ton noch einmal daneben, wie im Chorsatz für zwei Stimmen.
    function unison() {
        const own=signed
        if(!own || rangeEnd>slot || many){fail(qsTr("Wähle zuerst einen einzelnen Ton."));return}
        const tone=own.pitches.reduce((a,b)=>Math.abs(b-step)<Math.abs(a-step) ? b:a)
        if(!send({op:"unison",staff:staff,voice:voice,slot:own.slot,pitch:tone}))return
        step=tone
        if(writing)placed={staff:staff,voice:voice,slot:own.slot,next:slot,chord:false}
        // Gewählt ist danach der neue Kopf.
        headAt=eventAt(staff,voice,own.slot).pitches.lastIndexOf(tone)
        if(preview)warning=velinBridge.play(own.slot,1,staff)
    }
    // Ein gehaltener Ton löst sich aus seiner Bindung und bewegt sich allein.
    function partNote(delta) {
        if(chosenPitch===null || rangeEnd>slot || many){fail(qsTr("Wähle zuerst einen einzelnen Ton."));return}
        const goal=chosenPitch+delta
        if(!send({op:"nudge",staff:staff,voice:voice,slot:slot,last:slot,pitch:chosenPitch,head:chosenHead,steps:delta,down:delta<0,alone:true}))return
        step=goal
        keepVisible()
        if(preview)warning=velinBridge.play(slot,1,staff)
    }
    property var accidental: null
    // Eine gewählte Verzierung mit Nebennote: ihr gilt ein Vorzeichen.
    readonly property string chosenGrace: signChosen ? nearSigns.find(n=>chosenPart.split("/")[4].split(" ")[0]===n) || "":""
    // Setzt ein Vorzeichen von Hand vor jede gewählte Note, auch wo es sich
    // sonst von selbst versteht. Noch einmal gewählt steht es wieder nur, wo
    // es nötig ist. Über einem Triller gilt es der Nebennote.
    function setSign(value) {
        if(chosenGrace){
            const name=chosenGrace, part=chosenPart, to=name+" "+["bb","b","n","#","x"][value+2]
            if(!sign(to))return
            // Dasselbe noch einmal lässt den Triller ohne Vorzeichen.
            if(!hasSign(name))sign(name)
            chosenPart=part
            return
        }
        if(!several && (writing || chosenPitch===null)){alter(value);return}
        const only=picked.length ? lanesOf(true,true):[]
        const all=(several ? chosenEvents():[selected]).reduce((all,e)=>{
            const own=only.filter(l=>l.staff===e.staff && l.voice===e.voice && l.slot===e.slot).map(l=>l.pitch)
            const tones=!several ? [chosenPitch]:own.length && own.every(p=>p!==undefined && p!==null) ? own:e.pitches
            return all.concat([...new Set(tones)].map(p=>{
                const i=e.pitches.indexOf(p), head=e.look && e.look.heads ? e.look.heads[i]:null
                return {event:e,pitch:p,alter:e.alterations[i],shown:!!head && head.sign==="show"}
            }))
        },[])
        const again=all.length>0 && all.every(h=>h.alter===value && h.shown)
        const list=[]
        for(const h of all){
            const at={staff:h.event.staff,voice:h.event.voice,slot:h.event.slot,pitch:h.pitch}
            if(h.alter!==value)list.push(Object.assign({op:"move",delta:0,alter:value},at))
            if(h.shown===again)list.push(Object.assign({op:"look",action:"sign",sign:again ? "auto":"show"},at))
        }
        if(list.length)sendAll(list)
    }
    function alter(value) {
        if(chosenGrace){setSign(value);return}
        if(several){
            const only=picked.length ? lanesOf(true,true):[]
            const list=chosenEvents().reduce((all,e)=>{
                const own=only.filter(l=>l.staff===e.staff && l.voice===e.voice && l.slot===e.slot).map(l=>l.pitch)
                const tones=own.length && own.every(p=>p!==undefined && p!==null) ? own:e.pitches
                return all.concat([...new Set(tones)].map(p=>({op:"move",staff:e.staff,voice:e.voice,slot:e.slot,pitch:p,delta:0,alter:value})))
            },[])
            sendAll(list,true)
            return
        }
        if(writing || chosenPitch===null) { writing=true; accidental=accidental===value ? null:value }
        else send({op:"move",staff:staff,voice:voice,slot:slot,pitch:chosenPitch,delta:0,alter:value})
    }
    function region() { return block ? {staff:block.from,to:block.to,slot:block.slot,end:block.end}:{staff:staff,to:staff,slot:slot,end:rangeStop || slot+spanAt(staff,voice,slot)} }
    // Dauer dessen, was hier beginnt. Pausen, die nur eine Lücke füllen, stehen
    // nicht unter den Einsätzen. Ist hier nichts, gilt der gewählte Wert.
    function spanAt(l,v,t) {
        const own=eventAt(l,v,t), rest=own || t>=stateData.end ? []:velinBridge.restAt(l,v,t)
        if(own)return own.ticks
        if(!rest.length)return value
        const r=restValue(t,rest[0],rest[1])
        return whole*(2-Math.pow(2,-r.dotted))*Math.pow(2,r.length)
    }
    // Alles, was zwischen Anfang und Ende der Auswahl steht, auch Zeichen. Was
    // für die ganze Partitur gilt, etwa das Tempo, gehört nicht dazu.
    function marksInside() {
        if(picked.length || !block && rangeEnd<=slot)return []
        const r=region(), classes={lyric:"lyric",dynamic:"dynamic",hairpin:"dynamic",expression:"dynamic",chord:"chord",grip:"chord",text:"text",analysis:"text",figures:"text",line:"text"}
        const mine=v=>block ? !skip.includes("voice"+(v+1)):v===voice
        return stateData.marks.filter(m=>!m.all && m.staff>=r.staff && m.staff<=r.to && m.slot>=r.slot && m.slot<r.end && !(m.end>r.end)
            && !["tempo","gradual","mark","volta","jump","movement"].includes(m.kind) && !skip.includes(classes[m.kind] || "sign") && (typeof m.voice!=="number" || mine(m.voice)))
    }
    readonly property var insideParts: {
        const marks=marksInside().map(m=>"mark/"+m.id)
        if(picked.length || !block && rangeEnd<=slot || skip.includes("sign"))return marks
        const r=region(), mine=v=>block ? !skip.includes("voice"+(v+1)):v===voice
        for(const e of stateData.events)
            if(e.tokens && e.staff>=r.staff && e.staff<=r.to && e.slot>=r.slot && e.slot<r.end && mine(e.voice))
                for(const t of e.tokens)marks.push(["sign",e.staff,e.voice,e.slot,t[0]].join("/"))
        return marks
    }
    // Ein Bereich gilt nur seiner Stimme, ein Block allen.
    function skipped() { return block || skip.includes("voice"+(voice+1)) ? skip:skip.concat([0,1,2,3].filter(v=>v!==voice).map(v=>"voice"+(v+1))) }
    // ⇧-Klick: alles von der gewählten Note bis hierher. Klingen dort weitere
    // Stimmen, kommen sie mit.
    function reachTo(pos) {
        const lane=stateData.events.filter(e=>e.staff===pos.staff && e.voice===pos.voice)
        const at=eventAt(pos.staff,pos.voice,pos.slot) || lane.filter(e=>e.slot<=pos.slot && e.slot+e.ticks>pos.slot)[0]
        const own=selected, there=at ? at.slot:pos.slot
        const from=Math.min(slot,there), end=Math.min(stateData.end,Math.max(there+(at ? at.ticks:spanAt(pos.staff,pos.voice,there)),slot+spanAt(staff,voice,slot)))
        const others=stateData.events.some(e=>e.staff===staff && e.voice!==voice && e.pitches.length && e.slot<end && e.slot+e.ticks>from)
        if(!at || !own || others || pos.voice!==voice){blockTo(staff,from,end);return}
        const last=Math.max(slot,there)
        release()
        slot=from
        rangeEnd=last
    }
    // Direkt dahinter noch einmal. Was dort steht, weicht. Texte, Übemarken und
    // Dynamik kommen nur mit, wenn alles gewünscht ist.
    function doubleUp(whole) {
        if(partMark && partMark.kind==="again"){
            const m=partMark
            if(!send({op:"again",staff:m.staff,slot:m.end,bars:Number(m.value)}))return
            staff=m.staff; slot=m.end
            const next=stateData.marks.find(n=>n.kind==="again" && n.staff===m.staff && n.slot===m.end)
            chosenPart=next ? "mark/"+next.id:""
            return
        }
        const some=picked.length ? pickedRegion():null
        if(chosenPart || picked.length && !some){fail(qsTr("Wähle Noten oder einen Bereich zum Duplizieren."));return}
        if(some){
            // Einzeln Gewähltes steht danach dahinter und ist dort wieder gewählt.
            const span=some.end-some.slot, names=[...new Set(some.only.map(o=>["note",o[0],o[1],o[2]+span].join("/")))]
            if(!send(Object.assign({op:"block",action:"double",whole:!!whole,skip:whole ? skip:skip.concat(["words"])},some)))return
            writing=false
            slot=some.only.reduce((a,o)=>o[0]===staff && o[1]===voice ? Math.min(a,o[2]):a,Infinity)<Infinity ? some.only.filter(o=>o[0]===staff && o[1]===voice).reduce((a,o)=>Math.min(a,o[2]),Infinity)+span:some.end
            picked=names
            keepVisible()
            return
        }
        const r=region(), span=r.end-r.slot, hold=block, last=rangeEnd
        if(!block && !selected && rangeEnd<=slot){fail(qsTr("Wähle eine Note oder Pause."));return}
        if(!send(Object.assign({op:"block",action:"double",whole:!!whole,skip:whole ? skipped():skipped().concat(["words"])},r)))return
        writing=false
        if(hold){
            slot=r.end
            blockTo(r.to,r.end,r.end+span)
            block={from:r.staff,to:r.to,slot:r.end,end:r.end+span}
        }else{
            slot=r.end
            rangeEnd=last>r.slot ? last+span:-1
        }
        keepVisible()
    }
    function takeBlock(action) {
        const own=picked.length ? pickedRegion():null, names=picked
        if(picked.length){
            if(!own){fail(qsTr("Wähle auch Noten, dann kommt alles zusammen mit."));return}
            if(!send(Object.assign({op:"block",action:action,skip:skip},own)))return
            if(action==="copy")picked=names
        }
        const hold=block, end=rangeEnd, only=skip.includes("voice"+(voice+1)) || hold ? skip:skip.concat([0,1,2,3].filter(v=>v!==voice).map(v=>"voice"+(v+1)))
        if(!own && !send(Object.assign({op:"block",action:action,skip:only},region())))return
        if(action==="copy"){block=hold;rangeEnd=end}
        const n=stateData.clip.count
        warning=(n===1 ? qsTr("1 Einsatz"):root.fill(qsTr("%1 Einsätze"),n))+(stateData.clip.staves>1 ? root.fill(qsTr(" aus %1 Zeilen"),stateData.clip.staves):"")+(action==="copy" ? qsTr(" kopiert"):qsTr(" ausgeschnitten"))
    }
    // Gewählte Zeichen ohne Noten kommen allein in die Zwischenablage.
    readonly property var loose: chosenPart ? [chosenPart]:picked.every(n=>/^(mark|sign|grace)\//.test(n)) ? picked:[]
    function copySigns() {
        const small=chosenPart ? []:gracesPicked(), ids=loose.filter(n=>!n.startsWith("grace/")).map(markId)
        if(ids.some(id=>!id)){warning=root.fill(qsTr("„%1“ gehört zum Satz und lässt sich nicht kopieren."),partName);return false}
        const name=chosenPart ? partName:ids.length ? root.fill(qsTr("%1 Zeichen"),ids.length+small.length):small.length===1 ? qsTr("Vorschlag"):qsTr("Vorschläge"), hold=[chosenPart,picked]
        if(!send({op:"lift",ids:ids,graces:small}))return false
        chosenPart=hold[0];picked=hold[1]
        warning=root.fill(qsTr("%1 kopiert   ·   Noten wählen und ⌘V"),name)
        return true
    }
    function pasteSigns() {
        const all=()=>JSON.stringify([stateData.marks.map(m=>m.id),stateData.events.map(e=>[e.signs,e.fingers,e.grace])]), before=all()
        chosenPart=""
        // Ein gewählter Vorschlag meint die Note, zu der er gehört.
        const small={}
        for(const g of gracesPicked())small[[g.staff,g.voice,g.slot].join("/")]={staff:g.staff,voice:g.voice,slot:g.slot,last:g.slot}
        const own=lanes(false), list=(own.length ? own:Object.values(small)).map(l=>({op:"stick",staff:l.staff,voice:l.voice,slot:l.slot,last:l.last}))
        // Zeichen und kleine Noten kommen zusammen als ein Schritt an.
        if(!sendAll(list.length ? [{op:"each",list:list}]:[]))return
        const n=stateData.clip.signs, graces=stateData.clip.graces===n
        warning=all()===before ? qsTr("Das steht hier schon."):root.fill(qsTr("%1 eingesetzt"),(graces ? n===1 ? qsTr("Vorschlag"):qsTr("Vorschläge"):n===1 ? qsTr("Zeichen"):root.fill(qsTr("%1 Zeichen"),n)))
        keepVisible()
    }
    function cutNotes() {
        if(loose.length){
            const own=loose, small=chosenPart ? []:gracesPicked().map(g=>Object.assign({op:"grace",remove:true},g))
            if(!copySigns())return
            if(send({op:"each",list:small.concat(own.filter(n=>!n.startsWith("grace/")).map(n=>({op:"remove",id:markId(n)})))})){chosenPart="";picked=[];warning=own.length===1 ? qsTr("Zeichen ausgeschnitten"):root.fill(qsTr("%1 Zeichen ausgeschnitten"),own.length)}
            return
        }
        if(block || picked.length || skip.length || marksInside().length){takeBlock("cut");return}
        if(send({op:"cut",staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd),keep:true})){
            const n=stateData.clip.count
            warning=n===1?qsTr("1 Einsatz ausgeschnitten"):root.fill(qsTr("%1 Einsätze ausgeschnitten"),n)
        }
    }
    // Die Auswahl und die gleich lange Zwischenablage wechseln die Plätze.
    function tradeNotes() {
        takeClip()
        const end=rangeEnd
        if(!send({op:"trade",staff:staff,voice:voice,slot:slot,last:Math.max(slot,end)}))return
        const own=stateData.events.filter(e=>e.staff===staff && e.voice===voice && e.slot>=slot && e.slot<slot+stateData.clip.ticks)
        const last=own.reduce((a,b)=>Math.max(a,b.slot),slot)
        rangeEnd=last>slot ? last:-1
        warning=qsTr("Getauscht. Die bisherigen Noten liegen in der Zwischenablage.")
    }
    // Schneidet die Zeit der Auswahl aus allen Zeilen, der Rest des Takts rückt vor.
    function trimTime() {
        const end=rangeEnd>slot ? rangeStop:slot+spanAt(staff,voice,slot)
        const at=slot
        if(send({op:"trim",staff:staff,voice:voice,slot:at,end:Math.min(stateData.end,end)})){slot=at;keepVisible()}
    }
    // Beim Einschieben nimmt die Rücktaste den Einsatz vor der Marke samt seiner Zeit.
    function closeUp() {
        const own=stateData.events.filter(e=>e.staff===staff && e.voice===voice && (e.slot===slot || e.slot+e.ticks===slot))
        const event=own.find(e=>e.slot<slot) || own[0]
        if(!event){fail(qsTr("Vor der Marke steht nichts."));return}
        if(send({op:"trim",alone:true,staff:staff,voice:voice,slot:event.slot,end:event.slot+event.ticks})){slot=event.slot;keepVisible()}
    }
    // Ort und Inhalt der Marke in Worten, auch für VoiceOver.
    function whereText() {
        if(slot>=stateData.end)return qsTr("Ende des Stücks")
        const b=currentBar, beat=1+(slot-b.start)/pace*(ownMeter || b).denominator/whole
        const names=[qsTr("Longa"),qsTr("Brevis"),qsTr("Ganze"),qsTr("Halbe"),qsTr("Viertel"),qsTr("Achtel"),qsTr("Sechzehntel"),qsTr("Zweiunddreißigstel"),qsTr("Vierundsechzigstel")]
        const what=!selected ? qsTr("frei"):["",qsTr("punktierte "),qsTr("doppelt punktierte ")][selected.dotted]+names[2-selected.length]+" "+(selected.pitches.length ? selected.pitches.map(pitchName).join(" "):qsTr("Pause"))
        return root.fill(qsTr("%1, Schlag %2, Stimme %3, %4, %5"),barTitle(barOf(slot)),(+beat.toFixed(2)).toString().replace(".",qsTr(",")),(voice+1),lineName(staff),what)
    }
    // Tastenbelegung: nur Abweichungen von der Vorgabe, leer heißt ohne Taste.
    property var keymap: ({})
    function keyOf(id) { return keymap[id] ?? (Acts.byId[id] ? Acts.byId[id].key:"") }
    function keeps(id) { return keymap[id]===undefined }
    readonly property var customKeys: Object.keys(keymap).filter(id=>keymap[id] && Acts.byId[id]).map(id=>({id:id,key:keymap[id]}))
    /// Vorgabetasten, die ihr Befehl abgegeben hat.
    readonly property var freed: Object.keys(keymap).filter(id=>Acts.byId[id] && Acts.byId[id].key && Acts.byId[id].key!==keymap[id]).map(id=>Acts.byId[id].key)
    function keyOwner(key,except) { return key ? Acts.all.find(a=>a.id!==except && keyOf(a.id)===key):undefined }
    // Gibt einem Befehl eine Taste. Ein anderer Besitzer gibt sie dabei ab.
    function assignKey(id,key) {
        const next=Object.assign({},keymap), owner=keyOwner(key,id)
        if(owner)next[owner.id]=""
        if(key===Acts.byId[id].key)delete next[id]
        else next[id]=key
        keymap=next
    }
    // Buchstaben der Töne und Tasten zum Bewegen bleiben fest.
    function keyFixed(key) { return /^[A-H]$/.test(key) || /^(Shift\+)?(Left|Right|Up|Down|Tab|Backtab|Return|Enter|Esc|Backspace|Del|PgUp|PgDown|0)$/.test(key) }
    // Vorzeichen einer Tonart, Kreuze positiv. Eigene Reihen haben keine Zahl.
    function fifthsOf(name) {
        const own=Acts.all.find(a=>a.group==="Tonarten" && a.name.split(" oder ").includes(name))
        return own ? Number(own.id.slice(3)):null
    }
    function tip(id,name) {
        const key=keyOf(id)
        return (name || qsTr(Acts.byId[id].name))+(key ? " ("+velinBridge.keyLabel(key)+")":"")
    }
    // Ein getipptes Wort passt zu einer Beschriftung in beiden Sprachen.
    function means(label,typed) {
        const low=typed.toLowerCase()
        return !!low && (label.toLowerCase()===low || label===qsTr(low.charAt(0).toUpperCase()+low.slice(1)))
    }
    // Führt einen Befehl der gemeinsamen Liste aus.
    // Ein Satz mit Lücken: %1 steht für die erste Angabe. Der Satz kommt schon
    // übersetzt an, die Angaben bleiben, wie sie sind.
    function fill(text,...parts) { return text.replace(/%([1-9])/g,(whole,n)=>parts[n-1] ?? "") }
    function perform(id) {
        deedAt=Date.now()
        const own=Acts.byId[id]
        if(!own)return
        if(own.sign){sign(own.go);return}
        if(own.go){command(own.go);return}
        const tuned=/^(key|meter)(.+)$/.exec(id)
        if(tuned){if(tuned[1]==="key")keyDialog.take(id==="keyNone" ? "atonal":own.name.split(" oder ")[0]);else meterDialog.take(tuned[2]);return}
        const numbered=/^(long|voice)([0-9])$/.exec(id)
        if(numbered){if(numbered[1]==="long")selectDuration(Number(numbered[2])-7);else setVoice(Number(numbered[2])-1);return}
        const moved=/^(bar|line|piece)(Back|Next|Start|End)(Add)?$/.exec(id)
        if(moved){leap(moved[1],["Next","End"].includes(moved[2]),!!moved[3]);return}
        const doing={
            new:()=>guard("new"),open:()=>guard("open"),openWindow:()=>windowDialog.open(),window:()=>openWindow(),close:()=>root.close(),save:save,saveAs:()=>saveDialog.open(),export:()=>exportPanel.open(),hear:()=>hearDialog.open(),share:()=>sharePanel.open(),extensions:()=>extensionPanel.open(),print:()=>printDialog.open(),settings:()=>settingsDialog.open(),help:()=>helpDialog.show(""),
            undo:()=>send({op:"undo"}),redo:()=>send({op:"redo"}),cut:cutNotes,copy:copyNotes,paste:()=>pasteNotes(0),merge:mergeNotes,trade:tradeNotes,trim:trimTime,selectAll:selectAll,growUp:()=>growBlock(-1),growDown:()=>growBlock(1),repeat:()=>doubleUp(false),duplicate:()=>doubleUp(false),duplicateAll:()=>doubleUp(true),erase:erase,transpose:editTranspose,respell:()=>nudge(false,true),find:()=>ask("suche "),commands:()=>commands.open(),
            write:()=>{writing=!writing},letters:toggleLetters,viewFlow:toggleFlow,viewPrint:toggleProof,lensNext:()=>nextLens(1),lensBack:()=>nextLens(-1),rest:()=>{rest=!rest;writing=true},dot:()=>toggleDot(),doubleDot:()=>toggleDot(2),tie:toggleTie,slash:strum,muffle:muffle,chordStyle:()=>{chordWaysOpen=true;propertiesOpen=true},cue:()=>dress("small"),setFlat:()=>setSign(-1),setNatural:()=>setSign(0),setSharp:()=>setSign(1),setDoubleFlat:()=>setSign(-2),setDoubleSharp:()=>setSign(2),flat:()=>alter(-1),doubleFlat:()=>alter(-2),doubleSharp:()=>alter(2),natural:()=>alter(0),sharp:()=>alter(1),lyric:()=>editText("lyric"),chord:()=>editText("chord"),text:()=>editText("text"),expressionText:()=>editText("expression"),systemText:()=>editText("score"),flip:flipOver,mark:toggleMark,meter:()=>editMeter(""),key:()=>editKey(""),
            play:()=>play(false),resume:resume,unison:unison,record:()=>record(false),pulse:()=>record(true),click:()=>{click=!click},loop:toggleLoop,preview:()=>{preview=!preview},place:tellPlace,
            byLength:()=>enterBy("normal"),byPitch:()=>enterBy("pitch"),byRhythm:()=>enterBy("rhythm"),byChange:()=>enterBy("replace"),byPush:()=>enterBy("push"),
            pageBack:()=>turnPage(-1),pageNext:()=>turnPage(1),zoomIn:()=>changeZoom(0.1),zoomOut:()=>changeZoom(-0.1),zoomFull:()=>fit("100"),restsTogether:()=>{restsSingle=!restsSingle;look(frame.part,frame.written)},
            rowDown:()=>shiftBar(true),rowUp:()=>shiftBar(false),rowKeep:keepTogether,newSection:()=>addMovement(""),frameAbove:()=>addFrame({kind:"above"}),frameBeside:()=>addFrame({kind:"beside"}),frameText:()=>addFrame({kind:"text"}),barBefore:()=>insertBars(barOf(slot),1,true),noBreak:()=>breakAt("keep"),rowsLock:()=>send({op:"lock",on:true}),rowsFree:()=>send({op:"lock",on:false}),
            barAdd:()=>insertBars(barOf(slot),1),barsAppend:()=>insertBars(stateData.bars.length-1,8),barRemove:removeBars,barEmpty:emptyBars,pasteDouble:()=>pasteNotes(1),pasteHalf:()=>pasteNotes(-1),
            properties:toggleProperties,palettes:()=>{palettesOpen=!palettesOpen},mixer:()=>{mixerOpen=!mixerOpen},pages:()=>{pagesOpen=!pagesOpen},timeline:()=>{timeOpen=!timeOpen},piano:()=>{pianoOpen=!pianoOpen},braille:openBraille,ensemble:()=>ensembleDialog.open(),about:()=>aboutDialog.open(),page:()=>pageDialog.open(),layout:openLayout,animation:()=>{reduce=!reduce},theme:()=>{scheme=dark ? "light":"dark"},full:toggleFull
        }[id]
        if(doing)doing()
    }
    // Paletteneinträge sind Befehle der Liste oder eigene mit Name und Wortlaut.
    property var ownPalettes: []
    property var foldedPalettes: []
    // Gruppen, die alle Einträge zeigen.
    property var widePalettes: []
    property bool palettesOpen: false
    readonly property bool palettesShown: palettesOpen && !proof
    // Notenwert = Schläge: beginnt mit dem geltenden Tempo, die Zahl steht zum
    // Überschreiben bereit.
    function stampTempo(unit) {
        const at=block ? block.slot:slot, parts={1:4,2:2,4:1,8:0.5,16:0.25}
        const quarters=text=>(parts[parseInt(text)] || 1)*(text.includes(".") ? 1.5:1)
        let pace=120, latest=-1
        for(const m of stateData.marks){
            const own=m.kind==="tempo" && m.slot<=at && m.slot>=latest ? /(?:^|[ (])(\d+\.?)=(\d+)\)?$/.exec(String(m.text || m.value)):null
            const plain=m.kind==="tempo" && m.slot<=at && m.slot>=latest && /^\d+$/.test(String(m.value)) ? Number(m.value):0
            if(own || plain){pace=own ? Number(own[2])*quarters(own[1]):plain;latest=m.slot}
        }
        const old=stateData.marks.filter(m=>m.kind==="tempo").map(m=>m.id)
        if(!send({op:"expression",staff:staff,voice:voice,slot:at,end:null,text:"tempo "+unit+"="+Math.max(1,Math.round(pace/quarters(unit)))}))return
        const now=stateData.marks.find(m=>m.kind==="tempo" && m.slot===at && !old.includes(m.id)) || stateData.marks.find(m=>m.kind==="tempo" && m.slot===at)
        if(now)Qt.callLater(()=>{inlineEdit.show("mark/"+now.id);typing.select(typing.text.lastIndexOf("=")+1,typing.length)})
    }
    // Das Schmuckzeichen „Faulenzer“ wiederholt nichts, gemeint ist die Funktion.
    function barItem(item) { return /^(symbol )?faulenzer/.exec(item.go || "") ? "faulenzer"+((item.go || "").match(/^faulenzer( [24])$/) || ["",""])[1]:"" }
    function stamp(item) {
        if(proof)return
        if(barItem(item)){command(barItem(item));return}
        // Eine Zahl über 16 ist ein Tempo, darunter steht ein Notenwert.
        const beat=/^tempo (\d+\.?)=(\d+)$/.exec(item.go || "")
        if(beat && Number(beat[2])>16){stampTempo(beat[1]);return}
        if(item.id)perform(item.id)
        else if(item.sign)sign(item.go)
        else command(item.go)
    }
    // Legt ein Zeichen dort an, wo es losgelassen wird.
    property var haul: null
    function haulTo(item,x,y) {
        haul={item:item,x:x,y:y}
        const at=sheet.mapFromItem(null,x,y), inside=area.contains(area.mapFromItem(null,x,y)), line=wallKind(item)
        const pos=inside && !line ? sheet.spotAt(at.x,at.y,true):null
        haul.pos=pos
        haul.wall=inside && line ? sheet.wallAt(at.x,at.y,line==="open"):null
        // Bereichszeichen gelten für die Auswahl, wenn sie darauf fallen.
        const whole=/^(repeatBars|volta.*)$/.test(item.id || ""), span=barRange(), here=pos ? barOf(pos.slot):-1
        haul.keep=!!pos && spans(item) && (whole ? here>=span[0] && here<=span[1]:!picked.length && (block ? pos.staff>=block.from && pos.staff<=block.to && pos.slot>=block.slot && pos.slot<block.end
            :rangeEnd>slot && pos.staff===staff && pos.slot>=slot && pos.slot<=rangeEnd))
        // Ein Faulenzer zeigt alle Takte, die er füllt.
        const count=Number(barItem(item).split(" ")[1] || 1), bars=whole ? (haul.keep ? span:[here,here]):[here,Math.min(stateData.bars.length,here+count)-1]
        const drop=!pos ? null:whole || barItem(item) ? {staff:pos.staff,first:barStart(bars[0]),last:barStart(bars[1]+1)-grain}
            :haul.keep ? {staff:pos.staff,first:block ? block.slot:slot,last:block ? block.end-grain:rangeEnd}:{staff:pos.staff,first:pos.slot,last:pos.slot}
        if(JSON.stringify(drop)!==JSON.stringify(sheet.drop))sheet.drop=drop
        haul.trill=pos && /^set/.test(item.id || "") ? sheet.trillAt(at.x,at.y,pos):""
        const shown=haul.trill ? sheet.ghostAt(item,haul.trill):sheet.ghostsOf(item,pos,haul.wall,drop)
        if(JSON.stringify(shown)!==JSON.stringify(sheet.stamps))sheet.stamps=shown
    }
    // Strich oder Wiederholungszeichen, das an einem Taktstrich steht.
    function wallKind(item) {
        const own=item.go || ""
        return {"wiederholung anfang":"open","wiederholung ende":"close","wiederholung ende und anfang":"both"}[own] || (/^taktstrich ./.test(own) ? "line":"")
    }
    // Zeichen, die einen Bereich brauchen.
    function spans(item) {
        return /^(repeatBars|volta.*|cresc|decresc|crescWord|dimWord|pedal.*|8v[ab]|15m[ab]|line|lineAll|arrow|rit|rall|allarg|accel|stringendo|calando|bogen|rowKeep)$/.test(item.id || "")
    }
    // Erster und letzter Takt der Auswahl, auch über mehrere Zeilen.
    function barRange() {
        if(block)return [barOf(block.slot),barOf(Math.max(block.slot,block.end-1))]
        const own=picked.map(n=>n.split("/")).filter(p=>p[0]==="note").map(p=>barOf(Number(p[3])))
        if(own.length)return [Math.min(...own),Math.max(...own)]
        const at=Math.min(slot,stateData.end-1)
        return [barOf(at),barOf(rangeEnd>at ? rangeEnd:at)]
    }
    // Takt vor einem Taktstrich, −1 am Anfang des Stücks.
    function wallBar(name) { return name==="bar/start" ? -1:stateData.bars.findIndex(b=>"bar/"+b.id===name) }
    readonly property bool wallChosen: chosenPart.startsWith("bar/")
    // Ein Taktstrich nimmt dem einen Takt Breite und gibt sie dem anderen.
    function moveWall(bar,dx) {
        const bars=stateData.bars, own=bars[bar], next=bars[bar+1]
        if(!own || !next || next.row!==own.row){fail(qsTr("Hier endet die Zeile. Verschieben lassen sich die Taktstriche dazwischen."));return false}
        const wide=b=>Math.max(1,b.right-b.origin), now=b=>1+((stateData.placements["stretch/"+b.id] || [0])[0])/100
        const a=wide(own), b=wide(next), low=0.6, high=4
        // Beide Takte bleiben in den Grenzen, die der Kern erlaubt.
        const least=Math.max(a*low/now(own)-a,b-b*high/now(next)), most=Math.min(a*high/now(own)-a,b-b*low/now(next))
        const by=Math.max(least,Math.min(most,dx))
        const to=[[bar,now(own)*(a+by)/a],[bar+1,now(next)*(b-by)/b]], name=chosenPart
        const done=send({op:"each",list:to.map(t=>({op:"room",kind:"bar",staff:0,voice:0,slot:barStart(t[0]),last:null,to:Math.round((t[1]-1)*100)}))})
        if(done)chosenPart=name
        return done
    }
    // Entfernt Wiederholung, besonderen Strich oder eigene Lage, in dieser Folge.
    function clearWall(bar) {
        const own=stateData.bars[bar], next=stateData.bars[bar+1], list=[]
        if(own && own.close)list.push({op:"form",kind:"close",first:bar,last:bar})
        if(next && next.open)list.push({op:"form",kind:"open",first:bar+1,last:bar+1})
        if(!list.length && own && own.line)list.push({op:"barline",bar:bar,kind:"single"})
        const moved=[own,next].filter(b=>b && stateData.placements["stretch/"+b.id])
        if(!list.length)for(const b of moved)list.push({op:"room",kind:"bar",staff:0,voice:0,slot:b.start,last:null,to:0})
        if(!list.length){fail(qsTr("Ein einfacher Taktstrich bleibt stehen. Unsichtbar wird er über die Palette „Taktstriche“."));return false}
        return send(list.length===1 ? list[0]:{op:"each",list:list})
    }
    function dropStamp() {
        const own=haul
        haul=null; sheet.drop=null; sheet.stamps=[]
        if(!own)return
        if(own.pos)idle=false
        const line=wallKind(own.item)
        if(line){
            if(!own.wall){fail(qsTr("Lass den Strich auf einem Taktstrich los."));return}
            const bar=own.wall.bar, before=stateData.bars[bar], after=stateData.bars[bar+1]
            // Ein zweites Mal gezogen bleibt das Zeichen stehen.
            if(line==="open" && after && after.open || line==="close" && before && before.close || line==="both" && before && before.close && after && after.open){fail(qsTr("Das steht hier schon."));return}
            writing=false; release(); choosePart("bar/"+(before ? before.id:"start"))
            stamp(own.item)
            return
        }
        if(own.keep){
            const [first,last]=barRange(), bars=stateData.bars
            if(own.item.id==="repeatBars" && bars[last].close && (bars[first].open || first===0) && !bars.slice(first,last).some(b=>b.close)){fail(qsTr("Das steht hier schon."));return}
            writing=false; chosenPart=""
            stamp(own.item)
            return
        }
        if(!own.pos){warning=barItem(own.item) ? qsTr("Lass den Faulenzer auf einem Takt los."):qsTr("Lass das Zeichen auf einer Note oder Pause los.");return}
        writing=false; chosenPart=""; rangeEnd=-1; release()
        staff=own.pos.staff; voice=own.pos.voice; slot=barItem(own.item) ? barStart(barOf(own.pos.slot)):own.pos.slot; step=own.pos.pitch
        if(own.trill)choosePart(own.trill)
        stamp(own.item)
        // Gewählt lässt sich der Faulenzer mit ⌘D gleich fortsetzen.
        const sign=barItem(own.item) ? stateData.marks.find(m=>m.kind==="again" && m.staff===staff && m.slot===slot):null
        if(sign)chosenPart="mark/"+sign.id
    }
    function plainItem(item) { return {id:item.id || "",name:item.name,group:"",go:item.go || "",glyph:item.glyph || "",sign:!!item.sign} }
    function changePalette(index,change) { ownPalettes=ownPalettes.map((p,i)=>i===index ? Object.assign({},p,change):p) }
    function addPalette(name,items) {
        const taken=ownPalettes.some(p=>p.name===name)
        if(!name || taken){warning=taken ? root.fill(qsTr("Eine Palette „%1“ gibt es schon."),name):qsTr("Gib der Palette einen Namen.");return false}
        ownPalettes=ownPalettes.concat([{name:name,items:(items || []).map(plainItem)}])
        return true
    }
    function collect(index,item) {
        const own=ownPalettes[index], new_=plainItem(item)
        if(own.items.some(i=>i.name===new_.name && i.go===new_.go && i.id===new_.id)){warning=root.fill(qsTr("„%1“ steht schon in „%2“."),item.name,own.name);return}
        changePalette(index,{items:own.items.concat([new_])})
        warning=root.fill(qsTr("„%1“ steht jetzt in „%2“."),item.name,own.name)
    }
    function shiftStamp(index,place,by) {
        const items=ownPalettes[index].items.slice(), to=Math.max(0,Math.min(items.length-1,place+by))
        items.splice(to,0,items.splice(place,1)[0])
        changePalette(index,{items:items})
    }
    // Eigene Befehle aus Dateien. In der Suche stehen nur eingeschaltete.
    property var extensions: velinBridge.extensions()
    readonly property var extensionItems: extensions.filter(e=>e.enabled).reduce((all,e)=>all.concat(e.commands.map(c=>({id:"",name:c.name,group:e.name,go:"erweiterung "+e.id+" "+c.id,glyph:""}))),[])
    function extend(id,name) {
        const own=velinBridge.runExtension(id,name,block ? {all:false,staff:block.from,voice:voice,slot:block.slot,last:block.end-1}:{all:false,staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd)})
        if(own.error){warning=own.error;return false}
        const end=rangeEnd
        if(own.list.length && !send({op:"each",list:own.list}))return false
        if(end>slot)rangeEnd=end
        warning=own.message || (own.list.length ? qsTr("Erweiterung ausgeführt."):qsTr("Hier gab es nichts zu ändern."))
        return true
    }
    // Was es auch mit Wirkung gibt, heißt hier ausdrücklich „nur Zeichen“.
    readonly property var symbolItems: symbolPicker.all.filter(s=>s[0]!=="faulenzer" && s[2]!=="Vorzeichen").map(s=>({id:"",name:symbolName(s)+(Acts.all.some(a=>a.name.toLowerCase()===s[0]) ? qsTr(" (nur Zeichen)"):""),group:s[2],go:"symbol "+s[0]+" "+s[3],glyph:s[1],sign:true,symbol:s[0]}))
    readonly property var ownItems: ownPalettes.reduce((all,p)=>all.concat(p.items.filter(i=>!i.id).map(i=>Object.assign({},i,{group:p.name}))),[])
    // Wie oft etwas über „/“ gewählt wurde, Älteres verblasst. Getipptes
    // beginnt mit „!“, Einträge mit Kennung mit „#“.
    property var used: ({})
    function favour(key) {
        const next={}
        for(const k in used)if(used[k]*0.96>0.1)next[k]=used[k]*0.96
        next[key]=(next[key] || 0)+1
        used=next
    }
    // Suchworte aller Einträge, einmal vorbereitet statt bei jeder Taste.
    readonly property var shelf: ({list:[],from:[]})
    function shelved() {
        const from=[ownItems,extensionItems,symbolItems,velinBridge.language]
        if(from.some((f,i)=>f!==shelf.from[i])){
            shelf.from=from
            shelf.list=Acts.prepare(ownItems.concat(extensionItems,Acts.all,Acts.removing,symbolItems))
        }
        return shelf.list
    }
    function lookUp(text) {
        const typed=Object.keys(used).filter(k=>k[0]==="!").map(k=>({id:"",name:k.slice(1),group:"Zuletzt",go:k.slice(1),glyph:""}))
        const found=Acts.search(Acts.prepare(typed).concat(shelved()),text,used).slice(0,60)
        return found.map(i=>i.symbol ? Object.assign({},i,{go:"symbol "+i.symbol,key:i.go}):i)
    }
    // Was „/“ anbietet. Ohne Text das Häufigste, sonst die Treffer. Was nur als
    // Befehl mit Angaben Sinn ergibt, steht selbst an erster Stelle.
    function suggest(text) {
        if(!text.trim()){
            const all=shelved(), often=Object.keys(used).sort((a,b)=>used[b]-used[a]).map(k=>k[0]==="!" ? {id:"",name:k.slice(1),group:"Zuletzt",go:k.slice(1),glyph:""}:(all.find(a=>a.key===k) || {}).item).filter(i=>i)
            const usual=["mf","staccato","accent","cresc","rit","text","chord"].map(id=>Acts.byId[id])
            return often.concat(usual.filter(u=>!often.includes(u))).slice(0,commands.most).map(i=>i.symbol ? Object.assign({},i,{go:"symbol "+i.symbol,key:i.go}):i)
        }
        const hits=lookUp(text), typed={id:"",name:text.trim(),group:"Befehl",go:text,glyph:"",typed:true}
        return !hits.length || Acts.literal(text,hits[0]) ? [typed].concat(hits):hits
    }
    // Umriss des Gewählten im Fenster, falls es zu sehen ist.
    function chosenBox() {
        if(proof || !stateData.bars.length || slot>=stateData.end || !frame.staves[staff])return null
        const u=sheet.unit, part=(partInfo.boxes || [])[0], at=(x,y)=>sheet.mapToItem(null,x,y)
        let from, to
        if(chosenPart && part){
            const x=sheet.pageLeft(part.page), y=sheet.pageTop(part.page)
            from=at(x+part.box.x*u,y+part.box.y*u); to=at(x+(part.box.x+part.box.width)*u,y+(part.box.y+part.box.height)*u)
        }else{
            const x=sheet.xPos(slot)*u, y=sheet.yPos(slot,staff)*u, bar=barOf(slot), middle=middleOf(staff,bar)
            const reach=strung ? 74:46, rise=selected && !strung ? selected.pitches.map(p=>(middle-p)*14/3):[]
            from=at(x-4*u,y+Math.min(-reach,...rise.map(r=>r-14))*u); to=at(x+18*u,y+Math.max(reach,...rise.map(r=>r+14))*u)
        }
        const open=area.mapToItem(null,0,0)
        if(to.x<open.x || from.x>open.x+area.width || to.y<open.y || from.y>open.y+area.height)return null
        return {left:from.x,top:from.y,right:to.x,bottom:to.y}
    }
    // Werkzeuge, die in den Leisten fehlen. Die Suche findet sie weiter.
    property var tucked: []
    function shows(tag) { return !tucked.includes(tag) }
    function tuck(tag,away) { tucked=tucked.filter(t=>t!==tag).concat(away ? [tag]:[]) }
    // Arbeitsbereiche merken sich Leisten und Ansicht, nie die Musik.
    property var ownSpaces: []
    readonly property var spaces: ownSpaces.concat(Acts.spaces.filter(s=>!ownSpaces.some(o=>o.name===s.name)))
    readonly property var look_: ({properties:propertiesOpen,mixer:mixerOpen,overview:pagesOpen,timeline:timeOpen,palettes:palettesOpen,view:viewMode===2 ? 0:viewMode,tucked:tucked.slice().sort()})
    function isSpace(own) { return Object.keys(look_).every(k=>JSON.stringify(k==="tucked" ? own.look[k].slice().sort():own.look[k])===JSON.stringify(look_[k])) }
    function useSpace(name) {
        const own=spaces.find(s=>[s.name,qsTr(s.name)].some(n=>n.toLowerCase()===name.toLowerCase()))
        if(!own){fail(qsTr("Diesen Arbeitsbereich gibt es nicht."));return false}
        const l=own.look
        propertiesOpen=l.properties; mixerOpen=l.mixer; pagesOpen=l.overview; timeOpen=l.timeline; palettesOpen=l.palettes; viewMode=l.view; tucked=l.tucked
        area.forceActiveFocus()
        return true
    }
    function storeSpace(name) {
        if(!name){fail(qsTr("Gib dem Arbeitsbereich einen Namen."));return false}
        ownSpaces=ownSpaces.filter(s=>s.name!==name).concat([{name:name,look:look_}])
        warning=root.fill(qsTr("Arbeitsbereich „%1“ gesichert."),name)
        return true
    }
    function dropSpace(name) { ownSpaces=ownSpaces.filter(s=>s.name.toLowerCase()!==name.toLowerCase()) }
    // Größe der gewählten Zeichen in Prozent, bei verschiedenen null.
    readonly property var sized: {
        const stretched=["slur","hairpin","gradual","line","volta","pedal","octave","frame","picture","movement"]
        const fits=n=>{
            if(!n.startsWith("mark/"))return !!n && !["sign","joint","divider","divider-right","bar"].includes(n.split("/")[0])
            const m=stateData.marks.find(m=>"mark/"+m.id===n)
            return !!m && !stretched.includes(m.kind)
        }
        return (pickedMarks.length ? pickedMarks:chosenPart ? [chosenPart]:[]).filter(fits)
    }
    function sizeOf(name) { return (stateData.placements[name] || [])[2] ?? 100 }
    readonly property var sizeNow: {const all=new Set(sized.map(sizeOf));return all.size===1 ? [...all][0]:null}
    function resizeParts(to,by) {
        if(!sized.length)return false
        return sendAll(sized.map(n=>({op:"place",part:n,size:Math.max(25,Math.min(400,Math.round(by ? sizeOf(n)+by:to)))})))
    }
    // Hilfe zu dem, was gerade gewählt ist.
    function topic() {
        const kind=partMark ? partMark.kind:chosenPart.split("/")[0]
        if(kind)return Acts.topics[kind] || "zeichen"
        if(selected && selected.triplet)return "teilungen"
        if(writing)return kit ? "schlagzeug":"schreiben"
        if(block || picked.length || rangeEnd>slot)return "auswahl"
        return kit ? "schlagzeug":signed && (signed.signs || []).length ? "zeichen":"start"
    }
    // Eigenschaften mit der Tastatur: öffnen springt hinein, ⎋ kehrt zur Note zurück.
    function toggleProperties() {
        if(propertiesOpen){closeProperties();return}
        propertiesOpen=true
        propertiesClose.forceActiveFocus(Qt.TabFocusReason)
    }
    function closeProperties() {
        propertiesOpen=false
        area.forceActiveFocus()
        area.tell(whereText())
    }
    // Seiten gibt es nur in der Seitenansicht, dort zeigt sich das Layout.
    function openLayout() {
        if(viewMode!==0 && viewMode!==1)viewMode=0
        layoutPanel.show(); layoutOpen=true
        layoutClose.forceActiveFocus()
    }
    function closeLayout() { layoutOpen=false; area.forceActiveFocus() }
    function saveSheets(all,most) {
        if(seamless)viewMode=0
        const before=pages
        if(!send(Object.assign({op:"squeeze"},all ? {all:true}:{},most ? {pages:most}:{})))return false
        warning=all ? qsTr("Die Stimmen brauchen jetzt weniger Seiten."):fill(qsTr("Jetzt %1 statt %2 Seiten."),pages,before)
        return true
    }
    function layoutForAll() {
        if(!send({op:"outfit"}))return false
        warning=qsTr("Alle Stimmen haben jetzt dieses Layout.")
        return true
    }
    function tellPlace() {
        warning=whereText()
        area.tell(warning)
    }
    // Hält an und wählt die zuletzt gespielte Note der Zeile.
    function stopAndSelect() {
        const at=playingSlot
        stopPlayback()
        const own=stateData.events.filter(e=>e.staff===staff && e.pitches.length && e.slot<=at)
        if(!own.length){slot=Math.max(0,at);return}
        const event=own.reduce((a,b)=>b.slot>a.slot || b.slot===a.slot && b.voice===voice ? b:a)
        writing=false;rangeEnd=-1;idle=false
        voice=event.voice;slot=event.slot;step=Math.max(...event.pitches)
        keepVisible()
    }
    // Ein gewählter Kopf oder alle Töne eines Bereichs, danach erklingt es neu.
    // Mit `steps` geht es um Stufen in der Tonart statt um Halbtöne.
    function nudge(down,respell=false,steps=0) {
        const change={op:respell ? "respell":"nudge",pitch:null,down:down,steps:steps}
        if(many){
            // Von außen nach innen, damit kein Ton auf einen anderen trifft.
            const own=lanesOf(true,true).filter(l=>!picked.length || !continued(l)).sort((a,b)=>down ? (a.pitch || 0)-(b.pitch || 0):(b.pitch || 0)-(a.pitch || 0))
            const small=respell ? []:gracesPicked().map(g=>Object.assign({op:"grace",steps:steps,down:down},g))
            if(!sendAll(own.map(l=>Object.assign({},change,l)).concat(small)))return
            // Einzeln gewählte Köpfe heißen nach ihrer Höhe und ziehen mit.
            if(picked.length)picked=picked.map(renamed)
            if(!own.length && small.length)hearGrace(small[0])
            else if(preview && picked.length)warning=velinBridge.play(Number(picked[0].split("/")[3]) || slot,1,staff)
            return
        }
        const single=rangeEnd<=slot
        if(writing ? !signed:chosenPitch===null){fail(qsTr("Wähle zuerst eine Note."));return}
        const at=writing ? signed.slot:slot
        const own=writing ? signed:selected, end=rangeEnd
        const head=single ? headOf(own,writing ? step:chosenPitch):-1, pitch=single ? own.pitches[head]:null
        if(!send(Object.assign(change,{staff:staff,voice:voice,slot:at,last:Math.max(at,rangeEnd),pitch:pitch,head:single ? head:null})))return
        if(!single)rangeEnd=end
        else {
            step=(writing ? signed:selected).pitches[head]
            headAt=head
        }
        keepVisible()
        if(preview)warning=velinBridge.play(at,1,staff)
    }
    // Zieht die Auswahl um Stufen und zeigt jeden Schritt gleich gestochen. Bis
    // zum Loslassen ersetzt jede Fassung die vorige.
    function lifting() {
        const single=!many && rangeEnd<=slot, own=writing ? fresh:selected
        if(!many && (!own || !own.pitches.length))return null
        const head=single ? headOf(own,step):-1, pitch=single ? own.pitches[head]:null
        const small=many ? gracesPicked().map(g=>Object.assign({grace:true},g)):[]
        const list=many ? lanesOf(true,true).filter(l=>!picked.length || !continued(l)).concat(small):[{staff:staff,voice:voice,slot:own.slot,last:single ? own.slot:rangeEnd,pitch:pitch,head:single ? head:null}]
        // In der Tabulatur wechselt die Zahl die Saite, ihr Ton bleibt.
        return list.length ? {strings:list.every(l=>!l.grace && !!frame.staves[l.staff].tab),at:0,list:list,pitch:pitch,head:head,step:step,picked:picked.slice(),end:rangeEnd,block:block,first:list.reduce((a,b)=>b.slot<a.slot ? b:a)}:null
    }
    function liftTo(lift,climb) {
        if(!lift || lift.at===climb)return true
        const order=lift.list.slice().sort((a,b)=>climb<0 ? (a.pitch || 0)-(b.pitch || 0):(b.pitch || 0)-(a.pitch || 0))
        if(lift.strings && lift.missed===climb)return false
        const all=lift.strings ? order.map(l=>({op:"string",exact:true,by:-climb,staff:l.staff,voice:l.voice,slot:l.slot,last:l.last,pitch:l.pitch ?? null,head:l.head ?? null})):order.map(l=>Object.assign({op:l.grace ? "grace":"nudge",down:climb<0,steps:climb},l))
        const done=send({op:"live",fresh:!lift.at,change:!climb ? null:all.length===1 ? all[0]:{op:"each",list:all}})
        // Was nicht geht, etwa zwei Töne auf einer Stufe, lässt den letzten Stand.
        if(!done){const problem=warning,back=lift.at;lift.missed=climb;lift.at=0;if(back)liftTo(lift,back);warning=problem;return false}
        lift.at=climb
        rangeEnd=lift.end;block=lift.block
        step=lift.pitch===null ? lift.step:lift.pitch+(lift.strings ? 0:climb)
        if(lift.head>=0)headAt=lift.head
        picked=lift.picked.map(renamed)
        lift.missed=undefined
        if(lift.strings){
            const own=eventAt(lift.first.staff,lift.first.voice,lift.first.slot), place=own && own.strings ? own.strings[Math.max(0,lift.head)]:null
            if(place)stringAt=place[0]
        }
        if(preview && climb && lift.first.grace)hearGrace(lift.first)
        else if(preview && climb)hearTone(lift.first,lift.pitch===null ? null:step)
        return true
    }
    // Eine angeklickte Note klingt sofort, im Akkord nur der nächste Ton.
    function hearAt(pos) {
        const own=preview && !recording && pos ? eventAt(pos.staff,pos.voice,pos.slot):null
        if(!own || !own.pitches.length)return
        // Während die Musik läuft, gilt sie allein. Aus der Pause heraus
        // beginnt sie ohnehin neu bei dieser Note.
        if(afloat)return
        if(playing)stopPlayback()
        hearTone(pos,own.pitches.reduce((a,b)=>Math.abs(b-pos.pitch)<Math.abs(a-pos.pitch) ? b:a))
    }
    // Ein einzelner Ton eines Akkords klingt beim Ziehen allein.
    function hearTone(at,pitch) {
        const own=eventAt(at.staff,at.voice,at.slot), i=own && pitch!==null ? own.pitches.indexOf(pitch):-1
        if(i<0 || frame.staves[at.staff].kit){warning=velinBridge.play(at.slot,1,at.staff);return}
        const midi=60+12*Math.floor(pitch/7)+[0,2,4,5,7,9,11][(pitch%7+7)%7]+own.alterations[i]+(own.heard || 0)
        velinBridge.request(JSON.stringify({op:"audition",midi:[midi]}))
        warning=velinBridge.play(0,1,at.staff)
    }
    // Eine kleine Note klingt beim Anklicken und Ziehen ebenso wie eine große.
    function hearGrace(g) {
        const own=eventAt(g.staff,g.voice,g.slot), note=own ? graceOf(own,g.side,g.note):null
        if(!preview || recording || !note || frame.staves[g.staff].kit)return
        const midi=note[2].map((p,i)=>60+12*Math.floor(p/7)+[0,2,4,5,7,9,11][(p%7+7)%7]+note[3][i]+(own.heard || 0))
        velinBridge.request(JSON.stringify({op:"audition",midi:g.head>=0 && g.head<midi.length ? [midi[g.head]]:midi}))
        warning=velinBridge.play(0,1,g.staff)
    }
    // Ein Akkordsymbol klingt so, wie die Begleitung es spielt. Sein Griffbild
    // meint denselben Akkord.
    function hearChord(mark) {
        const own=mark && mark.kind==="grip" ? stateData.marks.find(m=>m.kind==="chord" && m.slot===mark.slot && m.staff===mark.staff):mark
        if(!preview || recording || !own || own.kind!=="chord" || own.unknown || afloat || /^n\.?c\.?$/i.test(own.value))return
        if(playing)stopPlayback()
        warning=velinBridge.playChord(own.id)
    }
    // Vorschläge, die ein Befehl neu an eine Note setzt, auch eingefügte.
    function freshGraces(cmd,events) {
        const adds=c=>c.op==="stick" && stateData.clip.graces>0 || c.op==="expression" && /^(vorschl|nachschl|grace)/i.test(c.text || ""), list=cmd.op==="each" ? cmd.list:[cmd]
        const own=list.filter(adds)
        if(!own.length)return []
        const names=[]
        for(const e of events){
            if(!e.grace || !e.grace.length || !own.some(c=>c.staff===e.staff && c.voice===e.voice && e.slot>=c.slot && e.slot<=Math.max(c.slot,c.last ?? c.end ?? c.slot)))continue
            const old=eventAt(e.staff,e.voice,e.slot), known=(old && old.grace || []).map(g=>JSON.stringify(g)), seen=[0,0]
            const all=e.grace.map(g=>({at:seen[g[0]]++,g:g})), fresh=own[0].op==="stick" ? all:all.filter(a=>{const i=known.indexOf(JSON.stringify(a.g));if(i<0)return true;known.splice(i,1);return false})
            for(const a of fresh)a.g[2].forEach((p,h)=>names.push(["grace",e.staff,e.voice,e.slot,a.g[0],a.at,h].join("/")))
        }
        return names
    }
    function chooseGraces(names) {
        const at=names[0].split("/").slice(1).map(Number)
        chosenPart="";block=null
        staff=at[0];voice=at[1];slot=at[2]
        rangeEnd=-1
        picked=names
    }
    function graceOf(e,side,number) { return (e.grace || []).filter(g=>g[0]===side)[number] || null }
    // Gewählte Vorschläge, der letzte im Takt zuerst, damit keiner beim
    // Entfernen seine Nummer verliert.
    function gracesPicked() {
        return picked.filter(n=>n.startsWith("grace/")).map(n=>n.split("/").slice(1).map(Number)).map(p=>({staff:p[0],voice:p[1],slot:p[2],side:p[3],note:p[4],head:p[5]})).sort((a,b)=>b.note-a.note || b.head-a.head)
    }
    // Ein einzeln gewählter Kopf heißt nach Höhe und Platz, die Höhe ändert sich.
    function renamed(name) {
        const p=name.split("/"), own=p[0]==="note" && p.length>5 ? eventAt(Number(p[1]),Number(p[2]),Number(p[3])):null
        if(own)p[4]=own.pitches[Number(p[5])] ?? p[4]
        return p.join("/")
    }
    // Ein übergebundener Ton wandert schon mit dem gewählten Kopf davor.
    function continued(l) {
        const now=eventAt(l.staff,l.voice,l.slot)
        return !!now && now.held && stateData.events.some(e=>e.staff===l.staff && e.voice===l.voice && e.slot+e.ticks===l.slot && e.tied && picked.some(n=>n.split("/").slice(0,4).join("/")===["note",e.staff,e.voice,e.slot].join("/")))
    }
    // Zeit und Zeile, auf Wunsch zugleich um Stufen höher, als ein Schritt.
    function shiftNotes(change,climb=0) {
        if(!selected){fail(qsTr("Wähle zuerst eine Note oder einen Bereich."));return}
        const own={staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd)}, move=Object.assign({op:"shift"},own,change)
        const raise={op:"nudge",down:climb<0,steps:climb,pitch:rangeEnd>slot ? null:chosenPitch,head:rangeEnd>slot ? null:chosenHead}
        if(!send(climb ? {op:"each",list:[Object.assign(raise,own),move]}:move))return
        const now=stateData.selection || {staff:change.to ?? staff,voice:voice,slot:change.target ?? slot,last:own.last+(change.target ?? slot)-slot}
        staff=now.staff; voice=now.voice; slot=now.slot
        rangeEnd=now.last>now.slot ? now.last:-1
        step+=climb
        keepVisible()
    }
    function erase() {
        if(block){send(Object.assign({op:"block",action:"clear",skip:skip},region()));return}
        if(picked.length){
            const own=pickedRegion(), list=gracesPicked().map(g=>Object.assign({op:"grace",remove:true},g)).concat(pickedMarks.map(n=>({op:"remove",id:markId(n)})))
            if(own)list.push(Object.assign({op:"block",action:"clear",skip:[]},own,{ids:[]}))
            if(list.length)send({op:"each",list:list})
            else release()
            return
        }
        if(silence && !writing){fail(qsTr("Diese Pause füllt nur eine Lücke. Schreibe eine Note hinein."));return}
        if(writing && entry==="push" && !kit){closeUp();return}
        if(fresh && rangeEnd<=slot){
            const at=fresh.slot
            const head=placed.chord ? 0:headOf(fresh,step)
            if(send({op:"erase",staff:staff,voice:voice,slot:at,pitch:fresh.pitches[head],head:head}) && !(eventAt(staff,voice,at) || {pitches:[]}).pitches.length){placed=null;slot=at}
            return
        }
        if(rangeEnd>slot && marksInside().length){if(send(Object.assign({op:"block",action:"clear",skip:skipped()},region())))rangeEnd=-1;return}
        if(rangeEnd>slot){send({op:"cut",staff:staff,voice:voice,slot:slot,last:rangeEnd});return}
        send({op:"erase",staff:staff,voice:voice,slot:slot,pitch:chosenPitch===null ? 0:chosenPitch,head:chosenPitch===null ? null:chosenHead})
    }
    readonly property bool scoreKeys: !proof && !recoveryDialog.visible && !inlineEdit.visible && !commands.visible && !meterDialog.visible && !keyDialog.visible && !newScore.visible && !transposeDialog.visible && !ensembleDialog.visible && !arrangeDialog.visible && !settingsDialog.visible && !textEntry.visible && !symbolPicker.visible && !extensionPanel.visible && !sharePanel.visible && !linePanel.visible && !framePanel.visible && !movementPanel.visible && !switchPanel.visible && !tuningPanel.visible && !rulePanel.visible && !stringPanel.visible && !gripPanel.visible && !picturePicker.visible && !printDialog.visible && !cleanPanel.visible && !ambitusPanel.visible && !helpDialog.visible && !keysDialog.visible && !toolsDialog.visible && !stampDialog.visible && !snip
    /// Ob Buchstaben auf der Tastatur Noten schreiben. Sonst setzt sie die Maus.
    property bool keyed: true
    readonly property bool spelt: writing && keyed
    function toggleLetters() {
        if(spelt)keyed=false
        else {keyed=true;writing=true}
        warning=keyed ? qsTr("Buchstaben schreiben Noten, auch F."):qsTr("Buchstaben schreiben keine Noten, F wechselt die Ansicht.")
        area.forceActiveFocus()
    }
    // Übernimmt, was ein anderes Fenster oder ein zweites Vélin kopiert hat.
    // Die Auswahl hier bleibt, sie ist meist schon das Ziel.
    function takeClip() {
        const own=velinBridge.takeClip()
        if(!own)return
        if(own.error)fail(own.error)
        else stateData=Object.assign({},stateData,{clip:own})
    }
    function copyNotes() {
        if(loose.length){copySigns();return}
        if(block || picked.length || skip.length || marksInside().length){takeBlock("copy");return}
        if(send({op:"copy",staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd)})){
            const n=stateData.clip.count
            warning=n===1?qsTr("1 Einsatz kopiert"):root.fill(qsTr("%1 Einsätze kopiert"),n)
        }
    }
    function pasteNotes(scale) {
        takeClip()
        if(stateData.clip && stateData.clip.signs){pasteSigns();return}
        const first=slot
        if(stateData.clip && stateData.clip.staves && !(scale && stateData.clip.staves===1 && stateData.clip.voices===1)){
            const single=!block && stateData.clip.staves===1 && stateData.clip.voices===1
            if(scale){fail(qsTr("Bereiche über mehrere Zeilen behalten ihre Dauer."));return}
            const top=block ? block.from:staff, start=block ? block.slot:slot, rows=stateData.clip.staves, span=stateData.clip.ticks
            if(!send({op:"block",action:"paste",staff:top,slot:start,voice:single ? voice:null}))return
            if(single){
                writing=false
                const last=stateData.events.filter(e=>e.staff===staff && e.voice===voice && e.slot>=start && e.slot<start+span).reduce((a,b)=>Math.max(a,b.slot),start)
                rangeEnd=last>start ? last:-1
                keepVisible()
                return
            }
            staff=top; slot=start
            if(stateData.clip.lanes){writing=false;pickLanes(top,start,span,stateData.clip.lanes)}
            else blockTo(top+rows-1,start,start+span)
            keepVisible()
            return
        }
        if(!send({op:"paste",staff:staff,voice:voice,slot:first,scale:scale}))return
        writing=false
        const stop=first+stateData.clip.ticks*Math.pow(2,scale)
        const last=stateData.events.filter(e=>e.staff===staff && e.voice===voice && e.slot>=first && e.slot<stop).reduce((a,b)=>Math.max(a,b.slot),first)
        rangeEnd=last>first?last:-1
        keepVisible()
    }
    // Vereint die Zwischenablage mit dem, was schon dasteht. Passt der Rhythmus
    // nicht dazu, kommt sie in die nächste freie Stimme.
    function mergeNotes() {
        takeClip()
        const clip=stateData.clip
        if(clip && clip.signs){pasteSigns();return}
        const top=block ? block.from:staff, start=block ? block.slot:slot, from=voice
        if(!send({op:"merge",staff:top,voice:voice,slot:start}))return
        writing=false
        const now=stateData.selection
        if(clip.staves>1 || clip.voices>1){
            staff=top;slot=start
            blockTo(top+clip.staves-1,start,Math.min(stateData.end,start+clip.ticks))
            warning=qsTr("Vereint mit dem, was schon dastand.")
        }else{
            staff=now.staff;voice=now.voice;slot=now.slot
            rangeEnd=now.last>now.slot ? now.last:-1
            warning=voice===from ? qsTr("Vereint mit dem, was schon dastand."):root.fill(qsTr("Der Rhythmus ist ein anderer, deshalb steht es in Stimme %1."),voice+1)
        }
        keepVisible()
    }
    // Verschiebt die gewählte Pause um Linienabstände oder an eine Stelle.
    function moveRest(change) {
        const own=silence || selected
        if(!own || own.pitches && own.pitches.length)return false
        if(own.full){warning=qsTr("Eine Pause für den ganzen Takt bleibt in der Mitte.");return true}
        const at=change.target ?? slot
        if(!send(Object.assign({op:"rest",staff:staff,voice:voice,slot:slot,length:own.length,dotted:own.dotted},change)))return true
        slot=at
        Qt.callLater(followValue)
        keepVisible()
        return true
    }
    // Solo: Nur diese Zeilen klingen, die übrigen treten zurück.
    property var solo: []
    property bool soloKey: false
    property bool soloUsed: false
    property real soloAt: 0
    // Taschenlampe: Beim Spielen beleuchtet gehaltenes S die Zeilen unter dem
    // Zeiger. Ein kurzer Druck bleibt davon unberührt.
    property bool torchReady: false
    readonly property string torchAt: torchReady && soloKey && afloat && pointer.containsMouse ? sheet.linesNear(pointer.mouseX,pointer.mouseY).join():""
    readonly property var torch: torchAt ? torchAt.split(",").map(Number):[]
    onTorchAtChanged: if(torchAt)soloUsed=true
    onSoloKeyChanged: {torchReady=false;if(soloKey)torchDelay.restart();else torchDelay.stop()}
    Timer { id: torchDelay; interval: 180; onTriggered: root.torchReady=true }
    // Was hell ist, klingt. Laufende Musik folgt sofort.
    readonly property string heard: sheet.loud.join()
    onHeardChanged: velinBridge.request(JSON.stringify({op:"hear",solo:sheet.loud}))
    readonly property string cast: frame.staves.map(s=>s.id).join("/")
    onCastChanged: if(solo.length)hearOnly([])
    function hearOnly(list) {
        const next=list.slice().sort((a,b)=>a-b)
        if(next.join()===solo.join())return
        solo=next
        warning=next.length ? root.fill(qsTr("Solo: %1   ·   S oder ⎋ alles hören"),next.map(lineName).join(", ")):qsTr("Alle Zeilen klingen wieder.")
    }
    function extendSelection(direction) {
        if(!selected)return
        const prev=Math.max(slot,rangeEnd)
        const slots=stateData.events.filter(e=>e.staff===staff && e.voice===voice && (e.slot-prev)*direction>0).map(e=>e.slot)
        if(!slots.length)return
        if(direction>0)rangeEnd=Math.min(...slots)
        else if(rangeEnd>slot){
            const target=Math.max(...slots)
            rangeEnd=target===slot?-1:target
        }else{
            rangeEnd=slot
            slot=Math.max(...slots)
        }
    }
    function navigate(dir) {
        idle=false
        rangeEnd=-1
        const slots=stateData.events.filter(e=>e.staff===staff && e.voice===voice && (e.slot-slot)*dir>0).map(e=>e.slot)
        slot=slots.length ? (dir>0 ? Math.min(...slots):Math.max(...slots)):Math.max(0,Math.min(stateData.end-grain,slot+dir*grain))
    }
    // Sprung um einen Takt, an den Rand der Zeile oder des Stücks. Mit `add`
    // wächst die Auswahl bis dorthin.
    function leap(unit,ahead,add) {
        const bars=stateData.bars
        if(proof || !bars.length)return
        idle=false
        const last=block ? block.end-1:Math.max(slot,rangeEnd), from=block ? block.slot:slot
        const at=barOf(Math.min(stateData.end-1,add && ahead ? last:from)), row=systems.indexOf(systems.filter(b=>b<=at).pop())
        let first=0, end=bars.length-1
        if(unit==="line"){first=systems[row];end=(systems[row+1] ?? bars.length)-1}
        const own=stateData.events.filter(e=>e.staff===staff && e.voice===voice)
        // Letzter Einsatz bis zum Ende eines Takts, sonst dessen Anfang.
        const until=bar=>Math.max(barStart(bar),...own.filter(e=>e.slot<barStart(bar+1)).map(e=>e.slot))
        if(!add){
            rangeEnd=-1; release()
            slot=unit!=="bar" ? (ahead ? until(end):barStart(first)):ahead ? barStart(Math.min(bars.length-1,at+1)):from>barStart(at) ? barStart(at):barStart(Math.max(0,at-1))
            Qt.callLater(keepVisible)
            return
        }
        if(ahead){
            const done=block ? block.end>=barStart(at+1):last>=until(at)
            const goal=unit==="bar" ? Math.min(bars.length-1,at+(done ? 1:0)):end
            if(block)block=Object.assign({},block,{end:barStart(goal+1)})
            else if(until(goal)>slot)rangeEnd=until(goal)
            return
        }
        const goal=unit!=="bar" ? barStart(first):from>barStart(at) ? barStart(at):barStart(Math.max(0,at-1))
        if(goal>=from)return
        if(block){block=Object.assign({},block,{slot:goal});return}
        slot=goal; rangeEnd=last
        Qt.callLater(keepVisible)
    }
    // Leert ganze Takte der gewählten Zeilen, es bleibt eine Ganztaktpause.
    function emptyBars() {
        const own=region()
        send({op:"block",action:"clear",skip:[],staff:own.staff,to:own.to,slot:barStart(barOf(own.slot)),end:barStart(barOf(Math.max(own.slot,own.end-1))+1)})
    }
    readonly property string letters: english ? "CDEFGAB":"CDEFGAH"
    function pitchName(p,i) {
        if(selected.strokes)return selected.strokes[i]
        const sign=selected.alterations[i]
        if(!english && sign===-1 && (p%7+7)%7===6)return "B"+(4+Math.floor(p/7))
        return letters[(p%7+7)%7]+["♭♭","♭","","♯","♯♯"][sign+2]+(4+Math.floor(p/7))
    }
    /// Name eines klingenden Tons nach seiner MIDI-Nummer und zurück.
    function midiName(n) {
        const german=["C","Cis","D","Es","E","F","Fis","G","As","A","B","H"], plain=["C","C#","D","Eb","E","F","F#","G","Ab","A","Bb","B"]
        return (english ? plain:german)[n%12]+(Math.floor(n/12)-1)
    }
    function midiOf(text) {
        const m=text.trim().match(/^([A-Ha-h])(isis|eses|is|es|s|##|#|♯|bb|b|♭)?(-?\d)$/)
        if(!m)return -1
        const letter=m[1].toUpperCase(), sign=m[2] || ""
        if(english && letter==="H" || sign==="s" && !["E","A"].includes(letter))return -1
        const step={C:0,D:2,E:4,F:5,G:7,A:9,H:11,B:english ? 11:10}[letter]
        const by=["isis","##"].includes(sign) ? 2:["is","#","♯"].includes(sign) ? 1:["eses","bb"].includes(sign) ? -2:!sign || !english && letter==="B" ? 0:-1
        const n=(Number(m[3])+1)*12+step+by
        return n>=0 && n<128 ? n:-1
    }
    property bool rest: false
    property int length: -2
    property int staff: 0
    /// Aktive Stimme ab null. Sie gilt für Eingabe, Auswahl und Bereich.
    property int voice: 0
    property int slot: 0
    property int rangeEnd: -1
    onSlotChanged: {idle=false;rangeEnd=-1;release();Qt.callLater(followValue)}
    onStaffChanged: {idle=false;rangeEnd=-1;release();Qt.callLater(followValue)}
    onVoiceChanged: {headAt=-1;rangeEnd=-1;release();Qt.callLater(followValue)}
    /// Nach einem Klick ins Leere ist nichts gewählt. Die Stelle bleibt gemerkt,
    /// dort beginnen Schreiben, Einsetzen und Wiedergabe.
    property bool idle: false
    readonly property bool nothing: idle && !writing && !many && !chosenPart && rangeEnd<=slot
    function letGo() { warning="";rangeEnd=-1;release();idle=true;Qt.callLater(followValue) }
    // Ein Takt einer Zeile mit allen Stimmen.
    function takeBar(pos) {
        const bar=stateData.bars[barOf(pos.slot)]
        idle=false
        staff=pos.staff;voice=pos.voice;slot=bar.start;step=pos.pitch;headAt=-1
        blockTo(staff,bar.start,bar.start+bar.ticks)
    }
    // Die erste Pfeiltaste wählt wieder, was an der gemerkten Stelle steht.
    function takeUp() {
        const own=stateData.events.find(e=>e.staff===staff && e.voice===voice && e.slot<=slot && e.slot+e.ticks>slot)
        if(own)slot=own.slot
        idle=false
        Qt.callLater(followValue)
    }
    // Diese Änderungen gelten der gewählten Note und brauchen eine.
    readonly property var noteOps: ["block","copy","cut","erase","expression","look","move","nudge","realize","respell","rest","shift","string","strum","swap","tie","trade","trim","triplet","tupletnumber","unison"]
    // Bereich über mehrere Zeilen mit Beginn und ausgeschlossenem Ende.
    property var block: null
    // Einzeln gewählte Noten „note/Zeile/Stimme/Einsatz“ und Zeichen „mark/…“.
    property var picked: []
    readonly property var pickedMarks: picked.filter(n=>n.startsWith("mark/") || n.startsWith("sign/"))
    readonly property bool many: block!==null || picked.length>0
    // Was Kopieren und Einsetzen auslassen.
    property var skip: []
    readonly property var filters: [[qsTr("Noten"),"notes"],[qsTr("Stimme 1"),"voice1"],[qsTr("Stimme 2"),"voice2"],[qsTr("Stimme 3"),"voice3"],[qsTr("Stimme 4"),"voice4"],[qsTr("Liedtext"),"lyric"],[qsTr("Dynamik"),"dynamic"],[qsTr("Zeichen"),"sign"],[qsTr("Akkorde"),"chord"],[qsTr("Texte"),"text"]]
    function sift(name) { skip=skip.includes(name) ? skip.filter(n=>n!==name):skip.concat(name) }
    readonly property var arrows: ({[Qt.Key_Left]:[-1,0],[Qt.Key_Right]:[1,0],[Qt.Key_Up]:[0,-1],[Qt.Key_Down]:[0,1]})
    function release() { if(block)block=null; if(picked.length)picked=[] }
    // Alles Gewählte je Zeile und Stimme mit erstem und letztem Einsatz.
    function lanes(sounding) { return lanesOf(sounding,false) }
    // Mehr als ein Einsatz ist gewählt.
    readonly property bool several: !writing && (many || rangeEnd>slot)
    // Alle klingenden Einsätze der Auswahl.
    function chosenEvents() {
        const seen=new Set(), all=[]
        for(const l of lanes(true))for(const e of stateData.events){
            const key=[e.staff,e.voice,e.slot].join("/")
            if(e.staff!==l.staff || e.voice!==l.voice || e.slot<l.slot || e.slot>l.last || !e.pitches.length || seen.has(key))continue
            seen.add(key);all.push(e)
        }
        return all
    }
    // Zusammenhängend je Stimme, auch bei einzeln Gewähltem.
    function chosenRuns() {
        const found={}
        for(const e of chosenEvents()){
            const run=found[e.staff+"/"+e.voice]
            if(run)run.last=Math.max(run.last,e.slot)
            else found[e.staff+"/"+e.voice]={staff:e.staff,voice:e.voice,slot:e.slot,last:e.slot}
        }
        return Object.values(found)
    }
    // `heads` nennt einzeln gewählte Köpfe, sonst zählt jeder Akkord einmal.
    function lanesOf(sounding,heads) {
        if(picked.length){
            const all=picked.filter(n=>n.startsWith("note/")).map(n=>n.split("/").slice(1).map(Number)).filter(p=>!sounding || (eventAt(p[0],p[1],p[2]) || {pitches:[]}).pitches.length)
            const seen=new Set(), first=p=>{const key=p.slice(0,3).join("/");if(seen.has(key))return false;seen.add(key);return true}
            const own=heads ? all:all.filter(first)
            return own.map(p=>Object.assign({staff:p[0],voice:p[1],slot:p[2],last:p[2]},heads && p.length>3 ? {pitch:p[3],head:p[4] ?? null}:{}))
        }
        if(nothing)return []
        if(!block)return [{staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd)}]
        const found={}
        for(const e of stateData.events){
            if(e.staff<block.from || e.staff>block.to || e.slot<block.slot || e.slot>=block.end || skip.includes("voice"+(e.voice+1)) || sounding && !e.pitches.length)continue
            const lane=found[e.staff+"/"+e.voice]
            if(!lane)found[e.staff+"/"+e.voice]={staff:e.staff,voice:e.voice,slot:e.slot,last:e.slot}
            else {lane.slot=Math.min(lane.slot,e.slot);lane.last=Math.max(lane.last,e.slot)}
        }
        return Object.values(found)
    }
    // Einzeln Gewähltes als Bereich mit genau diesen Köpfen für den Kern.
    function pickedRegion() {
        const own=picked.filter(n=>n.startsWith("note/")).map(n=>n.split("/").slice(1).map(Number))
        if(!own.length)return null
        const lines=own.map(p=>p[0]), ends=own.map(p=>{const e=eventAt(p[0],p[1],p[2]);return p[2]+(e ? e.ticks:grain)})
        return {staff:lines.reduce((a,b)=>Math.min(a,b)),to:lines.reduce((a,b)=>Math.max(a,b)),slot:own.map(p=>p[2]).reduce((a,b)=>Math.min(a,b)),end:ends.reduce((a,b)=>Math.max(a,b)),
            only:own.map(p=>p.length>4 ? [p[0],p[1],p[2],p[4]]:p.slice(0,3)),ids:pickedMarks.filter(n=>n.startsWith("mark/")).map(markId)}
    }
    // Alles in diesen Zeilen und Stimmen der Zwischenablage, einzeln gewählt.
    function pickLanes(top,start,span,lanes) {
        const own=new Set(lanes.map(l=>(top+l[0])+"/"+l[1]))
        picked=stateData.events.filter(e=>e.slot>=start && e.slot<start+span && e.pitches.length && own.has(e.staff+"/"+e.voice)).map(e=>["note",e.staff,e.voice,e.slot].join("/"))
    }
    // Name einer gezeichneten Pause in der Auswahl, auch ohne eigenen Einsatz.
    function restName(l,v,t,length,dots) { return (eventAt(l,v,t) ? ["note",l,v,t]:["rest",l,v,t,length,dots]).join("/") }
    /// Gezeichnete Pause an der gewählten Stelle, die kein eigener Einsatz ist.
    property var silence: null
    function seekRest() {
        const own=proof || nothing || selected || slot>=stateData.end ? []:velinBridge.restAt(staff,voice,slot)
        let next=own.length ? Object.assign({staff:staff,voice:voice,slot:slot},restValue(slot,own[0],own[1])):null
        // In einem leeren Takt steht sonst der Cursor, nicht die Pause.
        if(next && next.full && !tapped && !eventsOn(staff,stateData.bars[barOf(slot)]).length)next=null
        if(JSON.stringify(next)!==JSON.stringify(silence))silence=next
    }
    // Eine Pause für den ganzen Takt dauert, was der Takt dauert.
    function restValue(t,length,dots) {
        const bar=stateData.bars[barOf(t)], size=(l,d)=>whole*(2-Math.pow(2,-d))*Math.pow(2,l)
        if(length===0 && !dots && bar && t===bar.start)
            for(let l=2;l>=-6;--l)for(let d=2;d>=0;--d)if(size(l,d)===bar.ticks)return {length:l,dotted:d,full:true}
        return {length:length,dotted:dots,full:false}
    }
    // Der Notenwert oben folgt dem zuletzt Gewählten, auch einer Pause. Ein
    // leerer Takt ändert ihn erst, wenn seine Pause selbst angeklickt wird.
    function followValue(hit) {
        tapped=hit===true
        seekRest()
        if(writing || block || chosenPart)return
        let own=silence && silence.full && hit!==true ? null:silence || selected
        if(picked.length){
            const p=picked[picked.length-1].split("/"), n=p.slice(1).map(Number)
            if(p[0]==="rest")own=restValue(n[2],n[3],n[4])
            else if(p[0]==="note")own=eventAt(n[0],n[1],n[2])
            else if(p[0]==="grace"){const e=eventAt(n[0],n[1],n[2]), g=e ? graceOf(e,n[3],n[4]):null;own=g ? {length:g[1],dotted:0}:null}
            else own=null
        }
        if(!own)return
        length=own.length
        dotted=Math.min(2,own.dotted)
    }
    onPickedChanged: Qt.callLater(followValue)
    // Schickt viele Änderungen als einen Schritt, die Auswahl bleibt. Mit
    // `fit` geschieht, was passt, und eine Meldung nennt den Rest.
    function sendAll(list,fit=false) {
        if(!list.length){fail(qsTr("In der Auswahl passt nichts dazu."));return false}
        const hold=[rangeEnd,block,picked]
        if(!send(list.length===1 ? list[0]:{op:fit ? "spread":"each",list:list}))return false
        rangeEnd=hold[0];block=hold[1];picked=hold[2]
        const told=fit && list.length>1 ? stateData.selection:null
        if(told && told.skipped>0)fail(fill(qsTr("%1 von %2 Stellen blieben unverändert. %3"),told.skipped,told.of,qsTr(told.why)),true)
        return true
    }
    function blockTo(line,from,end) {
        writing=false; chosenPart=""; warning=""; rangeEnd=-1; picked=[]
        block={from:Math.min(staff,line),to:Math.max(staff,line),slot:from,end:end}
    }
    function selectAll() {
        if(proof)return
        slot=0
        blockTo(0,0,stateData.end)
        block={from:0,to:frame.staves.length-1,slot:0,end:stateData.end}
    }
    // Aus dem Einsatz oder Bereich wird ein Block, sonst wächst er um eine Zeile.
    function growBlock(by) {
        const first=block ? block.slot:slot, end=block ? block.end:rangeStop || slot+spanAt(staff,voice,slot)
        const low=block ? block.from:staff, high=block ? block.to:staff
        const other=low<staff ? low:high, next=Math.max(0,Math.min(frame.staves.length-1,other+by))
        if(!block && next===staff)return
        blockTo(next,first,Math.min(stateData.end,end))
    }
    // Rand des Blocks zum nächsten oder vorigen Taktstrich.
    function stretchBlock(by) {
        const at=barOf(block.end-1), bar=stateData.bars[at], next=stateData.bars[at+1]
        const end=by>0 ? (block.end<bar.start+bar.ticks ? bar.start+bar.ticks:next ? next.start+next.ticks:block.end):bar.start>block.slot ? bar.start:block.end
        block=Object.assign({},block,{end:end})
    }
    function pick(name) {
        writing=false; warning=""; block=null
        const first=picked.length || !selected || chosenPart ? []:[noteName(staff,voice,slot,chosenHead)]
        const start=chosenPart.startsWith("mark/") || signChosen ? [chosenPart]:first
        const now=picked.length ? picked:start
        chosenPart=""; rangeEnd=-1
        picked=now.includes(name) ? now.filter(n=>n!==name):now.concat(name)
    }
    // Im Akkord wie im Finder: `far` markiert alles vom zuletzt geklickten Ton
    // bis hierher, sonst kommt genau dieser Ton dazu oder geht wieder.
    function pickHead(pos,far) {
        const e=eventAt(pos.staff,pos.voice,pos.slot)
        if(!far){
            pick(noteName(pos.staff,pos.voice,pos.slot,pos.head))
            if(pos.staff===staff && pos.voice===voice && pos.slot===slot){step=e.pitches[pos.head];headAt=pos.head}
            return
        }
        const all=e.pitches, heads=all.map((p,i)=>i).sort((a,b)=>all[a]-all[b] || a-b)
        const a=heads.indexOf(chosenHead), b=heads.indexOf(pos.head)
        writing=false; warning=""; block=null; chosenPart=""; rangeEnd=-1
        picked=heads.slice(Math.min(a,b),Math.max(a,b)+1).map(i=>noteName(staff,voice,slot,i))
    }
    // Name eines Tons in der Auswahl. Im Akkord gehören Höhe und Platz dazu.
    function noteName(l,v,t,head) {
        const own=eventAt(l,v,t), near=own && own.pitches.length>1 && head>=0
        return ["note",l,v,t].concat(near ? [own.pitches[head],head]:[]).join("/")
    }
    // Was auf dem Blatt hellblau leuchtet: Zeile, Stimme, Beginn, Ende, Stufe
    // und der wievielte unter gleichen Köpfen.
    readonly property bool marksShown: !proof && (!playing || paused || meddled)
    function stepOf(e,at) {
        if(e.pitches.length<2 || at<0)return 127
        if(e.strings){const place=e.strings[at];return place ? 2*(place[0]-1)-ruleOf(e.staff,barOf(e.slot)).lines+1:127}
        return middleOf(e.staff+(e.look ? e.look.staff:0),barOf(e.slot))-e.pitches[at]
    }
    function glowOf(l,v,e,at) { return [l,v,e.slot,e.slot+1,at<0 ? 127:stepOf(e,at),at<0 ? -1:rankOf(e,at)] }
    readonly property var chosenNotes: {
        if(!marksShown || chosenPart)return []
        if(writing && !many && rangeEnd<=slot){
            if(!fresh)return []
            // Hinter einem Taktstrich leuchtet der übergebundene Rest mit.
            const all=[], tone=placed.chord ? null:fresh.pitches[headOf(fresh,step)]
            for(let e=fresh;e;e=e.tied ? eventAt(staff,voice,e.slot+e.ticks):null)all.push(glowOf(staff,voice,e,tone===null || !e.pitches.includes(tone) ? -1:headOf(e,tone)))
            return all
        }
        if(block)return [0,1,2,3].filter(v=>!skip.includes("voice"+(v+1))).reduce((all,v)=>{for(let l=block.from;l<=block.to;++l)all.push([l,v,block.slot,block.end,127,-1]);return all},[])
        if(picked.length)return picked.filter(n=>/^(note|rest|grace)\//.test(n)).map(n=>({kind:n[0],p:n.split("/").slice(1).map(Number)})).map(o=>{
            const p=o.p, e=o.kind==="r" ? null:eventAt(p[0],p[1],p[2])
            if(o.kind==="g"){
                const g=e ? graceOf(e,p[3],p[4]):null
                return [p[0],p[1],p[2],p[2]+1,g && p[5]>=0 && p[5]<g[2].length ? middleOf(p[0],barOf(p[2]))-g[2][p[5]]:127,-1,p[3],p[4]]
            }
            return o.kind==="n" && e && p.length>4 && p[4]<e.pitches.length ? glowOf(p[0],p[1],e,p[4]):[p[0],p[1],p[2],p[2]+1,127,-1]
        })
        if(rangeEnd>slot)return [[staff,voice,slot,rangeEnd+1,127,-1]]
        return selected ? [glowOf(staff,voice,selected,chosenHead)]:silence ? [[staff,voice,slot,slot+1,127,-1]]:[]
    }
    readonly property var chosenParts: !marksShown || inlineEdit.visible || textEntry.visible ? []:chosenPart ? [chosenPart]:picked.length ? pickedMarks:insideParts
    readonly property color glow: velinBridge.tint(darkPaper,strong)
    /// Versatz des Gewählten beim Ziehen in Bildpunkten einer Seite von 100 %.
    property point drag: Qt.point(0,0)
    readonly property bool breathes: active && !reduce
    onChosenNotesChanged: Qt.callLater(paintChoice)
    onChosenPartsChanged: Qt.callLater(paintChoice)
    onBreathesChanged: Qt.callLater(paintChoice)
    onDragChanged: paintChoice()
    function paintChoice() { velinBridge.choose(chosenNotes,chosenParts,drag,breathes) }
    function pickChord() {
        if(chosenPitch===null){fail(qsTr("Wähle zuerst einen Akkord."));return false}
        block=null; rangeEnd=-1
        picked=[["note",staff,voice,slot].join("/")]
        warning=root.fill(qsTr("Ganzer Akkord mit %1%2"),selected.pitches.length,(selected.pitches.length===1 ? qsTr(" Ton."):qsTr(" Tönen.")))
        return true
    }
    // Gleiche Zeichen oder gleich lange Noten derselben Zeile.
    function pickSimilar() {
        const one=pickedMarks.length ? pickedMarks[0]:chosenPart, m=stateData.marks.find(m=>"mark/"+m.id===one)
        let names=[]
        if(m)names=stateData.marks.filter(o=>o.kind===m.kind && o.staff===m.staff && !o.all===!m.all && (o.text || "")===(m.text || "") && (o.value || "")===(m.value || "")).map(o=>"mark/"+o.id)
        else if(selected)names=stateData.events.filter(e=>e.staff===staff && e.voice===voice && e.length===selected.length && e.dotted===selected.dotted && !e.pitches.length===!selected.pitches.length).map(e=>["note",e.staff,e.voice,e.slot].join("/"))
        else {fail(qsTr("Wähle zuerst eine Note oder ein Zeichen."));return false}
        chosenPart=""; block=null; rangeEnd=-1
        picked=names
        warning=root.fill(qsTr("%1 gleiche gewählt."),names.length)
        return true
    }
    // Zeichen einer Zeile stehen danach auf der Höhe des tiefsten.
    function alignPicked() {
        const own=pickedMarks.map(n=>stateData.marks.find(m=>"mark/"+m.id===n)).filter(m=>m && m.y!==undefined)
        if(own.length<2){fail(qsTr("Wähle mit ⌘-Klick mindestens zwei Zeichen."));return false}
        const unit=28/300, list=[], groups={}
        for(const m of own){
            const at=stateData.placements["mark/"+m.id] || [0,0], key=rowOf(m.slot)+"/"+m.staff
            groups[key]=(groups[key] || []).concat({mark:m,x:at[0],high:m.y+at[1]*unit})
        }
        for(const group of Object.values(groups)){
            const low=Math.max(...group.map(g=>g.high))
            for(const g of group)list.push({op:"place",part:"mark/"+g.mark.id,x:g.x,y:Math.round((low-g.mark.y)/unit)})
        }
        return sendAll(list)
    }
    function movePicked(x,y) {
        return sendAll(pickedMarks.filter(n=>n.startsWith("mark/")).map(n=>{
            const at=stateData.placements[n] || [0,0]
            return {op:"place",part:n,x:at[0]+Math.round(x*300/28),y:at[1]+Math.round(y*300/28)}
        }))
    }
    readonly property string manyText: block ? root.fill(qsTr("%1, %2 gewählt%3"),(block.from===block.to ? qsTr("1 Zeile"):root.fill(qsTr("%1 Zeilen"),block.to-block.from+1)),barSpan(barOf(block.slot),barOf(block.end-1)),(skip.length ? root.fill(qsTr("   ·   Filter lässt %1 aus"),filters.filter(f=>skip.includes(f[1])).map(f=>f[0]).join(", ")):qsTr("   ·   ⇧← ⇧→ ändert das Ende"))):picked.length ? root.fill(qsTr("%1 gewählt   ·   ⌘- oder ⌥-Klick ergänzt"),picked.length):""
    function setVoice(n) {
        const there=!!eventAt(staff,n,slot)
        // Ein gewählter Einsatz wechselt die Stimme, sofern sie dort frei ist.
        if(!writing && selected && n!==voice && (rangeEnd>slot || !there)){shiftNotes({into:n});return}
        voice=n
        warning=""
    }
    function swapVoices(first,second) {
        return send({op:"swap",staff:staff,first:barOf(slot),last:barOf(Math.max(slot,rangeEnd)),voices:[first-1,second-1]})
    }
    readonly property string place: lineName(staff)+(voice>0 ? root.fill(qsTr("   /   Stimme %1"),(voice+1)):"")
    onWritingChanged: {
        if(!writing)aheadTimer.restart()
        forget()
        keepChoice()
        if(gathers){unfold({all:writing});Qt.callLater(keepVisible)}
    }
    // Was gewählt ist, bleibt es beim Wechsel zwischen Auswahl und Schreiben.
    function keepChoice() {
        if(!writing){
            const p=justSet()
            if(!p)return
            // Der Cursor stand dahinter, jetzt ist die Note selbst gewählt.
            const tone=step, head=headAt
            if(p.slot!==slot){
                slot=p.slot
                step=tone; headAt=head
                if(p.chord)picked=[["note",p.staff,p.voice,p.slot].join("/")]
            }
            return
        }
        if(many || rangeEnd>slot && selected || !selected || !selected.pitches.length){
            if(!many && rangeEnd>slot && selected && selected.pitches.length)placed={staff:staff,voice:voice,slot:slot,next:slot,chord:false}
            return
        }
        // Eben geschrieben: der Cursor geht wieder dahinter, sonst bleibt er hier.
        const p=placed, back=p && p.staff===staff && p.voice===voice && p.slot===slot && p.next>slot
        const at=slot, tone=step, head=headAt
        let next=slot
        if(back)for(let e=selected;e;e=e.tied ? eventAt(staff,voice,next):null)next=e.slot+e.ticks
        next=Math.min(stateData.end,next)
        if(next!==slot)slot=next
        step=tone; headAt=head
        placed={staff:staff,voice:voice,slot:at,next:next,chord:false}
    }
    // Die gerade gesetzte Note, auch wenn das Schreiben eben endet.
    function justSet() {
        const p=placed
        if(!p || p.next!==slot || p.staff!==staff || p.voice!==voice)return null
        const own=eventAt(p.staff,p.voice,p.slot)
        return own && own.pitches.length ? p:null
    }
    property int step: 0
    property real zoom: 1
    property string warning: ""
    // Etwas ging nicht oder nur zum Teil: unten links und als kleine Meldung.
    function fail(text,partly=false) {
        warning=text
        if(partly || !commands.visible)alertCard.say(qsTr(text))
    }
    property bool preview: velinBridge.hasOutput()
    property bool playing: false
    // Es klingt gerade. Bearbeiten geht trotzdem, die Musik übernimmt es.
    readonly property bool afloat: playing && !paused && !recording
    // Beim Abspielen bleibt das Blatt ruhig, bis jemand etwas darin tut.
    property bool meddled: false
    onAfloatChanged: meddled=false
    function meddle() { if(afloat){meddled=true;roam();actedAt=Date.now()} }
    property real actedAt: 0
    // Wer gerade etwas greift oder schreibt, behält seinen Ausschnitt.
    readonly property bool occupied: inlineEdit.visible || textEntry.visible || commands.visible || !!sheet.band || pointer.grip!==null
    onOccupiedChanged: if(!occupied && afloat)roam()
    // Wie weit sich die gespielte Stelle durch neue oder entfernte Takte verschob.
    property int renewShift: 0
    Timer { id: renewing; interval: 50; onTriggered: root.renew() }
    // Vor dem Übernehmen einer Änderung: Beginn, Ende und Stelle wandern mit
    // ihrem Takt. Fehlt der gespielte Takt, ist hier Schluss.
    function carryOn(bars) {
        const moved=at=>{
            const old=stateData.bars[barOf(Math.min(at,stateData.end-1))], now=old && bars.find(b=>b.id===old.id)
            return now && at-old.start<=now.ticks ? now.start-old.start:null
        }
        const here=moved(Math.max(0,Math.floor(playingAt))), from=moved(playedFrom), stop=playedStop===null ? 0:moved(playedStop-1)
        if(here===null)return false
        playedFrom=from===null ? bars[barOf(Math.floor(playingAt))].start:playedFrom+from
        if(playedStop!==null)playedStop=stop===null ? null:playedStop+stop
        renewShift+=here
        renewing.restart()
        return true
    }
    function renew() {
        const shift=renewShift
        renewShift=0
        // Wer jetzt schreibt, bleibt, wo er ist.
        hopping=null
        if(!afloat)return
        velinBridge.request(JSON.stringify({op:"transport",cycle:looped,click:click,sound:clickSound,count:0,stop:playedStop,solo:sheet.loud}))
        if(velinBridge.renew(playedFrom,speed,shift))return
        // Mit fremden Instrumenten beginnt es an derselben Stelle neu.
        const at=Math.floor(playingAt)+shift, text=warning, from=playedFrom, stop=playedStop, acted=meddled
        velinBridge.stop()
        startAt(at,0,stop,true)
        meddled=acted
        if(!warning){warning=text;playedFrom=from}
        else {playing=false;playingSlot=-1}
    }
    // Mitten im Spielen an eine andere Stelle springen.
    function jumpTo(at) {
        const stop=playedStop!==null && at<playedStop ? playedStop:null
        velinBridge.stop()
        startAt(at,0,stop,true)
        if(warning){playing=false;playingSlot=-1}
    }
    // Klick auf eine Notenzeile beim Abspielen: sofort dorthin, oder erst, wenn
    // die Musik an derselben Stelle ihres Taktes ist. Dann läuft der Puls durch.
    property bool hopInTime: false
    /// Der Sprung, auf den die Musik noch wartet.
    property var hopping: null
    readonly property var hops: [[qsTr("springt sofort"),false],[qsTr("springt im Takt"),true]]
    // Nächste Stelle, an der die Musik im Takt so weit ist wie das Ziel. In
    // einem zu kurzen Takt ist es dessen Ende.
    function hopTime(to) {
        const bars=stateData.bars, goal=bars[barOf(to)], phase=to-goal.start, here=playingAt
        const at=barOf(Math.floor(here)), now=bars[at], next=bars[at+1] || now, early=whole/64
        if(phase<now.ticks && now.start+phase>here+early)return now.start+phase
        const end=now.start+now.ticks
        return end+(phase<next.ticks ? phase:phase%(whole/next.denominator))
    }
    function hopTo(to,line) {
        if(!afloat)return
        to=Math.max(0,Math.min(stateData.end-1,to))
        const stop=playedStop!==null && to<playedStop ? playedStop:null
        if(!stateData.events.some(e=>e.pitches.length && e.slot+e.ticks>to)){warning=qsTr("Ab hier stehen keine spielbaren Noten.");return}
        // Innerhalb einer Schleife bleibt ihr Anfang, wo er war.
        const from=looped && to>=playedFrom && stop===playedStop ? playedFrom:to, at=hopInTime ? hopTime(to):-1
        meddled=false; warning=""
        velinBridge.request(JSON.stringify({op:"transport",cycle:looped,click:click,sound:clickSound,count:0,stop:stop,solo:sheet.loud}))
        const done=velinBridge.leap(from,to,speed,playingAt,at)
        // Fremde Instrumente spielen nur für einen, sie beginnen am Ziel neu.
        if(!done && at<0){jumpTo(to);playhead.land();return}
        hopping={to:to,line:line,from:from,stop:stop,own:!done,begin:playingAt,at:at}
        checkHop()
    }
    // Anteil des Wartens, der schon vorbei ist.
    property real hopShare: 0
    function checkHop() {
        const own=hopping
        if(!own)return
        const share=own.own ? (playingAt<own.begin ? 1:(playingAt-own.begin)/(own.at-own.begin)):velinBridge.leaping()
        if(share>=0 && share<1){hopShare=share;return}
        hopping=null
        if(own.own)jumpTo(own.to)
        else {
            playedFrom=own.from; playedStop=own.stop
            playingAt=Math.max(0,velinBridge.place()); playingSlot=Math.floor(playingAt)
            steady(playingAt)
        }
        playhead.land()
    }
    property bool paused: false
    property int playingSlot: -1
    property int playedFrom: 0
    property var playedStop: null
    property real playingAt: 0
    property real speed: 1
    // Schleife, Klick und Einzähler gelten nur beim Hören.
    property bool looped: false
    property bool click: false
    property string clickSound: "beep"
    readonly property var clickSounds: [[qsTr("Signalton"),"beep"],[qsTr("Mechanisch"),"clockwork"],[qsTr("Holzblock"),"woodblock"],[qsTr("Claves"),"claves"],[qsTr("Sticks"),"sticks"],[qsTr("Rimshot"),"rim"],[qsTr("Kuhglocke"),"cowbell"],[qsTr("Hi-Hat"),"hat"]]
    // Tempo, Klick und Wiederholungen gelten sofort, die Musik läuft an ihrer
    // Stelle weiter. In der Pause gelten sie, sobald es weitergeht.
    property bool stale: false
    onSpeedChanged: retune()
    onClickChanged: retune()
    onClickSoundChanged: if(click)retune()
    function retune() {
        if(afloat)renewing.restart()
        else if(playing && paused)stale=true
    }
    function toggleRepeats() {
        const on=stateData.repeats===false
        if(!send({op:"repeats",on:on}) || !playing || recording)return
        // Ohne Wiederholungen gibt es nur noch den Weg nach vorn.
        const here=Math.max(0,Math.floor(playingAt))
        if(!on && here<playedFrom)playedFrom=here
        retune()
    }
    /// Ein Takt zum Aussuchen, sofern gerade nichts läuft.
    function hearClick(sound) {
        clickSound=sound
        if(playing || !preview)return
        if(send({op:"audition",click:sound}))warning=velinBridge.playClick()
    }
    property int countIn: 0
    // Ausgeschlossenes Ende des gewählten Bereichs, sonst nichts.
    readonly property var rangeStop: {
        if(rangeEnd<=slot)return null
        const last=eventAt(staff,voice,rangeEnd)
        return last ? last.slot+last.ticks:rangeEnd+grain
    }
    // Mischer: Ziehen wirkt sofort im Klang, das Loslassen schreibt.
    property bool mixerOpen: false
    /// Eigenes Fenster, etwa für einen zweiten Bildschirm.
    property bool mixerApart: false
    property var mixerSpot: []
    property var mixerSize: []
    // Gewünschte Maße der Leisten. Gezeigt wird, was neben ein lesbares Blatt
    // passt, im größeren Fenster gilt wieder der Wunsch.
    property real paletteWish: 266
    property real propertiesWish: 304
    property real mixerWish: 290
    property bool sizing: false
    readonly property real sideRoom: width-(pagesShown ? pagesPanel.width:0)-280
    readonly property real paletteMost: Math.max(266,Math.min(640,sideRoom-(layoutOpen ? layoutPanel.width:propertiesOpen ? 304:0)))
    readonly property real paletteWide: Math.max(266,Math.min(paletteWish,paletteMost))
    readonly property real propertiesMost: Math.max(304,Math.min(640,sideRoom-(palettesShown ? paletteWide:0)))
    readonly property real propertiesWide: Math.max(304,Math.min(propertiesWish,propertiesMost))
    readonly property real mixerMost: Math.max(290,Math.min(640,height-132-180-padsHeight-pianoHeight-brailleHeight-(timePanel.open ? timePanel.height:0)))
    readonly property real mixerHigh: Math.max(290,Math.min(mixerWish,mixerMost))
    // Platz eines Fensters. Liegt zu wenig davon auf einem Bildschirm, kommt es
    // auf den des Hauptfensters.
    function seated(spot,wide,high,screens) {
        const fits=s=>Math.min(spot[0]+wide,s[0]+s[2])-Math.max(spot[0],s[0])>=Math.min(160,wide) && spot[1]>=s[1] && spot[1]+40<=s[1]+s[3]
        if(spot.length===2 && screens.some(fits))return spot
        const own=screens.find(s=>root.x+root.width/2>=s[0] && root.x+root.width/2<s[0]+s[2] && root.y>=s[1] && root.y<s[1]+s[3]) || screens[0]
        return own ? [Math.round(own[0]+Math.max(0,(own[2]-wide)/2)),Math.round(own[1]+Math.max(0,own[3]-high-80))]:[0,0]
    }
    function allScreens() { return Array.from(Application.screens,s=>[s.virtualX,s.virtualY,s.width,s.height]) }
    function seatMixer() {
        const at=seated(mixerSpot,mixerWindow.width,mixerWindow.height,allScreens())
        mixerWindow.x=at[0]; mixerWindow.y=at[1]
    }
    readonly property int screenCount: Application.screens.length
    onScreenCountChanged: if(mixerWindow.visible)Qt.callLater(seatMixer)
    // Auswahlfenster des Mischers erscheinen im Hauptfenster.
    function ahead() { if(mixerApart)requestActivate() }
    property var strips: []
    property var levels: []
    property var reductions: []
    property var tuning: ({reference:4400,temperament:"equal",root:0,shift:0,preset:"",cents:Array(12).fill(0)})
    function loadMixer() {
        if(!mixerOpen && !tuningPanel.visible)return
        const reply=JSON.parse(velinBridge.request('{"op":"mixer"}')), next=reply.strips || []
        if(!effects.length)effects=reply.effects || []
        if(reply.tuning && JSON.stringify(reply.tuning)!==JSON.stringify(tuning))tuning=reply.tuning
        if(JSON.stringify(next)!==JSON.stringify(strips))strips=next
    }
    function mix(strip,change,live) {
        const command=Object.assign({op:"mix",strip:strip},change)
        if(live)velinBridge.request(JSON.stringify(Object.assign({live:true},command)))
        else send(command)
    }
    // Stufen für „Vorn“, im Mischer und in der Übefassung dieselben.
    readonly property var depths: [[qsTr("dezent"),50],[qsTr("deutlich"),100],[qsTr("stark"),160]]
    function askDepth(strip,button) {
        const menu=mixerApart ? apartDepth:depthMenu
        menu.strip=strip
        menu.popup(button,0,-menu.implicitHeight-4)
    }
    // Instrument eines Kanalzugs: eigener Klang oder ein installiertes Plugin.
    property int voiceStrip: 0
    function chooseVoice(strip,effects) {
        voiceStrip=strip
        voicePicker.search=""
        voicePicker.effects=!!effects
        voicePicker.source=""
        voicePicker.units=velinBridge.instruments(!!effects)
        if(!effects)readFonts()
        ahead()
        voicePicker.open()
    }
    function assignVoice(id,name) {
        velinBridge.stop()
        if(!send({op:"voice",strip:voiceStrip,id:id,name:name}))return
        loadMixer()
        const problem=velinBridge.loadInstruments()
        if(problem)warning=problem
        else if(id && !id.startsWith("sf:"))warning=velinBridge.hasOutput() ? velinBridge.showInstrument(voiceStrip):""
    }
    // SoundFonts, aus denen zuletzt gewählt wurde, und ihre Klänge.
    property var fontFiles: []
    property var fonts: []
    function readFonts() {
        const next=[]
        for(const path of fontFiles) {
            const known=fonts.find(f=>f.path===path)
            const own=known || JSON.parse(velinBridge.request(JSON.stringify({op:"soundfont",path:path})))
            if(own.presets)next.push(own)
        }
        fonts=next
    }
    function addFont(path) {
        const own=JSON.parse(velinBridge.request(JSON.stringify({op:"soundfont",path:path})))
        if(!own.presets) { warning=own.error || qsTr("Diese Datei ist kein lesbares SoundFont."); return false }
        fonts=[own].concat(fonts.filter(f=>f.path!==path)).slice(0,12)
        fontFiles=fonts.map(f=>f.path)
        voicePicker.source=path; voicePicker.search=""
        return true
    }
    // Effektkette eines Zugs. Regler wirken sofort, ein anderer Aufbau setzt
    // die Wiedergabe an derselben Stelle neu an.
    property var effects: []
    property int rackStrip: 0
    readonly property var rack: (strips[rackStrip] || {}).inserts || []
    function openRack(strip) { rackStrip=strip; ahead(); rackDialog.open() }
    function changeRack(action,change,live) {
        const command=Object.assign({op:"rack",strip:rackStrip,action:action},change)
        if(live){velinBridge.request(JSON.stringify(Object.assign({live:true},command)));return true}
        if(action==="knob" || action==="bypass")return send(command)
        const at=playing && !paused ? looped ? playedFrom:Math.max(0,playingSlot):-1
        stopPlayback()
        if(!send(command))return false
        loadMixer()
        const problem=velinBridge.loadInstruments()
        if(at>=0)startAt(at,0,null)
        if(problem)warning=problem
        return true
    }
    function addEffect(kind,id,name) {
        if(!changeRack("add",{kind:kind,id:id || "",name:name || ""}))return
        if(id && !warning && velinBridge.hasOutput())warning=velinBridge.showInstrument(rackStrip,rack.length-1)
    }
    function knobText(knob,value) {
        if(knob.unit==="dB")return root.fill(qsTr("%1 dB"),(value>0 ? "+":"")+(value/10).toFixed(1).replace(".",qsTr(",")))
        if(knob.unit===":1")return (value/10).toFixed(1).replace(".",qsTr(","))+" : 1"
        return value+" "+knob.unit
    }
    function clearLevels() { levels=[]; reductions=[] }
    function meter() {
        const result=JSON.parse(velinBridge.request('{"op":"meters"}'))
        const peaks=result.peaks || [], now=Date.now()
        reductions=result.reductions || []
        const back=0.18*Math.max(0,now-(meterTimer.last || now))
        meterTimer.last=now
        // Zehntel Dezibel: 18 dB je Sekunde Rücklauf, Spitzen stehen 1,5 s.
        levels=peaks.map((pair,i)=>pair.map((peak,side)=>{
            const old=(levels[i] || [])[side] || {level:-600,top:-600,since:0,over:false}
            const level=Math.max(peak,old.level-back,-600)
            const fresh=level>=old.top || now-old.since>1500
            return {level:level,top:fresh ? level:old.top,since:fresh ? now:old.since,over:old.over || peak>=0}
        }))
    }
    onMixerOpenChanged: {
        loadMixer()
        Qt.callLater(keepVisible)
    }
    onStateDataChanged: loadMixer()
    onProofChanged: velinBridge.guides(!proof)
    Timer {
        id: meterTimer
        property double last: 0
        interval: 40; repeat: true
        running: root.mixerOpen && (root.playing && !root.paused || root.levels.some(pair=>pair.some(side=>side.level>-600)))
        onTriggered: root.meter()
    }
    function toggleLoop() { looped=!looped;warning="" }
    function transportCommand(input) {
        const found=input.match(/^(schleife|klick|metronom|einzähler|vorzählen)(?: +(aus|[0-4]))?$/)
        if(!found)return false
        const off=found[2]==="aus"
        if(found[1]==="schleife")looped=off ? false:!looped
        else if(found[1]==="klick" || found[1]==="metronom")click=off ? false:!click
        else countIn=off ? 0:found[2] ? Number(found[2]):countIn ? 0:1
        warning=""
        return true
    }
    function stopPlayback() {
        velinBridge.stop()
        hopping=null
        playing=false
        paused=false
        stale=false
        playingSlot=-1
    }
    function play(fromBeginning) {
        if(recording){if(take.pulse)beat();else finishTake();return}
        if(playing && !paused && !fromBeginning) {
            if(velinBridge.pause(true))paused=true
            else {stopPlayback();warning=qsTr("Das Audiogerät ist nicht verfügbar.")}
            return
        }
        // Nach der Pause geht es wieder dort los, wo zuletzt gestartet wurde.
        const again=paused && !fromBeginning ? playedFrom:-1
        stopPlayback()
        if(!formReady())return
        // Ein gewählter Bereich begrenzt die Wiedergabe.
        const stop=fromBeginning ? null:rangeStop
        const none=!stateData.events.some(e=>e.pitches.length && e.slot+e.ticks>slot)
        // Hinter der letzten geschriebenen Note ist deren Takt zu hören.
        const start=again>=0 ? again:stop===null && (fromBeginning || none) ? (!fromBeginning && writing && signed ? barStart(barOf(signed.slot)):0):slot
        startAt(start,countIn,stop)
    }
    // Spielt nach der Pause genau dort weiter, wo sie den Klang anhielt.
    function resume() {
        if(paused && stale){
            const from=playedFrom, at=Math.max(0,Math.floor(playingAt)), stop=playedStop
            stopPlayback()
            startAt(at,0,stop,true)
            if(playing)playedFrom=from
        }
        else if(paused && velinBridge.pause(false))paused=false
        else play(false)
    }
    // Mit `kept` springt die Musik nur, das Bild bleibt, wo es ist.
    function startAt(start,count,stop,kept) {
        playedStop=stop
        velinBridge.request(JSON.stringify({op:"transport",cycle:looped,click:click,sound:clickSound,count:count,stop:stop,solo:sheet.loud}))
        warning=velinBridge.play(start,speed,-1)
        if(!warning){
            if(kept)steady(start)
            else {roaming=false;drift=0}
            playedFrom=start;playingSlot=start;playingAt=start;playing=true;keepVisible()
        }
    }
    // Aufnahme: Töne behalten ihre gespielte Zeit, geschrieben werden sie
    // gerastert. Jede Fassung ersetzt die vorige und bleibt ein Schritt.
    property var take: null
    property bool recording: false
    readonly property bool pulsing: recording && take.pulse
    property int raster: 1260
    property int recordCount: 1
    readonly property var rasters: [["1/4",5040],["1/8",2520],["1/16",1260],["1/32",630]]
    readonly property bool takeShown: !!take && !proof && (recording || stateData.taken===true)
    onRasterChanged: if(take && !take.pulse && take.tones.length && (recording || stateData.taken))writeTake()
    onPlayingChanged: {if(!playing)followedRow=-1;if(!playing && recording && !take.pulse)Qt.callLater(finishTake)}
    Timer { id: takeTimer; interval: 120; onTriggered: root.writeTake() }
    function record(pulse) {
        if(recording){finishTake();return}
        if(proof || slot>=stateData.end){warning=proof ? qsTr("Zum Aufnehmen verlasse die Druckansicht."):qsTr("Ende des Stücks");return}
        stopPlayback()
        if(!formReady())return
        const at=slot
        if(!pulse){
            velinBridge.request(JSON.stringify({op:"transport",click:true,sound:clickSound,count:recordCount,record:true,staff:staff,voice:voice}))
            warning=velinBridge.play(at,speed,-1)
            if(warning)return
            playedFrom=at;playingSlot=at;playingAt=at;playing=true
        }
        warning=""
        struck=[]
        roaming=false; drift=0
        take={pulse:!!pulse,staff:staff,voice:voice,slot:at,at:at,tones:[],held:({}),written:false}
        recording=true
        keepVisible()
    }
    function finishTake() {
        if(!recording)return
        const now=take.pulse ? take.at:playing ? velinBridge.struck():playingAt
        for(const key of Object.keys(take.held))releaseKey(Number(key),now)
        recording=false
        if(!take.pulse && playing)stopPlayback()
        velinBridge.request('{"op":"transport"}')
        const open=takeTimer.running
        takeTimer.stop()
        if(open)writeTake()
        if(!take.tones.length)take=null
        else if(take.pulse)slot=Math.min(stateData.end,take.at)
    }
    function writeTake() {
        // Beim Puls stehen gehaltene Töne schon bis zur letzten Zählzeit da.
        const held=take.pulse ? Object.keys(take.held).filter(k=>take.held[k]<take.at).map(k=>[Number(k),take.held[k],take.at]):[]
        const tones=take.tones.concat(held)
        if(tones.length && send({op:"take",staff:take.staff,voice:take.voice,slot:take.slot,step:take.pulse ? 315:raster,tones:tones,spelling:midiSpelling,again:take.written}))take.written=true
    }
    // Abgehörte Töne kommen in Sekunden. Ihr Tempo lässt sich danach ändern.
    property bool hearing: false
    function hearFile(path) {
        if(hearing || recording)return false
        if(proof || slot>=stateData.end){warning=proof ? qsTr("Zum Abhören verlasse die Druckansicht."):qsTr("Ende des Stücks");return false}
        if(kit){fail(qsTr("Wähle eine Zeile mit Tonhöhen."));return false}
        stopPlayback()
        take=null
        hearing=true
        warning=root.fill(qsTr("Hört %1 ab …"),fileName(path))
        velinBridge.listen(path)
        return true
    }
    function heardAll(text) {
        hearing=false
        const own=JSON.parse(text || "{}")
        if(own.error){warning=own.error;return}
        if(!own.tones || !own.tones.length){fail(qsTr("In dieser Aufnahme ist keine Melodie zu erkennen."));return}
        take={pulse:false,heard:own.tones,clear:own.clear,tempo:own.tempo,staff:staff,voice:voice,slot:slot,at:slot,tones:[],held:({}),written:false}
        paceHeard(1)
    }
    function paceHeard(factor) {
        const next=take.tempo*factor
        if(next<20 || next>400){fail(qsTr("Das Tempo läge außerhalb von 20 bis 400."));return}
        const old=[take.tempo,take.tones], first=take.heard[0][1], per=next/60*whole/4
        take.tempo=next
        take.tones=take.heard.map(t=>[t[0],take.slot+(t[1]-first)*per,take.slot+(t[2]-first)*per])
        writeTake()
        if(!take.written){[take.tempo,take.tones]=old;return}
        take=Object.assign({},take)
        const vague=take.heard.filter(t=>t[3]<0.7).length
        warning=root.fill(qsTr("%1 gehört%2.%3"),take.heard.length+(take.heard.length===1 ? qsTr(" Ton"):qsTr(" Töne")),(vague ? root.fill(qsTr(", %1 davon unsicher"),vague):""),(take.clear<0.5 ? qsTr(" Die Aufnahme klingt mehrstimmig oder geräuschhaft, prüfe das Ergebnis."):""))
        area.tell(warning)
        keepVisible()
    }
    function releaseKey(key,now) {
        const from=take.held[key]
        delete take.held[key]
        if(from===undefined || take.pulse && now<=from)return
        // Was noch im Vorzähler liegt, gehört nur knapp vor der Eins dazu.
        if(from<take.slot-raster/2)return
        take.tones.push([key,Math.max(take.slot,from),Math.max(take.slot,now)])
        takeTimer.restart()
    }
    function recordKey(key,velocity) {
        const now=take.pulse ? take.at:velinBridge.struck()
        if(!take.pulse)velinBridge.request(JSON.stringify({op:"press",staff:take.staff,key:key,velocity:velocity}))
        if(velocity<1){releaseKey(key,now);return}
        if(take.held[key]!==undefined)releaseKey(key,now)
        if(kit && take.pulse){take.tones.push([key,now,now+value]);writeTake()}
        else take.held[key]=now
        if(take.pulse && preview && send({op:"audition",midi:Object.keys(take.held).map(Number).concat(kit ? [key]:[])}))warning=velinBridge.play(0,1,take.staff)
    }
    // Ein Puls schaltet um den gewählten Notenwert weiter.
    function beat() {
        take.at+=value
        writeTake()
        slot=Math.min(stateData.end,take.at)
        keepVisible()
    }
    function recordCommand(input) {
        const found=/^(?:aufnahme|record)(?: +(puls|pulse|klick|click|vorzähler +([0-4])|raster +1\/(4|8|16|32)))?$/.exec(input)
        if(!found)return false
        if(found[2])recordCount=Number(found[2])
        else if(found[3])raster=whole/Number(found[3])
        else record(/^pul/.test(found[1] || ""))
        return true
    }
    // Eine andere Stelle zu wählen beendet die Pause, weiter geht es von dort.
    Connections {
        target: root
        function onSlotChanged() { root.headAt=-1;if(root.paused && !root.holding)root.stopPlayback() }
        function onStaffChanged() { root.headAt=-1;if(root.paused && !root.holding)root.stopPlayback() }
    }
    FrameAnimation {
        running: root.playing && !root.paused
        onTriggered: {
            root.checkHop()
            const pos=velinBridge.position()
            if(pos<0){if(!root.hopping)root.stopPlayback();return}
            const at=Math.min(root.stateData.end-0.001,velinBridge.place())
            root.playingAt=at
            if(root.drift)root.drift=Math.abs(root.drift)<0.5 ? 0:root.drift*Math.exp(-Math.min(0.05,frameTime)*2.5)
            root.watch(at)
            root.followPlay(at,false)
            const now=Math.floor(at), was=root.playingSlot
            if(was!==now){root.playingSlot=now;if(root.follow==="glide" || root.viewMode===1)root.keepSeen(true)}
        }
    }
    Connections {
        target: velinBridge
        function onClipChanged() { root.takeClip() }
        function onPackShare(at,share) { exportPanel.at=at;exportPanel.share=share }
        function onPacked(at,problem,lost) { exportPanel.packed(at,problem,lost) }
        function onPackDone(problem) { exportPanel.finish(problem) }
        function onAudioExported(message) { root.warning=message; if(sharePanel.waiting)sharePanel.finish(message) }
        function onHeard(melody) { root.heardAll(melody) }
        function onUnheard(problem,preview) {
            if(!preview)root.stopPlayback()
            root.warning=preview && root.muteSlash ? root.muteText:problem
            root.muteSlash=false
        }
    }
    property bool closingApproved: false
    property string pending: ""
    property string backupError: ""
    property bool proceedAfterSave: false
    function checkBackup() {
        backupError=JSON.parse(velinBridge.request('{"op":"backup"}')).backup || ""
        if(backupError)backupTimer.restart()
    }
    Timer { id:backupTimer; interval:1500; onTriggered:root.checkBackup() }
    property int dotted:0
    property bool triplet:false
    // Teilung aus so vielen Werten in der Zeit von so vielen.
    property var ratio:[3,2]
    readonly property int whole: 20160
    readonly property int eighth: whole/8
    /// Taktart dieser Zeile, falls sie von den anderen abweicht.
    readonly property var ownMeter: ((currentBar || {}).meters || [])[staff] || null
    readonly property real pace: ownMeter ? ownMeter.share[0]/ownMeter.share[1]:1
    readonly property int value: Math.round(whole*(2-Math.pow(2,-dotted)) * Math.pow(2,length)*pace)
    readonly property int stride: triplet ? value*ratio[1]/ratio[0]:value
    // Kleinster Schritt des Cursors, höchstens eine Achtel.
    readonly property int grain: Math.min(Math.round(eighth*pace),value)
    // Zuletzt gesetzte Note. Sie bleibt gewählt, bis der Cursor weiterzieht.
    property var placed: null
    readonly property var fresh: {
        const p=writing ? justSet():null
        return p ? eventAt(p.staff,p.voice,p.slot):null
    }
    // Beim Schreiben steht der Cursor schon hinter der gemeinten Note.
    readonly property var signed: {
        if(!writing && selected && selected.pitches.length)return selected
        if(fresh)return fresh
        const before=eventsIn(staff,stateData.bars[barOf(Math.max(0,slot-1))] || {start:0,ticks:0})
        return writing ? before.find(e=>e.voice===voice && e.slot+e.ticks===slot && e.pitches.length):undefined
    }
    // Umschließt die Auswahl eines Textfelds mit einer Auszeichnung oder löst sie.
    function markUp(field: TextEdit,sign: string) {
        const from=field.selectionStart, to=field.selectionEnd, inner=field.text.slice(from,to), size=sign.length
        if(field.text.slice(from-size,from)===sign && field.text.slice(to,to+size)===sign){
            field.remove(to,to+size);field.remove(from-size,from)
            field.select(from-size,to-size)
            return
        }
        field.insert(to,sign);field.insert(from,sign)
        if(inner)field.select(from+size,to+size)
        else field.cursorPosition=from+size
    }
    // Setzt eine Linie und öffnet gleich ihre Texte.
    function addLine() {
        const known=stateData.marks.filter(m=>m.kind==="line").map(m=>m.id)
        if(!sign("linie"))return
        const own=stateData.marks.find(m=>m.kind==="line" && !known.includes(m.id))
        if(own){choosePart("mark/"+own.id);linePanel.open()}
    }
    // Raum vor der Note, Breite der Takte oder Raum über dem System.
    // Raum unter oder über einer Notenzeile, in Linienabständen.
    readonly property var staffRooms: {
        const found=[]
        for(const name of Object.keys(stateData.placements || {})){
            const own=name.split("/")
            if(!["under","over","exact"].includes(own[0]))continue
            const bar=stateData.bars.findIndex(b=>b.id===own[1]), line=frame.staves.findIndex(s=>s.id===own[2])
            if(bar>=0 && line>=0)found.push({name:name,kind:own[0],bar:bar,staff:line,row:stateData.bars[bar].row,size:stateData.placements[name][1]/100})
        }
        return found
    }
    // Alle Takte einer Zeile teilen sich ihren Raum.
    function roomOf(kind) {
        const row=currentBar ? currentBar.row:-1
        if(kind==="row")return stateData.bars.map((b,i)=>({bar:i,row:b.row,size:(stateData.placements["spacer/"+b.id] || [0,0])[1]/100})).filter(b=>b.row===row && b.size).sort((a,b)=>b.size-a.size)[0] || null
        return staffRooms.find(r=>r.kind===kind && r.row===row && r.staff===staff) || null
    }
    // Der Raum, den die Zeile zur nächsten sichtbaren gerade hat.
    function gapNow(over) {
        const place=placeOf(rowOf(slot)), by=over ? -1:1
        let next=staff+by
        while(place.hidden.includes(next))next+=by
        return next<0 || next>=place.lines.length ? 8:Math.max(0,Math.round(Math.abs(place.lines[next]-place.lines[staff])*3/28-4))
    }
    function makeRoom(kind,wish) {
        const own=["note","bar"].includes(kind) ? null:roomOf(kind)
        // Ein neuer Raum beginnt beim jetzigen, damit der erste Schritt schon wirkt.
        if(!own && wish.by && ["under","over","exact"].includes(kind))wish={to:100*gapNow(kind==="over")+wish.by}
        if(many && ["note","bar"].includes(kind)){
            const runs=chosenRuns(), wide=runs.reduce((a,r)=>a ? Object.assign({},a,{slot:Math.min(a.slot,r.slot),last:Math.max(a.last,r.last)}):r,null)
            const list=kind==="bar" ? (wide ? [wide]:[]):picked.length ? lanes(true):runs
            if(list.length)return sendAll(list.map(l=>Object.assign({op:"room",kind:kind},l,{last:l.last>l.slot ? l.last:null},wish)),true)
        }
        return send(Object.assign({op:"room",kind:kind,staff:staff,voice:voice,slot:own ? barStart(own.bar):slot,last:!own && rangeEnd>slot ? rangeEnd:null},wish))
    }
    readonly property var roomNow: ({note:selected ? (selected.room || 0)/100:0,
        bar:100+((stateData.placements["stretch/"+(currentBar ? currentBar.id:"")] || [0])[0]),
        row:(roomOf("row") || {size:0}).size,under:(roomOf("under") || {size:0}).size,over:(roomOf("over") || {size:0}).size,exact:(roomOf("exact") || {size:0}).size})
    function sign(text) {
        if(many){
            // Ein Bogen verbindet auch zwei Noten verschiedener Zeilen oder Stimmen.
            const pair=text==="bogen" ? picked.filter(n=>n.startsWith("note/")).map(n=>n.split("/").slice(1).map(Number)).sort((a,b)=>a[2]-b[2]):[]
            if(pair.length===2 && picked.length===2 && (pair[0][0]!==pair[1][0] || pair[0][1]!==pair[1][1]))
                return send({op:"span",staff:pair[0][0],voice:pair[0][1],slot:pair[0][2],to:pair[1][0],to_voice:pair[1][1],last:pair[1][2]})
            const own=lanes(true).filter(l=>picked.length || !stateData.events.some(e=>e.staff===l.staff && e.voice<l.voice && e.slot===l.slot))
            const has=l=>{const signs=(eventAt(l.staff,l.voice,l.slot) || {}).signs || [];return (Acts.pairs[text] || [text]).every(s=>signs.includes(s))}
            // Fehlt das Zeichen irgendwo, kommt es nur dort hinzu.
            const list=picked.length && !own.every(has) ? own.filter(l=>!has(l)):own
            return sendAll(list.map(l=>({op:"expression",staff:l.staff,voice:l.voice,slot:l.slot,end:l.last>l.slot ? l.last:null,text:text})),true)
        }
        if(!signed){fail(qsTr("Wähle zuerst eine Note."));return false}
        return send({op:"expression",staff:staff,voice:voice,slot:signed.slot,end:rangeEnd>slot ? rangeEnd:null,string:writing ? null:bentString,text:text})
    }
    // Ein getippter Befehl gilt allem Gewählten.
    function utter(text) {
        if(many && lanes(true).length)return sign(text)
        return send({op:"expression",staff:staff,voice:voice,slot:slot,end:rangeEnd>slot ? rangeEnd:null,string:bentString,text:text})
    }
    // Derselbe Text an jeder gewählten Stelle, je Instrument einmal.
    function inscribe(kind,text) {
        const seen=new Set(), own=many && !["mark","score"].includes(kind) ? lanes(true):[]
        const list=own.filter(l=>{
            const key=(kind==="figures" ? "s"+l.staff:"i"+frame.staves[l.staff].instrument)+"/"+l.slot
            if(seen.has(key))return false
            seen.add(key)
            return true
        }).map(l=>({op:"text",kind:kind,staff:l.staff,slot:l.slot,text:text}))
        return list.length ? sendAll(list,true):send({op:"text",kind:kind,staff:staff,slot:slot,text:text})
    }
    // Liedtext, Akkorde und Texte entstehen direkt an der Note.
    function editText(kind) {
        if(proof)return
        if(playing && !afloat)stopPlayback()
        meddle()
        textEntry.show(kind)
    }
    // Schreibweise der Akkordsymbole. Sie gilt im ganzen Stück, und das
    // nächste beginnt mit ihr.
    property var chordHabit: ({})
    property bool chordWaysOpen: false
    readonly property var chordMark: partMark ? (partMark.kind==="chord" ? partMark:undefined):selected ? markAt("chord"):undefined
    readonly property var chordWays: [
        ["major",qsTr("Dur"),[qsTr("Wie getippt"),"C","Cmaj","CM","C△"]],
        ["seventh",qsTr("Große Septime"),[qsTr("Wie getippt"),"Cmaj7","Cma7","CM7","C△7","C△","Cj7"]],
        ["minor",qsTr("Moll"),[qsTr("Wie getippt"),"Cm","C−","Cmi","Cmin"]],
        ["diminished",qsTr("Vermindert"),[qsTr("Wie getippt"),"Cdim","C°"]],
        ["half",qsTr("Halbvermindert"),[qsTr("Wie getippt"),"Cm7♭5","Cø","Cø7"]],
        ["augmented",qsTr("Übermäßig"),[qsTr("Wie getippt"),"Caug","C+"]],
        ["place",qsTr("Zusatz"),[qsTr("Auf der Zeile"),qsTr("Hochgestellt"),qsTr("Nur Zahlen hoch")]],
        ["face",qsTr("Schrift"),[qsTr("Grotesk"),qsTr("Wie das Blatt")]]]
    function spellChords(change) {
        if(send(Object.assign({op:"chords"},change)))chordHabit=Object.assign({},frame.page.chords)
    }
    function markAt(kind) {
        const at=kind==="mark" ? barStart(barOf(slot)):slot
        return stateData.marks.find(m=>m.kind===kind && m.slot===at && (m.all || m.staff===staff || m.staff===staff-line.part))
    }
    function toggleMark() {
        if(proof)return
        send({op:"text",kind:"mark",staff:staff,slot:slot,text:"",remove:!!markAt("mark")})
    }
    // Umbrüche gelten vor dem Takt am Cursor, bei einem Bereich für alle Takte.
    readonly property string wrapHere: (stateData.bars[turnBar] || {}).wrap || "free"
    readonly property int turnBar: barOf(Math.min(slot,stateData.end-1))
    function breakAt(kind) {
        const bar=turnBar
        if(bar<1){fail(qsTr("Vor dem ersten Takt gibt es keinen Umbruch."));return false}
        const now=stateData.bars[bar].wrap || "free"
        return send({op:"breaks",list:[{bar:bar,kind:now===kind ? "free":kind}]})
    }
    function keepTogether() {
        const from=turnBar, to=rangeEnd>slot ? barOf(rangeEnd):from
        if(to===from){fail(qsTr("Wähle zuerst einen Bereich über mehrere Takte."));return false}
        const list=[{bar:from,kind:"line"}]
        for(let bar=from+1;bar<=to;++bar)list.push({bar:bar,kind:"keep"})
        return send({op:"breaks",list:list})
    }
    // Schiebt den Takt am Cursor in die Zeile darunter oder darüber.
    function shiftBar(down) {
        const bar=turnBar, row=stateData.bars[bar].row, next=systems[row+1]
        if(down){
            if(stateData.bars[bar].first){fail(qsTr("Der erste Takt einer Zeile bleibt in ihr."));return false}
            const list=[{bar:bar,kind:"line"}]
            for(let k=bar+1;k<=(next===undefined ? bar:next);++k)list.push({bar:k,kind:"keep"})
            return send({op:"breaks",list:list})
        }
        if(row<1){fail(qsTr("Darüber gibt es keine Zeile."));return false}
        const list=[]
        for(let k=systems[row];k<=bar;++k)list.push({bar:k,kind:"keep"})
        if(bar+1<stateData.bars.length)list.push({bar:bar+1,kind:"line"})
        return send({op:"breaks",list:list})
    }
    // Wiederholungen, Klammern und Sprünge gelten für ganze Takte.
    // Öffnet das Befehlsfeld mit einem Anfang, der nur noch zu ergänzen ist.
    function ask(start) { commands.open(); query.text=start }
    function form(kind,more) {
        if(proof)return false
        let [first,last]=barRange()
        // Am gewählten Taktstrich beginnt der nächste Takt.
        if(wallChosen){
            const bar=wallBar(chosenPart), to=["open","repeat","volta","segno","coda","place"].includes(kind) ? bar+1:bar
            if(to<0 || to>=stateData.bars.length){warning=to<0 ? qsTr("Vor dem ersten Takt endet nichts."):qsTr("Hier endet das Stück.");return false}
            first=last=to
        }
        const hold=[rangeEnd,block,picked,chosenPart], done=send(Object.assign({op:"form",kind:kind,first:first,last:last},kind==="repeat" ? {replace:true}:{},more || {}))
        if(done){rangeEnd=hold[0];block=hold[1];picked=hold[2];if(hold[3].startsWith("bar/"))chosenPart=hold[3]}
        return done
    }
    function formCommand(input,plain) {
        // Der Name behält seine Schreibweise.
        const named=/^(ziel|weiter bei|springe zu|sprung zu)\s+(.+)$/i.exec(plain || input)
        if(named)return form(named[1].toLowerCase()==="ziel" ? "place":"goto",{name:named[2].trim()})
        const side=/^wiederholung (anfang|ende|ende und anfang)$/.exec(input)
        if(side)return form({anfang:"open",ende:"close"}[side[1]] || "both")
        if(input==="zur coda zeichen")return form("tocoda",{name:"coda"})
        const edge=/^(?:klammer|volta)((?: *[0-9]+[.,]?)+) (offen|zu|geschlossen)$/.exec(input)
        if(edge)return form("volta",{numbers:edge[1].match(/[0-9]+/g).map(Number),closed:edge[2]!=="offen"})
        const found=input.match(/^(wiederholung|klammer|volta|segno|coda|fine|zur coda|d\.? ?c\.?|da capo|d\.? ?s\.?|dal segno|ohne form)(?: +al +(fine|coda))?((?: *[0-9]+[.,]?)*)$/)
        if(!found)return null
        const numbers=(found[3].match(/[0-9]+/g) || []).map(Number), until=found[2] ? {until:found[2]}:{}
        const word=found[1].replace(/[. ]/g,"")
        if(word==="wiederholung")return form("repeat",numbers.length ? {count:numbers[0]}:{})
        if(word==="klammer" || word==="volta")return form("volta",{numbers:numbers})
        const kinds={segno:"segno",coda:"coda",fine:"fine",zurcoda:"tocoda",dc:"dacapo",dacapo:"dacapo",ds:"dalsegno",dalsegno:"dalsegno",ohneform:"clear"}
        return form(kinds[word],until)
    }
    readonly property var barlines: [[qsTr("Einfach"),"single"],[qsTr("Doppelt"),"double"],[qsTr("Gestrichelt"),"dashed"],[qsTr("Gepunktet"),"dotted"],[qsTr("Schlussstrich"),"end"],[qsTr("Umgekehrter Schlussstrich"),"reverse"],[qsTr("Dick"),"heavy"],[qsTr("Doppelt dick"),"heavies"],[qsTr("Unsichtbar"),"none"]]
    // Strich am Ende des Takts am Cursor oder des gewählten Bereichs.
    function barline(name) {
        const kind=barlines.find(l=>means(l[0],name) || l[1]===name.toLowerCase()) || barlines.find(l=>l[0].toLowerCase().startsWith(name.toLowerCase()) && name)
        if(!kind){fail(qsTr("Wähle einfach, doppelt, gestrichelt, gepunktet, Schlussstrich, umgekehrt, dick, doppelt dick oder unsichtbar."));return false}
        const bar=wallChosen ? wallBar(chosenPart):barRange()[1]
        if(bar<0){fail(qsTr("Vor dem ersten Takt steht kein eigener Strich."));return false}
        return send({op:"barline",bar:bar,kind:kind[1]})
    }
    // Ein offener Sprung hält die Wiedergabe an und zeigt seinen Takt.
    function formReady() {
        const open=stateData.form
        if(!open || stateData.repeats===false)return true
        rangeEnd=-1;slot=barStart(open.bar);keepVisible()
        warning=root.fill(qsTr("%1: %2 Ohne Wiederholungen hören geht über das Tempomenü."),barTitle(open.bar),qsTr(open.text))
        return false
    }
    readonly property bool hasChords: stateData.marks.some(m=>m.kind==="chord")
    readonly property bool chordsHeard: stateData.marks.some(m=>m.kind==="chord" && m.heard)
    // Eine Verzierung nennt hinter ihrem Namen den Abstand der Nebennote.
    readonly property var nearSigns: ["trill","short-trill","mordent"]
    function hasSign(name) { return Acts.pairs[name] ? Acts.pairs[name].every(hasSign):!!signed && (signed.signs || []).some(s=>s===name || [...nearSigns,"breath","caesura"].includes(name) && s.startsWith(name+" ")) }
    readonly property string graced: nearSigns.find(n=>hasSign(n)) || ""
    readonly property bool slurred: !!signed && stateData.marks.some(m=>m.kind==="slur" && m.staff===staff && m.voice===voice && m.slot===signed.slot)
    function toggleTriplet() {
        divide([3,2])
    }
    function divide(wanted) { group(wanted,false) }
    /// Mit `nest` nur den gewählten Wert innerhalb seiner Teilung.
    function group(wanted,nest) {
        if(several){if(sendAll(chosenEvents().map(e=>({op:"triplet",staff:e.staff,voice:e.voice,slot:e.slot,tuplet:wanted,nest:nest})),true))ratio=wanted;return}
        if(!writing && selected){
            send({op:"triplet",staff:staff,voice:voice,slot:slot,tuplet:wanted,nest:nest})
            if(!warning)ratio=wanted
            return
        }
        writing=true;dotted=0;warning=""
        triplet=!triplet || ratio[0]!==wanted[0] || ratio[1]!==wanted[1]
        ratio=wanted
    }
    readonly property var groupShown: selected && selected.ratio ? selected.ratio:writing && triplet ? ratio:null
    function isGroup(wanted) { return !!groupShown && groupShown[0]===wanted[0] && groupShown[1]===wanted[1] }
    readonly property var divisions: [[2,3,qsTr("Duole")],[3,2,qsTr("Triole")],[4,3,qsTr("Quartole")],[5,4,qsTr("Quintole")],[6,4,qsTr("Sextole")],[7,4,qsTr("Septole")],[8,6,qsTr("Oktole")],[9,8,qsTr("Nonole")]]
    function toggleTie() {
        if(several){sendAll(chosenEvents().map(e=>({op:"tie",staff:e.staff,voice:e.voice,slot:e.slot,length:e.length,dotted:e.dotted})),true);return}
        const here=selected, added=!here || !here.pitches.length
        const distance=here ? here.ticks:value
        if(!send({op:"tie",staff:staff,voice:voice,slot:slot,length:length,dotted:dotted}))return
        if(added && writing)slot=Math.min(stateData.end,slot+distance)
        keepVisible()
    }
    readonly property int dots: writing ? dotted:selected ? selected.dotted:0
    // Ein oder zwei Punkte. Derselbe Griff noch einmal nimmt sie zurück.
    // Neue Dauer für alles Gewählte. Was im Weg steht, weicht. Der Wert gilt
    // danach auch beim Schreiben. `n` oder `dots` ohne Angabe bleiben je Note.
    // Eine Pause ändert ihre Länge wie eine Note. Die eines leeren Takts erst,
    // wenn sie selbst angeklickt ist, sonst meint der Wert die nächste Note.
    property bool tapped: false
    readonly property bool pausing: !writing && !several && !!silence && (!silence.full || tapped)
    function pauseOf(own) { return Object.assign({pitches:[],ticks:whole*(2-Math.pow(2,-own.dotted))*Math.pow(2,own.length)},own) }
    function pickedRests() {
        return picked.map(n=>n.split("/")).filter(p=>p[0]==="rest" || p[0]==="note" && (eventAt(...p.slice(1,4).map(Number)) || {pitches:[1]}).pitches.length===0).map(p=>{
            const n=p.slice(1).map(Number)
            return eventAt(n[0],n[1],n[2]) || pauseOf(Object.assign({staff:n[0],voice:n[1],slot:n[2]},restValue(n[2],n[3],n[4])))
        })
    }
    function resizeTo(n,dots) {
        const small=gracesPicked()
        if(small.length && n!==null){
            const done=sendAll(small.map(g=>Object.assign({op:"grace",length:Math.max(-6,Math.min(0,n))},g)))
            if(!done || !lanes(true).length)return done
        }
        const wide=many || rangeEnd>slot, size=(l,d)=>whole*(2-Math.pow(2,-d))*Math.pow(2,l), list=[], ends={}
        const own=wide ? lanes(true).reduce((all,l)=>all.concat(stateData.events.filter(e=>e.staff===l.staff && e.voice===l.voice && e.pitches.length && e.slot>=l.slot && e.slot<=l.last)),[]):[selected || pauseOf(silence)]
        // Sind nur Pausen gewählt, gilt der Wert ihnen.
        if(!own.length)own.push(...pickedRests().sort((a,b)=>a.slot-b.slot))
        for(const e of own){
            const lane=e.staff+"/"+e.voice
            // Eine verlängerte Note hat diese gerade verdrängt.
            if(e.slot<(ends[lane] || 0))continue
            const to=n===null ? e.length:n, dot=dots===null ? Math.min(e.dotted,to+6):Math.min(dots,to+6)
            ends[lane]=e.slot+size(to,dot)*e.ticks/size(e.length,e.dotted)
            list.push({op:"resize",staff:e.staff,voice:e.voice,slot:e.slot,length:to,dotted:Math.max(0,dot),rest:!e.pitches.length})
        }
        if(!(wide ? sendAll(list):send(list[0])))return false
        // Eine Pause aus einer Lücke hat jetzt einen eigenen Einsatz.
        if(picked.some(n=>n.startsWith("rest/")))picked=picked.map(n=>{const p=n.split("/").map(Number);return n.startsWith("rest/") ? restName(p[1],p[2],p[3],p[4],p[5]):n})
        length=list[0].length; dotted=list[0].dotted
        // Von einem Bereich kann das Ende verdrängt sein.
        if(rangeEnd>slot)rangeEnd=list[list.length-1].slot>slot ? list[list.length-1].slot:-1
        else if(picked.length)picked=picked.filter(name=>{const p=name.split("/").map(Number);return !name.startsWith("note/") || !!eventAt(p[1],p[2],p[3])})
        return true
    }
    function toggleDot(count){
        const n=count || 1
        if(!writing && (selected || many || pausing)){
            // Bei mehreren gehen die Punkte erst weg, wenn alle sie haben.
            const own=many ? lanes(true).reduce((all,l)=>all.concat(stateData.events.filter(e=>e.staff===l.staff && e.voice===l.voice && e.pitches.length && e.slot>=l.slot && e.slot<=l.last)),[]):[selected || silence]
            if(!own.length)own.push(...pickedRests())
            resizeTo(null,own.length && own.every(e=>e.dotted===n) ? 0:n)
        }
        else if(length-n< -6)warning=qsTr("Punkte unter einer Vierundsechzigstel gibt es nicht.")
        else {writing=true;triplet=false;dotted=dotted===n ? 0:n;warning=""}
    }
    function barOf(t) {
        const bars=stateData.bars
        let low=0, high=bars.length-1
        while(low<high){
            const mid=(low+high+1)>>1
            if(t>=bars[mid].start)low=mid
            else high=mid-1
        }
        return Math.max(0,low)
    }
    // Der Kern liefert Einsätze nach Zeile und Takt geordnet. Binäre Suche
    // hält die Eingabe auch bei Zehntausenden Noten schnell.
    function firstEvent(l,start) {
        const events=stateData.events
        let low=0, high=events.length
        while(low<high){
            const mid=(low+high)>>1, e=events[mid]
            if(e.staff<l || (e.staff===l && e.slot<start))low=mid+1
            else high=mid
        }
        return low
    }
    function eventsIn(l,bar) {
        const first=firstEvent(l,bar.start)
        return stateData.events.slice(first,Math.max(first,firstEvent(l,bar.start+bar.ticks)))
    }
    /// Was auf dieser Zeile steht, auch von der Nachbarzeile geliehene Töne.
    function eventsOn(l,bar) {
        const home=e=>e.staff+(e.look ? e.look.staff:0)===l
        return [l,l-1,l+1].filter(i=>i>=0 && i<frame.staves.length).reduce((all,i)=>all.concat(eventsIn(i,bar).filter(home)),[])
    }
    function eventAt(l,v,t) {
        const events=stateData.events, bar=barOf(t), stop=barStart(bar+1)
        // Alle früheren Takte liegen vor dem Taktbeginn, alle Stimmen dahinter.
        for(let i=firstEvent(l,barStart(bar));i<events.length;++i){
            const e=events[i]
            if(e.staff!==l || e.slot>=stop)return undefined
            if(e.voice===v && e.slot===t)return e
        }
        return undefined
    }
    // Gezählt wird ab dem ersten vollen Takt, davor steht der Auftakt.
    readonly property int lead: stateData.bars.length && stateData.bars[0].pickup ? 1:0
    // Ausgenommene Takte haben keine Zahl, eine neue Zählung darf Zahlen wiederholen.
    function barTitle(i) {
        const bar=stateData.bars[i], n=bar && bar.number!==undefined ? bar.number:i+1-lead
        return n>0 ? root.fill(qsTr("Takt %1"),n):i<lead ? qsTr("Auftakt"):qsTr("Takt ohne Zahl")
    }
    function barSpan(from,to) {
        if(from===to)return barTitle(from)
        const a=barTitle(from), b=barTitle(to), plain=/^Takt [0-9]+$/
        return plain.test(a) && plain.test(b) ? root.fill(qsTr("Takte %1 bis %2"),a.slice(5),b.slice(5)):root.fill(qsTr("%1 bis %2"),a,b)
    }
    function goToBar(i) { rangeEnd=-1; slot=barStart(i); keepVisible(); return true }
    // Wählt ganze Takte in der Stimme am Cursor.
    function selectBars(from,to) {
        goToBar(from)
        const own=eventsIn(staff,stateData.bars[to]).filter(e=>e.voice===voice)
        const last=own.length ? own[own.length-1].slot:barStart(to)
        rangeEnd=last>slot ? last:-1
        return true
    }
    // Takt 23, Takte 4 bis 9, Seite 2, Übemarke D oder ein Text im Stück.
    function find(text) {
        const wish=text.trim().toLowerCase()
        const bars=wish.match(/^(?:takte? *)?([0-9]+)(?: *(?:-|–|bis) *([0-9]+))?$/)
        if(bars){
            const at=n=>n===0 && lead ? 0:stateData.bars.findIndex(b=>b.number===n && n>0)
            const from=at(Number(bars[1])), to=at(Number(bars[2] || bars[1]))
            if(from<0 || to<0){
                const highest=stateData.bars.reduce((n,b)=>Math.max(n,b.number || 0),0)
                warning=root.fill(qsTr("Wähle einen Takt von 1 bis %1."),highest)
                return false
            }
            return bars[2] ? selectBars(Math.min(from,to),Math.max(from,to)):goToBar(from)
        }
        if(wish==="auftakt" && lead)return goToBar(0)
        const page=wish.match(/^seite *([0-9]+)$/)
        if(page){
            const row=systems.findIndex((s,i)=>placeOf(i).page===Number(page[1])-1)
            if(row<0){fail(qsTr("Diese Seite gibt es nicht."));return false}
            return goToBar(systems[row])
        }
        const name=wish.replace(/^(probenmarke|übemarke|marke) */,"")
        const order=stateData.marks.slice().sort((a,b)=>a.slot-b.slot)
        const found=order.find(m=>m.kind==="mark" && String(m.value).toLowerCase()===name)
            || order.find(m=>["text","score","expression","tempo","gradual","lyric","chord"].includes(m.kind) && name && String(m.text || m.value).toLowerCase().includes(name))
        if(!found){fail(qsTr("Nichts gefunden. Zum Beispiel: Takt 8, Takte 4 bis 9, Seite 2 oder D."));return false}
        if(!found.all)staff=found.staff
        rangeEnd=-1; slot=Math.min(found.slot,stateData.end-1); keepVisible()
        return true
    }
    function rowOf(t) { const bar=stateData.bars[barOf(t)]; return bar ? bar.row:0 }
    function barStart(i) { return i<stateData.bars.length ? stateData.bars[i].start:stateData.end }
    readonly property var currentBar: stateData.bars[barOf(slot)]
    function patched(list,cut) {
        // Der alte Stand entfällt, deshalb genügt die Änderung am Ort.
        if(cut[1]===cut[2].length)for(let i=0;i<cut[1];++i)list[cut[0]+i]=cut[2][i]
        else list.splice(cut[0],cut[1],...cut[2])
        return list
    }
    // Zuletzt gezeigte Ansichten dieses Stands, die älteste zuerst.
    property var former: []
    function send(cmd) {
        const here=cmd.staff===staff && cmd.slot===slot
        // Einsetzen braucht nur eine Stelle, keine Auswahl.
        if(nothing && here && cmd.action!=="paste" && noteOps.includes(cmd.op)){fail(qsTr("Wähle zuerst eine Note oder einen Bereich."));return false}
        // Beim Wechsel der Ansicht genügt der Name einer, die noch bereitliegt.
        const turns=cmd.op==="lens", held=turns ? former.filter(v=>velinBridge.holds(v.seq)):[]
        const response = JSON.parse(velinBridge.request(JSON.stringify(Object.assign({since:stateData.seq},turns ? {held:held.map(v=>v.seq)}:{},cmd))))
        if (response.error) {
            fail(response.error)
            return false
        }
        // Nichts hat sich geändert, etwa beim Vorhören einzelner Tasten.
        if(response.quiet)return true
        const old=held.find(v=>v.seq===response.again)
        if(old)for(const key of ["frame","systems","bars","events","marks"])response[key]=old[key]
        if(response.stand!==stateData.stand){former=[];brewing=null}
        else if(turns)former=former.filter(v=>v!==old).concat([stateData]).slice(-12)
        // Bei bekanntem Stand kommen nur die geänderten Takte und Ereignisse.
        if(response.bars_cut) {
            response.bars=patched(stateData.bars,response.bars_cut)
            response.events=patched(stateData.events,response.events_cut)
        }
        if(!response.frame)response.frame=stateData.frame
        if(!response.systems)response.systems=stateData.systems
        if(playing && cmd.op!=="mix" && cmd.op!=="rack" && cmd.op!=="lens" && cmd.op!=="copy" && cmd.op!=="save" && cmd.op!=="musicxml" && cmd.op!=="midi" && cmd.op!=="folder" && cmd.op!=="state" && cmd.op!=="repeats" && cmd.op!=="take" && !(afloat && response.bars && carryOn(response.bars)))stopPlayback()
        warning = ""
        const wedgeNow=cmd.op==="expression" && !writing ? response.marks.find(m=>spanOps[m.kind] && !stateData.marks.some(o=>o.id===m.id)):null
        const smallNow=writing ? []:freshGraces(cmd,response.events)
        const oldIndex=barOf(slot)
        const offset=slot-barStart(oldIndex)
        const atEnd=slot===stateData.end
        const copied=!!response.clip && response.clip.id!==(stateData.clip || {}).id
        sheet.ghost=null
        if(staff>=response.frame.staves.length)staff=response.frame.staves.length-1
        stateData = response
        aheadTimer.interval=turns ? 80:700
        aheadTimer.restart()
        if(copied)velinBridge.lendClip()
        if(response.dirty || backupError)backupTimer.restart()
        if(cmd.op==="removebar" || cmd.op==="meter" || cmd.op==="key" || cmd.op==="undo" || cmd.op==="redo"){
            const bar=response.bars[Math.min(oldIndex,response.bars.length-1)]
            slot=atEnd ? stateData.end:bar.start+Math.max(0,Math.min(offset,bar.ticks-grain))
            sheet.ghost=null
            Qt.callLater(keepVisible)
        }
        if(cmd.op!=="copy" && cmd.op!=="expression" && cmd.op!=="musicxml" && cmd.op!=="midi" && cmd.op!=="folder" && cmd.op!=="save" && cmd.op!=="state" && cmd.op!=="repeats" && cmd.op!=="take" && cmd.op!=="live"){rangeEnd=-1;release()}
        if(wedgeNow)Qt.callLater(()=>choosePart("mark/"+wedgeNow.id))
        if(smallNow.length)Qt.callLater(chooseGraces,smallNow)
        refreshPaper()
        return true
    }
    function openFile(path) {
        const own=/\.velin$/i.test(path)
        // Dieselbe Datei steht nie in zwei Fenstern.
        if(own && velinBridge.showWork(path))return true
        if(!send(own ? {op:"open",path:path}:{op:"import",path:path,take:taking}))return false
        resetPosition()
        const report=own ? []:stateData.selection.report
        if(!report.length)return true
        importReport.informativeText=report.map(l=>qsTr(l)).join("\n")
        importReport.open()
        return true
    }
    function resetPosition() {
        accidental=null; dotted=0; triplet=false; staff = 0; voice = 0; slot = 0; step = 0; writing = false; rest = false
        area.contentX = 0; area.contentY = 0; viewMode=viewMode===3 ? 3:0
    }
    function proceed(action) {
        if (action === "open") openDialog.open()
        if (action === "folder") projectOpen.open()
        if (action.startsWith("open:")) {
            const path=action.slice(5)
            if(!openFile(path))recent=recent.filter(p=>p!==path)
        }
        if (action === "new") {
            scoreTitle.text=qsTr("Ohne Titel")
            scoreCount.text="16"
            scoreMeter.text="4/4"
            scoreKey.text=qsTr("C-Dur")
            newScore.open()
        }
        if (action === "recover") recoveryDialog.offer(true)
        if (action === "versions") versionsDialog.show()
        if (action === "close") { send({op:"discard"}); closingApproved=true; root.close() }
    }
    // Gespeichert wird nebenher, das Fenster bleibt frei. Wer danach etwas
    // vorhat, bekommt es erst, wenn die Datei steht.
    property bool saving: false
    property var savedThen: null
    property string savingNext: ""
    function store(path,then) {
        if(then)savedThen=then
        // Was inzwischen dazukam, sichert gleich der nächste Durchgang.
        if(saving){savingNext=path;return true}
        const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"writing",path:path})))
        if(reply.error){savedThen=null;fail(reply.error);return false}
        saving=true
        saveLabel.begin()
        savePoll.restart()
        return true
    }
    Timer {
        id: savePoll
        interval: 15; repeat: true
        onTriggered: {
            const reply=JSON.parse(velinBridge.request('{"op":"written"}'))
            if(reply.busy)return
            stop()
            root.saving=false
            const then=root.savedThen, next=root.savingNext
            root.savingNext=""
            if(reply.error){root.savedThen=null;saveLabel.drop();root.fail(reply.error);return}
            root.send({op:"state"})
            if(next && (root.stateData.dirty || next!==root.stateData.path)){root.store(next,null);return}
            root.savedThen=null
            saveLabel.done()
            if(then)then()
        }
    }
    function guard(action) {
        if(saving){savedThen=()=>guard(action);return}
        if(velinBridge.storeInstruments())send({op:"state"})
        if (!stateData.dirty) { proceed(action); return }
        pending = action
        confirmDialog.open()
    }
    onClosing: function(event) {
        if (!closingApproved && stateData.dirty) { event.accepted = false; guard("close") }
    }
    function save() {
        if(velinBridge.storeInstruments())send({op:"state"})
        if (stateData.path) return store(stateData.path,null)
        saveDialog.open()
        return false
    }
    // Eingabeart: Dauer zuerst, Ton zuerst, nur Rhythmus oder nur Tonhöhe.
    property string entry: "normal"
    readonly property var entries: [["normal",qsTr("Dauer zuerst")],["pitch",qsTr("Ton zuerst")],["rhythm",qsTr("Nur Rhythmus")],["replace",qsTr("Nur Tonhöhe")],["push",qsTr("Einschieben")]]
    readonly property string entryHint: entry==="push" ? qsTr("C D E F G A H schiebt ein, alles Folgende rückt weiter   ·   ⌫ rückt zurück   ·   Esc Auswahl"):entry==="rhythm" ? qsTr("1–7 setzt den Rhythmus   ·   0 Pause   ·   Esc Auswahl"):
        entry==="replace" ? qsTr("C D E F G A H ersetzt den nächsten Ton   ·   ⇧ Akkord   ·   Esc Auswahl"):
        waitingKeys.length ? root.fill(qsTr("%1 vorgemerkt   ·   1–7 setzt   ·   Esc verwirft"),waitingKeys.length+(waitingKeys.length===1 ? qsTr(" Taste"):qsTr(" Tasten"))):
        waiting.length ? root.fill(qsTr("Vorgemerkt: %1   ·   1–7 setzt   ·   Esc verwirft"),waiting.map(w=>!english && w.sign===-1 && (w.pitch%7+7)%7===6 ? "B":letters[(w.pitch%7+7)%7]+({"-1":"♭","1":"♯"}[String(w.sign)] || "")).join(" ")):qsTr("Töne vormerken, dann 1–7 für die Dauer   ·   Esc Auswahl")
    /// Vorgemerkte Höhen mit Vorzeichen oder gespielte Tasten.
    property var waiting: []
    property var waitingKeys: []
    property int replaced: -1
    /// Ein Ton kommt gerade zum vorigen Akkord dazu.
    property bool joining: false
    onEntryChanged: forget()
    function forget() { waiting=[]; waitingKeys=[]; replaced=-1 }
    function enterBy(mode) { entry=mode; rest=false; writing=true; area.forceActiveFocus() }
    function placeWaiting() {
        const at=slot
        if(at>=stateData.end){fail(qsTr("Ende des Stücks"));return}
        const existing=eventAt(staff,voice,at), distance=existing && existing.pitches.length ? existing.ticks:stride
        const own=waitingKeys.length ? {midi:waitingKeys,spelling:midiSpelling}:{pitches:waiting.map(w=>[w.pitch,w.sign])}
        if(!send(Object.assign({op:"enter",staff:staff,voice:voice,slot:at,length:length,dotted:dotted,tuplet:triplet ? ratio:null},own)))return
        forget()
        const now=eventAt(staff,voice,at)
        if(now && now.pitches.length)step=Math.max(...now.pitches)
        if(preview)warning=velinBridge.play(at,1,staff)
        slot=Math.min(stateData.end,at+distance)
        keepVisible()
    }
    function replaceAt(tick,change) {
        if(!send(Object.assign({op:"phrase",action:"repitch",staff:staff,voice:voice,slot:tick},change)))return
        const now=stateData.selection, own=eventAt(staff,voice,now.slot)
        if(own)step=Math.max(...own.pitches)
        accidental=null
        if(preview)warning=velinBridge.play(now.slot,1,staff)
        slot=Math.min(stateData.end,now.next)
        replaced=now.slot
        keepVisible()
    }
    // Werkzeuge für die Auswahl: doppelt, halb, Krebs, spiegeln, halten.
    function phrase(action,more) {
        if(many){
            // Ein Intervall kommt zu jedem gewählten Ton, alles andere gilt je
            // Stimme von der ersten bis zur letzten Note.
            const own=picked.length && action==="add" ? lanes(true):chosenRuns()
            return sendAll(own.map(l=>Object.assign({op:"phrase",action:action},l,more)),true)
        }
        if(!selected){fail(qsTr("Wähle zuerst eine Note oder einen Bereich."));return false}
        if(!send(Object.assign({op:"phrase",action:action,staff:staff,voice:voice,slot:slot,last:Math.max(slot,rangeEnd)},more)))return false
        const now=stateData.selection
        slot=now.slot
        rangeEnd=now.last>now.slot ? now.last:-1
        keepVisible()
        return true
    }
    function pairOf() { for(let n=1;n<5;++n)if(hasSign("wechseltremolo "+n))return n; return 0 }
    // Aussehen der gewählten Noten. Im Akkord gilt es dem gewählten Kopf.
    function lookOf(name) {
        const own=selected ? selected.look:null
        if(!own)return name==="shape" || name==="color" || name==="tilt" ? null:name==="staff" ? 0:name==="fan" ? "none":name==="hidden" || name==="flipped" || name==="small" || name==="silent" ? false:name==="slash" ? "none":"auto"
        return ["shape","sign","color","flipped","small"].includes(name) ? (own.heads[Math.max(0,selected.pitches.indexOf(chosenPitch))] || {shape:null,sign:"auto",color:null,flipped:false,small:false})[name]:own[name]
    }
    function dress(action,more) {
        if(many)return sendAll(lanesOf(false,["head","sign","color","flip","small"].includes(action)).map(l=>Object.assign({op:"look",action:action},l,more)),true)
        const end=rangeEnd, single=end<=slot
        const change={op:"look",action:action,staff:staff,voice:voice,slot:slot,last:Math.max(slot,end)}
        if(single && selected && selected.pitches.length>1 && ["head","sign","color","flip","small"].includes(action))change.pitch=chosenPitch
        if(!send(Object.assign(change,more)))return false
        if(!single)rangeEnd=end
        return true
    }
    // Umkehren: Hälse auf die andere Seite, Crescendo wird Diminuendo, Bögen
    // wölben sich nach der anderen Seite.
    function turnOf(name) {
        const p=name.split("/"), m=p[0]==="mark" ? stateData.marks.find(o=>o.id===p[1]):null
        if(m && m.kind==="hairpin")return {op:"turn",id:m.id}
        if(m && m.kind==="slur")return {op:"turn",id:m.id,above:m.above}
        if(p[0]==="sign" && p[4].startsWith("tie"))return {op:"turn",id:markId(name),staff:Number(p[1]),voice:Number(p[2]),slot:Number(p[3]),key:Number(p[4].slice(3))}
        return null
    }
    // Zeilen, auf denen Saiten gegriffen werden.
    function corded(line) { const own=frame.staves[line]; return !!own && !!(own.board || own.tab) }
    readonly property bool muffled: !!selected && !!selected.look && selected.look.heads.length>0 && selected.look.heads.every(h=>h.shape==="cross")
    // Ein Kreuz statt des Kopfs dämpft den ganzen Anschlag, nochmals klingt er.
    function muffle() {
        const change={op:"look",action:"head",shape:muffled ? null:"cross"}
        if(many)return sendAll(lanesOf(false,false).map(l=>Object.assign({},l,change)),true)
        const end=rangeEnd
        if(!send(Object.assign(change,{staff:staff,voice:voice,slot:slot,last:Math.max(slot,end)})))return false
        if(end>slot)rangeEnd=end
        return true
    }
    function flipOver() {
        if(proof)return
        if(chosenPart){
            const own=turnOf(chosenPart)
            if(own)send(own)
            else warning=qsTr("Umkehren lassen sich Hälse, Gabeln und Bögen.")
            return
        }
        if(!many){dress("turn",{});return}
        sendAll(picked.map(turnOf).filter(t=>t).concat(lanesOf(true).map(l=>Object.assign({op:"look",action:"turn"},l))))
    }
    readonly property var shapes: [[qsTr("Normal"),null],[qsTr("Kreuz"),"cross"],[qsTr("Kreis mit Kreuz"),"circled"],[qsTr("Raute"),"diamond"],[qsTr("Dreieck"),"triangle"],[qsTr("Schrägstrich"),"slash"],[qsTr("Mensural"),"mensural"],[qsTr("Ohne Kopf"),"empty"]]
    readonly property var stems: [[qsTr("Automatisch"),"auto"],[qsTr("Aufwärts"),"up"],[qsTr("Abwärts"),"down"],[qsTr("Ohne Hals"),"none"]]
    readonly property var beams: [[qsTr("Automatisch"),"auto"],[qsTr("Hier trennen"),"break"],[qsTr("Mit voriger verbinden"),"join"],[qsTr("Zweiten Balken trennen"),"inner"],[qsTr("Einzeln"),"alone"]]
    readonly property var tilts: [[qsTr("Automatisch"),null],[qsTr("Waagerecht"),0],[qsTr("Leicht steigend"),2],[qsTr("Steigend"),4],[qsTr("Leicht fallend"),-2],[qsTr("Fallend"),-4]]
    readonly property var fans: [[qsTr("Gleich viele Balken"),"none"],[qsTr("Fächer auf, schneller"),"spread"],[qsTr("Fächer zu, langsamer"),"close"]]
    /// Neigung in kleinen Schritten, ausgehend vom gewählten Balken.
    function tiltBy(by) { return dress("tilt",{tilt:(lookOf("tilt") ?? 0)+by}) }
    /// Köpfe auf die Nachbarzeile und wieder zurück.
    function toStaff(by) { return dress("staff",{to:lookOf("staff")===by ? 0:by}) }
    readonly property bool severalStaves: frame.staves[staff].parts>1 && !kit
    readonly property var warnings: [[qsTr("Automatisch"),"auto"],[qsTr("Immer zeigen"),"show"],[qsTr("In Klammern"),"bracket"],[qsTr("Ausblenden"),"hide"]]
    readonly property var slashes: [[qsTr("Noten"),"none"],[qsTr("Rhythmus"),"rhythm"],[qsTr("Puls"),"beat"]]
    readonly property var colors: [[qsTr("Wie das Blatt"),null],[qsTr("Rot"),"#d63031"],[qsTr("Orange"),"#e1661c"],[qsTr("Grün"),"#0f915c"],[qsTr("Blau"),"#2c5bd1"],[qsTr("Violett"),"#9634be"]]
    function lookCommand(input) {
        const part=input.match(/^(kopf|hals|balken|vorzeichen|farbe) +(.+)$/)
        const simple={stichnoten:["small"],stichnote:["small"],"kleine noten":["small"],"stichnoten stumm":["sound",{on:false}],"stichnoten klingen":["sound",{on:true}],ausblenden:["hide"],einblenden:["hide"],"kopf spiegeln":["flip"],"notenbild zurücksetzen":["reset"],tonklassen:["classes"],"schrägstriche":["slash",{slash:"beat"}],rhythmus:["slash",{slash:"rhythm"}],"ohne schrägstriche":["slash",{slash:"none"}],"hals länger":["length",{by:1}],"hals kürzer":["length",{by:-1}],"farbe tonklassen":["classes"],"fächer auf":["fan",{fan:"spread"}],"fächer zu":["fan",{fan:"close"}],"fächer aus":["fan",{fan:"none"}],"balken waagerecht":["tilt",{tilt:0}],"balkenneigung automatisch":["tilt",{tilt:null}],"zeile darunter":["staff",{to:1}],"zeile darüber":["staff",{to:-1}],"eigene zeile":["staff",{to:0}]}[input]
        if(input==="balken steigend")return tiltBy(1)
        if(input==="balken fallend")return tiltBy(-1)
        if(simple){
            if(input==="einblenden" && !lookOf("hidden"))return true
            return dress(simple[0],simple[1])
        }
        if(!part)return null
        const own={kopf:["head","shape",shapes,{ohne:"empty",strich:"slash",kreis:"circled"}],hals:["stem","stem",stems,{auto:"auto",auf:"up",ab:"down",ohne:"none"}],balken:["beam","beam",beams,{auto:"auto",trennen:"break",verbinden:"join",innen:"inner"}],
            vorzeichen:["sign","sign",warnings,{auto:"auto",zeigen:"show",klammer:"bracket",aus:"hide"}],farbe:["color","color",colors,{ohne:null,schwarz:null}]}[part[1]]
        const known=own[2].find(o=>means(o[0],part[2]))
        const value=known ? known[1]:part[2] in own[3] ? own[3][part[2]]:part[1]==="farbe" && part[2][0]==="#" ? part[2]:undefined
        if(value===undefined){warning=root.fill(qsTr("Möglich sind: %1"),Object.keys(own[3]).concat(own[2].map(o=>o[0].toLowerCase())).join(", "));return false}
        return dress(own[0],{[own[1]]:value})
    }
    function phraseCommand(input) {
        const look=lookCommand(input)
        if(look!==null)return look
        const simple={doppelt:"double",verdoppeln:"double",halb:"halve",halbieren:"halve",krebs:"reverse",umkehren:"reverse",spiegeln:"mirror",halten:"legato","bis folgeton":"legato","zählzeiten":"regroup"}[input]
        if(simple)return phrase(simple)
        if(input==="spiegeln tonart")return phrase("mirror",{diatonic:true})
        const mode=entries.find(e=>means(e[1],input))
        if(mode){Qt.callLater(enterBy,mode[0]);return true}
        const part=input.match(/^(sekunde|terz|quarte|quinte|sexte|septime|oktave|none|dezime)(?: +(darüber|darunter))?$/)
        if(!part)return null
        const number=2+["sekunde","terz","quarte","quinte","sexte","septime","oktave","none","dezime"].indexOf(part[1])
        return phrase("add",{number:part[2]==="darunter" ? -number:number})
    }
    function selectDuration(n) {
        if(writing && (entry==="rhythm" || entry==="pitch" && (waiting.length || waitingKeys.length))){
            dotted=Math.min(dotted,n+6)
            length=n
            if(entry==="rhythm")writeAt(staff,slot,step,rest,true)
            else placeWaiting()
            return
        }
        if(!writing && (selected || many || pausing)){resizeTo(n,null);return}
        dotted=Math.min(dotted,n+6)
        length = n; writing = true
    }
    function writeAt(line, tick, pitch, pause, advance, explicitSign=null) {
        if(!pause && frame.staves[line].kit){staff=line;strike([padNear(line,pitch).id],tick,advance && !padChord);return}
        if(entry==="replace" && !pause && !joining){staff=line;replaceAt(tick,{pitch:pitch,alter:explicitSign===null ? accidental:explicitSign});return}
        if (tick >= stateData.end) { warning = qsTr("Ende des Stücks"); return }
        const existing=eventAt(line,voice,tick), push=entry==="push" && !joining
        const distance=existing && !push && (pause || existing.pitches.length || existing.triplet) ? existing.ticks : stride
        if (!send({op:"insert",push:push,staff:line,voice:voice,slot:tick,pitch:pause ? null : pitch,length:length,dotted:dotted,tuplet:triplet ? ratio:null,alter:explicitSign===null ? accidental:explicitSign})) return
        staff = line
        if (!pause) {
            step=pitch; accidental=null
            if(preview)warning=velinBridge.play(tick,1,line)
        }
        slot = advance ? Math.min(stateData.end,tick+distance) : tick
        headAt = -1
        placed = pause ? null:{staff:line,voice:voice,slot:tick,next:slot,chord:false}
        if(!warning && !pause && existing && existing.pitches.includes(pitch))warning=qsTr("Dieser Ton steht schon da. ⇧-Klick setzt ihn noch einmal daneben.")
        keepVisible()
    }
    // Gespielte Tasten sammeln sich kurz und werden dann ein Akkord.
    property var struck: []
    property string midiDevice: ""
    property string midiSpelling: ""
    onMidiDeviceChanged: velinBridge.chooseMidi(midiDevice)
    // Maschinensteuerung: Ein Videoprogramm oder Mischpult steuert die Wiedergabe.
    property bool machined: false
    function machine(command,seconds) {
        if(proof || recording)return
        if(command===1 || command===9)stopPlayback()
        else if(command===2 || command===3){if(!playing)play(false)}
        else if(command===0x44){
            const at=JSON.parse(velinBridge.request(JSON.stringify({op:"moment",seconds:seconds})))
            if(at.error){warning=at.error;return}
            const on=playing && !paused
            stopPlayback()
            rangeEnd=-1; slot=at.slot
            keepVisible()
            if(on)startAt(at.slot,0,null)
        }
    }
    property var midiDevices: velinBridge.midiDevices()
    Connections {
        target: velinBridge
        function onMidiMachine(command,seconds) { if(root.machined && (root.active || velinBridge.works()<2))root.machine(command,seconds) }
        function onMidiPedal(down) { if(down && root.pulsing)root.beat() }
        function onMidiDevicesChanged() { root.midiDevices=velinBridge.midiDevices() }
        function onMidiKey(pitch,velocity) {
            if(!root.active && velinBridge.works()>1)return
            if(root.recording){root.recordKey(pitch,velocity);return}
            if(velocity<1)return
            if(!root.struck.includes(pitch))root.struck=root.struck.concat([pitch])
            if(!gathering.running)gathering.start()
        }
    }
    Timer { id: gathering; interval: 30; onTriggered: root.enterKeys() }
    function enterKeys() {
        const keys=struck
        struck=[]
        if(playing && !(afloat && writing) || !keys.length)return
        if(kitDialog.visible && kitDialog.learning){kitDialog.learn(keys[0]);return}
        if(kit){
            const pads=kit.pads.filter(p=>keys.includes(p.trigger))
            if(!pads.length)warning=root.fill(qsTr("Taste %1 ist keinem Schlag zugeordnet."),keys[0])
            else if(writing && scoreKeys)strike(pads.map(p=>p.id),slot,!padChord)
            else hear(pads)
            return
        }
        if(!writing || !scoreKeys){
            if(preview && send({op:"audition",midi:keys}))warning=velinBridge.play(0,1,staff)
            return
        }
        if(entry==="replace"){replaceAt(slot,{midi:keys,spelling:midiSpelling});return}
        if(entry==="pitch"){
            waiting=[]; waitingKeys=keys
            if(preview && send({op:"audition",midi:keys}))warning=velinBridge.play(0,1,staff)
            return
        }
        const at=slot
        if(at>=stateData.end){fail(qsTr("Ende des Stücks"));return}
        const existing=eventAt(staff,voice,at), push=entry==="push", distance=existing && !push ? existing.ticks:stride
        if(!send({op:"enter",push:push,staff:staff,voice:voice,slot:at,length:length,dotted:dotted,tuplet:triplet ? ratio:null,midi:keys,spelling:midiSpelling}))return
        const now=eventAt(staff,voice,at)
        if(now && now.pitches.length)step=Math.max(...now.pitches)
        if(preview)warning=velinBridge.play(at,1,staff)
        slot=Math.min(stateData.end,at+distance)
        placed={staff:staff,voice:voice,slot:at,next:slot,chord:keys.length>1}
        keepVisible()
    }
    // Schlagwerk: Pads, Buchstaben und MIDI-Pads setzen dieselben Schläge.
    readonly property var kit: line.kit || null
    property bool padsOpen: true
    property bool padNotes: false
    property bool padChord: false
    /// Letzter Schlag: Stelle, folgende Stelle und getroffene Pads.
    property var lastHit: ({slot:-1,next:-1,ids:[]})
    readonly property bool padsShown: !!kit && padsOpen && !proof
    readonly property int padsHeight: padsShown ? 40+Math.min(3,Math.ceil(kit.pads.filter(p=>!p.hidden).length/kit.columns))*46:0
    // Bildschirmklavier: Tasten gehen denselben Weg wie ein MIDI-Klavier.
    property bool pianoOpen: false
    readonly property bool pianoShown: pianoOpen && !kit && !proof
    readonly property int pianoHeight: pianoShown ? 132:0
    /// Zuletzt gesetzte Tasten für ⇧, das einen Akkord aufbaut.
    property var pressedKeys: ({slot:-1,keys:[]})
    readonly property var soundingKeys: {
        if(!pianoShown || !selected || !selected.pitches.length)return []
        const by=[0,2,4,5,7,9,11], more=selected.heard || 0
        return selected.pitches.map((p,i)=>60+12*Math.floor(p/7)+by[(p%7+7)%7]+selected.alterations[i]+more)
    }
    function pressKey(key,join) {
        area.forceActiveFocus()
        if(recording){recordKey(key,90);return}
        if(playing && !(afloat && writing))return
        const onto=join && writing && pressedKeys.slot>=0 && eventAt(staff,voice,pressedKeys.slot)
        const keys=onto ? pressedKeys.keys.filter(k=>k!==key).concat([key]):[key]
        if(onto)slot=pressedKeys.slot
        const at=slot
        struck=keys
        enterKeys()
        pressedKeys=writing ? {slot:at,keys:keys}:{slot:-1,keys:[]}
    }
    // Musikbraille: Zellen der Takte um den Cursor und Eingabe mit sechs Punkten.
    property bool brailleOpen: false
    property bool brailleWriting: false
    readonly property bool brailleShown: brailleOpen && !proof
    readonly property int brailleHeight: brailleShown ? 96:0
    /// Stand der Eingabe und die Schritte davor für ⌫.
    property var brailleState: null
    property var brailleSteps: []
    readonly property bool brailleHere: !!brailleState && brailleState.slot===slot && brailleState.voice===voice && brailleState.staff===staff
    readonly property int brailleBar: brailleHere ? brailleState.bar:barOf(Math.max(0,Math.min(slot,stateData.end-1)))
    readonly property bool brailleRange: rangeEnd>slot
    readonly property int brailleFrom: brailleRange ? barOf(slot):brailleBar-brailleBar%4
    readonly property int brailleTo: Math.min(stateData.bars.length,brailleRange ? barOf(rangeEnd)+1:brailleFrom+4)
    readonly property var brailleLine: brailleShown ? readBraille(stateData,staff,brailleFrom,brailleTo):({cells:"",slots:[],missing:[],upward:false})
    /// Zellen des gewählten Einsatzes, Anfang und Ende.
    readonly property var brailleSpan: {
        const own=brailleLine.slots, from=own.indexOf(slot)
        if(from<0)return [-1,-1]
        let to=from
        while(to<own.length && (own[to]===slot || brailleRange && own.lastIndexOf(rangeEnd)>=to))++to
        return [from,to]
    }
    function readBraille(state,line,from,to) {
        const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"braille",staff:line,slot:barStart(from),end:barStart(to)})))
        return reply.error ? {cells:"",slots:[],missing:[],upward:false,error:reply.error}:reply
    }
    function brailleTell(text) { warning=text; area.tell(qsTr(text)) }
    function openBraille() {
        brailleOpen=!brailleOpen
        if(brailleShown)Qt.callLater(()=>brailleCells.forceActiveFocus())
        else {endBraille();area.forceActiveFocus()}
    }
    function brailleView() {
        return {staff:staff,upward:brailleLine.upward,bars:stateData.bars.length,start:barStart,
            empty:(from,to,v)=>!stateData.events.some(e=>e.staff===staff && e.voice===v && e.slot>=from && e.slot<to)}
    }
    function brailleAt(state) { brailleState=Object.assign({},state,{staff:staff}); voice=state.voice; slot=state.slot }
    // Eine Zelle der Eingabe, 0 ist der Leerraum.
    function brailleCell(cell) {
        if(playing && !afloat)stopPlayback()
        if(kit){brailleTell(qsTr("Schlagzeug lässt sich nicht in Braille eingeben."));return}
        if(rangeEnd>slot)rangeEnd=-1
        if(!brailleHere){brailleSteps=[];brailleAt(Braille.fresh(slot,barOf(Math.max(0,Math.min(slot,stateData.end-1))),voice,step))}
        for(const next of Braille.feed(brailleState,cell,brailleView())) {
            const before=Object.assign({},brailleState,{pend:""})
            if(next.problem){brailleAt(next.state);brailleTell(next.problem);return}
            const list=next.list
            if(list.length && !send(list.length===1 ? list[0]:{op:"each",list:list})){const why=warning;brailleAt(Object.assign(before,{tie:false}));brailleTell(why);return}
            if(next.say)brailleSteps=brailleSteps.concat([{before:before,sent:list.length>0,after:stateData}])
            brailleAt(next.state)
            if(next.say)brailleTell(next.say)
            const last=next.state.last
            if(last && !last.rest){step=last.pitch;if(preview && list.some(l=>l.op==="insert" && l.pitch!==null))velinBridge.play(last.slot,1,staff)}
        }
        Qt.callLater(keepVisible)
    }
    function brailleBack() {
        if(brailleHere && brailleState.pend){brailleAt(Object.assign({},brailleState,{pend:brailleState.pend.slice(0,-1)}));return}
        const last=brailleHere ? brailleSteps[brailleSteps.length-1]:null
        if(!last || last.sent && last.after!==stateData){brailleSteps=[];brailleTell(qsTr("Weiter zurück geht es mit ⌘Z."));return}
        if(last.sent && !send({op:"undo"}))return
        const rest=brailleSteps.slice(0,-1)
        // Nach dem Zurücknehmen ist der neue Stand der des Schritts davor.
        if(last.sent)for(const s of rest)s.after=stateData
        brailleSteps=rest
        brailleAt(last.before)
        brailleTell(qsTr("Zurückgenommen"))
    }
    // Ein Bogen aus einzelnen Zeichen entsteht spätestens am Ende der Eingabe.
    function endBraille() {
        if(brailleHere)sendAllQuiet(Braille.finish(brailleState,brailleView()))
        brailleWriting=false; brailleState=null; brailleSteps=[]
    }
    function sendAllQuiet(list) { return !list.length || send(list.length===1 ? list[0]:{op:"each",list:list}) }
    // MEI Basic kennt nicht jedes Zeichen. Was fehlt, steht in der Meldung.
    function exportMei(path) {
        const got=JSON.parse(velinBridge.request(JSON.stringify({op:"musicxml",path:path})))
        warning=got.error ?? (got.lost.length ? root.fill(qsTr("MEI gespeichert. Darin fehlen %1."),got.lost.map(l=>qsTr(l)).join(", ")):qsTr("MEI gespeichert."))
        return !got.error
    }
    function exportBraille(path) {
        const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"brf",path:path})))
        if(reply.error){warning=reply.error;return false}
        warning=root.fill(qsTr("Musikbraille gespeichert, %1.%2"),(reply.pages===1 ? qsTr("eine Seite"):root.fill(qsTr("%1 Seiten"),reply.pages)),(reply.missing.length ? root.fill(qsTr(" Nicht enthalten: %1."),reply.missing.map(l=>qsTr(l)).join(", ")):""))
        return true
    }
    function padNear(l,pitch) {
        const pads=frame.staves[l].kit.pads.filter(p=>!p.hidden)
        const far=p=>Math.abs(p.height-pitch)-(lastHit.ids.includes(p.id) ? 0.5:0)
        return pads.reduce((a,b)=>a && far(a)<=far(b) ? a:b,null)
    }
    function hear(pads) {
        if(!pads.length)return
        lastHit={slot:-1,next:-1,ids:pads.map(p=>p.id)}
        if(send({op:"audition",midi:pads.map(p=>p.key)}))warning=velinBridge.play(0,1,staff)
    }
    function strike(ids,tick,advance) {
        if(tick>=stateData.end){fail(qsTr("Ende des Stücks"));return false}
        const cmd={op:"strike",staff:staff,slot:tick,length:length,dotted:dotted,tuplet:triplet ? ratio:null,strokes:ids}
        // Die erste Stimme überlässt dem Set die Wahl.
        if(voice>0)cmd.voice=voice
        if(!send(cmd))return false
        const next=Math.min(stateData.end,tick+stride)
        lastHit={slot:tick,next:next,ids:ids}
        step=kit.pads.find(p=>ids.includes(p.id)).height
        slot=advance ? next:tick
        if(preview)warning=velinBridge.play(tick,1,staff)
        keepVisible()
        return true
    }
    function hitPad(pad,chord) {
        if(recording){
            if(!pad.trigger){warning=root.fill(qsTr("%1 hat noch keine MIDI-Taste."),pad.name);return}
            recordKey(pad.trigger,90);if(recording)recordKey(pad.trigger,0)
            return
        }
        if(!writing){hear([pad]);return}
        if(!chord || slot!==lastHit.next || lastHit.slot<0){strike([pad.id],slot,!padChord && !chord);return}
        // Mit ⇧ kommt der Schlag zum vorigen dazu.
        const next=slot
        if(strike([pad.id],lastHit.slot,false)){slot=next;lastHit={slot:lastHit.slot,next:next,ids:lastHit.ids}}
    }
    function padKey(event) {
        const pad=event.text.length===1 ? kit.pads.find(p=>p.letter===event.text.toUpperCase()):null
        if(!pad)return false
        if(!event.isAutoRepeat)hitPad(pad,!!(event.modifiers & Qt.ShiftModifier))
        return true
    }
    function editKit(change) { return send(Object.assign({op:"kit",staff:staff},change)) }
    // Kamera bei der Wiedergabe: mitlaufen, am Rand springen oder stehen bleiben.
    property string follow: "glide"
    readonly property var followings: [[qsTr("läuft mit"),"glide"],[qsTr("springt am Rand"),"jump"],[qsTr("bleibt stehen"),"off"]]
    // Selbst geblättert: Das Bild bleibt stehen, bis der Strich von allein in
    // ihm ankommt, seinen Rand oder die Mitte erreicht.
    property bool roaming: false
    /// Der Strich im vorigen Bild, solange jemand selbst blättert.
    property var trace: null
    /// Abstand des Strichs von seinem Platz beim Mitlaufen, klingt weich ab.
    property real drift: 0
    function roam() { slideRide.stop(); if(playing){roaming=true;trace=null} }
    function steady(at) {
        const x=sheet.x+sheet.unit*sheet.flow(at)-area.contentX
        drift=!reduce && frame.endless && follow==="glide" && x>0 && x<area.width ? x-area.width*0.35:0
    }
    function watch(at) {
        if(!roaming)return
        const row=rowOf(Math.floor(at)), p=placeOf(row), unit=sheet.unit
        const x=sheet.x+unit*sheet.flow(at)-area.contentX, top=sheet.y+sheet.pageTop(p.page)+(p.top-40)*unit-area.contentY, high=(p.height+80)*unit
        const inside=Math.min(top+high,area.height)-Math.max(top,0), was=trace, time=Date.now()
        const still=was && was.left===area.contentX && was.top===area.contentY && was.unit===unit && was.width===area.width && was.height===area.height
        const now={x:x,row:row,seen:x>=0 && x<=area.width-12 && inside>=0.3*Math.min(high,area.height),whole:top>=0 && top+high<=area.height,
            left:area.contentX,top:area.contentY,unit:unit,width:area.width,height:area.height,since:still ? was.since:time}
        trace=now
        // Bewegt hat sich nur der Strich, wenn das Bild schon eine Weile ruht.
        if(!still || time-now.since<250 || occupied)return
        const passes=share=>was.x<area.width*share && x>=area.width*share
        const left=was.seen && (!now.seen || row!==was.row && !now.whole)
        const back=left || (frame.endless && follow==="glide" ? now.seen && (passes(0.35) || passes(0.5)):!was.seen && now.seen)
        if(!back)return
        followedRow=was.seen ? was.row:row
        roaming=false; trace=null
        steady(at)
    }
    function followPlay(at,first) {
        // Wer selbst geblättert hat, behält seinen Ausschnitt.
        if(follow==="off" || playing && roaming || !first && occupied)return
        const x=sheet.x+sheet.unit*sheet.flow(at), end=Math.max(0,area.contentWidth-area.width)
        if(follow==="glide"){
            if(frame.endless)area.contentX=Math.max(0,Math.min(end,x-area.width*0.35-drift))
            return
        }
        if(x>area.contentX+area.width-12 || x<area.contentX)area.contentX=Math.max(0,Math.min(end,x-40-velinBridge.leadWidth(true)))
        followRow(rowOf(Math.floor(at)))
    }
    // Schlüssel, Taktart und Kurznamen am Rand, wenn der Zeilenanfang fehlt.
    property bool remind: true
    readonly property bool reminding: remind && !proof && !snip
    onRemindingChanged: velinBridge.lead(reminding)
    // Zuletzt gezeigtes System der laufenden Wiedergabe.
    property int followedRow: -1
    // Senkrecht bewegt sich das Bild nur, wenn das gespielte System fehlt. Ist
    // es höher als das Fenster, bleiben dieselben Zeilen im Blick.
    function followRow(row) {
        const spot=r=>{const p=placeOf(r), y=sheet.y+sheet.pageTop(p.page)+p.top*sheet.unit;return {top:y-40*sheet.unit,bottom:y+(p.height+40)*sheet.unit}}
        const now=spot(row), from=area.contentY, to=from+area.height, high=now.bottom-now.top, fits=high<=area.height
        const old=followedRow>=0 && followedRow!==row && followedRow<systems.length ? spot(followedRow):null
        const start=followedRow<0, seen=Math.min(now.bottom,to)-Math.max(now.top,from)
        followedRow=row
        if(now.top>=from && now.bottom<=to)return
        // Beim Beginn und innerhalb eines Systems genügt ein guter Teil davon.
        if(!old && seen>=0.3*Math.min(high,area.height))return
        const goal=fits ? now.top-12:old && old.bottom>from && old.top<to ? now.top+from-old.top:
            start ? sheet.y+sheet.unit*sheet.yPos(barStart(systems[row]),staff)-area.height/2:now.top-12
        area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,goal))
    }
    // Lage einer Zeile im Fenster, und das Bild so, dass sie dort steht.
    function seatOf(t,l) { return sheet.y+sheet.unit*sheet.yPos(t,l)-area.contentY }
    function seat(t,l,y) { area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,area.contentY+seatOf(t,l)-y)) }
    // Zuletzt gezeigte Stelle beim Bearbeiten.
    property var lookedAt: null
    function keepVisible() { keepSeen(false) }
    // Beginnt eine Zeile außerhalb des Bildes, gleitet das Blatt zu ihr.
    NumberAnimation {
        id: slideRide
        target: area; property: "contentX"; duration: root.swift(420); easing.type: Easing.OutCubic
        function go(to) {
            if(running && Math.abs(slideRide.to-to)<1)return
            stop()
            if(root.reduce || !root.ready){area.contentX=to;return}
            slideRide.to=to; start()
        }
    }
    // Mit `led` führt die Musik, sonst zählt eine gerade bearbeitete Stelle.
    function keepSeen(led) {
        if(holding)return
        // Beim Start hat das Fenster noch keine Größe.
        if(area.height<=0 || area.width<=0)return
        // Beim Bearbeiten während der Musik zählt die bearbeitete Stelle.
        const mine=afloat && !led && meddled && Date.now()-actedAt<=1500
        const active=playing && !mine ? playingSlot:Math.min(stateData.end-1,slot)
        if(playing && !paused && !mine && viewMode!==1 && follow!=="glide"){followPlay(playingAt,true);return}
        if(playing && !paused && !mine && (occupied || roaming))return
        if(playing && !paused && !mine){
            // Seitwärts nur, wenn der Strich das Fenster verlässt.
            const x=sheet.x+sheet.unit*sheet.xPos(active)
            if(!frame.endless && (x<area.contentX+16+velinBridge.leadWidth(false) || x>area.contentX+area.width-32))
                slideRide.go(Math.max(0,Math.min(area.contentWidth-area.width,x-(x>area.contentX+area.width/2 ? Math.max(area.width*0.2,velinBridge.leadWidth(true)+40):area.width*0.5))))
            followRow(activeRow)
            return
        }
        // Der Fokus stellt ein System in die Mitte, sofern es ganz ins Bild passt.
        const centred=viewMode===1 && (placeOf(activeRow).height+80)*sheet.unit<=area.height
        if(centred){
            area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,sheet.y+sheet.unit*(sheet.yPos(active,0)+placeOf(activeRow).height/2)-area.height/2))
        }
        const cx=sheet.x+sheet.unit*sheet.xPos(active)
        if(cx<area.contentX+16+velinBridge.leadWidth(false) || cx>area.contentX+area.width-32)
            area.contentX=Math.max(0,Math.min(area.contentWidth-area.width,cx-area.width/2))
        const past=lookedAt, now=seatOf(active,staff), low=area.height-56
        lookedAt={slot:active,staff:staff}
        if(centred || low<=40 || now>=40 && now<=low)return
        // Im nächsten System bleibt die Zeile, wo sie im vorigen stand.
        const old=past && past.staff===staff && past.slot<stateData.end && rowOf(past.slot)!==rowOf(active) ? seatOf(past.slot,staff):-1
        seat(active,staff,old>=40 && old<=low ? old:now>low ? area.height-90:90)
    }
    // Volle Größe oder kleiner, bis das Blatt in die Breite passt.
    function fitWidth() {
        zoom=1
        if(!seamless && sheet.width+48>area.width)zoom=Math.max(0.3,(area.width-48)/sheet.width)
        area.contentX=0
    }
    // Zoomstufen: 100 %, Seitenbreite, ganze Seite und Doppelseite.
    function fit(kind) {
        const page=placeOf(activeRow).page
        if(gridFrom>=0 && kind!=="all"){pagesAcross=gridFrom;gridFrom=-1}
        if(kind==="100"){zoom=1;Qt.callLater(keepVisible);return}
        if(kind==="all"){
            // Ein zweites Mal führt zurück zur gewählten Stelle.
            if(gridFrom>=0){fit("100");return}
            if(viewMode!==2)viewMode=0
            zoom=1
            const high=sheet.pageHeight, broad=sheet.pageWidth
            let best=[0,1]
            for(let n=1;n<=pages;++n){
                const rows=Math.ceil(pages/n), size=Math.min((area.width-24-24*n)/(n*broad),(area.height-24-24*rows)/(rows*high))
                if(size>best[0])best=[size,n]
            }
            gridding=true; gridFrom=pagesAcross; pagesAcross=best[1]; gridding=false
            zoom=Math.max(leastZoom,Math.min(1,best[0]))
            Qt.callLater(()=>Qt.callLater(()=>{area.contentX=0;area.contentY=Math.min(0,Math.max(-area.topMargin,(sheet.height+48-area.height)/2))}))
            return
        }
        if(viewMode!==2)viewMode=0
        pagesAcross=kind==="spread" ? 2:1
        zoom=1
        const wide=kind==="spread" ? 2*sheet.pageWidth+24:sheet.pageWidth
        const next=kind==="width" ? (area.width-48)/wide:Math.min((area.width-48)/wide,(area.height-48)/sheet.pageHeight)
        zoom=Math.max(0.15,Math.min(4,next))
        // Erst danach, sonst verschiebt die Auswahl den Ausschnitt.
        Qt.callLater(()=>Qt.callLater(()=>{
            area.contentX=0
            area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,sheet.y+sheet.pageTop(page)-24))
        }))
    }
    function changeZoom(delta) {
        // Weit draußen sind die Stufen feiner.
        const now=zoomRide.running ? zoomRide.to:zoom, part=(delta<0 ? now<=0.3:now<0.3) ? 20:10
        const goal=Math.max(leastZoom,Math.min(4,Math.round((now+Math.sign(delta)/part)*part)/part))
        zoomRide.stop()
        if(reduce){zoomAt(goal,Qt.point(area.width/2,area.height/2));return}
        zoomRide.from=zoom; zoomRide.to=goal
        zoomRide.start()
    }
    // Unterwegs vergrößert die Grafikkarte nur das fertige Bild.
    // Alle Bewegungen laufen mit 175 % ihres Grundtempos, wie auf dem Blatt.
    function swift(ms) { return Math.round(ms/1.75) }
    property real zoomPace: 1
    onZoomPaceChanged: if(zoomRide.running)zoomAt(zoomPace,Qt.point(area.width/2,area.height/2))
    NumberAnimation {
        id: zoomRide
        target: root; property: "zoomPace"; duration: root.swift(190); easing.type: Easing.OutCubic
        onFinished: root.zoomAt(to,Qt.point(area.width/2,area.height/2))
    }
    // Der Punkt unter dem Zeiger bleibt beim Vergrößern stehen.
    function zoomAt(next,point) {
        const x=(area.contentX+point.x-sheet.x)/sheet.unit, y=(area.contentY+point.y-sheet.y)/sheet.unit
        zoom=Math.max(leastZoom,Math.min(4,next))
        roam()
        const clamp=(at,size,span,before,after)=>Math.max(-before,Math.min(Math.max(0,size-span)+after,at))
        area.contentX=clamp(sheet.x+x*sheet.unit-point.x,area.contentWidth,area.width,area.leftMargin,area.rightMargin)
        area.contentY=clamp(sheet.y+y*sheet.unit-point.y,area.contentHeight,area.height,area.topMargin,area.bottomMargin)
    }
    // Grundeinstellungen überdauern das Beenden.
    property bool ready: false
    /// Datei beim Start und ob schon ein anderes Fenster offen ist.
    property string startFile: ""
    property bool companion: false
    readonly property string workPath: stateData.path || ""
    // Zuletzt geöffnete Dateien gelten für alle Fenster.
    onActiveChanged: if(!active)soloKey=false;else if(ready){systemStrong=velinBridge.systemContrast();const own=velinBridge.settings().recent;if(own)recent=own}
    function openWindow(path) {
        if(!velinBridge.openWork(path || ""))warning=qsTr("Hier lässt sich kein weiteres Fenster öffnen.")
    }
    /// Beim Ziehen schreibt erst das Loslassen die Einstellungen.
    property var keptPanels: [266,304,290]
    readonly property var habits: ({exporting:exportHabit,used:used,mmc:machined,contrast:contrast,mixerApart:mixerApart,mixerSpot:mixerSpot,mixerSize:mixerSize,hopInTime:hopInTime,panels:sizing ? keptPanels:[paletteWish,propertiesWish,mixerWish],follow:follow,remind:remind,pads:padsOpen,padNotes:padNotes,piano:pianoOpen,braille:brailleOpen,overview:pagesOpen,timeline:timeOpen,timeMeta:timeMeta,timeFolded:timeFolded,timeWidth:timeWidth,dark:dark,scheme:scheme,whitePaper:whitePaper,english:english,language:language,saveDelay:saveDelay,taking:taking,folder:folder,reduce:reduce,view:viewMode===2 ? 0:viewMode,across:gridFrom>=0 ? gridFrom:pagesAcross,zoom:zoom,preview:preview,letters:keyed,mixer:mixerOpen,properties:propertiesOpen,rests:restsSingle,click:click,clickSound:clickSound,count:countIn,recordCount:recordCount,raster:raster,speed:speed,keymap:keymap,ownPalettes:ownPalettes,foldedPalettes:foldedPalettes,palettes:palettesOpen,tucked:tucked,spaces:ownSpaces,rules:ownRules,layouts:ownLayouts,ensembles:recentEnsembles,tunings:ownTunings,chords:chordHabit,recent:recent,fonts:fontFiles,midi:midiDevice,spelling:midiSpelling})
    onHabitsChanged: if(ready)velinBridge.remember(habits)
    function recall() {
        const own=velinBridge.settings()
        velinBridge.follow(root)
        if(own.language)velinBridge.language=own.language
        language=velinBridge.language; english=language==="en"
        // Ältere Einstellungen kennen nur Hell und Dunkel.
        scheme=own.scheme ?? (own.dark ? "dark":scheme); whitePaper=own.whitePaper ?? whitePaper
        contrast=own.contrast ?? contrast; mixerApart=own.mixerApart ?? mixerApart; mixerSpot=own.mixerSpot ?? mixerSpot
        hopInTime=own.hopInTime ?? hopInTime
        if(own.panels && own.panels.length===3)[paletteWish,propertiesWish,mixerWish]=own.panels
        if(own.mixerSize && own.mixerSize.length===2){mixerSize=own.mixerSize;mixerWindow.width=Math.max(420,mixerSize[0]);mixerWindow.height=Math.max(290,mixerSize[1])}
        english=own.english ?? english; saveDelay=own.saveDelay ?? saveDelay; taking=own.taking ?? taking; folder=own.folder ?? folder; pianoOpen=own.piano ?? pianoOpen; brailleOpen=own.braille ?? brailleOpen
        reduce=own.reduce ?? reduce; remind=own.remind ?? remind; zoom=own.zoom ?? zoom
        if(followings.some(f=>f[1]===own.follow))follow=own.follow
        keyed=own.letters ?? keyed; preview=own.preview ?? preview; click=own.click ?? click; if(clickSounds.some(c=>c[1]===own.clickSound))clickSound=own.clickSound; countIn=own.count ?? countIn; recordCount=own.recordCount ?? recordCount; if(rasters.some(r=>r[1]===own.raster))raster=own.raster; speed=own.speed ?? speed
        used=own.used ?? used; restsSingle=own.rests ?? restsSingle; propertiesOpen=own.properties ?? propertiesOpen; mixerOpen=own.mixer ?? mixerOpen
        viewMode=own.view ?? viewMode; pagesAcross=own.across ?? pagesAcross
        padsOpen=own.pads ?? padsOpen; padNotes=own.padNotes ?? padNotes
        pagesOpen=own.overview ?? pagesOpen; timeOpen=own.timeline ?? timeOpen; timeFolded=own.timeFolded ?? timeFolded; timeWidth=own.timeWidth ?? timeWidth
        keymap=own.keymap ?? keymap; ownPalettes=own.ownPalettes ?? ownPalettes; foldedPalettes=own.foldedPalettes ?? foldedPalettes; palettesOpen=own.palettes ?? palettesOpen; tucked=own.tucked ?? tucked; ownSpaces=own.spaces ?? ownSpaces; ownRules=own.rules ?? ownRules; ownLayouts=own.layouts ?? ownLayouts; recentEnsembles=own.ensembles ?? recentEnsembles; ownTunings=own.tunings ?? ownTunings; chordHabit=own.chords ?? chordHabit
        if(own.timeMeta && own.timeMeta.length===4)timeMeta=own.timeMeta
        fontFiles=own.fonts ?? fontFiles; midiDevice=own.midi ?? midiDevice; midiSpelling=own.spelling ?? midiSpelling; machined=own.mmc ?? machined
        exportHabit=own.exporting ?? exportHabit
        recent=recent.concat((own.recent ?? []).filter(p=>!recent.includes(p))).slice(0,10)
        ready=true
        prefer()
    }
    function prefer() {
        const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"prefer",english:english,speak:language==="en",delay:saveDelay})) || "{}")
        if(reply && reply.error)warning=reply.error
    }
    onEnglishChanged: if(ready)prefer()
    onSaveDelayChanged: if(ready)prefer()
    readonly property url startFolder: folder ? velinBridge.fileUrl(folder):""
    onStartFolderChanged: {
        if(!folder)return
        for(const dialog of [openDialog,saveDialog,exportDialog,projectOpen,projectSave,partsFolder])dialog.currentFolder=startFolder
    }
    /// Alles auf Anfang. Werke, Vorlagen und Sicherungen liegen woanders.
    function resetHabits() {
        scheme="light"; contrast="system"; mixerApart=false; mixerSpot=[]; mixerSize=[]; hopInTime=false; mixerWindow.width=960; mixerWindow.height=290; paletteWish=266; propertiesWish=304; mixerWish=290; dark=false; whitePaper=false; language="de"; english=false; saveDelay=500; taking="breaks"; folder=""; pianoOpen=false; brailleOpen=false
        reduce=false; remind=true; follow="glide"; zoom=1; keyed=true; preview=velinBridge.hasOutput(); click=false; clickSound="beep"; countIn=0; recordCount=1; raster=1260; speed=1
        restsSingle=false; propertiesOpen=false; mixerOpen=false; viewMode=0; pagesAcross=0
        pagesOpen=false; timeOpen=false; timeFolded=false; timeWidth=26; timeMeta=["tempo","meter","key","mark"]
        padsOpen=true; padNotes=false; fontFiles=[]; midiDevice=""; midiSpelling=""; machined=false; used=({}); keymap=({}); chordHabit=({}); tucked=[]; foldedPalettes=[]; palettesOpen=false; exportHabit=({})
    }
    Component.onCompleted: {
        knobs=velinBridge.fuse(root)
        velinBridge.attachPage(sheet)
        systemStrong=velinBridge.systemContrast()
        velinBridge.frameChoice(strong)
        velinBridge.animate(!reduce)
        velinBridge.guides(!proof)
        velinBridge.lead(reminding)
        area.updateViewport()
        send({op:"state"})
        takeClip()
        recall()
        if(startFile)openFile(startFile)
        else if(!companion)Qt.callLater(recoveryDialog.offer,false)
    }

    FileDialog {
        id: openDialog
        nameFilters: [qsTr("Noten (*.velin *.musicxml *.xml *.mxl *.mscz *.mscx *.mei *.mid *.midi *.kar *.gp *.gpx *.gp5 *.gp4 *.gp3 *.gtp *.ptb *.cap *.capx *.ove *.bww *.bmw *.sgu *.mgu *.md)")]
        onAccepted: root.openFile(velinBridge.localPath(selectedFile))
    }
    // Offener Projektordner, zum Beispiel für eine Versionsverwaltung.
    FolderDialog { id:projectOpen; title:qsTr("Projektordner öffnen"); onAccepted:root.openFile(velinBridge.localPath(selectedFolder)) }
    FolderDialog {
        id: projectSave
        title: qsTr("Ordner, in dem das Projekt entstehen soll")
        onAccepted: {
            const path=velinBridge.localPath(selectedFolder)+"/"+(root.stateData.title || qsTr("Ohne Titel")).replace(/[\/:\\]/g,"-").replace(/^\.+/,"")+" (Vélin)"
            if(root.send({op:"folder",path:path}))root.warning=root.fill(qsTr("Projektordner gespeichert: %1"),root.fileName(path))
        }
    }
    FileDialog {
        id: saveDialog
        fileMode: FileDialog.SaveFile
        defaultSuffix: "velin"
        nameFilters: [qsTr("Vélin (*.velin)")]
        onAccepted: {
            const next=root.proceedAfterSave
            root.proceedAfterSave=false
            root.store(velinBridge.localPath(selectedFile),next ? ()=>root.proceed(root.pending):null)
        }
        onRejected: root.proceedAfterSave=false
    }
    FileDialog {
        id: hearDialog
        nameFilters: [qsTr("Audio und Video (*.wav *.aif *.aiff *.flac *.mp3 *.m4a *.caf *.mp4 *.mov *.m4v)")]
        currentFolder: root.startFolder
        onAccepted: root.hearFile(velinBridge.localPath(selectedFile))
    }
    FileDialog {
        id: windowDialog
        nameFilters: openDialog.nameFilters
        currentFolder: root.startFolder
        onAccepted: root.openWindow(velinBridge.localPath(selectedFile))
    }
    FileDialog {
        id: exportDialog
        fileMode: FileDialog.SaveFile
        defaultSuffix: ["pdf","svg","png","wav","wav","flac","flac","m4a","mp4","mp4","musicxml","mxl","mscz","mscx","mei","mid","brf"][selectedNameFilter.index] || "pdf"
        nameFilters: [qsTr("PDF (*.pdf)"),qsTr("SVG (*.svg)"),qsTr("Bilder mit 300 dpi (*.png)"),qsTr("Audio, 24 Bit (*.wav)"),qsTr("Audio, 16 Bit (*.wav)"),qsTr("FLAC, 24 Bit (*.flac)"),qsTr("FLAC, 16 Bit (*.flac)"),qsTr("AAC, 256 kbit/s (*.m4a)"),qsTr("Video, rollende Seiten (*.mp4)"),qsTr("Video, laufende Zeile (*.mp4)"),qsTr("MusicXML (*.musicxml)"),qsTr("MusicXML, komprimiert (*.mxl)"),qsTr("MuseScore (*.mscz)"),qsTr("MuseScore, unkomprimiert (*.mscx)"),qsTr("MEI Basic (*.mei)"),qsTr("MIDI (*.mid)"),qsTr("Musikbraille (*.brf)")]
        onAccepted: {
            const path=velinBridge.localPath(selectedFile)
            if(/\.(musicxml|xml|mxl)$/i.test(path)){
                if(root.send({op:"musicxml",path:path}))root.warning=qsTr("MusicXML gespeichert.")
                return
            }
            if(/\.brf$/i.test(path)){root.exportBraille(path);return}
            if(/\.mei$/i.test(path)){root.exportMei(path);return}
            if(/\.msc[zx]$/i.test(path)){
                if(root.send({op:"musicxml",path:path}))root.warning=qsTr("Für MuseScore gespeichert.")
                return
            }
            if(/\.(wav|flac|m4a|mp4|mid|midi)$/i.test(path) && !root.formReady())return
            if(/\.midi?$/i.test(path)){
                if(root.send({op:"midi",path:path}))root.warning=qsTr("MIDI gespeichert.")
                return
            }
            root.warning=exportPanel.single(path,[4,6].includes(selectedNameFilter.index) ? 16:24,selectedNameFilter.index===9)
        }
    }
    MessageDialog {
        id: importReport
        objectName: "importReport"
        title: qsTr("Import")
        text: qsTr("Nicht alles aus der Datei ist enthalten.")
        buttons: MessageDialog.Ok
    }
    MessageDialog {
        id: confirmDialog
        objectName: "confirmDialog"
        title: qsTr("Änderungen speichern?")
        text: qsTr("Deine Änderungen sind noch nicht gespeichert.")
        buttons: MessageDialog.Save | MessageDialog.Discard | MessageDialog.Cancel
        onButtonClicked: function(button, role) {
            if (button === MessageDialog.Discard) root.proceed(root.pending)
            if (button === MessageDialog.Save) {
                root.proceedAfterSave=!root.stateData.path
                if(root.stateData.path)root.store(root.stateData.path,()=>root.proceed(root.pending))
                else root.save()
            }
        }
    }
    Shortcut { enabled: root.scoreKeys && root.keeps("undo"); sequences: [StandardKey.Undo]; onActivated: root.send({op:"undo"}) }
    Shortcut { enabled: root.scoreKeys && root.keeps("redo"); sequences: [StandardKey.Redo]; onActivated: root.send({op:"redo"}) }
    Shortcut { enabled: root.scoreKeys && root.keeps("selectAll"); sequences: [StandardKey.SelectAll]; onActivated: root.selectAll() }
    Shortcut { enabled: root.scoreKeys && root.keeps("growUp"); sequence: "Alt+Shift+Up"; onActivated: root.growBlock(-1) }
    Shortcut { enabled: root.scoreKeys && root.keeps("growDown"); sequence: "Alt+Shift+Down"; onActivated: root.growBlock(1) }
    Shortcut { enabled: root.scoreKeys && root.keeps("export"); sequence: "Ctrl+E"; onActivated: exportPanel.open() }
    Shortcut { enabled: root.scoreKeys && root.keeps("print"); sequences: [StandardKey.Print]; onActivated: printDialog.open() }
    Shortcut { enabled: root.scoreKeys && root.keeps("copy"); sequences: [StandardKey.Copy]; onActivated: root.copyNotes() }
    Shortcut { enabled: root.scoreKeys && root.keeps("cut"); sequences: [StandardKey.Cut]; onActivated: root.cutNotes() }
    Shortcut { enabled: root.scoreKeys && root.keeps("duplicate"); sequences: ["Ctrl+D"]; onActivated: root.doubleUp(false) }
    Shortcut { enabled: root.scoreKeys && root.keeps("duplicateAll"); sequences: ["Ctrl+Shift+D"]; onActivated: root.doubleUp(true) }
    Shortcut { enabled: root.scoreKeys && root.keeps("paste"); sequences: [StandardKey.Paste]; onActivated: root.pasteNotes(0) }
    Shortcut { enabled: root.scoreKeys && root.keeps("merge"); sequence: "Ctrl+Shift+V"; onActivated: root.mergeNotes() }
    Shortcut { enabled: root.scoreKeys && root.keeps("trade"); sequence: "Ctrl+Alt+V"; onActivated: root.tradeNotes() }
    Shortcut { enabled: root.scoreKeys && root.keeps("trim"); sequence: "Ctrl+Shift+X"; onActivated: root.trimTime() }
    Shortcut { enabled: root.scoreKeys && root.keeps("text"); sequence: "Ctrl+T"; onActivated: root.editText("text") }
    Shortcut { enabled: root.scoreKeys && root.keeps("systemText"); sequence: "Ctrl+Alt+T"; onActivated: root.editText("score") }
    Shortcut { enabled: root.scoreKeys && root.keeps("transpose"); sequences: ["Ctrl+Shift+T"]; onActivated: root.editTranspose() }
    Item {
        Repeater {
            model: root.divisions
            Item {
                required property var modelData
                Shortcut { enabled: root.scoreKeys && root.keeps("group"+modelData[0]); sequence: "Ctrl+"+modelData[0]; onActivated: root.divide(modelData.slice(0,2)) }
            }
        }
    }
    Shortcut { enabled: root.keeps("close"); sequence: "Ctrl+W"; onActivated: root.close() }
    Shortcut { enabled: root.keeps("saveAs"); sequences: [StandardKey.SaveAs]; onActivated: saveDialog.open() }
    Shortcut { enabled: root.keeps("save"); sequences: [StandardKey.Save]; onActivated: root.save() }
    Shortcut { enabled: root.keeps("open"); sequences: [StandardKey.Open]; onActivated: root.guard("open") }
    Shortcut { enabled: root.scoreKeys && root.keeps("find"); sequences: [StandardKey.Find]; onActivated: root.ask("suche ") }
    Shortcut { enabled: root.scoreKeys && root.keeps("settings"); sequences: [StandardKey.Preferences]; onActivated: settingsDialog.open() }
    Shortcut { enabled: root.scoreKeys && root.keeps("properties"); sequence: "Ctrl+I"; onActivated: root.toggleProperties() }
    Shortcut { enabled: root.keeps("full"); sequences: [StandardKey.FullScreen]; onActivated: root.toggleFull() }
    Shortcut { enabled: root.keeps("window"); sequence: "Ctrl+Shift+N"; onActivated: root.openWindow() }
    Shortcut { enabled: root.keeps("openWindow"); sequence: "Ctrl+Shift+O"; onActivated: windowDialog.open() }
    Shortcut { enabled: root.scoreKeys && root.keeps("pages"); sequence: "Ctrl+Shift+M"; onActivated: root.pagesOpen=!root.pagesOpen }
    Shortcut { enabled: root.keeps("new"); sequences: [StandardKey.New]; onActivated: root.guard("new") }
    Shortcut { enabled: root.scoreKeys && root.keeps("help"); sequence: "F1"; onActivated: helpDialog.show("") }
    Shortcut { enabled: root.scoreKeys && root.keeps("palettes"); sequence: "Ctrl+Shift+P"; onActivated: root.palettesOpen=!root.palettesOpen }
    Instantiator {
        model: Acts.all.filter(a=>["Bewegen"].includes(a.group) && a.key || /^zoom(In|Out|Full|All)$/.test(a.id))
        delegate: Shortcut {
            required property var modelData
            enabled: root.keeps(modelData.id) && (root.scoreKeys || root.proof && modelData.id.startsWith("zoom"))
            sequences: modelData.id==="zoomIn" ? ["Ctrl++","Ctrl+="]:[modelData.key]
            onActivated: root.perform(modelData.id)
        }
    }
    Instantiator {
        model: root.customKeys
        delegate: Shortcut {
            required property var modelData
            enabled: root.scoreKeys; sequence: modelData.key
            onActivated: root.perform(modelData.id)
        }
    }

    // Der Cursor steht danach im ersten neuen Takt.
    function insertBars(at,count,before) {
        if(!send(Object.assign({op:"extend",after:at,count:count},before ? {before:true}:{})))return false
        slot=barStart(at+(before ? 0:1))
        Qt.callLater(keepVisible)
        return true
    }
    function turnPage(direction) {
        const page=Math.max(0,Math.min(pages-1,placeOf(activeRow).page+direction))
        if(afloat)meddle();else stopPlayback()
        rangeEnd=-1
        slot=rowStart(stateData.systems.findIndex(s=>s[0]===page))
        roam()
        area.contentY=Math.min(area.contentHeight-area.height,sheet.pageTop(page))
        area.contentX=Math.max(0,Math.min(area.contentWidth-area.width,sheet.x+sheet.columnLeft(page)-24))
        keepVisible()
    }
    component FormField: TextInput {
        color:root.ink; leftPadding:10; rightPadding:10
        height:38; clip:true; selectByMouse:true; verticalAlignment:TextInput.AlignVCenter
        Rectangle {z:-1; anchors.fill:parent; radius:8; color:root.paper; border.color:parent.activeFocus?root.ink:root.separator}
    }
    function decimals(value) { return String(value).replace(".",language==="en" ? ".":",") }
    // Zahl zum Eintippen, auch mit Komma. ↑ und ↓ ändern um 1, mit ⇧ um 0,1.
    component NumberField: FormField {
        id: numeral
        property string name: ""
        property real now: 0
        property string unit: ""
        // Steht statt der Null da.
        property string none: ""
        property real least: 0
        property real greatest: 100
        property bool whole: false
        property bool touched: false
        readonly property string shown: !now && none ? none:root.decimals(now)+unit
        signal chosen(real value)
        width: 66; height: 30; leftPadding: 4; rightPadding: 4
        horizontalAlignment: TextInput.AlignHCenter; font.pixelSize: 13; maximumLength: 10
        activeFocusOnTab: true; Accessible.name: name
        Binding on text { value: numeral.shown; when: !numeral.activeFocus; restoreMode: Binding.RestoreNone }
        function put(value) {
            const own=whole ? Math.round(value):Math.round(value*100)/100, next=Math.max(least,Math.min(greatest,own))
            if(next!==own)root.fail(root.fill(qsTr("Möglich sind %1 bis %2."),root.decimals(least),root.decimals(greatest)+unit))
            if(next!==now)chosen(next)
        }
        function settle() {
            if(!touched)return
            touched=false
            const value=parseFloat(text.trim().replace(",","."))
            if(!isNaN(value))put(value);else if(none)put(0)
        }
        onTextEdited: touched=true
        onActiveFocusChanged: if(activeFocus)Qt.callLater(selectAll);else {settle();deselect()}
        onAccepted: {settle();text=shown;selectAll()}
        Keys.onEscapePressed: event => {if(!touched){event.accepted=false;return}touched=false;text=shown;selectAll()}
        Keys.onPressed: event => {
            const way={[Qt.Key_Up]:1,[Qt.Key_Down]:-1}[event.key]
            if(!way)return
            event.accepted=true
            settle()
            put(now+way*(event.modifiers & Qt.ShiftModifier && !whole ? 0.1:1))
            text=shown;selectAll()
        }
    }
    // Zuletzt benutzte Besetzungen als Vorlagen, die neueste zuerst.
    property var recentEnsembles: []
    Popup {
        onAboutToShow: root.wax(newScore)
        onAboutToHide: root.wane(newScore)
        id:newScore
        objectName:"newScore"
        width:724; height:Math.min(root.height-130,560)
        x:Math.round((root.width-width)/2); y:100
        focus:true; modal:true; padding:16
        closePolicy: Popup.CloseOnEscape
        background:Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var templates: []
        property var found: []
        property int hit: 0
        readonly property var own: found[hit] || ({})
        // Taktart, die eine Vorlage gesetzt hat und die nächste ersetzen darf.
        property string offered: "4/4"
        readonly property int col: 340
        function load() { templates=root.catalog("").templates.concat(root.ownTemplates()); find() }
        function find() {
            const wanted=scoreSearch.text.trim().toLowerCase()
            const named=(t,group)=>Object.assign({},t,{group:group})
            if(wanted){
                const rank=t=>{const n=t.name.toLowerCase();return n.startsWith(wanted) ? 0:n.split(/[ (]/).some(w=>w.startsWith(wanted)) ? 1:n.includes(wanted) ? 2:(t.group || "").toLowerCase().startsWith(wanted) ? 3:t.parts.some(p=>p.toLowerCase().startsWith(wanted)) ? 4:9}
                found=templates.map((t,i)=>[rank(t),t.common ?? 99,i,t]).filter(t=>t[0]<9).sort((a,b)=>a[0]-b[0] || a[1]-b[1] || a[2]-b[2]).map(t=>named(t[3],qsTr("Treffer")))
            }else{
                const recent=root.recentEnsembles.map(id=>templates.find(t=>(t.path || t.id)===id)).filter(t=>t)
                const common=templates.filter(t=>typeof t.common==="number").sort((a,b)=>a.common-b.common)
                found=recent.map(t=>named(t,qsTr("Zuletzt benutzt"))).concat(templates.filter(t=>t.path).map(t=>named(t,qsTr("Eigene Vorlagen"))),common.map(t=>named(t,qsTr("Häufig"))),templates.filter(t=>!t.path))
            }
            pick(0)
            templateList.positionViewAtBeginning()
        }
        function pick(i) {
            hit=Math.max(0,Math.min(found.length-1,i))
            templateList.positionViewAtIndex(hit,ListView.Contain)
            const meter=own.meter || "4/4"
            if(scoreMeter.text===offered)scoreMeter.text=meter
            offered=meter
        }
        onOpened: {
            root.warning=""; scoreSearch.clear(); scoreAuthor.clear(); scorePickup.clear(); scoreTempo.clear()
            offered="4/4"; load()
            scoreSearch.forceActiveFocus()
        }
        onClosed: {root.warning="";area.forceActiveFocus()}
        function create() {
            const chosen=own
            if(!chosen.name){root.fail(qsTr("Keine Vorlage heißt so."));return}
            if(!/^[0-9]{1,4}$/.test(scoreCount.text)){root.fail(qsTr("Wähle 1 bis 1000 Takte."));return}
            if(root.send({op:"create",count:Number(scoreCount.text),meter:scoreMeter.text,title:scoreTitle.text,author:scoreAuthor.text,key:scoreKey.text,pickup:scorePickup.text,tempo:scoreTempo.text,ensemble:chosen.instruments || [],template:chosen.path,chords:root.chordHabit})){
                const id=chosen.path || chosen.id
                root.recentEnsembles=[id].concat(root.recentEnsembles.filter(r=>r!==id)).slice(0,5)
                root.resetPosition()
                close()
            }
        }
        component Entry: Column {
            id: entry
            property alias text: entryField.text
            property alias longest: entryField.maximumLength
            property string name
            property string label
            property string tip
            enabled: true
            opacity: enabled ? 1:0.4
            longest:40
            spacing:4
            function clear() { entryField.clear() }
            Text {text:entry.label;color:root.muted;font.pixelSize:12}
            FormField {
                id:entryField
                objectName:entry.name; width:entry.width; height:34
                Accessible.name:entry.label; onAccepted:newScore.create()
                Text {x:10;anchors.verticalCenter:parent.verticalCenter;visible:!entryField.text;text:entry.tip;color:root.muted;font.pixelSize:13}
            }
        }
        contentItem:Item {
            Column {
                width:newScore.col; spacing:10
                Text {text:qsTr("Neue Partitur"); color:root.ink; font.pixelSize:17;font.weight:Font.DemiBold}
                FormField {
                    id:scoreSearch
                    objectName:"templateSearch"
                    width:newScore.col; maximumLength:40; Accessible.name:qsTr("Vorlage suchen")
                    onTextEdited:newScore.find()
                    onAccepted:newScore.create()
                    Keys.onUpPressed:newScore.pick(newScore.hit-1)
                    Keys.onDownPressed:newScore.pick(newScore.hit+1)
                    Text {x:10;anchors.verticalCenter:parent.verticalCenter;visible:!scoreSearch.text;text:qsTr("Vorlage suchen, z. B. Quartett");color:root.muted}
                }
                ListView {
                    id:templateList
                    objectName:"templateList"
                    width:newScore.col; height:newScore.availableHeight-88; clip:true
                    boundsBehavior:Flickable.StopAtBounds
                    ScrollBar.vertical:ScrollBar {}
                    model:newScore.found
                    delegate:Item {
                        id:preset
                        required property int index
                        required property var modelData
                        readonly property bool leads: !index || newScore.found[index-1]?.group!==modelData.group
                        width:newScore.col-12; height:leads ? 58:30
                        Accessible.role:Accessible.ListItem; Accessible.name:modelData.name
                        Text {visible:preset.leads;x:10;height:28;verticalAlignment:Text.AlignVCenter;text:preset.modelData.group;color:root.muted;font.pixelSize:12}
                        Rectangle {
                            y:preset.height-30; width:parent.width; height:30; radius:8
                            color:preset.index===newScore.hit || presetArea.containsMouse ? (root.dark ? "#363636":"#e8e8e8"):"transparent"
                            Text {x:10;width:parent.width-20;elide:Text.ElideRight;anchors.verticalCenter:parent.verticalCenter;text:preset.modelData.name;color:root.ink;font.pixelSize:13}
                            MouseArea {id:presetArea;anchors.fill:parent;hoverEnabled:true;onClicked:newScore.pick(preset.index);onDoubleClicked:newScore.create()}
                        }
                    }
                }
            }
            Column {
                x:newScore.col+20; width:newScore.availableWidth-x; spacing:10
                Row {
                    width:parent.width
                    Text {objectName:"templateName";width:parent.width-32;height:32;verticalAlignment:Text.AlignVCenter;elide:Text.ElideRight;text:newScore.own.name || qsTr("Keine Vorlage heißt so.");color:root.ink;font.pixelSize:15;font.weight:Font.DemiBold}
                    Tool {
                        objectName:"templateDiscard"
                        visible:!!newScore.own.path; text:"×"; hint:qsTr("Eigene Vorlage in den Papierkorb legen")
                        onClicked:{
                            const name=newScore.own.name
                            if(!velinBridge.discardTemplate(name))return
                            newScore.load()
                            root.warning=root.fill(qsTr("%1 liegt im Papierkorb."),name)
                        }
                    }
                }
                Flickable {
                    width:parent.width; height:newScore.availableHeight-318; clip:true
                    contentHeight:partList.height; boundsBehavior:Flickable.StopAtBounds
                    ScrollBar.vertical:ScrollBar {}
                    Text {id:partList;objectName:"templateParts";width:parent.width-14;wrapMode:Text.Wrap;lineHeight:1.25;color:root.muted;font.pixelSize:13;text:newScore.seats(newScore.own.parts || [])}
                }
                Row {
                    spacing:10
                    Entry {id:scoreTitle;name:"scoreTitle";width:160;label:qsTr("Werktitel");longest:128}
                    Entry {id:scoreAuthor;name:"scoreAuthor";width:160;label:qsTr("Komponist");longest:128}
                }
                Row {
                    spacing:10
                    Entry {id:scoreKey;enabled:!newScore.own.music;name:"scoreKey";width:160;label:qsTr("Tonart");tip:qsTr("z. B. fis-Moll")}
                    Entry {id:scoreMeter;enabled:!newScore.own.music;name:"scoreMeter";width:160;label:qsTr("Taktart");tip:"7/8 2+2+3"}
                }
                Row {
                    spacing:10
                    Entry {id:scorePickup;enabled:!newScore.own.music;name:"scorePickup";width:103;label:qsTr("Auftakt");tip:qsTr("z. B. 1/4")}
                    Entry {id:scoreTempo;enabled:!newScore.own.music;name:"scoreTempo";width:104;label:qsTr("Tempo");tip:qsTr("z. B. 96");longest:6}
                    Entry {id:scoreCount;enabled:!newScore.own.music;name:"scoreCount";width:103;label:qsTr("Takte");longest:4}
                }
                Text {objectName:"newNotice";text:qsTr(root.warning) || (newScore.own.music ? qsTr("Diese Vorlage bringt Noten, Takte, Tonart und Tempo mit."):qsTr("Weitere Instrumente fügst du später unter Besetzung hinzu."));color:root.muted;font.pixelSize:12; width:parent.width; height:32; wrapMode:Text.Wrap}
                Row {
                    spacing:8
                    Tool {objectName:"scoreCreate";text:qsTr("Erstellen");primary:true;onClicked:newScore.create()}
                    Tool {text:qsTr("Abbrechen");onClicked:newScore.close()}
                }
            }
        }
        /// Namen in Partiturreihenfolge, gleiche Nachbarn mit ihrer Zahl.
        function seats(parts) {
            const all=[]
            for(const name of parts){const last=all[all.length-1];if(last && last[0]===name)last[1]++;else all.push([name,1])}
            return all.map(p=>p[1]>1 ? p[1]+" × "+p[0]:p[0]).join("\n")
        }
    }
    function ownTemplates() {
        const folder=velinBridge.templateFolder()
        return folder ? JSON.parse(velinBridge.request(JSON.stringify({op:"templates",path:folder}))).templates:[]
    }
    /// Gruppe und Umfang eines Instruments in der Auswahl.
    function kindOf(own) { return own.kit ? qsTr(own.family):midiName(own.range[0])+"–"+midiName(own.range[1])+"  ·  "+qsTr(own.family) }
    function catalog(text) { return JSON.parse(velinBridge.request(JSON.stringify({op:"catalog",text:text}))) }
    Popup {
        onAboutToShow: root.wax(ensembleDialog)
        onAboutToHide: root.wane(ensembleDialog)
        id:ensembleDialog
        objectName:"ensembleDialog"
        width:Math.min(root.width-48,1000); height:Math.min(root.height-96,800)
        x:Math.round((root.width-width)/2); y:Math.round((root.height-height)/2)
        focus:true; modal:true; padding:16
        closePolicy:Popup.CloseOnEscape
        background:Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var rows: []
        property var found: []
        property int current: 0
        property int hit: 0
        // Gezogenes Instrument und sein künftiger Platz.
        property int carried: -1
        property int landing: 0
        // Im kleinen Fenster steht Selteneres erst auf Wunsch da.
        readonly property bool slim: height<560
        property bool more: false
        readonly property var part: rows[current] || {long:"",short:"",name:""}
        function refresh() {
            const seen=parts.contentY
            rows=JSON.parse(velinBridge.request('{"op":"instruments"}')).instruments
            parts.forceLayout()
            parts.contentY=Math.max(0,Math.min(parts.contentHeight-parts.height,seen))
            current=Math.max(0,Math.min(current,rows.length-1))
            partName.text=part.long
            partShort.text=part.short
            showRange()
        }
        function showRange() { const r=part.range;rangeLow.text=r ? root.midiName(r[0]):"";rangeHigh.text=r ? root.midiName(r[1]):"" }
        // Gewählte Gruppe im Katalog, leer für alle.
        property string kind: ""
        property var kinds: []
        function find() {
            const all=root.catalog(search.text).found
            if(!kinds.length)kinds=all.map(f=>f.family).filter((f,i,l)=>l.indexOf(f)===i)
            const own=kind ? all.filter(f=>f.family===kind):all
            // Eine Suche, die nur anderswo trifft, sucht überall.
            if(kind && !own.length && all.length)kind=""
            found=kind ? own:all; hit=0; matches.positionViewAtBeginning()
        }
        // Zeilen mit einer Überschrift, wo eine neue Gruppe beginnt.
        readonly property int rowHeight: 38
        function opens(i) { return rows.length>1 && !!rows[i] && !!rows[i].family && (i===0 || rows[i-1].family!==rows[i].family) }
        function topOf(i) { let y=0;for(let k=0;k<i;++k)y+=rowHeight+(opens(k) ? 26:0);return y }
        function rowAt(y) { for(let i=0;i<rows.length;++i)if(y<topOf(i+1))return i;return rows.length-1 }
        // Beim Ziehen läuft eine lange Liste am Rand mit.
        property real pulledAt: 0
        function pull(y) { pulledAt=y;landing=rowAt(parts.contentY+y) }
        Timer {
            interval:16; repeat:true; running:ensembleDialog.carried>=0 && (ensembleDialog.pulledAt<20 && parts.contentY>0 || ensembleDialog.pulledAt>parts.height-20 && parts.contentY<parts.contentHeight-parts.height)
            onTriggered:{parts.contentY=Math.max(0,Math.min(parts.contentHeight-parts.height,parts.contentY+(ensembleDialog.pulledAt<20 ? -7:7)));ensembleDialog.pull(ensembleDialog.pulledAt)}
        }
        function change(command) {
            const done=root.send(Object.assign({op:"ensemble"},command))
            refresh()
            return done
        }
        function add(profile) {
            const before=rows.length
            if(!change({action:"add",profile:profile}) || rows.length===before)return
            // Das neue Instrument steht an seinem Platz in der Partitur.
            const at=rows.map((r,i)=>r.profile===profile ? i:-1)
            select(Math.max(...at))
            root.warning=root.fill(qsTr("%1 hinzugefügt."),part.name)
            search.selectAll()
        }
        // Bespielte Zeile, die auf eine Entscheidung wartet.
        property int leaving: -1
        readonly property var heirs: leaving<0 ? []:rows.map((r,i)=>({index:i,name:r.name,kit:!r.range})).filter(r=>r.index!==leaving && r.kit===!rows[leaving].range)
        function ask(i) { if(rows[i].bars && i!==leaving)leaving=i;else remove(i) }
        /// Legt die Noten als eigene Stimmen in ein anderes Instrument.
        function handOver(to) {
            const name=rows[to].name, from=leaving, first=i=>root.frame.staves.findIndex(s=>s.instrument===i)
            const list=[], last=root.stateData.bars.length-1
            for(let k=0;k<rows[from].staves;++k){
                const target=first(to)+Math.min(k,rows[to].staves-1)
                list.push({op:"arrange",action:"merge",staff:target,lines:[target,first(from)+k],first:0,last:last,chords:false,double:false,clear:false,replace:true})
            }
            list.push({op:"ensemble",action:"remove",index:from})
            const done=root.send({op:"each",list:list})
            refresh()
            if(done){leaving=-1;root.warning=root.fill(qsTr("Die Noten stehen jetzt bei %1."),name)}
        }
        function remove(i) {
            leaving=-1
            const row=rows[i]
            if(change({action:"remove",index:i}))root.warning=root.fill(qsTr("%1 entfernt%2"),row.name,(row.bars ? root.fill(qsTr(", mit Noten in %1%2"),row.bars,(row.bars===1 ? qsTr(" Takt."):qsTr(" Takten."))):"."))
        }
        function move(i,to) {
            if(to<0 || to>=rows.length || !change({action:"move",index:i,to:to}))return
            select(to)
        }
        function select(i) {
            current=i
            partName.text=part.long
            partShort.text=part.short
            showRange()
            parts.positionViewAtIndex(i,ListView.Contain)
        }
        function rename() {
            if(partName.text===part.long && partShort.text===part.short)return
            change({action:"name",index:current,name:partName.text,short:partShort.text})
        }
        function limit() {
            const low=root.midiOf(rangeLow.text), high=root.midiOf(rangeHigh.text), old=part.range || []
            if(low===old[0] && high===old[1])return
            if(low<0 || high<0){root.warning=root.fill(qsTr("Töne heißen etwa C4, %1."),(root.english ? qsTr("F#3 oder Bb5"):qsTr("Fis3 oder B5")));return}
            change({action:"range",index:current,low:low,high:high})
        }
        onOpened: {
            root.stopPlayback()
            root.warning=""
            search.clear(); leaving=-1; carried=-1; kind=""; more=false
            current=root.line.instrument
            refresh(); find()
            search.forceActiveFocus()
        }
        onClosed: {
            root.warning=""
            const first=root.frame.staves.findIndex(s=>s.instrument===current)
            if(first>=0 && root.line.instrument!==current)root.selectLine(first)
            area.forceActiveFocus()
            root.keepVisible()
        }
        contentItem:Item {
            Item {
                id:ensembleHead
                width:parent.width; height:32
                Text {id:ensembleName;height:32;verticalAlignment:Text.AlignVCenter;text:qsTr("Besetzung");color:root.ink;font.pixelSize:17;font.weight:Font.DemiBold}
                Text {
                    objectName:"ensembleSize"; anchors.left:ensembleName.right; anchors.leftMargin:12; height:33; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:13
                    readonly property int lines: ensembleDialog.rows.reduce((n,r)=>n+r.staves,0)
                    text:(ensembleDialog.rows.length===1 ? qsTr("1 Instrument"):root.fill(qsTr("%1 Instrumente"),ensembleDialog.rows.length))+(lines>ensembleDialog.rows.length ? "  ·  "+root.fill(qsTr("%1 Zeilen"),lines):"")
                }
                Row {
                    anchors.right:parent.right
                    Tool {objectName:"templateSave";sign:"save"; both:true; text:qsTr("Als Vorlage …");hint:qsTr("Besetzung, Namen, Klänge und Seite für neue Werke sichern (/vorlage)");enabled:velinBridge.templateFolder()!=="";onClicked:templateDialog.open()}
                    Tool {text:qsTr("Rückgängig");hint:qsTr("Letzte Änderung zurücknehmen");enabled:!!root.stateData.undo;onClicked:{root.send({op:"undo"});ensembleDialog.refresh()}}
                    Tool {text:"×";hint:qsTr("Schließen (Esc)");onClicked:ensembleDialog.close()}
                }
            }
            Shortcut {sequence:"Alt+Up";enabled:ensembleDialog.opened;onActivated:ensembleDialog.move(ensembleDialog.current,ensembleDialog.current-1)}
            Shortcut {sequence:"Alt+Down";enabled:ensembleDialog.opened;onActivated:ensembleDialog.move(ensembleDialog.current,ensembleDialog.current+1)}
            // Links steht, was in der Partitur ist, rechts, was dazukommt.
            Item {
                id:ensembleLeft
                anchors.top:ensembleHead.bottom; anchors.topMargin:12; anchors.bottom:parent.bottom
                width:Math.round((parent.width-32)*0.55)
                ListView {
                    id:parts
                    objectName:"ensembleParts"
                    anchors.top:parent.top; anchors.left:parent.left; anchors.right:parent.right; anchors.bottom:leavingBar.top; anchors.bottomMargin:8
                    clip:true; cacheBuffer:6000
                    boundsBehavior:Flickable.StopAtBounds
                    ScrollBar.vertical:ScrollBar {}
                    model:ensembleDialog.rows
                    delegate:Item {
                        id:partRow
                        required property int index
                        required property var modelData
                        readonly property bool heads: ensembleDialog.opens(index)
                        readonly property bool near: partHover.hovered || index===ensembleDialog.current
                        width:parts.width-12; height:ensembleDialog.rowHeight+(heads ? 26:0)
                        opacity:ensembleDialog.carried===index ? 0.45:1
                        HoverHandler {id:partHover}
                        Text {visible:partRow.heads;x:10;height:24;verticalAlignment:Text.AlignBottom;text:qsTr(partRow.modelData.family || "");color:root.muted;font.pixelSize:12;font.weight:Font.Medium}
                        Rectangle {
                            id:partFace
                            anchors.bottom:parent.bottom; width:parent.width; height:ensembleDialog.rowHeight; radius:8
                            color:partRow.index===ensembleDialog.current ? (root.dark ? "#363636":"#e8e8e8"):partHover.hovered ? (root.dark ? "#2c2c2c":"#f1f1f1"):"transparent"
                            Behavior on color {ColorAnimation {duration:root.reduce ? 0:root.swift(120)}}
                            MouseArea { anchors.fill:parent; onClicked:ensembleDialog.select(partRow.index) }
                            // Ziehgriff: Das Instrument folgt dem Zeiger in ganzen Zeilen.
                            Text {
                                objectName:"grip"+partRow.index
                                x:6; width:20; height:parent.height; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter
                                visible:ensembleDialog.rows.length>1; text:"≡"; color:root.muted; font.pixelSize:15
                                Accessible.role:Accessible.Grip; Accessible.name:root.fill(qsTr("%1 verschieben"),partRow.modelData.name)
                                MouseArea {
                                    anchors.fill:parent; cursorShape:Qt.SizeVerCursor; preventStealing:true
                                    onPressed:mouse=>{ensembleDialog.select(partRow.index);ensembleDialog.pull(mapToItem(parts,0,mouse.y).y);ensembleDialog.landing=partRow.index;ensembleDialog.carried=partRow.index}
                                    onPositionChanged:mouse=>ensembleDialog.pull(mapToItem(parts,0,mouse.y).y)
                                    onReleased:{const from=ensembleDialog.carried,to=ensembleDialog.landing;ensembleDialog.carried=-1;if(from!==to)ensembleDialog.move(from,to)}
                                    onCanceled:ensembleDialog.carried=-1
                                }
                            }
                            Text {
                                x:ensembleDialog.rows.length>1 ? 32:10; width:partSide.x-x-8; anchors.verticalCenter:parent.verticalCenter; elide:Text.ElideRight
                                text:partRow.modelData.name; color:root.ink; font.pixelSize:14
                            }
                            Row {
                                id:partSide
                                anchors.right:parent.right; anchors.rightMargin:partRow.near ? 4:12; anchors.verticalCenter:parent.verticalCenter
                                Text {
                                    height:32; rightPadding:partRow.near ? 8:0; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:12
                                    text:(partRow.modelData.staves>1 ? root.fill(qsTr("%1 Zeilen"),partRow.modelData.staves)+"  ·  ":"")+(partRow.modelData.bars===0 ? qsTr("leer"):partRow.modelData.bars+(partRow.modelData.bars===1 ? qsTr(" Takt"):qsTr(" Takte")))
                                }
                                Tool {objectName:"keep"+partRow.index;visible:!!root.sheetPage.sparing;text:qsTr("immer");hint:root.fill(qsTr("Auch zeigen, wo %1 schweigt"),partRow.modelData.name);chosen:partRow.modelData.kept;onClicked:{root.send({op:"keep",index:partRow.index,on:!partRow.modelData.kept});ensembleDialog.refresh()}}
                                Tool {visible:partRow.near && ensembleDialog.rows.length>1;text:"↑";hint:root.fill(qsTr("%1 nach oben"),partRow.modelData.name);enabled:partRow.index>0;onClicked:ensembleDialog.move(partRow.index,partRow.index-1)}
                                Tool {visible:partRow.near && ensembleDialog.rows.length>1;text:"↓";hint:root.fill(qsTr("%1 nach unten"),partRow.modelData.name);enabled:partRow.index<ensembleDialog.rows.length-1;onClicked:ensembleDialog.move(partRow.index,partRow.index+1)}
                                Tool {objectName:"partOut"+partRow.index;visible:partRow.near && ensembleDialog.rows.length>1;text:"×";hint:root.fill(qsTr("%1 entfernen"),partRow.modelData.name);onClicked:ensembleDialog.ask(partRow.index)}
                            }
                        }
                    }
                    Rectangle {
                        parent:parts.contentItem; z:2; visible:ensembleDialog.carried>=0 && ensembleDialog.landing!==ensembleDialog.carried
                        x:4; width:parts.width-20; height:2; radius:1; color:root.glow
                        y:ensembleDialog.topOf(ensembleDialog.landing+(ensembleDialog.landing>ensembleDialog.carried ? 1:0))-1
                    }
                }
                // Was mit den Noten einer Zeile geschieht, bevor sie geht.
                Rectangle {
                    id:leavingBar
                    anchors.bottom:partCard.top; anchors.bottomMargin:visible ? 8:0
                    width:parent.width; height:visible ? leavingRow.height+16:0; radius:10
                    visible:ensembleDialog.leaving>=0; color:root.dark ? "#363636":"#e8e8e8"
                    Flow {
                        id:leavingRow
                        x:12; y:8; width:parent.width-20; spacing:4
                        Text {objectName:"leavingText";width:Math.min(implicitWidth+8,parent.width);height:32;elide:Text.ElideRight;verticalAlignment:Text.AlignVCenter;color:root.ink;font.pixelSize:13;font.weight:Font.Medium;text:ensembleDialog.leaving<0 ? "":root.fill(ensembleDialog.rows[ensembleDialog.leaving].bars===1 ? qsTr("%1 spielt in 1 Takt."):qsTr("%1 spielt in %2 Takten."),ensembleDialog.rows[ensembleDialog.leaving].name,ensembleDialog.rows[ensembleDialog.leaving].bars)}
                        Tool {
                            objectName:"leavingMove"; visible:ensembleDialog.heirs.length>0; lists:true; text:qsTr("Übertragen"); hint:qsTr("Noten in eine andere Zeile legen, dann entfernen"); onClicked:heirMenu.open()
                            List {
                                id:heirMenu
                                y:parent.height
                                Instantiator {
                                    model:ensembleDialog.heirs
                                    onObjectAdded:(index,item)=>heirMenu.insertItem(index,item)
                                    onObjectRemoved:(index,item)=>heirMenu.removeItem(item)
                                    delegate:Command {required property var modelData;text:modelData.name;onTriggered:ensembleDialog.handOver(modelData.index)}
                                }
                            }
                        }
                        Tool {objectName:"leavingRemove";sign:"trash"; both:true; text:qsTr("Entfernen");hint:qsTr("Zeile mit ihren Noten entfernen");onClicked:ensembleDialog.remove(ensembleDialog.leaving)}
                        Tool {objectName:"leavingStay";text:qsTr("Abbrechen");onClicked:ensembleDialog.leaving=-1}
                    }
                }
                // Alles zum gewählten Instrument.
                Rectangle {
                    id:partCard
                    objectName:"partCard"
                    anchors.bottom:parent.bottom; width:parent.width; height:partForm.height+24; radius:10
                    color:"transparent"; border.color:root.separator
                    Column {
                        id:partForm
                        x:12; y:12; width:parent.width-24; spacing:8
                        Row {
                            spacing:8
                            FormField {id:partName;objectName:"partName";width:partForm.width-partShort.width-8;maximumLength:40;Accessible.name:qsTr("Name des Instruments");onEditingFinished:ensembleDialog.rename()}
                            FormField {id:partShort;objectName:"partShort";width:Math.min(140,Math.round(partForm.width*0.3));maximumLength:40;Accessible.name:qsTr("Kurzer Name");onEditingFinished:ensembleDialog.rename()}
                        }
                        Flow {
                            width:parent.width; spacing:8
                            Row {
                                spacing:8; rightPadding:16
                                Text {height:36;verticalAlignment:Text.AlignVCenter;text:qsTr("Umfang");color:root.muted;font.pixelSize:13}
                                FormField {id:rangeLow;objectName:"rangeLow";width:72;height:36;maximumLength:6;enabled:!!ensembleDialog.part.range;Accessible.name:qsTr("Tiefster klingender Ton");onEditingFinished:ensembleDialog.limit()}
                                Text {height:36;verticalAlignment:Text.AlignVCenter;text:qsTr("bis");color:root.muted;font.pixelSize:13}
                                FormField {id:rangeHigh;objectName:"rangeHigh";width:72;height:36;maximumLength:6;enabled:!!ensembleDialog.part.range;Accessible.name:qsTr("Höchster klingender Ton");onEditingFinished:ensembleDialog.limit()}
                            }
                            Row {
                                spacing:4
                                Text {height:36;verticalAlignment:Text.AlignVCenter;text:qsTr("Zeilen");color:root.muted;font.pixelSize:13}
                                Tool {objectName:"staffLess";y:2;text:"−";hint:qsTr("Unterste Zeile mit ihren Noten entfernen");enabled:ensembleDialog.part.staves>1;onClicked:ensembleDialog.change({action:"unstaff",index:ensembleDialog.current})}
                                Text {objectName:"staffCount";width:18;height:36;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;text:ensembleDialog.part.staves || 1;color:root.ink;font.pixelSize:14}
                                Tool {objectName:"staffMore";y:2;text:"+";hint:qsTr("Eine unabhängige Zeile darunter");enabled:!!ensembleDialog.part.range && ensembleDialog.part.staves<4;onClicked:ensembleDialog.change({action:"staff",index:ensembleDialog.current})}
                                Tool {objectName:"partMore";y:2;visible:ensembleDialog.slim;text:ensembleDialog.more ? qsTr("Weniger"):qsTr("Mehr");hint:qsTr("Weitere Angaben zum Instrument");onClicked:ensembleDialog.more=!ensembleDialog.more}
                            }
                        }
                        Flow {
                            width:parent.width; spacing:4; visible:!ensembleDialog.slim || ensembleDialog.more
                            Text {rightPadding:4;height:32;verticalAlignment:Text.AlignVCenter;text:qsTr("Dieselben Noten auch als");color:root.muted;font.pixelSize:13}
                            Tool {objectName:"coupleStaff";text:qsTr("Notenzeile");hint:qsTr("Zweite Ansicht derselben Noten, klingt nur einmal");enabled:!!ensembleDialog.part.range && ensembleDialog.part.staves<4;onClicked:ensembleDialog.change({action:"couple",index:ensembleDialog.current})}
                            Tool {objectName:"coupleTab";text:qsTr("Tabulatur");hint:qsTr("Bundzahlen zu denselben Noten (/tabulatur)");visible:!!ensembleDialog.part.strings;enabled:ensembleDialog.part.staves<4;onClicked:ensembleDialog.change({action:"couple",index:ensembleDialog.current,tab:true})}
                        }
                        Flow {
                            width:parent.width; spacing:4; visible:ensembleDialog.rows.length>1 && (!ensembleDialog.slim || ensembleDialog.more)
                            Text {height:32;rightPadding:4;verticalAlignment:Text.AlignVCenter;text:qsTr("Zeigen");color:root.muted;font.pixelSize:13}
                            Tool {objectName:"meterShown";visible:ensembleDialog.rows.length>1;text:qsTr("Taktart");hint:qsTr("Taktart in diesem Instrument drucken. Das Metrum bleibt für alle gleich.");chosen:!ensembleDialog.part.meterless;onClicked:{root.send({op:"keep",index:ensembleDialog.current,on:!ensembleDialog.part.meterless,meterless:true});ensembleDialog.refresh()}}
                            Tool {objectName:"tempoAbove";visible:ensembleDialog.rows.length>1;enabled:ensembleDialog.current>0;text:qsTr("mit Tempo");hint:qsTr("Tempo, Systemtexte und Übemarken auch über diesem Instrument");chosen:!!ensembleDialog.part.above || ensembleDialog.current===0;onClicked:{root.send({op:"keep",index:ensembleDialog.current,on:!ensembleDialog.part.above,above:true});ensembleDialog.refresh()}}
                        }
                    }
                }
            }
            Rectangle {anchors.top:ensembleLeft.top;anchors.bottom:parent.bottom;x:ensembleLeft.width+16;width:1;color:root.separator}
            Item {
                anchors.top:ensembleLeft.top; anchors.bottom:parent.bottom; anchors.right:parent.right
                width:parent.width-ensembleLeft.width-32
                FormField {
                    id:search
                    objectName:"instrumentSearch"
                    width:parent.width; maximumLength:40
                    Accessible.name:qsTr("Instrument suchen und hinzufügen")
                    onTextEdited:ensembleDialog.find()
                    onAccepted:{
                        const wanted=ensembleDialog.found[ensembleDialog.hit]
                        if(wanted)ensembleDialog.add(wanted.id)
                        else root.warning=qsTr("Kein passendes Instrument gefunden.")
                    }
                    Keys.onUpPressed:{ensembleDialog.hit=Math.max(0,ensembleDialog.hit-1);matches.positionViewAtIndex(ensembleDialog.hit,ListView.Contain)}
                    Keys.onDownPressed:{ensembleDialog.hit=Math.min(ensembleDialog.found.length-1,ensembleDialog.hit+1);matches.positionViewAtIndex(ensembleDialog.hit,ListView.Contain)}
                    Text {x:10;anchors.verticalCenter:parent.verticalCenter;visible:!search.text;text:qsTr("Instrument hinzufügen, z. B. Bratsche");color:root.muted}
                }
                Flow {
                    id:familyChips
                    anchors.top:search.bottom; anchors.topMargin:8; width:parent.width; spacing:2
                    visible:ensembleDialog.height>=560; height:visible ? implicitHeight:0
                    Repeater {
                        model:[""].concat(ensembleDialog.kinds)
                        Tool {required property string modelData;objectName:"family"+modelData;height:28;text:modelData ? qsTr(modelData):qsTr("Alle");chosen:ensembleDialog.kind===modelData;onClicked:{ensembleDialog.kind=modelData;ensembleDialog.find();search.forceActiveFocus()}}
                    }
                }
                ListView {
                    id:matches
                    objectName:"instrumentMatches"
                    anchors.top:familyChips.bottom; anchors.topMargin:8; anchors.bottom:ensembleNote.top; anchors.bottomMargin:8
                    width:parent.width; clip:true
                    boundsBehavior:Flickable.StopAtBounds
                    ScrollBar.vertical:ScrollBar {}
                    model:ensembleDialog.found
                    delegate:Rectangle {
                        id:match
                        required property int index
                        required property var modelData
                        // So oft steht es schon in der Partitur.
                        readonly property int there: ensembleDialog.rows.filter(r=>r.profile===modelData.id).length
                        width:matches.width-12; height:34; radius:8
                        color:index===ensembleDialog.hit || over.containsMouse ? (root.dark ? "#363636":"#e8e8e8"):"transparent"
                        Text {x:10;width:hall.x-x-8;elide:Text.ElideRight;anchors.verticalCenter:parent.verticalCenter;text:match.modelData.name+(match.there ? "   "+match.there+" ×":"");color:root.ink;font.pixelSize:14}
                        Text {id:hall;objectName:"matchFamily";anchors.right:parent.right;anchors.rightMargin:12;anchors.verticalCenter:parent.verticalCenter;text:root.kindOf(match.modelData);color:root.muted;font.pixelSize:12}
                        MouseArea {id:over;anchors.fill:parent;hoverEnabled:true;onClicked:ensembleDialog.add(match.modelData.id)}
                    }
                }
                Text {
                    id:ensembleNote
                    anchors.bottom:parent.bottom; width:parent.width; height:32; wrapMode:Text.Wrap; verticalAlignment:Text.AlignBottom; color:root.muted; font.pixelSize:12
                    text:qsTr(root.warning) || qsTr("Eingabetaste fügt den markierten Treffer hinzu. Auch Gruppen gehen, zum Beispiel „Holz“ oder „Schlagwerk“.")
                }
            }
        }
    }
    function arrange(merging) {
        if(frame.staves.length<2){fail(qsTr("Dafür braucht die Partitur mindestens zwei Zeilen. Füge sie unter Besetzung hinzu."));return}
        arrangeDialog.merging=merging
        arrangeDialog.open()
    }
    Popup {
        onAboutToShow: root.wax(arrangeDialog)
        onAboutToHide: root.wane(arrangeDialog)
        id:arrangeDialog
        objectName:"arrangeDialog"
        width:420; height:Math.min(root.height-140,250+lines.height+notice.height)
        x:Math.round((root.width-width)/2); y:100
        focus:true; modal:true; padding:16
        closePolicy:Popup.CloseOnEscape
        background:Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property bool merging: false
        property bool chords: true
        property bool twice: false
        property bool clearing: false
        property bool replacing: false
        property var picked: []
        property int row: 0
        property int first: 0
        property int last: 0
        readonly property string span: root.barSpan(first,last)
        function toggle(i) { picked=picked.includes(i) ? picked.filter(l=>l!==i):picked.concat(i); root.warning="" }
        function suggest() {
            const events=root.stateData.events
            const inside=e=>e.slot>=root.barStart(first) && e.slot<root.barStart(last+1) && e.pitches.length
            const count=root.frame.staves.length, here=root.staff
            if(merging){picked=[here,here+1<count ? here+1:here-1];return}
            // Ab hier abwärts so viele Zeilen, wie der größte Akkord Töne hat.
            const most=Math.max(2,...events.filter(e=>e.staff===here && inside(e)).map(e=>e.pitches.length))
            const from=Math.max(0,Math.min(here,count-most))
            picked=root.frame.staves.map((s,i)=>i).filter(i=>i>=from && i<from+most)
        }
        onMergingChanged:if(visible)suggest()
        onOpened: {
            root.stopPlayback()
            root.warning=""
            chords=true; twice=false; clearing=false; replacing=false
            first=root.barOf(root.slot); last=root.barOf(Math.max(root.slot,root.rangeEnd))
            row=root.staff
            suggest()
            lines.forceActiveFocus()
        }
        onClosed: {root.warning="";area.forceActiveFocus()}
        function apply() {
            if(!picked.length){root.fail(qsTr("Wähle mindestens eine Zeile."));return}
            if(root.send({op:"arrange",action:merging ? "merge":"distribute",staff:root.staff,lines:picked,first:first,last:last,
                chords:chords,double:twice && !merging,clear:clearing,replace:replacing}))close()
        }
        contentItem:Column {
            spacing:10
            Row {
                spacing:2
                Tool {objectName:"arrangeSplit";sign:"distribute"; both:true; text:qsTr("Verteilen");chosen:!arrangeDialog.merging;onClicked:arrangeDialog.merging=false}
                Tool {objectName:"arrangeMerge";sign:"gather"; both:true; text:qsTr("Zusammenfassen");chosen:arrangeDialog.merging;onClicked:arrangeDialog.merging=true}
            }
            Text {
                width:388; wrapMode:Text.Wrap; color:root.muted
                text:arrangeDialog.span+"   ·   "+(arrangeDialog.merging ? root.fill(qsTr("Diese Zeilen in „%1“ vereinen"),root.lineName(root.staff)):root.fill(qsTr("„%1“ auf diese Zeilen verteilen"),root.lineName(root.staff)))
            }
            ListView {
                id:lines
                objectName:"arrangeLines"
                width:388; height:Math.min(root.frame.staves.length*32,Math.max(96,root.height-440)); clip:true
                boundsBehavior:Flickable.StopAtBounds
                activeFocusOnTab:true
                model:root.frame.staves.length
                ScrollBar.vertical:ScrollBar {}
                Keys.onPressed:function(event) {
                    const d=arrangeDialog
                    if(event.key===Qt.Key_Up || event.key===Qt.Key_Down){
                        d.row=Math.max(0,Math.min(count-1,d.row+(event.key===Qt.Key_Up ? -1:1)))
                        positionViewAtIndex(d.row,ListView.Contain)
                    } else if(event.key===Qt.Key_Space)d.toggle(d.row)
                    else if(event.key===Qt.Key_Return || event.key===Qt.Key_Enter)d.apply()
                    else return
                    event.accepted=true
                }
                delegate:Rectangle {
                    id:entry
                    required property int index
                    readonly property bool on: arrangeDialog.picked.includes(index)
                    width:376; height:32; radius:8
                    color:index===arrangeDialog.row && lines.activeFocus ? (root.dark ? "#363636":"#e8e8e8"):"transparent"
                    Accessible.role:Accessible.CheckBox
                    Accessible.name:root.lineName(index)
                    Accessible.checked:on
                    Rectangle {
                        x:10; width:16; height:16; radius:4; anchors.verticalCenter:parent.verticalCenter
                        color:entry.on ? root.ink:"transparent"; border.color:entry.on ? root.ink:root.muted
                        Text {anchors.centerIn:parent;visible:entry.on;text:"✓";color:root.surface;font.pixelSize:12}
                    }
                    Text {x:38;width:330;elide:Text.ElideRight;anchors.verticalCenter:parent.verticalCenter;text:root.lineName(entry.index);color:root.ink;font.pixelSize:14}
                    MouseArea {anchors.fill:parent;onClicked:{arrangeDialog.row=entry.index;lines.forceActiveFocus();arrangeDialog.toggle(entry.index)}}
                }
            }
            Row {
                spacing:2
                Tool {text:qsTr("Akkordtöne");hint:arrangeDialog.merging ? qsTr("Gleiche Rhythmen zu Akkorden vereinen"):qsTr("Jeder Zeile einen Ton geben, oben der höchste");chosen:arrangeDialog.chords;onClicked:arrangeDialog.chords=true}
                Tool {text:qsTr("Stimmen");hint:arrangeDialog.merging ? qsTr("Jede Zeile als eigene Stimme behalten"):qsTr("Jeder Zeile eine ganze Stimme geben");chosen:!arrangeDialog.chords;onClicked:arrangeDialog.chords=false}
            }
            Row {
                spacing:2
                Tool {visible:!arrangeDialog.merging;text:qsTr("Verdoppeln");hint:qsTr("Übrige Zeilen verdoppeln Töne statt zu pausieren");chosen:arrangeDialog.twice;onClicked:arrangeDialog.twice=!arrangeDialog.twice}
                Tool {text:qsTr("Quellen leeren");hint:qsTr("Ausgangszeilen danach leeren");chosen:arrangeDialog.clearing;onClicked:arrangeDialog.clearing=!arrangeDialog.clearing}
                Tool {objectName:"arrangeReplace";text:qsTr("Ersetzen");hint:qsTr("Vorhandene Noten in den Zielen ersetzen");chosen:arrangeDialog.replacing;onClicked:{arrangeDialog.replacing=!arrangeDialog.replacing;root.warning=""}}
            }
            Text {
                id:notice
                width:388; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12
                text:qsTr(root.warning) || qsTr("Der Klang bleibt gleich. Leertaste wählt Zeilen, Eingabe übernimmt.")
            }
            Row {
                spacing:8
                Tool {objectName:"arrangeApply";text:qsTr("Übernehmen");primary:true;onClicked:arrangeDialog.apply()}
                Tool {text:qsTr("Abbrechen");onClicked:arrangeDialog.close()}
            }
        }
    }
    function editCredits() {
        area.contentX=Math.max(0,(area.contentWidth-area.width)/2)
        if(frame.endless)area.contentX=0
        area.contentY=0
        inlineEdit.show("title")
    }
    // Alle Werkangaben, Änderungen daran sind ein Schritt.
    function about() { return JSON.parse(velinBridge.request('{"op":"about"}')) }
    function describe(change) { return send(Object.assign({op:"details"},about(),change)) }
    // Jeder gezeichnete Teil lässt sich wählen, versetzen und oft bearbeiten.
    property string chosenPart: ""
    readonly property var partInfo: {stateData; return chosenPart ? velinBridge.part(chosenPart):({})}
    readonly property var partMark: chosenPart.startsWith("mark/") ? stateData.marks.find(m=>"mark/"+m.id===chosenPart):undefined
    // Kennung eines Zeichens, auch der Zeichen „sign/Zeile/Stimme/Einsatz/Name“ an Noten.
    function markId(name) {
        const p=name.split("/")
        if(p[0]==="mark")return p[1]
        const own=p[0]==="sign" ? eventAt(Number(p[1]),Number(p[2]),Number(p[3])):null
        return own && (own.tokens || []).concat(own.bows || []).filter(t=>t[0]===p[4]).map(t=>t[1])[0] || ""
    }
    readonly property bool signChosen: chosenPart.startsWith("sign/")
    readonly property string partName: {
        if(signChosen){
            const name=chosenPart.split("/")[4], own=Acts.all.find(a=>a.sign && a.id===name)
            return own ? own.name:name.startsWith("tie") ? qsTr("Haltebogen"):name.startsWith("finger") ? qsTr("Fingersatz"):name==="tremolo" ? qsTr("Tremolo"):qsTr("Zeichen")
        }
        const kinds={title:qsTr("Titel"),running:qsTr("Kolumnentitel"),author:qsTr("Name"),subtitle:qsTr("Untertitel"),lyricist:qsTr("Textdichter"),rights:qsTr("Rechtevermerk"),label:qsTr("Instrument"),name:qsTr("Instrumentenname"),brief:qsTr("Kurzname"),clef:qsTr("Schlüssel"),ahead:qsTr("Warnzeichen"),turn:qsTr("Schlüsselwechsel"),key:qsTr("Vorzeichnung"),meter:qsTr("Taktart"),number:qsTr("Taktzahl"),folio:qsTr("Seitenzahl"),bar:qsTr("Taktstrich"),head:qsTr("Kolumnentitel"),joint:qsTr("Silbenlinie"),divider:qsTr("Akkoladentrenner"),"divider-right":"Akkoladentrenner"}
        const marks={again:qsTr("Taktwiederholung"),slur:qsTr("Bogen"),hairpin:qsTr("Gabel"),dynamic:qsTr("Dynamik"),tempo:qsTr("Tempo"),gradual:qsTr("Tempoverlauf"),fermata:qsTr("Fermate"),lyric:qsTr("Liedtext"),chord:qsTr("Akkord"),text:qsTr("Text"),score:qsTr("Text"),expression:qsTr("Ausdruck"),mark:qsTr("Übemarke"),symbol:qsTr("Symbol"),enclosure:qsTr("Akkordklammer"),sticking:qsTr("Handsatz"),pluck:qsTr("Zupfhand"),string:qsTr("Saitennummer"),line:qsTr("Linie"),analysis:qsTr("Stufe"),figures:qsTr("Generalbass"),harp:qsTr("Harfenpedale"),grip:qsTr("Griffbild"),pedal:qsTr("Pedal"),octave:qsTr("Oktavlinie"),volta:qsTr("Klammer"),times:qsTr("Wiederholungszahl"),frame:qsTr("Rahmen"),picture:qsTr("Bild"),movement:qsTr("Satz"),place:qsTr("Sprungziel"),switch:qsTr("Instrumentenwechsel"),hammer:qsTr("Bindung"),glissando:qsTr("Übergang"),harmonic:qsTr("Flageolett"),bend:qsTr("Bending"),dive:qsTr("Tremolohebel")}
        return partMark ? marks[partMark.kind] || qsTr("Sprung"):kinds[chosenPart.split("/")[0]] || ""
    }
    onChosenPartChanged: {
        if(chosenPart)rangeEnd=-1
        const own=stateData.marks.find(m=>"mark/"+m.id===chosenPart)
        showOffer(own && spanOps[own.kind] ? own.id:"")
    }
    // Zeichen mit Griffen an beiden Enden und die Anfrage, die sie ändert.
    readonly property var spanOps: ({hairpin:"wedge",gradual:"gradual",pedal:"ends",octave:"ends",line:"ends",volta:"volta"})
    // Dynamikrädchen: Stufen einer gewählten Dynamik oder eines Vorschlags.
    readonly property var shades: ["ppp","pp","p","mp","mf","f","ff","fff"]
    // Gabel, deren Vorschläge gerade blass zu sehen sind.
    property string offered: ""
    property real closest: 1e9
    // Vorschlag unter dem Zeiger, "from" oder "to".
    property string ghostOver: ""
    readonly property var offers: partMark && spanOps[partMark.kind] && offered===partMark.id && marksShown ? partMark.offer || {}:({})
    // Solange gedreht wird, bleibt das Ziel stehen.
    property var dialing: null
    readonly property var dialOwn: {
        if(dialing)return dialing
        if(!marksShown || writing || inlineEdit.visible || !partMark)return null
        if(partMark.kind==="dynamic")return {mark:partMark.id}
        if(partMark.kind==="gradual")return pointer.grip && pointer.grip.pull ? null:{pace:partMark.id}
        return ghostOver && offers[ghostOver] ? {hairpin:partMark.id,side:ghostOver}:null
    }
    function showOffer(id) { offered=id; closest=1e9; ghostOver="" }
    // Vorschläge verschwinden, sobald sich der Zeiger vom Ende entfernt.
    function leaveOffer(px,py) {
        const all=Object.keys(offers).map(s=>Object.assign({side:s},sheet.offerSpot(offers[s])))
        if(!all.length)return
        const away=o=>Math.hypot(px-o.x,py-o.y), near=Math.min(...all.map(away))
        closest=Math.min(closest,near)
        const own=all.find(o=>o.side===ghostOver)
        if(own && away(own)>90)ghostOver=""
        if(near>70 && near>closest+60)showOffer("")
    }
    function setLevel(value) {
        const own=dialOwn
        if(!own)return false
        const fresh=!dialing
        if(fresh)dialing=Object.assign({at:crown.spot},own)
        const change=own.pace ? {op:"gradual",id:own.pace,goal:value}:own.mark ? {op:"dynamic",id:own.mark,value:value}:{op:"wedge",id:own.hairpin,[own.side]:value}
        const done=send({op:"live",fresh:fresh,change:change})
        velinBridge.tick()
        dialRest.restart()
        return done
    }
    Timer { id: dialRest; interval: 420; onTriggered: root.finishDial() }
    // Eine angenommene Stufe ist danach selbst gewählt.
    function finishDial() {
        const own=dialing
        dialRest.stop()
        dialing=null
        if(!own)return
        if(own.hairpin){
            const wedge=stateData.marks.find(m=>m.id===own.hairpin), at=wedge && (own.side==="to" ? wedge.end:wedge.slot)
            const level=wedge && stateData.marks.find(m=>m.kind==="dynamic" && m.staff===wedge.staff && m.slot===at)
            if(level)choosePart("mark/"+level.id)
        }
        const now=partMark
        if(preview && now && now.kind==="dynamic" && stateData.events.some(e=>e.staff===now.staff && e.slot===now.slot && e.pitches.length))warning=velinBridge.play(now.slot,1,now.staff)
    }
    // Zieht ein Ende einer Gabel, eines Tempoverlaufs oder die Dynamik daran über die Einsätze.
    function pull(grip,px,py) {
        const slot=grip.op==="volta" ? sheet.edgeAt(px,py):sheet.slotAt(px,py,grip.line)
        if(slot<0 || slot===grip.at)return
        const make=to=>({op:grip.op,id:grip.id,[grip.side || "end"]:to})
        if(send({op:"live",fresh:!grip.moved,change:make(slot)})){
            grip.at=slot; grip.moved=true
            velinBridge.tick()
        } else {
            // Was nicht geht, lässt den letzten Stand.
            const problem=warning
            if(grip.moved)send({op:"live",fresh:true,change:make(grip.at)})
            warning=problem
        }
        if(grip.side && offered!==grip.id)showOffer(grip.id)
    }
    Connections {
        target: root
        function onSlotChanged() { root.chosenPart="" }
        function onStaffChanged() { root.chosenPart="" }
        function onProofChanged() { root.chosenPart="" }
        function onWritingChanged() { if(root.writing)root.chosenPart="" }
        function onRangeEndChanged() { if(root.rangeEnd>=0)root.chosenPart="" }
    }
    function choosePart(name) {
        const [kind,line,bar,at0]=name.split("/")
        if(kind==="sign"){
            warning="";rangeEnd=-1;staff=Number(line);voice=Number(bar);slot=Number(at0);chosenPart=name
            return
        }
        const mark=kind==="mark" ? stateData.marks.find(m=>m.id===line):undefined
        const row=frame.staves.findIndex(s=>s.id===line), at=stateData.bars.find(b=>b.id===(bar || line))
        warning=""; rangeEnd=-1
        if(mark){staff=mark.staff;if(mark.voice!==undefined)voice=mark.voice;slot=Math.min(mark.slot,stateData.end-1)}
        else {if(row>=0 && row!==staff){staff=row;voice=0} if(at)slot=at.start}
        chosenPart=name
    }
    // Ein Linienabstand misst 28/3 Seiteneinheiten, der Kern zählt Hundertstel.
    // Nach dem Ziehen steht alles schon am Ziel, das Loslassen bewegt nichts.
    function still(change) {
        velinBridge.hush(true)
        hushTimer.restart()
        change()
    }
    Timer { id: hushTimer; interval: 120; onTriggered: velinBridge.hush(false) }
    function placePart(name,x,y) {
        if(name.startsWith("bar/"))return moveWall(wallBar(name),x)
        return send({op:"place",part:name,x:Math.round(x*300/28),y:Math.round(y*300/28)})
    }
    // Ein Zeichen folgt im Auszug der Partitur, bis es dort versetzt wird.
    readonly property bool linkable: !!partMark && frame.part!==null
    readonly property bool linked: linkable && !(stateData.unlinked || []).includes(chosenPart)
    function linkPart() { return linkable && send({op:"place",part:chosenPart,link:!linked}) }
    function discardPart() {
        const m=partMark
        if(wallChosen){clearWall(wallBar(chosenPart));return}
        if(m && m.kind==="lyric"){send({op:"lyrics",staff:m.staff,voice:m.voice,slot:m.slot,verse:m.verse,text:""});chosenPart=""}
        else if(m || signChosen){if(send({op:"remove",id:markId(chosenPart)}))chosenPart=""}
        else if(["author","subtitle","lyricist","rights"].includes(chosenPart)){if(describe({[chosenPart]:""}))chosenPart=""}
        else if(partInfo.x || partInfo.y || partInfo.size!==100)send({op:"place",part:chosenPart,x:0,y:0,size:100})
        else warning=root.fill(qsTr("%1 lässt sich verschieben, aber nicht löschen."),partName)
    }
    // Seiten entstehen immer mit Umbrüchen, auch aus der Endloszeile.
    function paged(action) {
        const before=seamless, look=e=>send(Object.assign(lensOf(frame.part,frame.written),e ? {}:{endless:false,flow:null}))
        if(before){look(false);area.updateViewport()}
        const answer=action()
        if(before)look(true)
        return answer
    }
    function editPart(name) {
        const kind=name.split("/")[0]
        const mark=kind==="mark" ? stateData.marks.find(m=>"mark/"+m.id===name):undefined
        if(kind==="folio" || kind==="head" || kind==="running" && (sheetPage.odd[1]!=="{titel}" || sheetPage.even[1]!=="{titel}"))pageDialog.showTab(2)
        else if(kind.startsWith("divider"))pageDialog.showTab(1)
        else if(kind==="bar")wallMenu.popup()
        else if(kind==="meter")editMeter("")
        else if(kind==="key")editKey("")
        else if(kind==="clef" || kind==="turn")clefMenu.popup()
        else if(mark && mark.kind==="hairpin")wedgePanel.open()
        else if(mark && mark.kind==="line")linePanel.open()
        else if(mark && ["frame","picture"].includes(mark.kind))framePanel.open()
        else if(mark && mark.kind==="movement")movementPanel.open()
        else if(mark && mark.kind==="switch"){staff=mark.staff;slot=mark.slot;switchPanel.open()}
        else if(mark && mark.kind==="grip"){slot=mark.slot;if(!frame.staves[staff] || frame.staves[staff].instrument!==frame.staves[mark.staff].instrument)staff=mark.staff;gripPanel.open()}
        else if(mark && mark.kind==="harp")send({op:"expression",staff:mark.staff,voice:0,slot:mark.slot,end:null,text:mark.value.endsWith("text") ? "pedale diagramm":"pedale text"})
        else if(mark && textEntry.kinds[mark.kind]){
            if(mark.verse)textEntry.verse=mark.verse
            slot=mark.slot
            textEntry.show(mark.kind)
        }
        else if(["title","running","author","subtitle","lyricist","rights","label","name","brief"].includes(kind) || mark && ["tempo","gradual","dynamic"].includes(mark.kind))inlineEdit.show(name)
        else warning=root.fill(qsTr("%1 lässt sich verschieben. Ein Text zum Bearbeiten gehört nicht dazu."),partName)
    }
    function partKey(event) {
        const key=event.key, far=event.modifiers & Qt.ShiftModifier ? 10:1
        const by={[Qt.Key_Left]:[-1,0],[Qt.Key_Right]:[1,0],[Qt.Key_Up]:[0,-1],[Qt.Key_Down]:[0,1]}[key]
        if(event.modifiers===Qt.AltModifier || event.modifiers===(Qt.AltModifier | Qt.ShiftModifier)){
            if(by && partMark && ["frame","picture"].includes(partMark.kind))return resizePart(by[0]*far*50,by[1]*far*50)
            // ⌥↑ und ⌥↓ drehen am Rädchen, auch am Vorschlag hinter einer Gabel.
            if(by && by[1] && partMark && partMark.kind==="hairpin" && partMark.offer && partMark.offer.to){offered=partMark.id;ghostOver="to"}
            if(by && by[1] && dialOwn){crown.step(-by[1]*(dialOwn.pace ? far:1));return true}
            if(by && by[0] && partMark && partMark.kind==="dynamic")return send(Object.assign({op:"dynamic",id:partMark.id},far===10 ? {bars:by[0]}:{by:by[0]})) || true
            // ⌥ verschiebt das Ende einer Gabel oder Linie um Einsätze, mit ⇧ um Takte.
            if(!partMark || !["hairpin","gradual","line","slur","volta"].includes(partMark.kind) || !by || !by[0])return false
            const reach=far===10 ? {bars:by[0]}:{by:by[0]}
            if(partMark.kind==="volta")send({op:"volta",id:partMark.id,bars:by[0]})
            else if(partMark.kind==="slur")send(Object.assign({op:"bow",id:partMark.id},reach))
            else if(partMark.kind==="line")rope(reach)
            else if(partMark.kind==="gradual")ease(reach)
            else wedge(reach)
            return true
        }
        if(event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))return false
        if(key===Qt.Key_X && event.modifiers & Qt.ShiftModifier && keeps("muffle") && selected){if(!event.isAutoRepeat)muffle();return true}
        if(key===Qt.Key_X && keeps("flip")){if(!event.isAutoRepeat)flipOver();return true}
        // „/“ und ein Vorzeichen gelten dem gewählten Zeichen, auch mit ⇧ davor.
        if(signChosen && ([Qt.Key_Shift,Qt.Key_Slash].includes(key) || event.text==="/"))return false
        if(chosenGrace && [Qt.Key_Plus,Qt.Key_Minus,Qt.Key_Equal].includes(key))return false
        if(signChosen && (by || ![Qt.Key_Escape,Qt.Key_Delete,Qt.Key_Backspace].includes(key))){chosenPart="";return false}
        if(by && wallChosen){if(by[0])moveWall(wallBar(chosenPart),by[0]*far*4)}
        else if(by)placePart(chosenPart,partInfo.x+by[0]*far,partInfo.y+by[1]*far)
        else if(key===Qt.Key_Escape)chosenPart=""
        else if(key===Qt.Key_Return || key===Qt.Key_Enter)editPart(chosenPart)
        else if(key===Qt.Key_Delete || key===Qt.Key_Backspace)discardPart()
        else if(key===Qt.Key_K && linkable)linkPart()
        else if((key===Qt.Key_Plus || key===Qt.Key_Minus) && sized.length)resizeParts(0,key===Qt.Key_Plus ? 10:-10)
        else return false
        return true
    }
    function wedge(change) { return partMark && partMark.kind==="hairpin" && send(Object.assign({op:"wedge",id:partMark.id},change)) }
    function ease(change) { return partMark && partMark.kind==="gradual" && send(Object.assign({op:"gradual",id:partMark.id},change)) }
    // Fermate und Atemzeichen der Auswahl mit ihrer Wirkung auf die Wiedergabe.
    readonly property var heldMark: partMark ? (partMark.kind==="fermata" ? partMark:undefined):selected ? stateData.marks.find(m=>m.kind==="fermata" && m.staff===staff && m.slot===slot):undefined
    function holdFor(percent) {
        const m=heldMark, own=m && stateData.events.find(e=>e.staff===m.staff && e.slot===m.slot), name=chosenPart
        const done=m && send({op:"expression",staff:m.staff,voice:own ? own.voice:voice,slot:m.slot,end:null,text:"fermate "+Math.round(percent/5)*5+"%"})
        if(done && name)chosenPart=name
        return done
    }
    readonly property string breather: (!partMark && selected && selected.signs || []).find(s=>/^(breath|caesura)( |$)/.test(s)) || ""
    readonly property real breathing: breather.includes(" ") ? Number(breather.split(" ")[1])/1000:breather==="caesura" ? 0.35:0
    // Leer kehrt zur üblichen Dauer zurück. Zweimal dasselbe Zeichen höbe es auf.
    function breatheFor(seconds) {
        const plain=seconds===null
        if(!breather || plain && !breather.includes(" ") || !plain && breather.includes(" ") && Math.abs(seconds-breathing)<0.0005)return false
        return send({op:"expression",staff:staff,voice:voice,slot:slot,end:null,text:(breather.startsWith("caesura") ? "zäsur":"atem")+(plain ? "":" "+seconds.toFixed(2))})
    }
    function rope(change) { return partMark && partMark.kind==="line" && send(Object.assign({op:"line",id:partMark.id},change)) }
    // Texte, Strich und Enden der gewählten Linie.
    Popup {
        onAboutToShow: root.wax(linePanel)
        id: linePanel
        objectName: "linePanel"
        width: 372; padding: 14
        x: Math.round((root.width-width)/2); y: Math.round(root.height-height-64)
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var own: ({value:"",next:"",finish:"",style:"dashed",left:"open",right:"open",below:false})
        readonly property var now: root.partMark && root.partMark.kind==="line" ? root.partMark:null
        onNowChanged: if(now)own=now
        onOpened: {if(now)own=now;lineStart.forceActiveFocus();lineStart.selectAll()}
        onAboutToHide: {root.wane(linePanel);store()}
        onClosed: area.forceActiveFocus()
        function store() {
            const change={}
            for(const [key,item,old] of [["start",lineStart,own.value],["next",lineNext,own.next],["finish",lineFinish,own.finish]])if(item.text.trim()!==old)change[key]=item.text.trim()
            return !Object.keys(change).length || root.rope(change)
        }
        contentItem: Column {
            spacing: 8
            Text { text:qsTr("Linie"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Row {
                spacing: 6
                FormField { id:lineStart; objectName:"lineStart"; width:108; text:linePanel.own.value; Accessible.name:qsTr("Text am Anfang"); onAccepted:linePanel.close(); Keys.onTabPressed:lineNext.forceActiveFocus() }
                FormField { id:lineNext; objectName:"lineNext"; width:108; text:linePanel.own.next; Accessible.name:qsTr("Text in jeder weiteren Zeile"); onAccepted:linePanel.close(); Keys.onTabPressed:lineFinish.forceActiveFocus() }
                FormField { id:lineFinish; objectName:"lineFinish"; width:108; text:linePanel.own.finish; Accessible.name:qsTr("Text am Ende"); onAccepted:linePanel.close(); Keys.onTabPressed:lineStart.forceActiveFocus() }
            }
            Row {
                spacing: 6
                Repeater {
                    model: [qsTr("Anfang"),qsTr("Neue Zeile"),qsTr("Ende")]
                    Text { required property string modelData; width:108; text:modelData; color:root.muted; font.pixelSize:12 }
                }
            }
            Repeater {
                model: [{key:"style",name:qsTr("Strich"),all:[["──","solid",qsTr("Durchgezogen")],["╌╌","dashed",qsTr("Gestrichelt")],["····","dotted",qsTr("Gepunktet")],[qsTr("ohne"),"none",qsTr("Nur Text")]]},
                    {key:"left",name:qsTr("Beginn"),all:[[qsTr("offen"),"open",qsTr("Offen")],[qsTr("Haken"),"hook",qsTr("Haken zur Zeile")],[qsTr("Pfeil"),"arrow",qsTr("Pfeil")],[qsTr("Kreis"),"circle",qsTr("Kreis")]]},
                    {key:"right",name:qsTr("Schluss"),all:[[qsTr("offen"),"open",qsTr("Offen")],[qsTr("Haken"),"hook",qsTr("Haken zur Zeile")],[qsTr("Pfeil"),"arrow",qsTr("Pfeil")],[qsTr("Kreis"),"circle",qsTr("Kreis")]]},
                    {key:"below",name:qsTr("Lage"),all:[[qsTr("über"),false,qsTr("Über der Zeile")],[qsTr("unter"),true,qsTr("Unter der Zeile")]]}]
                delegate: Row {
                    id: lineRow
                    required property var modelData
                    spacing: 2
                    Text { width:84; height:32; verticalAlignment:Text.AlignVCenter; text:lineRow.modelData.name; color:root.ink; font.pixelSize:14 }
                    Repeater {
                        model: lineRow.modelData.all
                        delegate: Tool {
                            required property var modelData
                            objectName: "line-"+lineRow.modelData.key+"-"+modelData[1]
                            text:modelData[0]; hint:modelData[2]; chosen:linePanel.own[lineRow.modelData.key]===modelData[1]
                            onClicked: {linePanel.store();root.rope({[lineRow.modelData.key]:modelData[1]})}
                        }
                    }
                }
            }
            Row {
                spacing: 4
                Text { width:82; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Länge"); color:root.ink; font.pixelSize:14 }
                Tool { text:qsTr("−Takt"); hint:qsTr("Ein Takt kürzer (⇧⌥←)"); onClicked:root.rope({bars:-1}) }
                Tool { text:"←"; hint:qsTr("Bis zum vorigen Einsatz (⌥←)"); onClicked:root.rope({by:-1}) }
                Tool { text:"→"; hint:qsTr("Bis zum nächsten Einsatz (⌥→)"); onClicked:root.rope({by:1}) }
                Tool { objectName:"lineBar"; text:qsTr("+Takt"); hint:qsTr("Ein Takt länger (⇧⌥→)"); onClicked:root.rope({bars:1}) }
            }
            Text { visible:!!root.warning; width:344; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) }
        }
    }
    // Rahmen, Bilder und Sätze.
    function made(kind,action) {
        const known=stateData.marks.filter(m=>m.kind===kind).map(m=>m.id)
        if(!action())return null
        const own=stateData.marks.find(m=>m.kind===kind && !known.includes(m.id))
        if(own){choosePart("mark/"+own.id);Qt.callLater(revealPart)}
        return own || null
    }
    // Rückt einen neuen Teil in die obere Hälfte des Fensters.
    function revealPart() {
        const at=(partInfo.boxes || [])[0]
        if(!at)return
        const top=sheet.y+sheet.pageTop(at.page)+at.box.y*sheet.unit, low=top+at.box.height*sheet.unit
        if(top<area.contentY+20 || low>area.contentY+area.height/2)area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,top-area.height/5))
    }
    function addFrame(wish) {
        const own=made("frame",()=>send(Object.assign({op:"frame"},wish.end ? {}:{bar:barOf(slot)},wish)))
        if(own && !wish.text)framePanel.open()
        return !!own
    }
    function addMovement(title) {
        const bar=barOf(slot), old=stateData.marks.find(m=>m.kind==="movement" && m.bar===bar)
        if(old && !title){choosePart("mark/"+old.id);movementPanel.open();return true}
        const wish=Object.assign({op:"movement",bar:bar},title ? {title:title}:{})
        if(old)return send(wish)
        const own=made("movement",()=>send(wish))
        if(own && !title)movementPanel.open()
        return !!own
    }
    function shape(change) {
        if(!partMark)return false
        if(partMark.kind==="picture")return send(Object.assign({op:"pin",id:partMark.id},change))
        return partMark.kind==="frame" && send(Object.assign({op:"frame",id:partMark.id},change))
    }
    // Größe über Griff oder ⌥ mit Pfeiltasten, in Hundertsteln eines Linienabstands.
    function resizePart(dx,dy) {
        const m=partMark
        if(!m || !["frame","picture"].includes(m.kind))return false
        if(m.kind==="frame" && m.frame!=="text")return shape({size:Math.max(100,m.size+Math.round(m.frame==="beside" ? dx:dy))})
        return !!m.picture && shape({width:Math.max(50,m.picture.width+Math.round(Math.abs(dx)>Math.abs(dy) ? dx:dy))})
    }
    readonly property string pictureFolder: velinBridge.templateFolder() ? velinBridge.templateFolder()+"/Bilder":""
    FileDialog {
        id: pictureFile
        title: qsTr("Bild wählen")
        nameFilters: [qsTr("Bilder (*.png *.jpg *.jpeg *.svg)")]
        onAccepted: picturePicker.take({path:velinBridge.localPath(selectedFile)})
    }
    // Bilder des Stücks und der eigenen Palette.
    Popup {
        onAboutToShow: root.wax(picturePicker)
        onAboutToHide: root.wane(picturePicker)
        id: picturePicker
        objectName: "picturePicker"
        width: 452; height: 392; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var all: ({own:[],kept:[]})
        // Ein gewählter Rahmen erhält das Bild, sonst steht es an der Note.
        property bool within: false
        function show(inside) {
            all=JSON.parse(velinBridge.request(JSON.stringify({op:"pictures",path:root.pictureFolder || null})))
            within=!!inside
            root.warning=""
            open()
        }
        function take(wish) {
            let done
            if(within)done=root.shape(wish)
            else if(root.selected && root.selected.pitches.length)done=root.made("picture",()=>root.send(Object.assign({op:"pin",staff:root.staff,voice:root.voice,slot:root.slot},wish)))
            else done=root.addFrame(Object.assign({kind:"text",text:""},wish))
            if(done)close()
        }
        onClosed: if(!framePanel.visible)area.forceActiveFocus()
        contentItem: Column {
            spacing: 10
            Row {
                spacing: 6
                Text { width:270; height:32; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:picturePicker.within ? qsTr("Bild im Rahmen"):root.selected && root.selected.pitches.length ? qsTr("Bild an der Note"):qsTr("Bild über der Zeile"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
                Tool { objectName:"pictureOpen"; sign:"open"; both:true; text:qsTr("Aus Datei …"); hint:qsTr("PNG, JPEG oder SVG, das Bild liegt danach im Stück"); onClicked:pictureFile.open() }
            }
            Flickable {
                width: 424; height: 284; clip: true; contentHeight: pictureGroups.height; boundsBehavior: Flickable.StopAtBounds
                Column {
                    id: pictureGroups
                    width: 424; spacing: 8
                    Repeater {
                        model: [{name:qsTr("In diesem Stück"),list:picturePicker.all.own},{name:qsTr("Palette"),list:picturePicker.all.kept}].filter(g=>g.list.length)
                        delegate: Column {
                            id: pictureGroup
                            required property var modelData
                            required property int index
                            spacing: 4
                            Text { text:pictureGroup.modelData.name; color:root.muted; font.pixelSize:12 }
                            Flow {
                                width: 424; spacing: 6
                                Repeater {
                                    model: pictureGroup.modelData.list
                                    delegate: AbstractButton {
                                        id: thumb
                                        required property var modelData
                                        objectName: (modelData.path ? "kept-":"own-")+modelData.name
                                        width: 98; height: 92; hoverEnabled: true
                                        Accessible.name: modelData.name
                                        readonly property string kind: modelData.data.startsWith("iVBOR") ? "png":modelData.data.startsWith("/9j") ? "jpeg":"svg+xml"
                                        background: Rectangle { radius:8; color:root.paper; border.width:thumb.visualFocus ? 2:1; border.color:thumb.hovered || thumb.visualFocus ? root.muted:root.separator }
                                        contentItem: Item {
                                            Image { x:8; y:6; width:82; height:58; fillMode:Image.PreserveAspectFit; sourceSize:Qt.size(164,116); source:"data:image/"+thumb.kind+";base64,"+thumb.modelData.data }
                                            Text { x:6; y:70; width:86; horizontalAlignment:Text.AlignHCenter; elide:Text.ElideMiddle; text:thumb.modelData.name; color:root.ink; font.pixelSize:11 }
                                        }
                                        onClicked: picturePicker.take(modelData.path ? {path:modelData.path}:{picture:modelData.id})
                                    }
                                }
                            }
                        }
                    }
                    Text { visible:!picturePicker.all.own.length && !picturePicker.all.kept.length; width:410; wrapMode:Text.Wrap; text:qsTr("Noch keine Bilder. Eine Datei darf danach verschoben werden, das Stück behält seine eigene Fassung."); color:root.muted; font.pixelSize:13 }
                }
            }
            Text { visible:!!root.warning; width:424; elide:Text.ElideRight; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) }
        }
    }
    // Inhalt und Raum des gewählten Rahmens oder Bilds.
    Popup {
        onAboutToShow: root.wax(framePanel)
        id: framePanel
        objectName: "framePanel"
        width: 420; padding: 14
        x: Math.round((root.width-width)/2); y: Math.round(root.height-height-64)
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var own: ({kind:"frame",frame:"text",value:"",align:"center",scale:100,size:1000})
        readonly property var now: root.partMark && ["frame","picture"].includes(root.partMark.kind) ? root.partMark:null
        readonly property bool framed: own.kind==="frame"
        onNowChanged: if(now)own=now
        onOpened: {if(now)own=now;root.warning="";frameText.text=own.value || "";if(framed)frameText.forceActiveFocus()}
        onAboutToHide: {root.wane(framePanel);store()}
        onClosed: area.forceActiveFocus()
        readonly property bool legend: own.frame==="grips"
        function store() { return !framed || !now || frameText.text.replace(/\s+$/,"")===(own.value || "") || root.shape({text:frameText.text}) }
        function change(wish) { return store() && root.shape(wish) }
        function decimal(hundredths) { return (Math.round(hundredths/10)/10).toString().replace(".",qsTr(",")) }
        contentItem: Column {
            spacing: 8
            Text { text:({above:qsTr("Raum über der Zeile"),beside:qsTr("Lücke vor dem Takt"),text:qsTr("Textblock"),grips:qsTr("Griffübersicht")})[framePanel.framed ? framePanel.own.frame:""] || qsTr("Bild"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Rectangle {
                visible: framePanel.framed && !framePanel.legend
                width: 392; height: 104; radius: 8; color: root.paper; border.color: frameText.activeFocus ? root.ink:root.separator
                Flickable {
                    id: frameView
                    anchors.fill: parent; anchors.margins: 8; clip: true; contentHeight: frameText.height; boundsBehavior: Flickable.StopAtBounds
                    TextEdit {
                        id: frameText
                        objectName: "frameText"
                        width: frameView.width; height: Math.max(frameView.height,contentHeight)
                        color: root.ink; selectByMouse: true; textFormat: TextEdit.PlainText; wrapMode: TextEdit.Wrap
                        font.family: "Source Serif 4"; font.pixelSize: 15
                        Accessible.name: qsTr("Text im Rahmen")
                        onCursorRectangleChanged: frameView.contentY=Math.max(0,Math.min(frameText.height-frameView.height,Math.max(cursorRectangle.y+cursorRectangle.height-frameView.height,Math.min(frameView.contentY,cursorRectangle.y))))
                        Keys.onPressed: function(event) {
                            const sign={[Qt.Key_I]:"*",[Qt.Key_B]:"**",[Qt.Key_U]:"__",[Qt.Key_Period]:"^"}[event.key]
                            if(event.modifiers===Qt.ControlModifier && sign)root.markUp(frameText,sign)
                            else if(event.modifiers===Qt.ControlModifier && [Qt.Key_Return,Qt.Key_Enter].includes(event.key))framePanel.close()
                            else return
                            event.accepted=true
                        }
                    }
                }
            }
            Row {
                visible: framePanel.framed && !framePanel.legend
                spacing: 2
                Tool { text:"K"; hint:qsTr("Kursiv (⌘I), auch *so*"); onClicked:{root.markUp(frameText,"*");frameText.forceActiveFocus()} }
                Tool { text:"F"; hint:qsTr("Fett (⌘B), auch **so**"); onClicked:{root.markUp(frameText,"**");frameText.forceActiveFocus()} }
                Tool { text:"U̲"; hint:qsTr("Unterstrichen (⌘U), auch __so__"); onClicked:{root.markUp(frameText,"__");frameText.forceActiveFocus()} }
                Repeater {
                    model: [[qsTr("Links"),"left",qsTr("Am linken Rand")],[qsTr("Mitte"),"center",qsTr("Jede Zeile mittig")],[qsTr("Rechts"),"right",qsTr("Am rechten Rand")],[qsTr("Spalte"),"column",qsTr("Linksbündige Zeilen, als Spalte in der Mitte")]]
                    delegate: Tool {
                        required property var modelData
                        objectName: "frame-"+modelData[1]
                        text: modelData[0]; hint: modelData[2]; chosen: framePanel.own.align===modelData[1]
                        onClicked: framePanel.change({align:modelData[1]})
                    }
                }
            }
            Row {
                visible: framePanel.framed && !framePanel.legend
                spacing: 2
                Text { width:118; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Schriftgröße"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"frameSmaller"; text:"−"; hint:qsTr("Schrift verkleinern"); onClicked:framePanel.change({scale:framePanel.own.scale-10}) }
                Tool { width:72; text:(framePanel.own.scale || 100)+" %"; hint:qsTr("Zurück auf 100 %"); onClicked:framePanel.change({scale:100}) }
                Tool { objectName:"frameLarger"; text:"+"; hint:qsTr("Schrift vergrößern"); onClicked:framePanel.change({scale:framePanel.own.scale+10}) }
            }
            Row {
                visible: framePanel.framed && !["text","grips"].includes(framePanel.own.frame)
                spacing: 2
                Text { width:118; height:32; verticalAlignment:Text.AlignVCenter; text:framePanel.own.frame==="beside" ? qsTr("Breite"):qsTr("Höhe"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"frameLess"; text:"−"; hint:qsTr("Weniger Raum (⌥ mit Pfeiltasten)"); onClicked:framePanel.change({size:Math.max(100,framePanel.own.size-100)}) }
                Text { width:72; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:root.fill(qsTr("%1 sp"),framePanel.decimal(framePanel.own.size || 0)); color:root.ink; font.pixelSize:13 }
                Tool { objectName:"frameMore"; text:"+"; hint:qsTr("Mehr Raum (⌥ mit Pfeiltasten)"); onClicked:framePanel.change({size:framePanel.own.size+100}) }
            }
            Row {
                visible: !framePanel.legend
                spacing: 2
                Text { width:118; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Bild"); color:root.ink; font.pixelSize:14 }
                Tool { visible:!framePanel.own.picture; objectName:"framePicture"; sign:"picture"; both:true; text:qsTr("Einfügen …"); hint:qsTr("PNG, JPEG oder SVG in diesen Rahmen setzen"); onClicked:if(framePanel.store())picturePicker.show(true) }
                Tool { visible:!!framePanel.own.picture; text:"−"; hint:qsTr("Bild verkleinern"); onClicked:framePanel.change({width:Math.round(framePanel.own.picture.width*0.9)}) }
                Text { visible:!!framePanel.own.picture; width:72; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:framePanel.own.picture ? root.fill(qsTr("%1 sp"),framePanel.decimal(framePanel.own.picture.width)):""; color:root.ink; font.pixelSize:13 }
                Tool { visible:!!framePanel.own.picture; text:"+"; hint:qsTr("Bild vergrößern"); onClicked:framePanel.change({width:Math.round(framePanel.own.picture.width/0.9)}) }
                Tool { visible:!!framePanel.own.picture; objectName:"pictureHalf"; text:"½"; hint:qsTr("Halbe Breite, das Seitenverhältnis bleibt"); onClicked:framePanel.change({width:Math.round(framePanel.own.picture.width/2)}) }
            }
            Row {
                visible: !!framePanel.own.picture
                spacing: 2
                Tool { objectName:"pictureKeep"; text:qsTr("In die Palette"); hint:qsTr("Mit dieser Breite für andere Stücke merken"); enabled:!!root.pictureFolder
                    onClicked: {
                        const answer=JSON.parse(velinBridge.request(JSON.stringify({op:"palette",picture:framePanel.own.picture.id,width:framePanel.own.picture.width,path:root.pictureFolder})))
                        root.warning=answer.error || qsTr("In der Palette gemerkt.")
                    } }
                Tool { text:qsTr("Tauschen …"); hint:qsTr("Ein anderes Bild an diese Stelle setzen"); onClicked:if(framePanel.store())picturePicker.show(true) }
                Tool { visible:framePanel.framed; text:qsTr("Ohne Bild"); onClicked:framePanel.change({picture:""}) }
            }
            Text { width:392; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || (framePanel.framed ? qsTr("Leere Rahmen halten nur Raum frei. ⌘⏎ schließt, Rücktaste auf der Seite entfernt den Rahmen."):qsTr("Rücktaste auf der Seite entfernt das Bild.")) }
        }
    }
    // Titel, Pause und Zählung eines neuen Satzes.
    Popup {
        onAboutToShow: root.wax(movementPanel)
        id: movementPanel
        objectName: "movementPanel"
        width: 372; padding: 14
        x: Math.round((root.width-width)/2); y: Math.round(root.height-height-64)
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var own: ({value:"",pause:3,numbers:true,names:true,titled:true,bar:1})
        readonly property var now: root.partMark && root.partMark.kind==="movement" ? root.partMark:null
        onNowChanged: if(now)own=now
        onOpened: {if(now)own=now;root.warning="";movementTitle.text=own.value;movementTitle.forceActiveFocus();movementTitle.selectAll()}
        onAboutToHide: {root.wane(movementPanel);store()}
        onClosed: area.forceActiveFocus()
        function change(wish) { return store() && root.send(Object.assign({op:"movement",bar:own.bar},wish)) }
        function store() {
            const title=movementTitle.text.trim()
            return !now || !title || title===own.value || root.send({op:"movement",bar:own.bar,title:title})
        }
        contentItem: Column {
            spacing: 8
            Text { text:qsTr("Satz"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            FormField { id:movementTitle; objectName:"movementTitle"; width:344; maximumLength:128; Accessible.name:qsTr("Titel des Satzes"); onAccepted:movementPanel.close() }
            Row {
                spacing: 2
                Text { width:118; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Pause davor"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"pauseLess"; text:"−"; hint:qsTr("Kürzere Pause beim Abspielen"); enabled:movementPanel.own.pause>0; onClicked:movementPanel.change({pause:Math.max(0,movementPanel.own.pause-0.5)}) }
                Text { width:64; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:movementPanel.own.pause.toString().replace(".",qsTr(","))+" s"; color:root.ink; font.pixelSize:13 }
                Tool { objectName:"pauseMore"; text:"+"; hint:qsTr("Längere Pause beim Abspielen"); enabled:movementPanel.own.pause<60; onClicked:movementPanel.change({pause:Math.min(60,movementPanel.own.pause+0.5)}) }
            }
            Row {
                spacing: 2
                Tool { objectName:"movementNumbers"; text:qsTr("Ab Takt 1"); hint:qsTr("Die Taktzahlen beginnen neu"); chosen:movementPanel.own.numbers; onClicked:movementPanel.change({numbers:!movementPanel.own.numbers}) }
                Tool { text:qsTr("Volle Namen"); hint:qsTr("Die erste Zeile nennt die Instrumente wieder ganz"); chosen:movementPanel.own.names; onClicked:movementPanel.change({names:!movementPanel.own.names}) }
                Tool { objectName:"movementTitled"; text:qsTr("Titel zeigen"); hint:qsTr("Der Titel steht über der ersten Zeile des Satzes"); chosen:!!movementPanel.own.titled; onClicked:movementPanel.change({titled:!movementPanel.own.titled}) }
            }
            Text { visible:!!root.warning; width:344; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) }
        }
    }
    // Anderes Instrument ab dem Takt am Cursor.
    Popup {
        onAboutToShow: root.wax(switchPanel)
        onAboutToHide: root.wane(switchPanel)
        id: switchPanel
        objectName: "switchPanel"
        width: 372; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        readonly property int bar: root.barOf(root.slot)
        readonly property var now: root.stateData.marks.find(m=>m.kind==="switch" && root.staff>=m.staff && root.staff<m.staff+m.staves && root.barOf(m.slot)===bar) || null
        property var found: []
        property int hit: 0
        function find() { found=root.catalog(switchSearch.text).found; hit=0 }
        function pick(id) { if(root.send({op:"switch",staff:root.staff,slot:root.slot,profile:id}))close() }
        onOpened: {root.warning="";switchSearch.text="";find();switchSearch.forceActiveFocus()}
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 8
            Text { width:344; elide:Text.ElideRight; text:switchPanel.bar>0 ? root.fill(qsTr("Ab %1 spielt „%2“"),root.barTitle(switchPanel.bar),root.lineName(root.staff)):root.fill(qsTr("„%1“ im ganzen Stück tauschen"),root.lineName(root.staff)); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            FormField {
                id: switchSearch
                objectName: "switchSearch"
                width:344; maximumLength:40; Accessible.name:qsTr("Instrument suchen")
                onTextEdited: switchPanel.find()
                onAccepted: { const own=switchPanel.found[switchPanel.hit]; if(own)switchPanel.pick(own.id);else root.warning=qsTr("Kein passendes Instrument gefunden.") }
                Keys.onUpPressed: {switchPanel.hit=Math.max(0,switchPanel.hit-1);switchList.positionViewAtIndex(switchPanel.hit,ListView.Contain)}
                Keys.onDownPressed: {switchPanel.hit=Math.min(switchPanel.found.length-1,switchPanel.hit+1);switchList.positionViewAtIndex(switchPanel.hit,ListView.Contain)}
                Text { x:10; anchors.verticalCenter:parent.verticalCenter; visible:!switchSearch.text; text:qsTr("Instrument suchen, z. B. Piccolo"); color:root.muted }
            }
            ListView {
                id: switchList
                width:344; height:180; clip:true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: switchPanel.found
                delegate: Rectangle {
                    id: choice
                    required property int index
                    required property var modelData
                    width:332; height:30; radius:8
                    color: index===switchPanel.hit || choiceArea.containsMouse ? (root.dark ? "#363636":"#e8e8e8"):"transparent"
                    Text { x:10; width:parent.width-choiceKind.width-32; elide:Text.ElideRight; anchors.verticalCenter:parent.verticalCenter; text:choice.modelData.name; color:root.ink; font.pixelSize:13 }
                    Text { id:choiceKind; anchors.right:parent.right; anchors.rightMargin:12; anchors.verticalCenter:parent.verticalCenter; text:root.kindOf(choice.modelData); color:root.muted; font.pixelSize:12 }
                    MouseArea { id:choiceArea; anchors.fill:parent; hoverEnabled:true; onClicked:switchPanel.pick(choice.modelData.id) }
                }
            }
            Tool { objectName:"switchBack"; visible:!!switchPanel.now; sign:"trash"; both:true; text:qsTr("Wechsel entfernen"); hint:qsTr("Das Instrument davor spielt weiter"); onClicked:switchPanel.pick("") }
            Text { width:344; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Die Noten klingen weiter gleich hoch. Schreibweise, Umfang und Klang folgen dem neuen Instrument.") }
        }
    }
    readonly property var temperaments: [["equal",qsTr("Gleichstufig")],["pythagorean",qsTr("Pythagoreisch")],["pure",qsTr("Rein")],["meantone",qsTr("Mitteltönig")],["werckmeister",qsTr("Werckmeister III")],["kirnberger",qsTr("Kirnberger III")],["vallotti",qsTr("Vallotti")]]
    readonly property var tones: qsTr("C Cis D Es E F Fis G As A B H").split(" ")
    function hertz(value) { return root.fill(qsTr("%1 Hz"),(value/10).toString().replace(".",qsTr(","))) }
    function tune(change) { const done=send(Object.assign({op:"tuning"},change)); loadMixer(); return done }
    // Eigene Stimmungen als Name und zwölf Zehntelcent über dem Grundton.
    property var ownTunings: []
    property var knownTunings: []
    /// Alle Stimmungen, deren Name zum Text passt, eigene zuerst.
    function tuningsFor(text) {
        if(!knownTunings.length)knownTunings=JSON.parse(velinBridge.request('{"op":"tunings"}')).tunings
        const wanted=text.trim().toLowerCase()
        const fits=name=>name.toLowerCase().includes(wanted)
        const own=ownTunings.filter(t=>fits(t.name)).map(t=>({id:"",name:t.name,cents:t.cents,group:qsTr("Eigene")}))
        return own.concat(knownTunings.filter(t=>fits(t.name) || fits(t.english)).map(t=>({id:t.id,name:language==="en" ? t.english:t.name,cents:t.cents,group:t.id[0]==="w" ? qsTr("Westlich"):qsTr("Arabisch")})))
    }
    function useTuning(own) { return tune(own.id ? {preset:own.id}:{own:own.cents}) }
    // Kammerton, Temperatur und eigene Abweichungen in Cent.
    Popup {
        onAboutToShow: root.wax(tuningPanel)
        onAboutToHide: root.wane(tuningPanel)
        id: tuningPanel
        objectName: "tuningPanel"
        width: 428; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onOpened: {root.warning="";tuningSearch.clear();tuningName.clear();find();root.loadMixer();tuningField.forceActiveFocus();tuningField.selectAll()}
        onClosed: area.forceActiveFocus()
        property bool circle: false
        property var found: []
        function find() { found=root.tuningsFor(tuningSearch.text) }
        // Eine Zahl in Cent oder ein Verhältnis zum Grundton wie 3/2.
        function store(index,text) {
            const ratio=/^\s*(\d+(?:[.,]\d+)?)\s*[\/:]\s*(\d+(?:[.,]\d+)?)\s*$/.exec(text)
            const number=s=>parseFloat(s.replace(",","."))
            const cents=ratio ? 1200*Math.log2(number(ratio[1])/number(ratio[2]))-100*index:number(text)
            const value=Math.round(cents*10)
            if(!isFinite(value) || value===root.tuning.cents[index])return
            root.tune({own:root.tuning.cents.map((c,i)=>i===index ? value:c)})
        }
        function keep() {
            const name=tuningName.text.trim()
            if(!name)return
            root.ownTunings=root.ownTunings.filter(t=>t.name!==name).concat([{name:name,cents:root.tuning.cents}])
            tuningName.clear(); find()
        }
        contentItem: Column {
            spacing: 8
            Text { text:qsTr("Stimmung"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Row {
                spacing: 2
                Text { width:92; height:38; verticalAlignment:Text.AlignVCenter; text:qsTr("Kammerton"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"tuningLess"; y:3; text:"−"; hint:qsTr("Ein Hertz tiefer"); enabled:root.tuning.reference>3800; onClicked:root.tune({reference:Math.max(3800,root.tuning.reference-10)}) }
                FormField {
                    id: tuningField
                    objectName: "tuningField"
                    width:92; maximumLength:9; horizontalAlignment:TextInput.AlignHCenter; Accessible.name:qsTr("Kammerton in Hertz")
                    readonly property string own: root.hertz(root.tuning.reference)
                    onOwnChanged: text=own
                    Component.onCompleted: text=own
                    onEditingFinished: { const value=Math.round(parseFloat(text.replace(",","."))*10); if(value>0 && value!==root.tuning.reference)root.tune({reference:Math.min(65000,value)}); text=own }
                }
                Tool { objectName:"tuningMore"; y:3; text:"+"; hint:qsTr("Ein Hertz höher"); enabled:root.tuning.reference<4800; onClicked:root.tune({reference:Math.min(4800,root.tuning.reference+10)}) }
                Text { width:66; height:38; leftPadding:12; verticalAlignment:Text.AlignVCenter; text:qsTr("Versatz"); color:root.ink; font.pixelSize:14 }
                FormField {
                    id: shiftField
                    objectName: "tuningShift"
                    width:76; maximumLength:10; horizontalAlignment:TextInput.AlignHCenter; Accessible.name:qsTr("Versatz aller Töne in Cent")
                    readonly property string own: root.fill(qsTr("%1 Cent"),(root.tuning.shift/10).toString().replace(".",qsTr(",")))
                    onOwnChanged: text=own
                    Component.onCompleted: text=own
                    onEditingFinished: { const value=Math.round(parseFloat(text.replace(",",".").replace("−","-"))*10); if(!isNaN(value) && value!==root.tuning.shift)root.tune({shift:Math.max(-32000,Math.min(32000,value))}); text=own }
                }
            }
            Flow {
                width:400; spacing:2
                Repeater {
                    model: root.temperaments
                    delegate: Tool { required property var modelData; objectName:"temperament-"+modelData[0]; text:modelData[1]; chosen:root.tuning.temperament===modelData[0]; onClicked:root.tune({temperament:modelData[0]}) }
                }
Tool { text:qsTr("Eigene"); hint:qsTr("Entsteht, sobald du unten eine Zahl änderst"); enabled:root.tuning.temperament==="own" && !root.tuning.preset; chosen:enabled }
            }
            FormField {
                id: tuningSearch
                objectName: "tuningSearch"
                width:400; height:34; maximumLength:40; Accessible.name:qsTr("Stimmung suchen")
                onTextEdited: tuningPanel.find()
                onAccepted: if(tuningPanel.found.length)root.useTuning(tuningPanel.found[0]);else root.warning=root.fill(qsTr("Diese Stimmung kenne ich nicht: %1"),text)
                Text { x:10; anchors.verticalCenter:parent.verticalCenter; visible:!tuningSearch.text; text:qsTr("71 weitere, z. B. Bach oder Rast"); color:root.muted; font.pixelSize:13 }
            }
            ListView {
                id: tuningList
                objectName: "tuningList"
                width:400; height:112; clip:true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: tuningPanel.found
                delegate: Rectangle {
                    id: temper
                    required property int index
                    required property var modelData
                    readonly property bool own: !modelData.id
                    readonly property bool now: own ? !root.tuning.preset && root.tuning.temperament==="own" && modelData.cents.join()===root.tuning.cents.join():modelData.id===root.tuning.preset
                    width:388; height:28; radius:8
                    color: now || temperArea.containsMouse ? (root.dark ? "#363636":"#e8e8e8"):"transparent"
                    Accessible.role: Accessible.ListItem; Accessible.name: modelData.name
                    Text { x:10; width:270; elide:Text.ElideRight; anchors.verticalCenter:parent.verticalCenter; text:temper.modelData.name; color:root.ink; font.pixelSize:13; font.weight:temper.now ? Font.DemiBold:Font.Normal }
                    Text { anchors.right:parent.right; anchors.rightMargin:temper.own ? 40:12; anchors.verticalCenter:parent.verticalCenter; text:temper.modelData.group; color:root.muted; font.pixelSize:12 }
                    MouseArea { id:temperArea; anchors.fill:parent; hoverEnabled:true; onClicked:root.useTuning(temper.modelData) }
                    Tool { visible:temper.own; anchors.right:parent.right; y:-2; text:"×"; hint:qsTr("Eigene Stimmung vergessen"); onClicked:{root.ownTunings=root.ownTunings.filter(t=>t.name!==temper.modelData.name);tuningPanel.find()} }
                }
            }
            Flow {
                width:400; spacing:0
                visible: root.tuning.temperament!=="equal"
                Text { width:92; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Grundton"); color:root.ink; font.pixelSize:14 }
                Repeater {
                    model: root.tones
                    delegate: Tool { required property int index; required property string modelData; objectName:"root-"+index; small:true; width:25; text:modelData; hint:root.fill(qsTr("Reinste Tonart auf %1"),modelData); chosen:root.tuning.root===index; onClicked:root.tune({root:index}) }
                }
            }
            Row {
                spacing: 2
                Text { width:200; height:28; verticalAlignment:Text.AlignVCenter; text:qsTr("Abweichung in Cent, auch als 3/2"); color:root.muted; font.pixelSize:12 }
                Tool { objectName:"orderSteps"; small:true; text:qsTr("Halbtöne"); hint:qsTr("Töne der Reihe nach"); chosen:!tuningPanel.circle; onClicked:tuningPanel.circle=false }
                Tool { objectName:"orderFifths"; small:true; text:qsTr("Quintenzirkel"); hint:qsTr("Töne in Quinten ab dem Grundton, der Klang bleibt"); chosen:tuningPanel.circle; onClicked:tuningPanel.circle=true }
            }
            Grid {
                columns:6; spacing:4
                Repeater {
                    model: 12
                    delegate: Column {
                        id: cell
                        required property int index
                        readonly property int step: tuningPanel.circle ? index*7%12:index
                        spacing: 1
                        Text { width:63; horizontalAlignment:Text.AlignHCenter; text:root.tones[(cell.step+root.tuning.root)%12]; color:root.muted; font.pixelSize:12 }
                        FormField {
                            objectName: "cents-"+cell.step
                            width:63; height:32; maximumLength:9; horizontalAlignment:TextInput.AlignHCenter
                            Accessible.name: root.fill(qsTr("Abweichung von %1 in Cent"),root.tones[(cell.step+root.tuning.root)%12])
                            readonly property string own: (root.tuning.cents[cell.step]/10).toString().replace(".",qsTr(","))
                            onOwnChanged: text=own
                            Component.onCompleted: text=own
                            onEditingFinished: {tuningPanel.store(cell.step,text);text=own}
                        }
                    }
                }
            }
            Row {
                spacing: 6
                FormField {
                    id: tuningName
                    objectName: "tuningName"
                    width:290; height:32; maximumLength:40; Accessible.name:qsTr("Name der eigenen Stimmung"); onAccepted:tuningPanel.keep()
                    Text { x:10; anchors.verticalCenter:parent.verticalCenter; visible:!tuningName.text; text:qsTr("Diese Tabelle merken als …"); color:root.muted; font.pixelSize:13 }
                }
                Tool { objectName:"tuningKeep"; text:qsTr("Merken"); enabled:!!tuningName.text.trim(); onClicked:tuningPanel.keep() }
            }
            Text { width:400; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Gilt für die eingebauten Klänge und den Audioexport, ab dem nächsten Start der Wiedergabe. Ohne Versatz trifft a′ genau den Kammerton.") }
        }
    }
    // Linienzahl und Abstand einer Zeile, ab einem Takt oder für die Auswahl.
    Popup {
        onAboutToShow: root.wax(rulePanel)
        onAboutToHide: root.wane(rulePanel)
        id: rulePanel
        objectName: "rulePanel"
        width: 392; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onOpened: {root.warning="";ruleName.clear();ruleLess.forceActiveFocus()}
        onClosed: area.forceActiveFocus()
        readonly property var own: root.ruleOf(root.staff,root.barOf(Math.min(root.slot,root.stateData.end-1)))
        readonly property int wide: Math.round(own.gap*100)
        readonly property bool tab: !!root.strung
        readonly property bool chosen: root.rangeEnd>root.slot || !!root.block
        readonly property int first: root.barOf(root.block ? root.block.slot:root.slot)
        readonly property int last: root.barOf(Math.max(0,root.region().end-1))
        readonly property var known: root.ownRules.find(r=>r.lines===own.lines && r.spacing===wide)
        function change(wish) {
            const area=root.region(), hold=root.block, end=root.rangeEnd
            const all=[]
            for(let l=area.staff;l<=area.to;++l)all.push(Object.assign({op:"rule",staff:l,slot:area.slot},chosen ? {last:area.end-1}:{},wish))
            root.warning=""
            root.send({op:"each",list:all})
            root.block=hold; root.rangeEnd=end
        }
        function keep() {
            const name=ruleName.text.trim()
            if(!name)return
            root.ownRules=root.ownRules.filter(r=>r.name!==name).concat([{name:name,lines:own.lines,spacing:wide}])
            ruleName.clear()
        }
        contentItem: Column {
            spacing: 8
            Text { width:364; elide:Text.ElideRight; text:root.fill(qsTr("Notenlinien, %1"),root.lineName(root.staff)); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Text { width:364; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:rulePanel.chosen ? (rulePanel.last>rulePanel.first ? root.fill(qsTr("%1 bis %2"),root.barTitle(rulePanel.first),root.barTitle(rulePanel.last)):root.fill(qsTr("Nur %1"),root.barTitle(rulePanel.first))):rulePanel.first>0 ? root.fill(qsTr("Ab %1. Mit einer Auswahl nur in ihren Takten."),root.barTitle(rulePanel.first)):qsTr("Ab dem Anfang. Mit einer Auswahl nur in ihren Takten.") }
            Row {
                spacing: 2
                Text { width:92; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Linien"); color:root.ink; font.pixelSize:14 }
                Tool { id:ruleLess; objectName:"ruleLess"; text:"−"; hint:qsTr("Eine Linie weniger"); enabled:!rulePanel.tab && rulePanel.own.lines>1; onClicked:rulePanel.change({lines:rulePanel.own.lines-1}) }
                Text { objectName:"ruleLines"; width:48; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:rulePanel.own.lines; color:root.ink; font.pixelSize:14 }
                Tool { objectName:"ruleMore"; text:"+"; hint:qsTr("Eine Linie mehr"); enabled:!rulePanel.tab && rulePanel.own.lines<10; onClicked:rulePanel.change({lines:rulePanel.own.lines+1}) }
            }
            Row {
                spacing: 2
                Text { width:92; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Abstand"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"gapLess"; text:"−"; hint:qsTr("Linien enger"); enabled:rulePanel.own.lines>1 && rulePanel.wide>50; onClicked:rulePanel.change({spacing:Math.max(50,rulePanel.wide-10)}) }
                Text { objectName:"ruleGap"; width:48; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:rulePanel.wide+" %"; color:root.ink; font.pixelSize:14 }
                Tool { objectName:"gapMore"; text:"+"; hint:qsTr("Linien weiter"); enabled:rulePanel.own.lines>1 && rulePanel.wide<250; onClicked:rulePanel.change({spacing:Math.min(250,rulePanel.wide+10)}) }
            }
            Row {
                visible: rulePanel.tab
                spacing: 2
                Text { width:92; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Zeigt"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"tabPlain"; text:qsTr("Nur Bünde"); chosen:!rulePanel.own.rhythm; onClicked:rulePanel.change({rhythm:false}) }
                Tool { objectName:"tabFull"; text:qsTr("Bünde und Rhythmus"); chosen:rulePanel.own.rhythm; onClicked:rulePanel.change({rhythm:true}) }
            }
            Flow {
                visible: !rulePanel.tab
                width: 364; spacing: 2
                Repeater {
                    model: [{name:qsTr("Fünf Linien"),lines:5,spacing:100},{name:qsTr("Eine Linie"),lines:1,spacing:100}].concat(root.ownRules)
                    delegate: Tool { required property int index; required property var modelData; objectName:"rule-"+index; text:modelData.name; hint:modelData.lines+(modelData.lines===1 ? qsTr(" Linie"):root.fill(qsTr(" Linien, Abstand %1 %"),modelData.spacing)); chosen:rulePanel.own.lines===modelData.lines && (modelData.lines===1 || rulePanel.wide===modelData.spacing); onClicked:rulePanel.change({lines:modelData.lines,spacing:modelData.spacing}) }
                }
            }
            Row {
                visible: !rulePanel.tab
                spacing: 6
                FormField { id:ruleName; objectName:"ruleName"; width:180; maximumLength:24; Accessible.name:qsTr("Name für diese Linien"); onAccepted:rulePanel.keep()
                    Text { visible:!ruleName.text; x:10; anchors.verticalCenter:parent.verticalCenter; text:qsTr("Name"); color:root.muted; font.pixelSize:13 } }
                Tool { objectName:"ruleKeep"; y:3; text:qsTr("Merken"); hint:qsTr("Diese Linien auch in anderen Stücken anbieten"); enabled:!!ruleName.text.trim(); onClicked:rulePanel.keep() }
                Tool { objectName:"ruleForget"; y:3; visible:!!rulePanel.known; text:qsTr("Vergessen"); hint:rulePanel.known ? root.fill(qsTr("„%1“ nicht mehr anbieten"),rulePanel.known.name):""; onClicked:root.ownRules=root.ownRules.filter(r=>r!==rulePanel.known) }
            }
            Text { width:364; visible:!!text; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || (rulePanel.tab ? qsTr("Eine Tabulatur hat eine Linie je Saite. Der Befehl „saiten“ öffnet die Stimmung."):"") }
        }
    }
    // Griffbild an der gewählten Stelle: anklicken, vorschlagen, schreiben.
    Popup {
        onAboutToHide: root.wane(gripPanel)
        id: gripPanel
        objectName: "gripPanel"
        width: 396; padding: 14
        x: Math.round((root.width-width)/2); y: 104
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var tuned: []
        property var proposals: []
        property int turn: -1
        property int stringAt: 0
        property int fretAt: 1
        // Griff im Aufbau, Saiten von der tiefsten zur höchsten.
        property var own: ({strings:[],barres:[],fingers:[],from:null})
        property int first: 1
        readonly property int rows: 5
        // Ohne Bild hängt der Griff am Akkordsymbol.
        property bool quiet: false
        readonly property var mark: {
            const here=(root.stateData.marks || []).filter(m=>m.slot===root.slot && root.frame.staves[m.staff] && root.frame.staves[m.staff].instrument===root.line.instrument)
            const chord=here.find(m=>m.kind==="chord" && m.hold)
            return here.find(m=>m.kind==="grip") || (chord ? chord.hold:undefined)
        }
        function blank() { return {strings:tuned.map(()=>null),barres:[],fingers:tuned.map(()=>0),from:null} }
        function load() {
            const grip=mark && mark.grip
            own=grip && grip.strings.length===tuned.length ? {strings:grip.strings.slice(),barres:grip.barres.slice(),fingers:grip.fingers.slice(),from:grip.from}:blank()
            first=grip ? grip.start:1
            stringAt=Math.min(stringAt,Math.max(0,tuned.length-1))
        }
        function textOf(grip) {
            const wide=grip.strings.some(f=>f>9)
            const barres=grip.barres.filter(b=>grip.strings.includes(b))
            const names=grip.strings.map(f=>f===null ? "x":String(f)).join(wide ? "-":"")
            return names+(grip.from ? root.fill(qsTr(" ab %1"),grip.from):"")+(barres.length ? root.fill(qsTr(" barré %1"),barres.join("+")):"")+(grip.fingers.some(f=>f) ? root.fill(qsTr(" finger %1"),grip.fingers.map(f=>f===5 ? "T":f).join("")):"")
        }
        function store(grip) {
            const keep=root.slot
            const empty=grip.strings.every(f=>f===null)
            root.warning=""
            const done=root.send({op:"grip",staff:root.staff,slot:root.slot,text:empty ? "":textOf(grip),shown:mark ? undefined:!quiet})
            root.slot=keep
            if(done){const at=first;load();if(!own.from)first=Math.min(at,own.strings.reduce((a,f)=>f>0 ? Math.min(a,f):a,99));if(first>90)first=at}
            return done
        }
        function put(string,fret) {
            const grip=JSON.parse(JSON.stringify(own))
            grip.strings[string]=grip.strings[string]===fret && fret>0 ? null:fret
            if(!grip.strings[string])grip.fingers[string]=0
            stringAt=string;turn=-1
            return store(grip)
        }
        function cap(string) { put(string,own.strings[string]===0 ? null:0) }
        function finger(string,value) {
            if(!own.strings[string])return
            const grip=JSON.parse(JSON.stringify(own))
            grip.fingers[string]=value
            store(grip)
        }
        function barre(fret) {
            if(!own.strings.includes(fret)){root.warning=root.fill(qsTr("Setze zuerst einen Punkt an Bund %1."),fret);return}
            const grip=JSON.parse(JSON.stringify(own))
            grip.barres=grip.barres.includes(fret) ? grip.barres.filter(b=>b!==fret):grip.barres.concat([fret]).sort((a,b)=>a-b)
            store(grip)
        }
        function propose(by) {
            if(!proposals.length){root.fail(qsTr("Setze zuerst ein Akkordsymbol oder einen Akkord."));return}
            turn=(turn<0 ? (by>0 ? 0:proposals.length-1):turn+by+proposals.length)%proposals.length
            root.warning=""
            const keep=root.slot
            if(root.send({op:"grip",staff:root.staff,slot:root.slot,text:proposals[turn],shown:mark ? undefined:!quiet})){root.slot=keep;load()}
        }
        function scroll(by) {
            const next=Math.max(1,Math.min(20,first+by))
            first=next
            fretAt=Math.max(next,Math.min(next+rows-1,fretAt))
        }
        onAboutToShow: {root.wax(gripPanel)
            root.warning="";turn=-1
            const answer=JSON.parse(velinBridge.request(JSON.stringify({op:"grips",staff:root.staff,slot:root.slot})))
            tuned=answer.open || []
            proposals=answer.grips || []
            load()
            fretAt=first
        }
        onOpened: gripKeys.forceActiveFocus()
        onClosed: {quiet=false;area.forceActiveFocus()}
        contentItem: Column {
            id: gripKeys
            focus: true
            spacing: 8
            Keys.onPressed: function(event) {
                const p=gripPanel, count=p.tuned.length
                if(event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier))return
                if(event.key===Qt.Key_Left)p.stringAt=(p.stringAt+count-1)%count
                else if(event.key===Qt.Key_Right)p.stringAt=(p.stringAt+1)%count
                else if(event.key===Qt.Key_Down){p.fretAt=Math.min(24,p.fretAt+1);if(p.fretAt>=p.first+p.rows)p.first=p.fretAt-p.rows+1}
                else if(event.key===Qt.Key_Up){p.fretAt=Math.max(1,p.fretAt-1);p.first=Math.min(p.first,p.fretAt)}
                else if(event.key===Qt.Key_Space || event.key===Qt.Key_Return || event.key===Qt.Key_Enter)p.put(p.stringAt,p.fretAt)
                else if(event.key===Qt.Key_X)p.put(p.stringAt,null)
                else if(event.key===Qt.Key_0 || event.key===Qt.Key_O)p.put(p.stringAt,0)
                else if(event.key>=Qt.Key_1 && event.key<=Qt.Key_4)p.finger(p.stringAt,event.key-Qt.Key_0)
                else if(event.key===Qt.Key_T)p.finger(p.stringAt,5)
                else if(event.key===Qt.Key_B)p.barre(p.fretAt)
                else if(event.key===Qt.Key_V)p.propose(event.modifiers & Qt.ShiftModifier ? -1:1)
                else if(event.key===Qt.Key_Backspace || event.key===Qt.Key_Delete)p.store(p.blank())
                else return
                event.accepted=true
            }
            Text { width:368; elide:Text.ElideRight; text:root.fill(qsTr("Griffbild   ·   %1"),root.barTitle(root.barOf(root.slot))); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Item {
                id: gripBoard
                objectName: "gripBoard"
                readonly property real gap: 40
                readonly property real high: 34
                readonly property int count: gripPanel.tuned.length
                width: 368; height: 30+gripPanel.rows*high+30
                readonly property real margin: (width-(count-1)*gap)/2
                Accessible.role: Accessible.StaticText
                Accessible.name: root.fill(qsTr("Griff %1"),gripPanel.textOf(gripPanel.own))
                // Offene und gedämpfte Saiten.
                Repeater {
                    model: gripBoard.count
                    delegate: Item {
                        id: gripString
                        required property int index
                        readonly property var fret: gripPanel.own.strings[index]
                        x: gripBoard.margin+index*gripBoard.gap-gripBoard.gap/2; width: gripBoard.gap; height: gripBoard.height
                        Tool {
                            objectName: "gripCap-"+gripString.index
                            anchors.horizontalCenter: parent.horizontalCenter; width:32; height:28
                            text: gripString.fret===null || gripString.fret===undefined ? "×":gripString.fret===0 ? "○":"·"
                            hint: root.fill(qsTr("%1: leer oder gedämpft (0, X)"),root.midiName(gripPanel.tuned[gripString.index] || 0))
                            onClicked: gripPanel.cap(gripString.index)
                        }
                        Rectangle { x: gripBoard.gap/2-0.5; y:30; width:1; height: gripPanel.rows*gripBoard.high; color: root.muted }
                        Tool {
                            objectName: "gripFinger-"+gripString.index
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: 30+gripPanel.rows*gripBoard.high+2; width:32; height:28
                            readonly property int own: gripPanel.own.fingers[gripString.index] || 0
                            enabled: gripString.fret>0
                            text: own===5 ? "T":own || "–"
                            hint: qsTr("Finger (1 bis 4, T)")
                            onClicked: gripPanel.finger(gripString.index,(own+1)%6)
                        }
                    }
                }
                Repeater {
                    model: gripPanel.rows+1
                    delegate: Rectangle {
                        required property int index
                        x: gripBoard.margin; y: 30+index*gripBoard.high-(index===0 && gripPanel.first===1 ? 2:0)
                        width: (gripBoard.count-1)*gripBoard.gap+1; height: index===0 && gripPanel.first===1 ? 4:1
                        color: index===0 && gripPanel.first===1 ? root.ink:root.muted
                    }
                }
                Repeater {
                    model: gripPanel.rows
                    delegate: Item {
                        id: gripRow
                        required property int index
                        readonly property int fret: gripPanel.first+index
                        readonly property bool flat: gripPanel.own.barres.includes(fret)
                        y: 30+index*gripBoard.high; height: gripBoard.high; width: gripBoard.width
                        Tool {
                            objectName: "gripBarre-"+gripRow.fret
                            x: -2; y:2; height:30; width: 40
                            text: gripRow.fret; chosen: gripRow.flat
                            hint: gripRow.flat ? qsTr("Barré lösen (B)"):root.fill(qsTr("Barré an Bund %1 (B)"),gripRow.fret)
                            onClicked: gripPanel.barre(gripRow.fret)
                        }
                        Rectangle {
                            readonly property var held: gripPanel.own.strings.reduce((a,f,i)=>f===gripRow.fret ? [Math.min(a[0],i),Math.max(a[1],i)]:a,[99,-1])
                            readonly property int stop: held[1]>held[0] ? held[1]:gripPanel.own.strings.reduce((a,f,i)=>f>=gripRow.fret ? i:a,held[1])
                            visible: gripRow.flat && held[1]>=0
                            x: gripBoard.margin+held[0]*gripBoard.gap-9; width: (stop-held[0])*gripBoard.gap+18; height:12; radius:6
                            anchors.verticalCenter: parent.verticalCenter; color: root.ink
                        }
                        Repeater {
                            model: gripBoard.count
                            delegate: Item {
                                id: gripCell
                                required property int index
                                objectName: "gripCell-"+index+"-"+gripRow.fret
                                x: gripBoard.margin+(index-0.5)*gripBoard.gap; width: gripBoard.gap; height: gripBoard.high
                                readonly property bool on: gripPanel.own.strings[index]===gripRow.fret
                                readonly property bool here: gripKeys.activeFocus && gripPanel.stringAt===index && gripPanel.fretAt===gripRow.fret
                                Accessible.role: Accessible.CheckBox
                                Accessible.name: root.fill(qsTr("Saite %1, Bund %2"),(gripBoard.count-index),gripRow.fret)
                                Accessible.checked: on
                                Rectangle {
                                    anchors.centerIn: parent; width:22; height:22; radius:11
                                    color: gripCell.on ? root.ink:gripTap.containsMouse ? root.band:"transparent"
                                    border.width: gripCell.here ? 2:0
                                    border.color: gripCell.on ? root.muted:root.ink
                                }
                                MouseArea { id:gripTap; anchors.fill:parent; hoverEnabled:true; onClicked:{gripPanel.fretAt=gripRow.fret;gripPanel.put(gripCell.index,gripRow.fret);gripKeys.forceActiveFocus()} }
                            }
                        }
                    }
                }
                WheelHandler { onWheel: event=>gripPanel.scroll(event.angleDelta.y>0 ? -1:1) }
            }
            Row {
                spacing: 2
                Tool { objectName:"gripBefore"; text:"‹"; hint:qsTr("Voriger Vorschlag (⇧V)"); enabled:gripPanel.proposals.length>0; onClicked:gripPanel.propose(-1) }
                Text { width:112; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; color:gripPanel.proposals.length ? root.ink:root.muted; font.pixelSize:13; text:!gripPanel.proposals.length ? qsTr("kein Vorschlag"):gripPanel.turn<0 ? gripPanel.proposals.length+(gripPanel.proposals.length===1 ? qsTr(" Vorschlag"):qsTr(" Vorschläge")):root.fill(qsTr("Vorschlag %1 / %2"),(gripPanel.turn+1),gripPanel.proposals.length) }
                Tool { objectName:"gripNext"; text:"›"; hint:qsTr("Nächster Vorschlag (V)"); enabled:gripPanel.proposals.length>0; onClicked:gripPanel.propose(1) }
                Divider {}
                Tool { objectName:"gripUp"; text:"−"; hint:qsTr("Bünde näher am Sattel zeigen"); enabled:gripPanel.first>1; onClicked:gripPanel.scroll(-1) }
                Text { width:58; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; color:root.ink; font.pixelSize:13; text:root.fill(qsTr("ab %1"),gripPanel.first) }
                Tool { objectName:"gripDown"; text:"+"; hint:qsTr("Höhere Bünde zeigen"); onClicked:gripPanel.scroll(1) }
            }
            Row {
                spacing: 2
                FormField {
                    id: gripText
                    objectName: "gripText"
                    width: 198; height: 32
                    Accessible.name: qsTr("Griff als Text, etwa x32010")
                    readonly property string now: gripPanel.mark ? gripPanel.mark.value:""
                    onNowChanged: text=now
                    Component.onCompleted: text=now
                    onAccepted: {
                        const keep=root.slot
                        root.warning=""
                        if(root.send({op:"grip",staff:root.staff,slot:root.slot,text:text,shown:gripPanel.mark ? undefined:!gripPanel.quiet})){root.slot=keep;gripPanel.load()}
                        gripKeys.forceActiveFocus()
                    }
                    Text { visible:!gripText.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:"x32010"; color:root.muted; font.pixelSize:14 }
                }
                Tool { objectName:"gripClear"; sign:"trash"; both:true; text:qsTr("Entfernen"); hint:qsTr("Griffbild entfernen (⌫)"); enabled:!!gripPanel.mark; onClicked:gripPanel.store(gripPanel.blank()) }
                Tool {
                    objectName:"gripLegend"; text:qsTr("Übersicht"); hint:qsTr("Jeden Griff einmal am Anfang zeigen (/griffübersicht)")
                    chosen: (root.stateData.marks || []).some(m=>m.kind==="frame" && m.frame==="grips")
                    enabled: chosen || (root.stateData.marks || []).some(m=>m.kind==="grip")
                    onClicked: {const keep=root.slot;root.warning="";root.send({op:"expression",staff:root.staff,voice:0,slot:root.slot,end:null,text:chosen ? "ohne griffübersicht":"griffübersicht"});root.slot=keep}
                }
            }
            Text { width:368; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("← → Saite   ·   ↑ ↓ Bund   ·   Leertaste Punkt   ·   0 leer   ·   X gedämpft   ·   1–4 Finger   ·   B Barré   ·   V Vorschlag") }
        }
    }
    // Stimmung der Saiten und Kapodaster.
    Popup {
        onAboutToShow: root.wax(stringPanel)
        onAboutToHide: root.wane(stringPanel)
        id: stringPanel
        objectName: "stringPanel"
        width: 428; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property bool keepFrets: false
        readonly property var own: root.board || {open:[],capo:0,frets:24,fixed:false}
        readonly property bool six: own.open.length===6
        readonly property var tunings: [[qsTr("Standard"),[64,59,55,50,45,40]],[qsTr("Drop D"),[64,59,55,50,45,38]],[qsTr("DADGAD"),[62,57,55,50,45,38]],[qsTr("Offen G"),[62,59,55,50,43,38]],[qsTr("Halbton tiefer"),[63,58,54,49,44,39]]]
        function change(wish) { root.warning=""; return root.send(Object.assign({op:"strings",staff:root.staff,keep_frets:keepFrets},wish)) }
        function store(index,text) {
            const note=root.midiOf(text)
            if(note===own.open[index])return
            if(note<0){root.warning=root.fill(qsTr("Töne heißen etwa E4, %1."),(root.english ? qsTr("F#3 oder Bb3"):qsTr("Fis3 oder B3")));return}
            change({open:own.open.map((n,i)=>i===index ? note:n)})
        }
        onOpened: {root.warning="";capoMore.forceActiveFocus()}
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 8
            Text { width:400; elide:Text.ElideRight; text:root.fill(qsTr("Saiten, %1"),root.lineName(root.staff)); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Flow {
                width:400; spacing:4
                Repeater {
                    model: stringPanel.own.open.length
                    delegate: Column {
                        id: stringCell
                        required property int index
                        spacing: 1
                        Text { width:63; horizontalAlignment:Text.AlignHCenter; text:stringCell.index+1; color:root.muted; font.pixelSize:12 }
                        FormField {
                            objectName: "string-"+(stringCell.index+1)
                            width:63; height:32; maximumLength:5; horizontalAlignment:TextInput.AlignHCenter
                            Accessible.name: root.fill(qsTr("Saite %1"),(stringCell.index+1))
                            readonly property string own: root.midiName(stringPanel.own.open[stringCell.index] || 0)
                            onOwnChanged: text=own
                            Component.onCompleted: text=own
                            onEditingFinished: {stringPanel.store(stringCell.index,text);text=own}
                        }
                    }
                }
            }
            Flow {
                visible: stringPanel.six
                width:400; spacing:2
                Repeater {
                    model: stringPanel.tunings
                    delegate: Tool { required property int index; required property var modelData; objectName:"strings-"+index; text:modelData[0]; hint:modelData[1].slice().reverse().map(root.midiName).join("  "); chosen:JSON.stringify(modelData[1])===JSON.stringify(stringPanel.own.open); onClicked:stringPanel.change({open:modelData[1]}) }
                }
            }
            Row {
                spacing: 2
                Text { width:126; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Beim Umstimmen"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"keepSound"; text:qsTr("Klang bleibt"); hint:qsTr("Die Bundzahlen passen sich an"); chosen:!stringPanel.keepFrets; onClicked:stringPanel.keepFrets=false }
                Tool { objectName:"keepFrets"; text:qsTr("Bünde bleiben"); hint:qsTr("Der Klang folgt der neuen Stimmung"); chosen:stringPanel.keepFrets; onClicked:stringPanel.keepFrets=true }
            }
            Rectangle { width:400; height:1; color:root.separator }
            Row {
                spacing: 2
                Text { width:126; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Kapodaster"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"capoLess"; text:"−"; hint:qsTr("Einen Bund tiefer"); enabled:stringPanel.own.capo>0; onClicked:stringPanel.change({capo:stringPanel.own.capo-1}) }
                Text { objectName:"capoText"; width:72; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:stringPanel.own.capo ? root.fill(qsTr("Bund %1"),stringPanel.own.capo):qsTr("ohne"); color:root.ink; font.pixelSize:14 }
                Tool { id:capoMore; objectName:"capoMore"; text:"+"; hint:qsTr("Einen Bund höher"); enabled:stringPanel.own.capo<12; onClicked:stringPanel.change({capo:stringPanel.own.capo+1}) }
            }
            Row {
                visible: stringPanel.own.capo>0
                spacing: 2
                Text { width:126; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Bünde zählen"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"capoShift"; text:qsTr("ab Kapodaster"); chosen:!stringPanel.own.fixed; onClicked:stringPanel.change({fixed:false}) }
                Tool { objectName:"capoFixed"; text:qsTr("ab Sattel"); chosen:!!stringPanel.own.fixed; onClicked:stringPanel.change({fixed:true}) }
            }
            Text { width:400; visible:!!text; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || (stringPanel.own.capo ? qsTr("Der Klang bleibt. Die geschriebene Ansicht zeigt die gegriffenen Töne."):"") }
        }
    }
    // Wünsche am Satzbild je Art, im gewählten Bereich oder im ganzen Stück.
    Popup {
        onAboutToHide: root.wane(cleanPanel)
        id: cleanPanel
        objectName: "cleanPanel"
        width: 400; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var wishes: ({})
        property var span: ({})
        readonly property var kinds: [["stems",qsTr("Hälse"),qsTr("Richtung und Länge")],["texts",qsTr("Lagen"),qsTr("Verschobene Texte und Zeichen")],["spaces",qsTr("Abstände"),qsTr("Raum vor Noten")],["breaks",qsTr("Umbrüche"),qsTr("Zeilen und Seiten")]]
        function count() { wishes=JSON.parse(velinBridge.request(JSON.stringify(Object.assign({op:"wishes"},span)))).wishes || ({}) }
        onAboutToShow: {root.wax(cleanPanel)
            const own=root.region()
            span=root.block || root.rangeEnd>root.slot ? {first:root.barOf(own.slot),last:root.barOf(own.end-1)}:({})
            root.warning=""; count()
        }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 6
            Text { text:qsTr("Satzbild bereinigen"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Text { text:cleanPanel.span.last===undefined ? qsTr("Im ganzen Stück. Eine Auswahl begrenzt es auf ihre Takte."):root.fill(qsTr("Nur %1"),root.barSpan(cleanPanel.span.first,cleanPanel.span.last)); color:root.muted; font.pixelSize:12 }
            Repeater {
                model: cleanPanel.kinds
                Item {
                    id: kindRow
                    required property var modelData
                    readonly property int own: cleanPanel.wishes[modelData[0]] || 0
                    width: 368; height: 40
                    Text { y:3; text:kindRow.modelData[1]+"   ·   "+(kindRow.own || qsTr("keine")); color:kindRow.own ? root.ink:root.muted; font.pixelSize:14 }
                    Text { y:21; text:kindRow.modelData[2]; color:root.muted; font.pixelSize:11 }
                    Tool { objectName:"clean-"+kindRow.modelData[0]; anchors.right:parent.right; y:4; text:qsTr("Zurücksetzen"); hint:root.fill(qsTr("%1 zurücksetzen, alles andere bleibt"),kindRow.modelData[1]); enabled:kindRow.own>0; onClicked:{if(root.send(Object.assign({op:"clean",class:kindRow.modelData[0]},cleanPanel.span)))cleanPanel.count()} }
                }
            }
        }
    }
    // Kopie zum Weitergeben. Anlegen und Senden sind zwei getrennte Schritte.
    FolderDialog { id:shareFolder; title:qsTr("Ordner, in dem die Kopie entstehen soll"); onAccepted:sharePanel.create(selectedFolder) }
    Popup {
        onAboutToHide: root.wane(sharePanel)
        id: sharePanel
        objectName: "sharePanel"
        width: 420; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property var contents: ({pdf:true,notes:true,sound:false})
        property var made: null
        property bool waiting: false
        property string told: ""
        function create(folder) {
            root.stopPlayback()
            const about=root.about(), page=root.sheetPage
            const wish=Object.assign({},about,contents,{fields:undefined,width:page.width,height:page.width*page.mm[1]/page.mm[0]})
            const answer=root.paged(()=>velinBridge.shareCopy(folder,wish))
            if(answer.error){told=answer.error;return false}
            made=answer
            waiting=!!answer.waiting
            told=waiting ? qsTr("Der Ton entsteht noch …"):answer.note ? root.fill(qsTr("Ohne Ton: %1"),qsTr(answer.note)):root.fill(qsTr("Kopie liegt in „%1“."),root.fileName(answer.folder))
            return true
        }
        function finish(message) {
            waiting=false
            told=message==="Freigabekopie gespeichert." ? root.fill(qsTr("Kopie liegt in „%1“."),root.fileName(made.folder)):message
        }
        onAboutToShow: {root.wax(sharePanel);if(!waiting){made=null;told=""}}
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 8
            Text { text:qsTr("Freigabekopie"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Text { width:388; wrapMode:Text.Wrap; text:qsTr("Ein neuer Ordner mit Vorschaubild und Werkangaben. Nichts davon wird übertragen."); color:root.muted; font.pixelSize:12 }
            Row {
                spacing: 2
                Repeater {
                    model: [["pdf",qsTr("PDF")],["notes",qsTr("Noten (MusicXML)")],["sound",qsTr("Ton (M4A)")]]
                    Tool { required property var modelData; objectName:"share-"+modelData[0]; text:modelData[1]; hint:qsTr("Gehört in die Kopie"); chosen:sharePanel.contents[modelData[0]]; enabled:!sharePanel.made; onClicked:sharePanel.contents=Object.assign({},sharePanel.contents,{[modelData[0]]:!sharePanel.contents[modelData[0]]}) }
                }
            }
            Text { width:388; wrapMode:Text.Wrap; visible:text.length>0; text:qsTr(sharePanel.told); color:root.ink; font.pixelSize:13 }
            Row {
                spacing: 2
                Tool { objectName:"shareCreate"; visible:!sharePanel.made; sign:"copy"; both:true; text:qsTr("Kopie anlegen …"); hint:qsTr("Ordner wählen"); onClicked:shareFolder.open() }
                Tool { objectName:"shareReveal"; visible:!!sharePanel.made; sign:"open"; both:true; text:qsTr("Im Finder zeigen"); hint:qsTr("Öffnet den Ordner"); onClicked:velinBridge.reveal(sharePanel.made.folder) }
                Tool { objectName:"shareSend"; visible:!!sharePanel.made; enabled:!sharePanel.waiting; sign:"export"; both:true; text:qsTr("Senden …"); hint:qsTr("Ziel wählen, erst dort wird übertragen"); onClicked:if(!velinBridge.offer(sharePanel.made.files,root))sharePanel.told=qsTr("Hier gibt es keine Ziele. Gib den Ordner selbst weiter.") }
            }
        }
    }
    // Erweiterungen einrichten. Eingeschaltet wird erst nach ausdrücklicher Wahl.
    FileDialog {
        id: extensionFile
        nameFilters: [qsTr("Erweiterung (*.js)")]
        onAccepted: extensionPanel.add(velinBridge.localPath(selectedFile))
    }
    Popup {
        onAboutToHide: root.wane(extensionPanel)
        id: extensionPanel
        objectName: "extensionPanel"
        width: 480; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        readonly property var rights: ({noten:qsTr("Noten"),zeichen:qsTr("Zeichen und Texte"),takte:qsTr("Takte"),tonart:qsTr("Tonarten")})
        property string told: ""
        function load() { root.extensions=velinBridge.extensions() }
        function act(problem,done) { told=problem || done; load(); return !problem }
        function add(file) {
            const before=root.extensions
            if(!act(velinBridge.installExtension(file),""))return false
            const own=root.extensions.find(e=>!before.some(b=>b.id===e.id && b.version===e.version))
            told=!own ? qsTr("Diese Fassung ist jetzt eingerichtet."):own.name+" "+own.version+(own.enabled ? qsTr(" ersetzt die ältere Fassung."):qsTr(" ist da und noch ausgeschaltet."))
            return true
        }
        onAboutToShow: {root.wax(extensionPanel);told=""; load() }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 8
            Text { text:qsTr("Erweiterungen"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Text { width:448; wrapMode:Text.Wrap; text:qsTr("Eigene Befehle aus einer Datei. Sie sehen nur das Stück, keine Dateien und kein Netz."); color:root.muted; font.pixelSize:12 }
            ListView {
                objectName: "extensionRows"
                width: 448; height: Math.min(contentHeight,320); clip: true; spacing: 4
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: root.extensions
                delegate: Item {
                    id: extensionRow
                    required property var modelData
                    width: 448; height: 58
                    Text { y:4; width:280; elide:Text.ElideRight; text:extensionRow.modelData.name+"   "+(extensionRow.modelData.version || ""); color:root.ink; font.pixelSize:14 }
                    Text { y:23; width:280; elide:Text.ElideRight; text:qsTr(extensionRow.modelData.problem || extensionRow.modelData.about || ""); color:root.muted; font.pixelSize:12 }
                    Text { y:39; width:280; elide:Text.ElideRight; visible:!extensionRow.modelData.problem; text:root.fill(qsTr("Darf ändern: %1"),((extensionRow.modelData.needs || []).map(n=>extensionPanel.rights[n]).join(", ") || qsTr("nichts"))); color:root.muted; font.pixelSize:12 }
                    Row {
                        anchors.right: parent.right; y: 10; spacing: 2
                        Tool { objectName:"enable-"+extensionRow.modelData.id; text:extensionRow.modelData.enabled ? qsTr("An"):qsTr("Aus"); hint:extensionRow.modelData.enabled ? qsTr("Ausschalten"):qsTr("Einschalten"); chosen:extensionRow.modelData.enabled; enabled:!extensionRow.modelData.problem; onClicked:extensionPanel.act(velinBridge.enableExtension(extensionRow.modelData.id,!extensionRow.modelData.enabled),"") }
                        Tool { objectName:"drop-"+extensionRow.modelData.id; text:qsTr("Entfernen"); hint:qsTr("In den Papierkorb legen"); onClicked:extensionPanel.act(velinBridge.removeExtension(extensionRow.modelData.id),root.fill(qsTr("%1 liegt im Papierkorb."),extensionRow.modelData.name)) }
                    }
                }
            }
            Text { visible:!root.extensions.length; text:qsTr("Noch keine eingerichtet."); color:root.muted; font.pixelSize:13 }
            Row {
                spacing: 8
                Tool { objectName:"addExtension"; sign:"plus"; both:true; text:qsTr("Hinzufügen …"); hint:qsTr("Datei einer neuen oder neueren Erweiterung wählen"); onClicked:extensionFile.open() }
                Text { height:32; width:330; elide:Text.ElideRight; verticalAlignment:Text.AlignVCenter; text:qsTr(extensionPanel.told); color:root.muted; font.pixelSize:12 }
            }
        }
    }
    // Tiefster und höchster Ton, immer nach dem letzten Stand.
    Popup {
        onAboutToShow: root.wax(ambitusPanel)
        onAboutToHide: root.wane(ambitusPanel)
        id: ambitusPanel
        objectName: "ambitusPanel"
        width: 360; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        readonly property bool chosen: !!root.block || root.rangeEnd>root.slot
        readonly property var rows: {
            root.stateData
            if(!visible)return []
            const own=root.region()
            return JSON.parse(velinBridge.request(JSON.stringify(Object.assign({op:"ambitus"},chosen ? {from:own.slot,to:own.end}:{})))).ambitus || []
        }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 6
            Text { text:qsTr("Ambitus"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Text { text:(ambitusPanel.chosen ? qsTr("In der Auswahl"):qsTr("Im ganzen Stück"))+(root.frame.written ? qsTr(", geschriebene Töne"):qsTr(", klingende Töne")); color:root.muted; font.pixelSize:12 }
            ListView {
                objectName: "ambitusRows"
                width: 328; height: Math.min(count*30,300); clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: ambitusPanel.rows
                delegate: Item {
                    id: ambitusRow
                    required property var modelData
                    width: 328; height: 30
                    Text { width:200; anchors.verticalCenter:parent.verticalCenter; elide:Text.ElideRight; text:ambitusRow.modelData.name; color:root.ink; font.pixelSize:14 }
                    Text { anchors.right:parent.right; anchors.verticalCenter:parent.verticalCenter; text:root.fill(qsTr("%1  bis  %2"),ambitusRow.modelData.low,ambitusRow.modelData.high); color:root.ink; font.pixelSize:14 }
                }
            }
            Text { visible:!ambitusPanel.rows.length; text:qsTr("Hier stehen noch keine Töne."); color:root.muted; font.pixelSize:13 }
        }
    }
    // Ausschnitt einer Seite in Seiteneinheiten ab der Ecke des Papiers.
    property var snip: null
    readonly property real millimetre: sheetPage.width/sheetPage.mm[0]
    function startSnip() {
        stopPlayback(); writing=false; chosenPart=""
        const own=block || selected ? region():{staff:0,to:frame.staves.length-1,slot:slot,end:slot+1}
        const whole=!block && rangeEnd<=slot, row=rowOf(Math.min(own.slot,stateData.end-1)), at=placeOf(row), first=systems[row]
        const last=(systems[row+1] || stateData.bars.length)-1, a=whole ? first:barOf(own.slot), b=whole ? last:Math.min(last,barOf(own.end-1))
        const bars=stateData.bars, turn=at.page%2 ? sheetPage.turn:0
        const left=a===first && own.slot<=bars[a].start || whole ? 20:own.slot===bars[a].start ? bars[a-1].right:sheet.xIn(own.slot)-8
        const right=whole || own.end>=bars[b].start+bars[b].ticks ? bars[b].right+3:sheet.xIn(own.end)-6
        const top=at.lines[whole ? 0:own.staff]-75, bottom=at.lines[whole ? at.lines.length-1:own.to]+75
        snip={page:at.page,x:left+turn,y:top,w:right-left,h:bottom-top}
        fitSnip()
        warning=qsTr("Ziehen verschiebt, die Griffe ändern die Größe   ·   ⏎ sichert   ·   ⌘C kopiert   ·   Esc schließt")
        area.forceActiveFocus()
        return true
    }
    function snipArea() { return Qt.rect(snip.x,snip.y,snip.w,snip.h) }
    // Legt den Ausschnitt an das Gedruckte darin an.
    function fitSnip() {
        const r=velinBridge.tighten(snip.page,snipArea())
        snip={page:snip.page,x:r.x,y:r.y,w:r.width,h:r.height}
    }
    function setSnip(x,y,w,h) {
        const wide=frame.endless ? sheet.span:sheetPage.width, tall=seamless ? sheet.tall:sheetPage.height
        w=Math.max(2*millimetre,Math.min(wide,w)); h=Math.max(2*millimetre,Math.min(tall,h))
        snip={page:snip.page,x:Math.max(0,Math.min(wide-w,x)),y:Math.max(0,Math.min(tall-h,y)),w:w,h:h}
    }
    function sizeSnip(width,height) { setSnip(snip.x,snip.y,width ? width*millimetre:snip.w,height ? height*millimetre:snip.h) }
    function snipKey(event) {
        const key=event.key, way=arrows[key], by=millimetre*(event.modifiers & Qt.AltModifier ? 0.1:1)
        if(way){if(event.modifiers & Qt.ShiftModifier)setSnip(snip.x,snip.y,snip.w+way[0]*by,snip.h+way[1]*by);else setSnip(snip.x+way[0]*by,snip.y+way[1]*by,snip.w,snip.h);return true}
        if(key===Qt.Key_Escape){snip=null;warning="";return true}
        if(key===Qt.Key_Return || key===Qt.Key_Enter){snipDialog.open();return true}
        if(key===Qt.Key_C && event.modifiers & Qt.ControlModifier){copySnip();return true}
        return false
    }
    function copySnip() { warning=velinBridge.copySnippet(snip.page,snipArea()) ? qsTr("Ausschnitt kopiert."):qsTr("Der Ausschnitt ist zu groß.") }
    Connections { target: root; enabled: !!root.snip; function onStateDataChanged() { root.snip=null } }
    FileDialog {
        id: snipDialog
        fileMode: FileDialog.SaveFile
        currentFolder: root.startFolder
        defaultSuffix: ["png","svg","pdf"][selectedNameFilter.index] || "png"
        nameFilters: [qsTr("Bild mit 300 dpi (*.png)"),qsTr("SVG (*.svg)"),qsTr("PDF (*.pdf)")]
        onAccepted: {
            const answer=velinBridge.saveSnippet(selectedFile,root.snip.page,root.snipArea())
            root.warning=answer || qsTr("Ausschnitt gesichert.")
            if(!answer)root.snip=null
        }
    }
    Rectangle {
        objectName: "snipBar"
        z: 3; visible: snipGlide.seen; opacity: 1-snipGlide.off
        transform: Glide { id: snipGlide; open: !!root.snip; dy: 26 }
        width: snipTools.width+20; height: 48; radius: 12
        x: Math.round(area.x+(area.width-width)/2); y: area.y+area.height-height-16
        color: root.surface; border.color: root.separator
        MouseArea { anchors.fill: parent }
        Row {
            id: snipTools
            x: 10; y: 5; spacing: 6
            FormField { objectName:"snipWidth"; width:66; maximumLength:6; Accessible.name:qsTr("Breite in Millimetern"); readonly property string own:root.snip ? (root.snip.w/root.millimetre).toFixed(1).replace(".",qsTr(",")):""; onOwnChanged:text=own; onEditingFinished:{const n=Number(text.replace(",","."));if(root.snip && n>0 && text!==own)root.sizeSnip(n,0);area.forceActiveFocus()} }
            Text { height:38; verticalAlignment:Text.AlignVCenter; text:"×"; color:root.muted; font.pixelSize:14 }
            FormField { objectName:"snipHeight"; width:66; maximumLength:6; Accessible.name:qsTr("Höhe in Millimetern"); readonly property string own:root.snip ? (root.snip.h/root.millimetre).toFixed(1).replace(".",qsTr(",")):""; onOwnChanged:text=own; onEditingFinished:{const n=Number(text.replace(",","."));if(root.snip && n>0 && text!==own)root.sizeSnip(0,n);area.forceActiveFocus()} }
            Text { height:38; verticalAlignment:Text.AlignVCenter; text:"mm"; color:root.muted; font.pixelSize:13 }
            Tool { objectName:"snipFit"; y:3; text:qsTr("Anlegen"); hint:qsTr("Bis an das Gedruckte verkleinern"); onClicked:root.fitSnip() }
            Tool { objectName:"snipCopy"; y:3; sign:"copy"; both:true; text:qsTr("Kopieren"); hint:qsTr("Als Bild mit 300 dpi in die Zwischenablage (⌘C)"); onClicked:root.copySnip() }
            Tool { objectName:"snipSave"; y:3; sign:"save"; both:true; text:qsTr("Sichern …"); hint:qsTr("Als PNG, SVG oder PDF ohne Rand (⏎)"); primary:true; onClicked:snipDialog.open() }
            Tool { y:3; text:"×"; hint:qsTr("Schließen (Esc)"); onClicked:{root.snip=null;root.warning="";area.forceActiveFocus()} }
        }
    }
    Rectangle {
        z: 3; visible: linkGlide.seen; opacity: 1-linkGlide.off
        transform: Glide { id: linkGlide; open: root.linkable && !root.proof && !root.snip && !inlineEdit.visible; dy: 26 }
        width: linkTool.width+12; height: 44; radius: 12
        x: Math.round(area.x+(area.width-width)/2); y: area.y+area.height-height-16
        color: root.surface; border.color: root.separator
        Tool {
            id: linkTool
            objectName: "linkPart"; x: 6; y: 6
            text: root.linked ? qsTr("Lage folgt der Partitur"):qsTr("Eigene Lage in diesem Auszug")
            hint: root.linked ? qsTr("Lage lösen (K). Verschieben löst sie auch."):qsTr("Wieder der Partitur folgen (K)")
            chosen: root.linked
            onClicked: root.linkPart()
        }
    }
    function symbolName(own) { const name=velinBridge.language==="en" && own[3] || own[0]; return name.charAt(0).toUpperCase()+name.slice(1) }
    function loadSymbols() { if(!symbolPicker.all.length)symbolPicker.all=JSON.parse(velinBridge.request('{"op":"symbols"}')) }
    // Eintrag einer Palette: Klick wirkt auf die Auswahl, Ziehen legt ihn ab.
    component Stamp: Tool {
        id: stampTool
        property var item: ({name:"",glyph:"",go:""})
        // Eigene Palette und Platz darin, sonst −1.
        property int home: -1
        property int place: -1
        // In der Suche steht der Name neben der Zeichnung.
        property bool wide: false
        readonly property var picture: Draw.plan(item)
        small: true; grid: 0
        plan: wide ? []:picture
        text: wide ? "":qsTr(item.name)
        hint: (item.id ? root.tip(item.id):qsTr(item.name))
        width: 46; height: 38
        Accessible.name: qsTr(item.name)
        onClicked: root.stamp(item)
        background: Rectangle {
            color: stampTool.down ? (root.dark ? "#494949":"#dedede"):stampTool.hovered ? (root.dark ? "#333333":"#ececec"):stampTool.wide ? "transparent":root.dark ? "#1c1c1c":"#ffffff"
            border.width: stampTool.visualFocus ? 2:stampTool.wide ? 0:1
            border.color: stampTool.visualFocus ? root.muted:root.separator
            radius: stampTool.wide ? 7:0
        }
        onPressAndHold: menu()
        function menu() { stampMenu.item=item; stampMenu.home=home; stampMenu.place=place; stampMenu.popup() }
        Sketch { visible:stampTool.wide; x:2; width:62; height:parent.height; grid:0; plan:stampTool.picture; color:root.ink }
        Text { visible:stampTool.wide; x:72; width:parent.width-78; height:parent.height; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:qsTr(stampTool.item.name); font.pixelSize:13; color:root.ink }
        TapHandler { acceptedButtons: Qt.RightButton; onTapped: stampTool.menu() }
        Keys.onPressed: function(event) {
            if(stampTool.home<0 || !(event.modifiers & Qt.AltModifier) || ![Qt.Key_Left,Qt.Key_Right].includes(event.key))return
            root.shiftStamp(stampTool.home,stampTool.place,event.key===Qt.Key_Left ? -1:1)
            event.accepted=true
        }
        DragHandler {
            target: null
            grabPermissions: PointerHandler.CanTakeOverFromAnything
            onCentroidChanged: if(active)root.haulTo(stampTool.item,centroid.scenePosition.x,centroid.scenePosition.y)
            onActiveChanged: if(!active)root.dropStamp()
        }
    }
    List {
        id: stampMenu
        objectName: "stampMenu"
        property var item: ({name:""})
        property int home: -1
        property int place: -1
        Command { text:qsTr("Anwenden"); onTriggered:root.stamp(stampMenu.item) }
        Gap {}
        Repeater {
            model: root.ownPalettes
            Command { required property int index; required property var modelData; visible:index!==stampMenu.home; height:visible ? implicitHeight:0; text:root.fill(qsTr("In „%1“ aufnehmen"),modelData.name); onTriggered:root.collect(index,stampMenu.item) }
        }
        Command { text:qsTr("In neue Palette …"); onTriggered:palettePanel.name("",[stampMenu.item]) }
        Gap { visible:stampMenu.home>=0; height:visible ? implicitHeight:0 }
        Command { visible:stampMenu.home>=0; height:visible ? implicitHeight:0; enabled:stampMenu.place>0; text:qsTr("Nach vorn     ⌥←"); onTriggered:root.shiftStamp(stampMenu.home,stampMenu.place,-1) }
        Command { visible:stampMenu.home>=0; height:visible ? implicitHeight:0; text:qsTr("Nach hinten     ⌥→"); onTriggered:root.shiftStamp(stampMenu.home,stampMenu.place,1) }
        Command { visible:stampMenu.home>=0; height:visible ? implicitHeight:0; text:qsTr("Aus der Palette nehmen"); onTriggered:root.changePalette(stampMenu.home,{items:root.ownPalettes[stampMenu.home].items.filter((i,k)=>k!==stampMenu.place)}) }
    }
    List {
        id: tuckMenu
        property string tag: "rest"
        Command { text:root.fill(qsTr("„%1“ ausblenden"),Acts.toolName(tuckMenu.tag)); onTriggered:root.tuck(tuckMenu.tag,true) }
        Command { text:qsTr("Werkzeugleiste anpassen …"); onTriggered:toolsDialog.open() }
    }
    List {
        id: paletteMenu
        property int index: 0
        readonly property var own: root.ownPalettes[index] || {name:"",items:[]}
        Command { text:qsTr("Umbenennen …"); onTriggered:palettePanel.name(paletteMenu.own.name,null) }
        Command { text:qsTr("Nach oben"); enabled:paletteMenu.index>0; onTriggered:{const all=root.ownPalettes.slice();all.splice(paletteMenu.index-1,0,all.splice(paletteMenu.index,1)[0]);root.ownPalettes=all} }
        Command { text:qsTr("Eigenes Zeichen …"); onTriggered:stampDialog.show(paletteMenu.index) }
        Gap {}
        Command { text:root.fill(qsTr("Palette „%1“ löschen"),paletteMenu.own.name); onTriggered:root.ownPalettes=root.ownPalettes.filter((p,i)=>i!==paletteMenu.index) }
    }
    Rectangle {
        id: palettePanel
        objectName: "palettePanel"
        width: root.paletteWide; height: area.height; y: 100; z: 1
        x: root.pagesShown ? pagesPanel.width:0
        visible: paletteGlide.seen
        transform: Glide { id: paletteGlide; open: root.palettesShown; peek: paletteBrink.warm ? 44/palettePanel.width:0; dx: -palettePanel.width }
        color: root.surface
        onVisibleChanged: if(visible)root.loadSymbols()
        // Namensfeld für eine neue oder umbenannte Palette.
        property var naming: null
        function name(old,items) { naming={old:old,items:items}; paletteName.text=old; Qt.callLater(()=>{paletteName.forceActiveFocus();paletteName.selectAll()}) }
        function named(text) {
            const own=naming, index=root.ownPalettes.findIndex(p=>p.name===own.old)
            if(own.old && text===own.old){naming=null;return}
            if(own.old && index>=0){
                if(!text || root.ownPalettes.some(p=>p.name===text)){root.fail(qsTr("Dieser Name ist leer oder schon vergeben."));return}
                root.changePalette(index,{name:text})
            } else if(!root.addPalette(text,own.items))return
            naming=null
            root.warning=""
            area.forceActiveFocus()
        }
        readonly property real inner: width-26
        MouseArea { anchors.fill: parent }
        Edge {
            objectName: "paletteEdge"
            x: parent.width-3; width: 8; height: parent.height
            onward: true; now: palettePanel.width; least: 266; most: root.paletteMost
            label: qsTr("Breite der Paletten")
            onSized: to=>root.paletteWish=to
        }
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: root.separator }
        FormField {
            id: stampSearch
            objectName: "stampSearch"
            x: 12; y: 12; width: palettePanel.inner-36; height: 32; font.pixelSize: 13; leftPadding: 32
            Accessible.name: qsTr("Alle Zeichen durchsuchen")
            Sketch { x:8; y:7; width:18; height:18; plan:Draw.icon("search"); color:root.muted }
            Keys.onEscapePressed: { if(text)clear();else area.forceActiveFocus() }
            onAccepted: if(palettePanel.found.length)root.stamp(palettePanel.found[0])
            Text { visible:!stampSearch.text; x:32; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Alle Zeichen …"); color:root.muted; font.pixelSize:13 }
        }
        Tool { x: parent.width-46; y: 12; text: "×"; hint: root.tip("palettes",qsTr("Paletten schließen")); onClicked: root.palettesOpen=false }
        readonly property var found: visible && stampSearch.text.trim() ? root.lookUp(stampSearch.text).filter(i=>i.go):[]
        Flickable {
            x: 12; y: 56; width: parent.width-13; height: parent.height-y-(paletteFoot.height+12)
            clip: true; contentHeight: paletteColumn.height+12; boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            Column {
                id: paletteColumn
                width: palettePanel.inner; spacing: 4
                Repeater {
                    model: palettePanel.found
                    delegate: Stamp { required property int index; required property var modelData; objectName:"found-"+index; wide:true; width:palettePanel.inner; item:modelData }
                }
                Text { visible:!!stampSearch.text.trim() && !palettePanel.found.length; width:palettePanel.inner-36; wrapMode:Text.Wrap; text:qsTr("Kein Zeichen heißt so."); color:root.muted; font.pixelSize:13 }
                Repeater {
                    model: stampSearch.text.trim() ? []:root.ownPalettes.map((p,i)=>({name:p.name,items:p.items,home:i})).concat(Acts.palettes.map(g=>({name:g,items:Acts.members(g),home:-1})))
                    delegate: Column {
                        id: paletteGroup
                        required property var modelData
                        readonly property bool folded: root.foldedPalettes.includes(modelData.name)
                        readonly property bool whole: root.widePalettes.includes(modelData.name)
                        // Spalten und Zahl der Einträge, die sofort zu sehen sind.
                        readonly property var shape: modelData.home<0 && Draw.shape[modelData.name] || [5,1000]
                        // Breiter gezogen passen mehr Spalten hin, „Mehr“ schließt die Zeile ab.
                        readonly property int across: Math.max(shape[0],Math.floor(shape[0]*palettePanel.inner/240))
                        readonly property int first: across===shape[0] ? shape[1]:shape[1]+(2*across-1-shape[1]%across)%across
                        readonly property int cell: Math.floor((palettePanel.inner-1+across)/across)
                        readonly property bool longer: modelData.items.length>first+1
                        readonly property var shown: longer && !whole ? modelData.items.slice(0,first):modelData.items
                        readonly property int free: across-shown.length%across
                        spacing: 2
                        Item {
                            width: palettePanel.inner; height: 30
                            AbstractButton {
                                id: foldButton
                                objectName: "fold-"+paletteGroup.modelData.name
                                width: parent.width-32; height: 30; focusPolicy: Qt.TabFocus; hoverEnabled: true
                                Accessible.name: qsTr(paletteGroup.modelData.name)+(paletteGroup.folded ? qsTr(", zugeklappt"):qsTr(", offen"))
                                contentItem: Item {
                                    Sketch { y:8; x:-2; width:15; height:15; plan:Draw.icon("fold"); rotation:paletteGroup.folded ? 0:90; color:root.muted
                                        Behavior on rotation { NumberAnimation { duration:root.reduce ? 0:root.swift(120); easing.type:Easing.OutQuad } } }
                                    Text { x:18; height:parent.height; width:parent.width-x; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:qsTr(paletteGroup.modelData.name); color:foldButton.visualFocus || foldButton.hovered || !paletteGroup.folded ? root.ink:root.muted; font.pixelSize:13; font.weight:Font.DemiBold; font.underline:foldButton.visualFocus }
                                }
                                onClicked: root.foldedPalettes=paletteGroup.folded ? root.foldedPalettes.filter(n=>n!==paletteGroup.modelData.name):root.foldedPalettes.concat([paletteGroup.modelData.name])
                            }
                            Tool { visible:paletteGroup.modelData.home>=0; anchors.right:parent.right; height:28; text:"⋯"; hint:qsTr("Umbenennen, ordnen, löschen"); onClicked:{paletteMenu.index=paletteGroup.modelData.home;paletteMenu.popup()} }
                        }
                        // Die Zellen teilen sich ihre Ränder.
                        Flow {
                            visible: !paletteGroup.folded
                            width: palettePanel.inner+1; spacing: -1
                            Repeater {
                                model: paletteGroup.shown
                                delegate: Stamp {
                                    required property int index
                                    required property var modelData
                                    objectName: "stamp-"+paletteGroup.modelData.name+"-"+modelData.name
                                    width: paletteGroup.cell; height: ["Schlüssel","Tonarten","Taktarten","Taktstriche"].includes(paletteGroup.modelData.name) ? 48:38
                                    item: modelData; home: paletteGroup.modelData.home; place: index
                                }
                            }
                            Stamp {
                                visible: paletteGroup.longer
                                objectName: "more-"+paletteGroup.modelData.name
                                width: paletteGroup.free*(paletteGroup.cell-1)+1; height: ["Schlüssel","Tonarten","Taktarten","Taktstriche"].includes(paletteGroup.modelData.name) ? 48:38
                                text: paletteGroup.whole ? qsTr("Weniger"):qsTr("Mehr"); hint: paletteGroup.whole ? qsTr("Nur das Wichtigste zeigen"):qsTr("Alle Zeichen dieser Gruppe zeigen"); Accessible.name: hint
                                onClicked: root.widePalettes=paletteGroup.whole ? root.widePalettes.filter(n=>n!==paletteGroup.modelData.name):root.widePalettes.concat([paletteGroup.modelData.name])
                                function menu() {}
                            }
                            Text { visible:!paletteGroup.modelData.items.length; width:palettePanel.inner-2; wrapMode:Text.Wrap; text:qsTr("Rechtsklick auf ein Zeichen nimmt es hier auf."); color:root.muted; font.pixelSize:12 }
                        }
                    }
                }
            }
        }
        Column {
            id: paletteFoot
            x: 12; y: parent.height-height-8; spacing: 4
            FormField {
                id: paletteName
                objectName: "paletteName"
                visible: !!palettePanel.naming; width: palettePanel.inner; height: 34; maximumLength: 40
                Accessible.name: qsTr("Name der Palette")
                onAccepted: palettePanel.named(text.trim())
                Keys.onEscapePressed: { palettePanel.naming=null; area.forceActiveFocus() }
                Text { visible:!paletteName.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Name, ⏎ sichert"); color:root.muted; font.pixelSize:13 }
            }
            Row {
                Tool { objectName:"newPalette"; sign:"plus"; both:true; text:qsTr("Palette"); hint:qsTr("Eigene Sammlung anlegen"); onClicked:palettePanel.name("",[]) }
                Tool { objectName:"newStamp"; sign:"plus"; both:true; text:qsTr("Zeichen"); hint:qsTr("Text, Symbol oder Befehl unter eigenem Namen"); onClicked:stampDialog.show(0) }
            }
        }
    }
    // Zeichen am Zeiger, bis ein Ziel gefunden ist. Dort steht dann die Vorschau.
    Rectangle {
        objectName: "haulCard"
        visible: !!root.haul && !sheet.stamps.length
        z: 5; x: (root.haul ? root.haul.x:0)+12; y: (root.haul ? root.haul.y:0)+10
        readonly property var picture: root.haul ? Draw.plan(root.haul.item):[]
        width: picture.length ? 70:haulText.implicitWidth+20; height: 40; radius: 8
        color: root.surface; border.color: root.separator; opacity: 0.8
        Sketch { anchors.fill:parent; anchors.margins:2; grid:0; plan:parent.picture; color:root.ink }
        Text { id:haulText; visible:!parent.picture.length; x:10; anchors.verticalCenter:parent.verticalCenter; text:root.haul ? qsTr(root.haul.item.name):""; color:root.ink; font.pixelSize:13 }
    }
    // Eigenes Zeichen aus einem Befehl.
    Popup {
        onAboutToShow: root.wax(stampDialog)
        onAboutToHide: root.wane(stampDialog)
        id: stampDialog
        objectName: "stampDialog"
        width: 400; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property int home: 0
        function show(index) { home=index; stampName.clear(); stampGo.clear(); root.warning=""; open(); stampName.forceActiveFocus() }
        function keep() {
            const name=stampName.text.trim(), go=stampGo.text.trim()
            if(!name || !go){root.fail(qsTr("Name und Befehl gehören beide dazu."));return}
            if(!root.ownPalettes.length)root.addPalette(qsTr("Eigene"),[])
            root.collect(Math.min(home,root.ownPalettes.length-1),{name:name,go:go})
            close()
        }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Eigenes Zeichen"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            FormField { id:stampName; objectName:"stampName"; width:368; maximumLength:40; Accessible.name:qsTr("Name"); onAccepted:stampGo.forceActiveFocus()
                Text { visible:!stampName.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Name, etwa: Mit Dämpfer"); color:root.muted; font.pixelSize:13 } }
            FormField { id:stampGo; objectName:"stampGo"; width:368; maximumLength:200; Accessible.name:qsTr("Befehl"); onAccepted:stampDialog.keep()
                Text { visible:!stampGo.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Befehl, etwa: text con sord."); color:root.muted; font.pixelSize:13 } }
            Row {
                visible: root.ownPalettes.length>1
                spacing: 2
                Repeater {
                    model: root.ownPalettes.slice(0,6)
                    delegate: Tool { required property int index; required property var modelData; text:modelData.name; chosen:stampDialog.home===index; onClicked:stampDialog.home=index }
                }
            }
            Text { width:368; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Alles, was das Befehlsfeld versteht, wird so zu einem Zeichen: symbol coda, linie rit. … a tempo, tempo Allegro.") }
            Row {
                spacing: 4
                Tool { text:qsTr("Ausprobieren"); hint:qsTr("Auf die Auswahl anwenden, ⌘Z nimmt es zurück"); enabled:!!stampGo.text.trim(); onClicked:root.command(stampGo.text) }
                Tool { objectName:"stampKeep"; text:qsTr("Aufnehmen"); primary:true; onClicked:stampDialog.keep() }
            }
        }
    }
    // Werkzeuge der Leisten zeigen oder ausblenden.
    Popup {
        onAboutToShow: root.wax(toolsDialog)
        onAboutToHide: root.wane(toolsDialog)
        id: toolsDialog
        objectName: "toolsDialog"
        width: 440; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 12
            Text { text:qsTr("Werkzeugleiste"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Flow {
                width: 408; spacing: 4
                Repeater {
                    model: Acts.optional
                    delegate: Tool { required property string modelData; objectName:"tool-"+modelData; text:Acts.toolName(modelData); chosen:root.shows(modelData); hint:chosen ? qsTr("Ausblenden"):qsTr("Zeigen"); onClicked:root.tuck(modelData,chosen) }
                }
            }
            Text { width:408; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr("Ausgeblendetes bleibt über / und seine Taste erreichbar. In schmalen Fenstern fehlen einige Werkzeuge ohnehin.") }
            Row {
                spacing: 4
                Tool { text:qsTr("Fertig"); primary:true; onClicked:toolsDialog.close() }
                Tool { objectName:"toolsAll"; text:qsTr("Alle zeigen"); enabled:root.tucked.length>0; onClicked:root.tucked=[] }
            }
        }
    }
    FileDialog {
        id: keysExport
        fileMode: FileDialog.SaveFile
        defaultSuffix: "json"
        nameFilters: [qsTr("Tastenbelegung (*.json)")]
        onAccepted: { const failed=velinBridge.storeSetup(selectedFile,{keymap:root.keymap}); root.warning=failed || qsTr("Belegung gespeichert.") }
    }
    FileDialog {
        id: keysImport
        nameFilters: [qsTr("Tastenbelegung (*.json)")]
        onAccepted: keysDialog.adopt(velinBridge.readSetup(selectedFile))
    }
    // Jeder Befehl mit seiner Taste.
    Popup {
        onAboutToShow: root.wax(keysDialog)
        onAboutToHide: root.wane(keysDialog)
        id: keysDialog
        objectName: "keysDialog"
        width: 560; height: Math.min(560,root.height-140); padding: 16
        x: Math.round((root.width-width)/2); y: 108
        focus: true; modal: true
        closePolicy: capture ? Popup.NoAutoClose:Popup.CloseOnEscape
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        // Befehl, der auf eine Taste wartet, und eine Taste mit altem Besitzer.
        property string capture: ""
        property var clash: null
        readonly property var shown: keysSearch.text.trim() ? Acts.matches(Acts.all,keysSearch.text):Acts.all
        function take(key) {
            const id=capture, owner=root.keyOwner(key,id)
            if(root.keyFixed(key)){root.warning=root.fill(qsTr("%1 bleibt fest: Töne schreiben, bewegen oder löschen."),velinBridge.keyLabel(key));return}
            if(owner){clash={id:id,key:key,owner:owner};return}
            root.assignKey(id,key)
            settle()
        }
        function settle() { capture=""; clash=null; root.warning=""; keysSearch.forceActiveFocus() }
        // Nur bekannte Befehle und freie Tasten, sonst bleibt die alte Belegung.
        function adopt(own) {
            if(own.error){root.warning=own.error;return}
            const next={}, given=own.keymap || {}
            for(const id in given)if(Acts.byId[id] && typeof given[id]==="string" && !root.keyFixed(given[id]))next[id]=given[id]
            const held={}
            for(const a of Acts.all){
                const key=next[a.id] ?? a.key
                if(key && held[key]){root.warning=root.fill(qsTr("Die Datei gibt %1 zwei Befehlen: %2 und %3."),velinBridge.keyLabel(key),held[key],a.name);return}
                if(key)held[key]=a.name
            }
            root.keymap=next
            root.warning=qsTr("Belegung übernommen.")
        }
        onOpened: { settle(); keysSearch.clear() }
        onClosed: { root.warning=""; area.forceActiveFocus() }
        contentItem: Item {
            Text { text:qsTr("Tasten"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            FormField { id:keysSearch; objectName:"keysSearch"; y:28; width:528; Accessible.name:qsTr("Befehl suchen")
                Text { visible:!keysSearch.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Befehl suchen"); color:root.muted; font.pixelSize:13 } }
            // Fängt den nächsten Tastendruck für den wartenden Befehl.
            Item {
                id: keyCatcher
                objectName: "keyCatcher"
                focus: !!keysDialog.capture
                Keys.onShortcutOverride: function(event) { event.accepted=true }
                Keys.onPressed: function(event) {
                    event.accepted=true
                    if(event.key===Qt.Key_Escape){keysDialog.settle();return}
                    if([Qt.Key_Shift,Qt.Key_Control,Qt.Key_Alt,Qt.Key_AltGr,Qt.Key_Meta].includes(event.key) || keysDialog.clash)return
                    keysDialog.take(velinBridge.keyName(event.key,event.modifiers))
                }
            }
            ListView {
                id: keyList
                objectName: "keyList"
                y: 76; width: 528; height: parent.height-y-76; clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: keysDialog.shown
                delegate: Item {
                    id: keyRow
                    required property int index
                    required property var modelData
                    readonly property bool leads: !index || keysDialog.shown[index-1]?.group!==modelData.group
                    readonly property string key: root.keyOf(modelData.id)
                    width: 514; height: leads ? 64:34
                    Text { visible:keyRow.leads; x:2; height:30; verticalAlignment:Text.AlignBottom; bottomPadding:4; text:qsTr(keyRow.modelData.group); color:root.muted; font.pixelSize:12; font.weight:Font.Medium }
                    Text { x:2; y:parent.height-34; width:300; height:34; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:qsTr(keyRow.modelData.name); color:root.ink; font.pixelSize:14 }
                    Row {
                        anchors.right: parent.right; y: parent.height-34
                        Tool { visible:!root.keeps(keyRow.modelData.id); text:"↺"; hint:qsTr("Zurück auf die Vorgabe"); onClicked:{const owner=root.keyOwner(keyRow.modelData.key,keyRow.modelData.id);if(owner)keysDialog.clash={id:keyRow.modelData.id,key:keyRow.modelData.key,owner:owner};else root.assignKey(keyRow.modelData.id,keyRow.modelData.key)} }
                        Tool { visible:!!keyRow.key; text:"×"; hint:qsTr("Ohne Taste"); onClicked:root.assignKey(keyRow.modelData.id,"") }
                        Tool {
                            objectName: "key-"+keyRow.modelData.id
                            width: 128; text: keysDialog.capture===keyRow.modelData.id ? qsTr("Taste drücken …"):keyRow.key ? velinBridge.keyLabel(keyRow.key):"—"
                            chosen: keysDialog.capture===keyRow.modelData.id
                            hint: qsTr("Neue Taste festlegen")
                            onClicked: { root.warning=""; keysDialog.clash=null; keysDialog.capture=keyRow.modelData.id; keyCatcher.forceActiveFocus() }
                        }
                    }
                }
            }
            Text {
                visible: !keysDialog.clash; y: parent.height-68; width: 528; height: 32; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter
                color: root.muted; font.pixelSize: 13
                text: qsTr(root.warning) || (keysDialog.capture ? qsTr("Esc bricht ab."):qsTr("Klick auf eine Taste, dann die neue drücken. Gilt sofort."))
            }
            Row {
                visible: !!keysDialog.clash; y: parent.height-68; spacing: 4
                Text { objectName:"clashText"; width:330; height:32; elide:Text.ElideRight; verticalAlignment:Text.AlignVCenter; color:root.ink; font.pixelSize:13; font.weight:Font.Medium; text:keysDialog.clash ? root.fill(qsTr("%1 gehört zu „%2“."),velinBridge.keyLabel(keysDialog.clash.key),keysDialog.clash.owner.name):"" }
                Tool { objectName:"clashTake"; text:qsTr("Dort wegnehmen"); primary:true; onClicked:{const c=keysDialog.clash;root.assignKey(c.id,c.key);keysDialog.settle()} }
                Tool { objectName:"clashKeep"; text:qsTr("Lassen"); onClicked:keysDialog.settle() }
            }
            Row {
                y: parent.height-32; spacing: 4
                Tool { text:qsTr("Fertig"); primary:true; onClicked:keysDialog.close() }
                Tool { text:qsTr("Exportieren …"); hint:qsTr("Eigene Belegung als Datei sichern"); onClicked:keysExport.open() }
                Tool { text:qsTr("Importieren …"); onClicked:keysImport.open() }
                Tool { objectName:"keysReset"; sign:"reset"; both:true; text:qsTr("Alle zurücksetzen"); enabled:Object.keys(root.keymap).length>0; onClicked:root.keymap=({}) }
            }
        }
    }
    // Hilfe ohne Netz, sie beginnt beim gewählten Element.
    Popup {
        onAboutToShow: root.wax(helpDialog)
        onAboutToHide: root.wane(helpDialog)
        id: helpDialog
        objectName: "helpDialog"
        width: Math.min(720,root.width-40); height: Math.min(480,root.height-140); padding: 16
        x: Math.round((root.width-width)/2); y: 108
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property string current: "start"
        readonly property var shown: Acts.helpFor(helpSearch.text)
        readonly property var own: Acts.article(current)
        function show(text) {
            const found=text ? Acts.helpFor(text):[]
            current=found.length ? found[0].id:root.topic()
            open()
            helpSearch.clear()
        }
        function step(by) { const at=shown.findIndex(h=>h.id===current); current=shown[Math.max(0,Math.min(shown.length-1,at+by))]?.id || current }
        onOpened: helpSearch.forceActiveFocus()
        onClosed: area.forceActiveFocus()
        contentItem: Item {
            FormField {
                id: helpSearch
                objectName: "helpSearch"
                width: 232; Accessible.name: qsTr("Hilfe durchsuchen")
                onTextEdited: if(helpDialog.shown.length && !helpDialog.shown.some(h=>h.id===helpDialog.current))helpDialog.current=helpDialog.shown[0].id
                Keys.onDownPressed: helpDialog.step(1)
                Keys.onUpPressed: helpDialog.step(-1)
                Text { visible:!helpSearch.text; x:10; height:parent.height; verticalAlignment:Text.AlignVCenter; text:qsTr("Hilfe durchsuchen"); color:root.muted; font.pixelSize:13 }
            }
            ListView {
                y: 48; width: 232; height: parent.height-y; clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: helpDialog.shown
                delegate: AbstractButton {
                    id: helpRow
                    required property var modelData
                    width: 224; height: 32; Accessible.name: qsTr(modelData.title)
                    background: Rectangle { radius:8; color:helpDialog.current===helpRow.modelData.id ? root.band:"transparent" }
                    contentItem: Text { leftPadding:10; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:qsTr(helpRow.modelData.title); color:root.ink; font.pixelSize:13 }
                    onClicked: helpDialog.current=modelData.id
                }
            }
            Flickable {
                x: 256; width: parent.width-x; height: parent.height; clip: true
                contentHeight: helpText.height; boundsBehavior: Flickable.StopAtBounds
                Column {
                    id: helpText
                    width: parent.width; spacing: 12
                    Row {
                        width: parent.width
                        Text { objectName:"helpTitle"; width:parent.width-32; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr(helpDialog.own.title); color:root.ink; font.pixelSize:18; font.weight:Font.DemiBold; elide:Text.ElideRight }
                        Tool { text:"×"; hint:qsTr("Schließen (Esc)"); onClicked:helpDialog.close() }
                    }
                    Repeater {
                        model: helpDialog.own.text
                        delegate: Text { required property string modelData; width:helpText.width-8; wrapMode:Text.Wrap; lineHeight:1.25; text:qsTr(modelData); color:root.ink; font.pixelSize:14 }
                    }
                }
            }
        }
    }
    // Zeichen der Musikschrift, für einen Text oder die gewählten Noten.
    Popup {
        onAboutToShow: root.wax(symbolPicker)
        onAboutToHide: root.wane(symbolPicker)
        id: symbolPicker
        objectName: "symbolPicker"
        width: 452; height: 420; padding: 14
        x: Math.round((root.width-width)/2); y: 112
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        // Nimmt den Namen entgegen, sonst hängt das Zeichen an der Note.
        property var into: null
        property var all: []
        readonly property var shown: {
            const words=symbolSearch.text.trim().toLowerCase().split(/\s+/)
            return all.filter(s=>words.every(w=>(s[0]+" "+s[2]+" "+qsTr(s[2])+" "+s[3]).toLowerCase().includes(w)))
        }
        function show(target) {
            root.loadSymbols()
            into=target || null
            root.warning=""
            open()
        }
        function take(name) {
            const target=into
            into=null
            close()
            if(target)target(name)
            else root.sign("symbol "+name)
        }
        onOpened: {symbolSearch.clear();symbolSearch.forceActiveFocus()}
        onClosed: if(into){const target=into;into=null;target("")}else if(!textEntry.visible)area.forceActiveFocus()
        contentItem: Column {
            spacing: 10
            FormField { id:symbolSearch; objectName:"symbolSearch"; width:424; Accessible.name:qsTr("Zeichen suchen"); onAccepted:if(symbolPicker.shown.length)symbolPicker.take(symbolPicker.shown[0][0])
                Text { visible:!symbolSearch.text; x:10; anchors.verticalCenter:parent.verticalCenter; text:qsTr("Zeichen suchen, ⏎ nimmt das erste"); color:root.muted; font.pixelSize:13 } }
            Flickable {
                width: 424; height: 340; clip: true; contentHeight: symbolGroups.height; boundsBehavior: Flickable.StopAtBounds
                Column {
                    id: symbolGroups
                    width: 424; spacing: 8
                    Repeater {
                        model: [...new Set(symbolPicker.shown.map(s=>s[2]))]
                        delegate: Column {
                            id: symbolGroup
                            required property string modelData
                            spacing: 2
                            Text { text:qsTr(symbolGroup.modelData); color:root.muted; font.pixelSize:12 }
                            Flow {
                                width: 424
                                Repeater {
                                    model: symbolPicker.shown.filter(s=>s[2]===symbolGroup.modelData)
                                    delegate: Tool {
                                        required property var modelData
                                        objectName: "symbol-"+modelData[0]
                                        width: Math.max(42,implicitContentWidth+12); height: 42; music: true; glyph: 24
                                        text: modelData[1]; hint: root.symbolName(modelData)
                                        onClicked: symbolPicker.take(modelData[0])
                                    }
                                }
                            }
                        }
                    }
                    Text { visible:!symbolPicker.shown.length; text:qsTr("Kein Zeichen heißt so."); color:root.muted; font.pixelSize:13 }
                }
            }
        }
    }
    // Bild und Länge der gewählten Gabel.
    Popup {
        onAboutToShow: root.wax(wedgePanel)
        onAboutToHide: root.wane(wedgePanel)
        id: wedgePanel
        objectName: "wedgePanel"
        width: 372; padding: 14
        x: Math.round((root.width-width)/2); y: Math.round(root.height-height-64)
        focus: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onClosed: area.forceActiveFocus()
        readonly property var own: root.partMark && root.partMark.kind==="hairpin" ? root.partMark:({value:"<",open:12,tilt:0})
        readonly property bool up: own.value==="<"
        function decimal(tenths) { return (tenths/10).toFixed(1).replace(".",qsTr(",")) }
        contentItem: Column {
            spacing: 8
            Text { text:wedgePanel.up ? qsTr("Crescendo"):qsTr("Diminuendo"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Row {
                spacing: 2
                Tool { objectName:"wedgeLines"; text:qsTr("Gabel"); chosen:!wedgePanel.own.words; onClicked:root.wedge({words:false}) }
                Tool { objectName:"wedgeWords"; text:wedgePanel.up ? "cresc.":"dim."; hint:qsTr("Wort mit Verlängerungslinie"); chosen:!!wedgePanel.own.words; onClicked:root.wedge({words:true}) }
                Tool { objectName:"wedgeSilent"; text:wedgePanel.up ? qsTr("Aus dem Nichts"):qsTr("Ins Nichts"); hint:qsTr("Kreis an der Spitze, der Klang verstummt dort"); chosen:!!wedgePanel.own.niente; onClicked:root.wedge({niente:!wedgePanel.own.niente}) }
            }
            Repeater {
                model: [{key:"open",name:qsTr("Öffnung"),from:4,to:40},{key:"tilt",name:qsTr("Neigung"),from:-40,to:40}]
                delegate: Row {
                    required property var modelData
                    readonly property int now: wedgePanel.own[modelData.key] || 0
                    enabled: !wedgePanel.own.words
                    opacity: enabled ? 1:0.4
                    spacing: 4
                    Text { width:176; height:32; verticalAlignment:Text.AlignVCenter; text:modelData.name; color:root.ink; font.pixelSize:14 }
                    Tool { objectName:modelData.key+"Less"; text:"−"; hint:root.fill(qsTr("%1 verringern"),modelData.name); enabled:now>modelData.from; onClicked:root.wedge({[modelData.key]:Math.max(modelData.from,now-2)}) }
                    Text { width:56; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:wedgePanel.decimal(now); color:root.ink; font.pixelSize:14 }
                    Tool { objectName:modelData.key+"More"; text:"+"; hint:root.fill(qsTr("%1 vergrößern"),modelData.name); enabled:now<modelData.to; onClicked:root.wedge({[modelData.key]:Math.min(modelData.to,now+2)}) }
                }
            }
            Row {
                spacing: 4
                Text { width:120; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Ende"); color:root.ink; font.pixelSize:14 }
                Tool { text:qsTr("−Takt"); hint:qsTr("Ein Takt kürzer (⇧⌥←)"); onClicked:root.wedge({bars:-1}) }
                Tool { text:"←"; hint:qsTr("Bis zum vorigen Einsatz (⌥←)"); onClicked:root.wedge({by:-1}) }
                Tool { text:"→"; hint:qsTr("Bis zum nächsten Einsatz (⌥→)"); onClicked:root.wedge({by:1}) }
                Tool { objectName:"wedgeBar"; text:qsTr("+Takt"); hint:qsTr("Ein Takt länger (⇧⌥→)"); onClicked:root.wedge({bars:1}) }
            }
            Text { width:344; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Die Dynamik am Ziel wandert mit dem Ende.") }
        }
    }
    List {
        id: clefMenu
        Repeater {
            model: root.clefs
            Command { required property var modelData; text:modelData[0]; onTriggered:root.setClef(modelData[1]) }
        }
    }

    Popup {
        id: pageDialog
        objectName: "pageDialog"
        width: 452
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true; padding: 16
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property int tab: 0
        property var members: []
        // Auszüge mit demselben Namen teilen Größe, Ränder, Schrift und Linien.
        function share(name,part) {
            root.send(Object.assign({op:"share",name:name},part===undefined ? {}:{part:part}))
            readParts(); papers.forceActiveFocus()
        }
        function readParts() { members=typeof root.frame.part==="number" ? JSON.parse(velinBridge.request('{"op":"instruments"}')).instruments:[] }
        onAboutToShow: {root.wax(pageDialog);readParts()}
        function showTab(index) { tab=index; open() }
        onOpened: if(tab===2)(headFields.itemAt(0) as HeadFields).focusFirst();else if(tab===0)papers.forceActiveFocus()
        onAboutToHide: {root.wane(pageDialog);if(tab===2)storeHeads()}
        onClosed: {tab=0;area.forceActiveFocus()}
        readonly property var names: ["A4",qsTr("A4 quer"),"A3",qsTr("A3 quer"),"A5",qsTr("Letter"),qsTr("Letter quer"),"B4"]
        function step(key,by) {
            const now=key==="size" ? root.sheetPage.wish:root.sheetPage[key]
            root.send(Object.assign({op:"paging"},{[key]:now+by}))
        }
        function storeHeads() {
            const odd=(headFields.itemAt(0) as HeadFields).texts(), even=(headFields.itemAt(1) as HeadFields).texts(), same=(a,b)=>a.every((t,i)=>t===b[i])
            if(same(odd,root.sheetPage.odd) && same(even,root.sheetPage.even))return true
            return root.send({op:"paging",odd:odd,even:even})
        }
        component HeadFields: Column {
            id: heads
            required property var modelData
            spacing: 4
            function texts() { return [0,1,2].map(i=>(headRow.itemAt(i) as FormField).text.trim()) }
            function focusFirst() { headRow.itemAt(0).forceActiveFocus() }
            Text { text:heads.modelData.name; color:root.muted; font.pixelSize:13 }
            Row {
                spacing: 6
                Repeater {
                    id: headRow
                    model: ["links",qsTr("in der Mitte"),"rechts"]
                    delegate: FormField {
                        required property int index
                        required property string modelData
                        objectName: heads.modelData.key+"Head"+index
                        width: 136; maximumLength: 200
                        text: root.sheetPage[heads.modelData.key][index]
                        Accessible.name: heads.modelData.name+", "+modelData
                        activeFocusOnTab: true
                        onAccepted: pageDialog.storeHeads()
                    }
                }
            }
        }
        component Amount: Row {
            required property var modelData
            spacing: 4
            Text { width:200; height:32; verticalAlignment:Text.AlignVCenter; text:modelData.name; color:root.ink; font.pixelSize:14 }
            Tool { objectName:modelData.key+"Less"; text:"−"; hint:root.fill(qsTr("%1 verkleinern"),modelData.name); onClicked:pageDialog.step(modelData.key,-modelData.by) }
            NumberField { objectName:"page-"+modelData.key; y:1; width:72; name:modelData.name; now:root.sheetPage[modelData.key==="size" ? "wish":modelData.key]; unit:modelData.unit; least:modelData.from; greatest:modelData.to; onChosen:value=>root.send({op:"paging",[modelData.key]:value}) }
            Tool { objectName:modelData.key+"More"; text:"+"; hint:root.fill(qsTr("%1 vergrößern"),modelData.name); onClicked:pageDialog.step(modelData.key,modelData.by) }
        }
        component Rule: Row {
            id: rule
            required property var modelData
            spacing: 2
            Text { width:128; height:32; verticalAlignment:Text.AlignVCenter; text:rule.modelData.name; color:root.ink; font.pixelSize:14 }
            Repeater {
                model: rule.modelData.all
                delegate: Tool {
                    required property var modelData
                    objectName: rule.modelData.key+modelData[1]
                    text: modelData[0]; chosen: root.sheetPage[rule.modelData.key]===modelData[1]
                    onClicked: root.send({op:"paging",[rule.modelData.key]:modelData[1]})
                }
            }
        }
        contentItem: Column {
            spacing: 10
            Text { text:root.fill(qsTr("Seite einrichten%1"),(root.frame.part===null ? "":root.sheetPage.style ? root.fill(qsTr("   ·   Stil „%1“"),root.sheetPage.style):qsTr("   ·   nur dieser Auszug"))); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Row {
                spacing: 2
                Repeater {
                    model: [qsTr("Papier"),qsTr("Abstände"),qsTr("Kolumnentitel")]
                    delegate: Tool {
                        required property int index
                        required property string modelData
                        objectName: "pageTab"+index
                        text: modelData; chosen: pageDialog.tab===index
                        onClicked: {if(pageDialog.tab===2)pageDialog.storeHeads();pageDialog.tab=index}
                    }
                }
            }
            Rectangle { width:420; height:1; color:root.separator }
            Column {
                visible: pageDialog.tab===0
                spacing: 8
                Flow {
                    id: papers
                    width: 420; spacing: 4
                    Keys.onPressed: function(event) {
                        const by={[Qt.Key_Left]:-1,[Qt.Key_Right]:1}[event.key]
                        if(!by)return
                        const at=pageDialog.names.indexOf(root.sheetPage.paper)
                        root.send({op:"paging",paper:pageDialog.names[Math.max(0,Math.min(pageDialog.names.length-1,at+by))]})
                        event.accepted=true
                    }
                    Repeater {
                        model: pageDialog.names
                        delegate: Tool {
                            required property string modelData
                            text: modelData; chosen: root.sheetPage.paper===modelData
                            onClicked: root.send({op:"paging",paper:modelData})
                        }
                    }
                }
                Repeater {
                    model: [{key:"size",name:qsTr("Notengröße"),unit:" %",by:5,from:20,to:400},{key:"margin",name:root.sheetPage.mirror ? qsTr("Rand innen"):qsTr("Rand links"),unit:" mm",by:1,from:0,to:80},{key:"outer",name:root.sheetPage.mirror ? qsTr("Rand außen"):qsTr("Rand rechts"),unit:" mm",by:1,from:0,to:80},{key:"weight",name:qsTr("Linienstärke"),unit:" %",by:10,from:10,to:500}]
                    delegate: Amount {}
                }
                Text {
                    objectName:"sizeFit"; width:420; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12
                    visible:root.sheetPage.size<root.sheetPage.wish
                    text:root.fill(qsTr("Damit das größte System auf die Seite passt, sind es jetzt %1 %. Größeres Papier schafft Platz."),root.decimals(root.sheetPage.size))
                }
                Repeater {
                    model: [{key:"mirror",name:qsTr("Satz","Seite"),all:[[qsTr("einseitig"),0],[qsTr("beidseitig"),1]]},{key:"face",name:qsTr("Schrift"),all:[[qsTr("mit Serifen"),0],[qsTr("Grotesk"),1]]}]
                    delegate: Rule {}
                }
                Column {
                    visible: typeof root.frame.part==="number"
                    spacing: 4
                    Row {
                        spacing: 8
                        Text { width:128; height:36; verticalAlignment:Text.AlignVCenter; text:qsTr("Gemeinsamer Stil"); color:root.ink; font.pixelSize:14 }
                        FormField {
                            id: styleName; objectName:"styleName"; width:200; height:36; maximumLength:60
                            text: root.sheetPage.style || ""; Accessible.name:qsTr("Name des gemeinsamen Stils")
                            Text { x:10; anchors.verticalCenter:parent.verticalCenter; visible:!styleName.text; text:qsTr("eigener"); color:root.muted; font.pixelSize:styleName.font.pixelSize }
                            onAccepted: pageDialog.share(text.trim() || null)
                        }
                        Tool { y:2; visible:!!root.sheetPage.style; objectName:"styleOwn"; text:qsTr("Lösen"); hint:qsTr("Dieser Auszug behält sein Aussehen, aber folgt dem Stil nicht mehr"); onClicked:pageDialog.share(null) }
                    }
                    Flow {
                        width: 420; spacing: 2
                        visible: !root.sheetPage.style && (root.sheetPage.styles || []).length>0
                        Repeater {
                            model: root.sheetPage.styles || []
                            delegate: Tool { required property string modelData; text:modelData; hint:qsTr("Diesen Stil übernehmen"); onClicked:pageDialog.share(modelData) }
                        }
                    }
                    Flow {
                        width: 420; spacing: 2
                        visible: !!root.sheetPage.style
                        Text { height:32; rightPadding:6; verticalAlignment:Text.AlignVCenter; text:qsTr("Gilt für"); color:root.muted; font.pixelSize:13 }
                        Repeater {
                            model: pageDialog.members
                            delegate: Tool {
                                required property int index
                                required property var modelData
                                objectName: "stylePart"+index
                                text: modelData.name; chosen: modelData.style===root.sheetPage.style
                                onClicked: pageDialog.share(chosen ? null:root.sheetPage.style,index)
                            }
                        }
                    }
                }
                Tool { objectName:"styleButton"; sign:"open"; both:true; text:qsTr("Stil aus anderer Partitur …"); hint:qsTr("Papier, Notengröße, Schrift und Linien übernehmen (/stil)"); onClicked:styleDialog.open() }
            }
            Column {
                visible: pageDialog.tab===1
                spacing: 8
                Repeater {
                    model: [{key:"spread",name:qsTr("Seite füllen"),all:[[qsTr("nein"),0],[qsTr("Systeme"),1],[qsTr("auch Zeilen"),2]]}]
                    delegate: Rule {}
                }
                Repeater {
                    model: [{key:"most",name:qsTr("Höchstens je Lücke"),unit:" sp",by:1,from:0,to:200}]
                    delegate: Amount { enabled:root.sheetPage.spread>0; opacity:enabled ? 1:0.4 }
                }
                Repeater {
                    model: [{key:"divider",name:qsTr("Akkoladentrenner"),all:[[qsTr("keine"),0],[qsTr("links"),1],[qsTr("beidseitig","Trenner"),2]]}]
                    delegate: Rule {}
                }
                Repeater {
                    model: [{key:"dividerSize",name:qsTr("Größe der Trenner"),unit:" %",by:10,from:10,to:1000}]
                    delegate: Amount { enabled:root.sheetPage.divider>0; opacity:enabled ? 1:0.4 }
                }
                Repeater {
                    model: [{key:"every",name:qsTr("Taktzahlen"),all:[[qsTr("Zeile"),0],["1",1],["5",5],["10",10],[qsTr("keine"),-1]]},{key:"bare",name:qsTr("Neue Tonart"),all:[[qsTr("mit Auflösung"),0],[qsTr("nur neue"),1]]},{key:"ahead",name:qsTr("Warnzeichen"),all:[[qsTr("zeigen"),1],[qsTr("keine"),0]]},{key:"large",name:qsTr("Taktarten"),all:[[qsTr("in jeder Zeile"),0],[qsTr("groß je Gruppe"),1]]},{key:"heads",name:qsTr("Notenköpfe"),all:[[qsTr("rund"),0],[qsTr("Formnoten"),1],[qsTr("Buchstaben"),2],[qsTr("mensural"),3]]},{key:"walls",name:qsTr("Taktstriche"),all:[[qsTr("durch die Zeilen"),0],[qsTr("nur dazwischen"),1]]}]
                    delegate: Rule {}
                }
                Text { width:420; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr("1 sp ist der Abstand zweier Notenlinien. Eigenen Raum über einem System gibt es in den Eigenschaften.") }
            }
            Column {
                visible: pageDialog.tab===2
                spacing: 8
                Repeater {
                    id: headFields
                    model: [{key:"odd",name:qsTr("Ungerade Seiten")},{key:"even",name:qsTr("Gerade Seiten")}]
                    delegate: HeadFields {}
                }
                Repeater {
                    model: [{key:"headFirst",name:qsTr("Erste Seite"),all:[[qsTr("aussparen"),0],[qsTr("zeigen"),1]]}]
                    delegate: Rule {}
                }
                Text { width:420; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr("{titel}, {auszug}, {seite} und {seiten} werden auf jeder Seite ersetzt. ⏎ übernimmt.") }
            }
            Text { width:420; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:13; text:qsTr(root.warning) || qsTr("Jede Änderung wirkt sofort und ist ein Schritt für ⌘Z.") }
        }
    }
    // Druckt oder sichert einzelne Seiten der gezeigten Ansicht.
    Popup {
        onAboutToHide: root.wane(printDialog)
        id: printDialog
        objectName: "printDialog"
        width: 372; padding: 16
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property int count: 1
        readonly property int from: parseInt(printFrom.text) || 0
        readonly property int to: parseInt(printTo.text) || 0
        readonly property bool fits: from>=1 && to>=from && to<=count
        onAboutToShow: {root.wax(printDialog);root.warning="";root.paged(()=>{count=velinBridge.pageCount()});printFrom.text="1";printTo.text=count}
        onOpened: {printFrom.forceActiveFocus();printFrom.selectAll()}
        onClosed: area.forceActiveFocus()
        function send() {
            if(!fits){root.warning=root.fill(qsTr("Wähle Seiten von 1 bis %1."),count);return}
            root.warning=root.paged(()=>velinBridge.printPages(from,to)) || ""
            if(!root.warning)close()
        }
        contentItem: Column {
            spacing: 10
            Text { text:root.fill(qsTr("Drucken   ·   %1"),(root.frame.part===null ? qsTr("Partitur"):root.frame.label || qsTr("Auszug"))); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Row {
                spacing: 8
                Text { height:38; verticalAlignment:Text.AlignVCenter; text:qsTr("Seiten"); color:root.ink; font.pixelSize:14 }
                FormField { id:printFrom; objectName:"printFrom"; width:56; maximumLength:4; inputMethodHints:Qt.ImhDigitsOnly; Accessible.name:qsTr("Von Seite"); onAccepted:printDialog.send(); Keys.onTabPressed:{printTo.forceActiveFocus();printTo.selectAll()} }
                Text { height:38; verticalAlignment:Text.AlignVCenter; text:qsTr("bis"); color:root.ink; font.pixelSize:14 }
                FormField { id:printTo; objectName:"printTo"; width:56; maximumLength:4; inputMethodHints:Qt.ImhDigitsOnly; Accessible.name:qsTr("Bis Seite"); onAccepted:printDialog.send(); Keys.onTabPressed:{printFrom.forceActiveFocus();printFrom.selectAll()} }
                Text { height:38; verticalAlignment:Text.AlignVCenter; text:root.fill(qsTr("von %1"),printDialog.count); color:root.muted; font.pixelSize:14 }
            }
            Row {
                spacing: 6
                Tool { objectName:"printButton"; sign:"print"; both:true; text:qsTr("Drucken …"); hint:qsTr("Weiter zum Druckfenster des Systems (⏎)"); primary:true; enabled:printDialog.fits; onClicked:printDialog.send() }
                Tool { objectName:"printFile"; sign:"save"; both:true; text:qsTr("Als PDF sichern …"); hint:qsTr("Nur diese Seiten als Datei"); enabled:printDialog.fits; onClicked:pagesFile.open() }
            }
            Text { width:340; wrapMode:Text.Wrap; visible:!!root.warning; color:root.muted; font.pixelSize:13; text:qsTr(root.warning) }
        }
    }
    FileDialog {
        id: pagesFile
        fileMode: FileDialog.SaveFile
        defaultSuffix: "pdf"; nameFilters: [qsTr("PDF (*.pdf)")]
        onAccepted: {
            root.warning=root.paged(()=>velinBridge.exportPage(selectedFile,24,printDialog.from,printDialog.to))
            if(!root.warning)printDialog.close()
        }
    }
    FileDialog {
        id: styleDialog
        nameFilters: [qsTr("Vélin (*.velin)")]
        onAccepted: if(root.send({op:"style",path:velinBridge.localPath(selectedFile)}))root.warning=qsTr("Stil übernommen.")
    }
    // Listen federn auf und gehen schneller, als sie kamen.
    component Arrive: Transition {
        ParallelAnimation {
            NumberAnimation { property:"opacity"; from:root.reduce ? 1:0; to:1; duration:root.reduce ? 0:root.swift(90) }
            NumberAnimation { property:"scale"; from:root.reduce ? 1:0.92; to:1; duration:root.reduce ? 0:root.swift(170); easing.type:Easing.OutBack; easing.overshoot:1.5 }
        }
    }
    component Depart: Transition {
        ParallelAnimation {
            NumberAnimation { property:"opacity"; to:0; duration:root.reduce ? 0:root.swift(70) }
            NumberAnimation { property:"scale"; to:root.reduce ? 1:0.96; duration:root.reduce ? 0:root.swift(70); easing.type:Easing.InQuad }
        }
    }
    // Fenster sind sofort offen und sofort wieder zu, damit keine Taste
    // verloren geht. Nur ihr Bild federt nach.
    ParallelAnimation {
        id: waxing
        property var who: null
        NumberAnimation { target: waxing.who; property: "opacity"; from: 0; to: 1; duration: root.swift(110) }
        NumberAnimation { target: waxing.who; property: "scale"; from: 0.92; to: 1; duration: root.swift(240); easing.type: Easing.OutBack; easing.overshoot: 1.6 }
    }
    function wax(popup) {
        if(waxing.running){waxing.stop();waxing.who.opacity=1;waxing.who.scale=1}
        if(reduce)return
        waxing.who=popup
        waxing.start()
    }
    function wane(popup) {
        if(waxing.running && waxing.who===popup){waxing.stop();popup.opacity=1;popup.scale=1}
        const card=popup.contentItem ? popup.contentItem.parent:null
        if(reduce || !card || !root.visible)return
        const at=card.mapToItem(null,0,0)
        shade.x=at.x; shade.y=at.y; shade.width=card.width; shade.height=card.height
        waning.restart()
    }
    // Die leere Karte eines eben geschlossenen Fensters.
    Rectangle {
        id: shade
        parent: Overlay.overlay
        visible: opacity>0
        opacity: 0; radius: 14; color: root.surface; border.color: root.separator
        ParallelAnimation {
            id: waning
            NumberAnimation { target: shade; property: "opacity"; from: 0.85; to: 0; duration: root.swift(130); easing.type: Easing.OutQuad }
            NumberAnimation { target: shade; property: "scale"; from: 1; to: 0.95; duration: root.swift(130); easing.type: Easing.InQuad }
        }
    }
    // Am Fensterrand lugt die geschlossene Leiste hervor, ein Klick fährt sie
    // ganz aus.
    component Brink: Item {
        id: brink
        property bool able: true
        property bool out: false
        /// −1 links, 1 rechts.
        property int side: 1
        /// Die Leiste selbst steht schon unter dem Streifen. Sie entsteht erst,
        /// wenn der sich nicht mehr bewegt.
        property bool warm: false
        signal taken
        onAbleChanged: if(!able)out=false
        // Ganz außen will das System das Fenster vergrößern. Solange der
        // Streifen zu sehen ist, zählt dort ein Klick für ihn, Ziehen bleibt.
        onOutChanged: {
            velinBridge.brink(root,out ? side:0)
            if(out)brinkWarm.restart()
            else {brinkWarm.stop();warm=false}
        }
        Connections {
            target: velinBridge
            function onBrinkTaken(side) { if(brink.out && side===brink.side)brink.taken() }
        }
        Timer { id: brinkWarm; interval: 200; onTriggered: brink.warm=true }
        width: 5; z: 2; enabled: able
        HoverHandler {
            id: brinkHover
            onHoveredChanged: brink.heed()
        }
        /// Ob der Zeiger auf dem hervorlugenden Streifen ist.
        property bool held: false
        onHeldChanged: heed()
        function heed() {
            if(brinkHover.hovered || held){brinkAway.stop();if(!out)brinkWait.restart()}
            else {brinkWait.stop();brinkAway.restart()}
        }
        Timer { id: brinkWait; interval: 110; onTriggered: if(brink.able && !root.occupied && !root.sizing)brink.out=true }
        Timer { id: brinkAway; interval: 220; onTriggered: if(velinBridge.beyond(root,brink.side))restart();else brink.out=false }
    }
    // Der Streifen einer hervorlugenden Leiste.
    component Lip: Rectangle {
        id: lip
        property Brink from
        property string sign: ""
        property string label: ""
        property Item panel
        property Glide glide
        // Er gleitet selbst herein und fährt beim Öffnen am Rand der Leiste mit.
        property real slide: from.out ? 1:0
        /// Beim Schließen der Leiste kommt der Streifen nicht wieder.
        property bool due: false
        Connections { target: lip.from; function onOutChanged() { if(lip.from.out)lip.due=true } }
        Connections { target: lip.glide; function onOpenChanged() { if(lip.glide.open)lip.due=false } }
        Behavior on slide { NumberAnimation { duration: root.reduce ? 0:root.swift(210); easing.type: Easing.OutCubic } }
        readonly property real shown: Math.max(44*slide,glide.off<1 ? panel.width*(1-glide.off):0)
        x: onward ? panel.x+shown-width:panel.x+panel.width-shown
        y: from.y; width: 44; height: from.height; z: 2
        color: lipArea.containsMouse ? root.paper:root.surface
        visible: slide>0 && opacity>0; opacity: due && !glide.open ? 1:0
        Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(160) } }
        Accessible.role: Accessible.Button; Accessible.name: label
        Accessible.onPressAction: from.taken()
        // Ein Hauch Schatten auf dem Blatt, die Leiste liegt darüber.
        property bool onward: false
        Rectangle { x: lip.onward ? parent.width-1:0; width: 1; height: parent.height; color: root.separator }
        Rectangle {
            x: lip.onward ? parent.width:-width; width: 10; height: parent.height
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: lip.onward ? 0:1; color: Qt.alpha("#000000",0.10) }
                GradientStop { position: lip.onward ? 1:0; color: "transparent" }
            }
        }
        Sketch { anchors.centerIn: parent; width: 22; height: 22; plan: Draw.icon(lip.sign); color: root.ink; opacity: lipArea.containsMouse ? 1:0.6 }
        MouseArea {
            id: lipArea
            anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
            onContainsMouseChanged: lip.from.held=containsMouse
            onClicked: lip.from.taken()
        }
    }
    // Leisten gleiten von ihrem Rand herein und wieder hinaus.
    // Rand einer Leiste. Ziehen ändert ihre Größe, ein Doppelklick stellt die
    // übliche her.
    component Edge: Item {
        id: edge
        property bool upright: true
        /// Zieht nach rechts größer, sonst nach links oder oben.
        property bool onward: false
        property real now: 0
        property real least: 0
        property real most: 0
        property string label: ""
        signal sized(real to)
        function go(to) { sized(Math.round(Math.max(least,Math.min(most,to)))) }
        z: 9
        activeFocusOnTab: true
        Accessible.role: Accessible.Slider; Accessible.name: label+", "+Math.round(now)
        Keys.onPressed: event=>{
            const more=upright ? (onward ? Qt.Key_Right:Qt.Key_Left):Qt.Key_Up, less=upright ? (onward ? Qt.Key_Left:Qt.Key_Right):Qt.Key_Down
            if(event.key!==more && event.key!==less)return
            go(now+(event.key===more ? 16:-16)); event.accepted=true
        }
        Rectangle {
            anchors.centerIn: parent
            width: edge.upright ? 2:parent.width; height: edge.upright ? parent.height:2
            color: root.glow; opacity: grip.pressed || edge.activeFocus ? 0.9:grip.containsMouse ? 0.5:0
            Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(120) } }
        }
        MouseArea {
            id: grip
            property real from: 0
            property real start: 0
            anchors.fill: parent; hoverEnabled: true; preventStealing: true
            cursorShape: edge.upright ? Qt.SizeHorCursor:Qt.SizeVerCursor
            // Im Fenster gemessen, denn der Rand wandert beim Ziehen mit.
            function at(mouse) { const p=mapToItem(null,mouse.x,mouse.y); return edge.upright ? p.x:p.y }
            onPressed: mouse=>{from=at(mouse);start=edge.now;root.keptPanels=[root.paletteWish,root.propertiesWish,root.mixerWish];root.sizing=true}
            onPositionChanged: mouse=>{if(pressed && Math.abs(at(mouse)-from)>=1)edge.go(start+(edge.upright && edge.onward ? 1:-1)*(at(mouse)-from))}
            onReleased: root.sizing=false
            onCanceled: root.sizing=false
            onDoubleClicked: edge.go(edge.least)
        }
    }
    component Glide: Translate {
        property bool open: false
        /// Sichtbarer Anteil, solange die Leiste nur hervorlugt.
        property real peek: 0
        property real dx: 0
        property real dy: 0
        property real off: open ? 0:1-peek
        readonly property bool seen: open || off<1
        x: dx*off; y: dy*off
        Behavior on off { NumberAnimation { duration: root.reduce ? 0:root.swift(210); easing.type: Easing.OutCubic } }
    }
    // Ein einziger Antrieb für alle Knöpfe, denn nur einer ploppt zugleich.
    NumberAnimation {
        id: popper
        // Verschwindet der Knopf mit seiner Liste, wird dies von selbst leer.
        property QtObject who: null
        target: who; property: "own"; to: 1; duration: root.swift(300); easing.type: Easing.OutBack; easing.overshoot: 3
    }
    /// Wann zuletzt eine Taste oder ein Menü etwas ausgelöst hat.
    property real deedAt: 0
    function pop(what,from) {
        if(reduce)return
        popper.stop()
        if(popper.who)popper.who.own=1
        popper.who=what; popper.from=from ?? 0.7
        popper.start()
    }
    // Hell und Dunkel blenden ineinander.
    function fadeOver(change) {
        const whole=root.contentItem
        if(reduce || !whole.grabToImage(shot=>{
            curtain.source=shot.url; curtain.shot=shot; curtain.opacity=1
            change()
            curtainFade.restart()
        }))change()
    }
    Image {
        id: curtain
        objectName: "curtain"
        property var shot: null
        z: 90; anchors.fill: parent; cache: false; opacity: 0; visible: opacity>0
        NumberAnimation { id: curtainFade; target: curtain; property: "opacity"; from: 1; to: 0; duration: root.swift(260); easing.type: Easing.InOutQuad; onFinished: {curtain.source="";curtain.shot=null} }
    }
    component Panel: Popup {
        id: card
        onAboutToShow: root.wax(card)
        onAboutToHide: root.wane(card)
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true; padding: 16
        closePolicy: Popup.CloseOnEscape
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onClosed: area.forceActiveFocus()
    }
    Panel {
        id: templateDialog
        objectName: "templateDialog"
        width: 420; height: 212
        property bool music: false
        readonly property string path: velinBridge.templateFolder()+"/"+templateName.text.trim()+".velin"
        readonly property bool known: opened && velinBridge.existing([path]).length>0
        function store() {
            const name=templateName.text.trim()
            if(!name || /[\/:]/.test(name) || name.startsWith(".")){root.fail(qsTr("Gib der Vorlage einen Namen ohne / und :"));return}
            if(!root.send({op:"template",path:path,music:music}))return
            root.warning=root.fill(qsTr("Vorlage „%1“ gesichert. Du findest sie unter Neu."),name)
            close()
        }
        onOpened: {root.warning="";templateName.forceActiveFocus();templateName.selectAll()}
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Besetzung als Vorlage sichern"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            FormField { id:templateName; objectName:"templateName"; width:388; maximumLength:60; text:qsTr("Meine Besetzung"); Accessible.name:qsTr("Name der Vorlage"); onAccepted:templateDialog.store() }
            Row {
                spacing: 2
                Tool { objectName:"templateBare"; text:qsTr("Ohne Noten"); hint:qsTr("Nur Besetzung, Namen, Klänge, Stimmen und Seite"); chosen:!templateDialog.music; onClicked:templateDialog.music=false }
                Tool { objectName:"templateMusic"; text:qsTr("Mit Musik"); hint:qsTr("Auch alle Takte mit Noten, Tonart und Tempo"); chosen:templateDialog.music; onClicked:templateDialog.music=true }
            }
            Text { width:388; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || (templateDialog.known ? qsTr("Diese Vorlage gibt es schon, sie wird ersetzt."):templateDialog.music ? qsTr("Ein neues Werk beginnt mit allem, was jetzt dasteht."):qsTr("Ohne Noten, mit Namen, Klängen, Stimmen und Seite.")) }
            Row {
                spacing: 8
                Tool { objectName:"templateStore"; text:templateDialog.known ? qsTr("Ersetzen"):qsTr("Sichern"); primary:true; onClicked:templateDialog.store() }
                Tool { text:qsTr("Abbrechen"); onClicked:templateDialog.close() }
            }
        }
    }
    Panel {
        id: aboutDialog
        objectName: "aboutDialog"
        width: 480; height: Math.min(root.height-140,368+Math.min(3,aboutOwn.count)*44)
        function add(name,value) { aboutOwn.append({name:name,value:value}) }
        function store() {
            const fields=[]
            for(let i=0;i<aboutOwn.count;++i)fields.push([aboutOwn.get(i).name,aboutOwn.get(i).value])
            const wish={op:"details",fields:fields}
            for(const row of aboutRows.children)if(row.key)wish[row.key]=row.value
            if(root.send(wish))close()
        }
        onOpened: {
            root.stopPlayback(); root.warning=""
            const now=root.about()
            for(const row of aboutRows.children)if(row.key)row.value=now[row.key]
            aboutOwn.clear()
            for(const field of now.fields)add(field[0],field[1])
            aboutRows.children[0].focusField()
        }
        ListModel { id: aboutOwn }
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Werkangaben"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Column {
                id: aboutRows
                spacing: 6
                Repeater {
                    model: [["title",qsTr("Titel"),128],["subtitle",qsTr("Untertitel"),256],["author",qsTr("Komponist"),128],["lyricist",qsTr("Textdichter"),128],["rights",qsTr("Rechte"),256]]
                    delegate: Row {
                        required property var modelData
                        readonly property string key: modelData[0]
                        property alias value: aboutEntry.text
                        function focusField() { aboutEntry.forceActiveFocus(); aboutEntry.selectAll() }
                        Text { width:108; height:38; verticalAlignment:Text.AlignVCenter; text:parent.modelData[1]; color:root.muted; font.pixelSize:13 }
                        FormField { id:aboutEntry; objectName:"about-"+parent.key; width:340; maximumLength:parent.modelData[2]; Accessible.name:parent.modelData[1]; onAccepted:aboutDialog.store() }
                    }
                }
            }
            ListView {
                objectName: "aboutFields"
                width: 448; height: Math.min(3,aboutOwn.count)*44; visible: aboutOwn.count>0
                clip: true; spacing: 6; boundsBehavior: Flickable.StopAtBounds
                model: aboutOwn
                delegate: Row {
                    required property int index
                    required property string name
                    required property string value
                    spacing: 8
                    FormField { objectName:"fieldName"+parent.index; width:146; maximumLength:256; text:parent.name; Accessible.name:qsTr("Name des Felds"); onTextEdited:aboutOwn.setProperty(parent.index,"name",text); onAccepted:aboutDialog.store() }
                    FormField { objectName:"fieldValue"+parent.index; width:246; maximumLength:256; text:parent.value; Accessible.name:qsTr("Wert des Felds"); onTextEdited:aboutOwn.setProperty(parent.index,"value",text); onAccepted:aboutDialog.store() }
                    Tool { text:"×"; hint:qsTr("Feld entfernen"); onClicked:aboutOwn.remove(parent.index) }
                }
            }
            Row {
                spacing: 8
                Tool { objectName:"aboutStore"; text:qsTr("Übernehmen"); primary:true; onClicked:aboutDialog.store() }
                Tool { text:qsTr("Abbrechen"); onClicked:aboutDialog.close() }
                Tool { objectName:"aboutAdd"; text:qsTr("+ Eigenes Feld"); hint:qsTr("Etwa Werkverzeichnis oder Anlass"); onClicked:aboutDialog.add(aboutOwn.count ? "":qsTr("Werkverzeichnis"),"") }
            }
            Text { width:448; elide:Text.ElideRight; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Titel und Namen stehen auf der ersten Seite, Rechte an deren Fuß.") }
        }
    }
    Panel {
        id: versionsDialog
        objectName: "versionsDialog"
        width: 420; height: 100+entriesOfFile.length*38
        property var entriesOfFile: []
        function show() {
            entriesOfFile=JSON.parse(velinBridge.request('{"op":"versions"}')).versions || []
            if(entriesOfFile.length)open()
            else root.warning=qsTr("Von dieser Datei gibt es noch keine frühere Fassung.")
        }
        function restore(index) {
            if(!root.send({op:"restore",index:index}))return
            close()
            root.resetPosition()
            root.warning=qsTr("Frühere Fassung geöffnet. Erst Speichern ersetzt die Datei.")
        }
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Frühere Fassungen"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Column {
                Repeater {
                    model: versionsDialog.entriesOfFile
                    delegate: Row {
                        required property var modelData
                        Text { width:290; height:38; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; color:root.ink; font.pixelSize:13; text:new Date(parent.modelData.time*1000).toLocaleString(Qt.locale(qsTr("de")),qsTr("d. MMM yyyy, HH:mm"))+"   ·   "+parent.modelData.title }
                        Tool { objectName:"version"+parent.modelData.index; height:38; text:qsTr("Öffnen"); hint:root.fill(qsTr("Fassung vom %1 öffnen"),new Date(parent.modelData.time*1000).toLocaleString(Qt.locale(qsTr("de")),qsTr("d. MMMM, HH:mm"))); onClicked:versionsDialog.restore(parent.modelData.index) }
                    }
                }
            }
            Text { width:388; color:root.muted; font.pixelSize:12; text:qsTr("Bei jedem Speichern bleiben die letzten fünf Fassungen erhalten.") }
        }
    }
    // Alles auf einmal ausgeben: Noten, Klang und eine Übefassung je Musiker.
    FolderDialog { id:exportFolder; title:qsTr("Ordner für den Export"); onAccepted:exportPanel.keep({folder:velinBridge.localPath(selectedFolder)}) }
    // Merkt sich Format, Übewünsche und Ordner über das Beenden hinaus.
    property var exportHabit: ({})
    Panel {
        id: exportPanel
        objectName: "exportPanel"
        width: 720; y: Math.max(20,Math.min(96,(root.height-height)/2))
        height: contentItem.implicitHeight+32
        // Der Export danach läuft im Hintergrund, zu sehen in `exportCard`:
        // idle, run oder done.
        property string phase: "idle"
        property var names: []
        readonly property bool several: names.length>1
        // Gewähltes: ganze Partitur, Gesamtklang, je Spalte die Nummern der Instrumente.
        property var picks: ({score:true,mix:false,notes:[],front:[],without:[],alone:[],more:[]})
        readonly property var habit: Object.assign({format:0,depth:100,cues:true,tempo:100,apart:true,together:false,folder:""},root.exportHabit)
        readonly property string target: habit.folder && velinBridge.existing([habit.folder]).length ? habit.folder:root.folder || velinBridge.usualFolder()
        readonly property var formats: [[qsTr("AAC, klein"),".m4a",24],[qsTr("WAV, 24 Bit"),".wav",24],[qsTr("WAV, 16 Bit"),".wav",16],[qsTr("FLAC, 24 Bit"),".flac",24],[qsTr("FLAC, 16 Bit"),".flac",16]]
        readonly property var columns: [["notes",qsTr("Noten"),qsTr("Einzelstimme als PDF")],["front",qsTr("Vorn"),qsTr("Die eigene Stimme tritt hervor. Die anderen machen ihr Platz, sobald sie spielt, und kommen in ihren Pausen wieder.")],["without",qsTr("Ohne mich"),qsTr("Alle anderen, zum Mitspielen")],["alone",qsTr("Allein"),qsTr("Nur die eigene Stimme, zum Kennenlernen")]]
        readonly property var others: [["png",qsTr("Bilder"),qsTr("Jede Seite als PNG mit 300 dpi"),".png"],["svg","SVG",qsTr("Seiten als Vektorgrafik"),".svg"],["musicxml","MusicXML",qsTr("Für andere Notenprogramme"),".musicxml"],["mxl","MXL",qsTr("MusicXML, komprimiert"),".mxl"],["mscz","MuseScore",qsTr("Zur Weiterarbeit in MuseScore 4"),".mscz"],["mid","MIDI",qsTr("Für Musikprogramme und Keyboards"),".mid"],["mei","MEI",qsTr("Für Notenforschung und Verovio"),".mei"],["brf","Braille",qsTr("Musikbraille mit 40 Zellen je Zeile"),".brf"],["pages",qsTr("Video, Seiten"),qsTr("Rollende Seiten mit Ton und Wiedergabestrich"),".mp4"],["line",qsTr("Video, Zeile"),qsTr("Eine laufende Zeile mit Ton und Wiedergabestrich"),".mp4"]]
        readonly property bool practising: picks.front.length+picks.without.length+picks.alone.length>0
        readonly property bool sounding: practising || picks.mix
        // Eigene Ordner lohnen sich erst, wenn jemand mehrere Dateien bekommt.
        readonly property bool crowded: several && names.some((n,i)=>["notes","front","without","alone"].filter(k=>picks[k].includes(i) && !(k==="notes" && habit.together && picks.notes.length>1)).length>1)
        readonly property var planned: {names;picks;habit;return plan()}
        function keep(own) { root.exportHabit=Object.assign({},root.exportHabit,own) }
        function pick(own) { picks=Object.assign({},picks,own) }
        function toggle(key,part) { const now=picks[key];pick({[key]:now.includes(part) ? now.filter(p=>p!==part):now.concat(part).sort((a,b)=>a-b)}) }
        // Die Überschrift wählt die ganze Spalte, der Name die ganze Zeile.
        function toggleAll(key) { pick({[key]:picks[key].length===names.length ? []:names.map((n,i)=>i)}) }
        function toggleRow(part) {
            const keys=several ? columns.map(c=>c[0]):["notes"], full=keys.every(k=>picks[k].includes(part)), next={}
            for(const k of keys)next[k]=picks[k].filter(p=>p!==part).concat(full ? []:[part]).sort((a,b)=>a-b)
            pick(next)
        }
        function pack(kind) {
            const all=names.map((n,i)=>i), none={score:false,mix:false,notes:[],front:[],without:[],alone:[],more:[]}
            if(kind==="practice")pick(Object.assign(none,{score:true,mix:true,notes:all,front:several ? all:[]}))
            else if(kind==="notes")pick(Object.assign(none,{score:true,notes:several ? all:[]}))
            else pick(none)
        }
        // Alle Dateien in der Reihenfolge ihres Entstehens: erst, was sofort fertig ist.
        function plan() {
            const title=root.stateData.title || qsTr("Ohne Titel"), list=[], taken={}, sound=formats[habit.format] || formats[0]
            const add=(job,name,suffix,dir)=>{
                const clean=t=>t.trim().replace(/[\/\\:]/g,"-").replace(/^\.+/,"")
                let own=clean(name), n=2
                while(taken[(dir || "")+"/"+own+suffix])own=clean(name)+" "+n++
                taken[(dir || "")+"/"+own+suffix]=true
                list.push(Object.assign({name:own,suffix:suffix,dir:clean(dir || ""),weight:1},job))
            }
            for(const m of others)if(picks.more.includes(m[0]) && ![".mp4"].includes(m[3]))add({kind:m[0],say:root.fill(qsTr("%1 wird verpackt …"),m[1])},title,m[3])
            if(picks.score)add({kind:"pdf",parts:[-1],say:qsTr("Die Partitur legt sich in Falten …")},title,".pdf")
            const dir=i=>habit.apart && crowded ? names[i]:""
            if(habit.together && picks.notes.length>1)add({kind:"pdf",parts:picks.notes,say:qsTr("Alle Stimmen rücken zusammen …"),weight:2},title+" - "+qsTr("Stimmen"),".pdf")
            else for(const i of picks.notes)add({kind:"pdf",parts:[i],say:root.fill(qsTr("%1 bekommt frische Noten …"),names[i])},title+" - "+names[i],".pdf",dir(i))
            if(picks.mix)add({kind:"sound",weight:4,label:title,wish:{part:-1},say:qsTr("Alle spielen zusammen …")},title,sound[1])
            const slow=habit.tempo===100 ? "":", "+root.decimals(habit.tempo)+" %"
            for(const [mode,word,say] of [["front",qsTr("vorn"),qsTr("%1 tritt einen Schritt nach vorn …")],["without",qsTr("ohne"),qsTr("%1 macht Pause, alle anderen spielen …")],["alone",qsTr("allein"),qsTr("%1 spielt ganz allein …")]])
                for(const i of picks[mode]){
                    if(!several)continue
                    const label=title+" - "+names[i]+" ("+word+slow+")"
                    add({kind:"sound",weight:4,label:label,wish:{part:i,mode:mode,depth:habit.depth,cues:habit.cues,speed:habit.tempo/100},say:root.fill(say,names[i])},label,sound[1],dir(i))
                }
            for(const m of others)if(picks.more.includes(m[0]) && m[3]===".mp4")add({kind:"film",line:m[0]==="line",weight:60,say:qsTr("Film ab! Bild für Bild …")},title+(m[0]==="line" ? " - "+qsTr("Zeile"):""),m[3])
            return list
        }
        property var jobs: []
        property int at: 0
        property real share: 0
        property bool cancelled: false
        property var problems: []
        property var notes: []
        property var files: []
        property string place: ""
        property string told: ""
        readonly property real whole: Math.max(1,jobs.reduce((n,j)=>n+j.weight,0))
        readonly property real progress: phase==="done" && !cancelled ? 1:(jobs.slice(0,at).reduce((n,j)=>n+j.weight,0)+(at<jobs.length ? share*jobs[at].weight:0))/whole
        function start() {
            const list=plan(), folder=velinBridge.fileUrl(target)
            told=""
            if(!list.length || phase==="run")return false
            if(list.some(j=>["sound","film","mid"].includes(j.kind)) && !root.formReady()){told=root.warning;return false}
            // Ein neuer Ordner, damit nie etwas überschrieben wird. Eine Datei braucht keinen.
            let into=""
            if(list.length===1){list[0].path=velinBridge.freshPath(folder,list[0].name,list[0].suffix)}
            else {
                into=velinBridge.freshPath(folder,root.fill(qsTr("%1 (Export)"),root.stateData.title || qsTr("Ohne Titel")))
                for(const dir of new Set(list.map(j=>j.dir)))if(!velinBridge.makeFolder(into+(dir ? "/"+dir:""))){told=qsTr("Der Ordner lässt sich hier nicht anlegen.");return false}
                for(const j of list)j.path=into+(j.dir ? "/"+j.dir:"")+"/"+j.name+j.suffix
            }
            const about=root.about()
            for(const j of list)if(j.kind==="sound")Object.assign(j.wish,{bits:(formats[habit.format] || formats[0])[2],title:j.label,artist:about.author,writer:about.author,rights:about.rights})
            told=launch(list,into)
            if(told){velinBridge.dropEmpty(foldersOf(list,into));return false}
            close()
            return true
        }
        // Name und Ort aus dem Dateifenster.
        function single(path,bits,line) {
            const file=root.fileName(path), dot=file.lastIndexOf("."), kind=file.slice(dot+1).toLowerCase(), about=root.about()
            const job={path:path,name:file.slice(0,dot),suffix:file.slice(dot),weight:1,say:qsTr("Deine Datei entsteht …")}
            if(["wav","flac","m4a"].includes(kind))Object.assign(job,{kind:"sound",wish:{part:-1,bits:bits,title:root.stateData.title,artist:about.author,writer:about.author,rights:about.rights}})
            else if(kind==="mp4")Object.assign(job,{kind:"film",line:line,say:qsTr("Film ab! Bild für Bild …")})
            else job.kind="page"
            return qsTr(launch([job],""))
        }
        function foldersOf(list,into) { return into ? [...new Set(list.map(j=>j.dir).filter(d=>d))].map(d=>into+"/"+d).concat(into):[] }
        // Der Stand von jetzt wird festgehalten, danach ist das Fenster frei.
        function launch(list,into) {
            if(phase==="run")return "Ein Export läuft noch."
            if(velinBridge.storeInstruments())root.send({op:"state"})
            const kinds={png:"page",svg:"page",mid:"midi",mxl:"musicxml",mscz:"musicxml",mei:"musicxml"}
            const problem=velinBridge.pack(JSON.stringify({lens:root.lensOf(root.frame.part,root.frame.written),linear:root.stateData.repeats===false,sound:root.clickSound,
                jobs:list.map(j=>({kind:kinds[j.kind] || j.kind,path:j.path,parts:j.parts,wish:j.wish,line:!!j.line}))}))
            if(problem)return problem
            place=into; jobs=list; at=0; share=0; cancelled=false; problems=[]; notes=[]; files=[]; phase="run"
            exportCard.begin()
            return ""
        }
        function packed(index,problem,lost) {
            const job=jobs[index]
            if(problem)problems=problems.concat(job.name+job.suffix+": "+qsTr(problem))
            else files=files.concat(job.path)
            if(lost.length)notes=notes.concat(root.fill(qsTr("%1 kennt nicht: %2."),job.suffix.slice(1).toUpperCase(),lost.map(l=>qsTr(l)).join(", ")))
            share=0; at=index+1
        }
        function finish(problem) {
            if(problem && !cancelled)problems=problems.concat(qsTr(problem))
            velinBridge.dropEmpty(foldersOf(jobs,place))
            phase="done"
        }
        function cancel() { cancelled=true;velinBridge.cancelPack() }
        // Gedrückt über Kästchen fahren: Das erste bestimmt, ob Haken kommen
        // oder gehen, alle weiteren folgen ihm.
        property bool brush: false
        property point brushed
        function put(row,column) {
            if(row<0){if(column<2)pick({[column ? "mix":"score"]:brush});return}
            const key=(columns[column] || [])[0]
            if(key && (several || !column) && picks[key].includes(row)!==brush)toggle(key,row)
        }
        // Auch schnelle Bewegungen lassen kein Kästchen aus.
        function paint(to) {
            const from=brushed, steps=Math.max(1,Math.ceil(Math.max(Math.abs(to.x-from.x),Math.abs(to.y-from.y))/8))
            for(let i=0;i<=steps;++i){
                const x=from.x+(to.x-from.x)*i/steps, y=from.y+(to.y-from.y)*i/steps, column=Math.floor((x-248)/110)
                if(column<0 || column>3)continue
                const top=totalRow.mapFromItem(sheetColumn,x,y).y, own=pickList.mapFromItem(sheetColumn,x,y).y
                if(top>=0 && top<totalRow.height)put(-1,column)
                else if(own>=0 && own<pickList.height){const row=pickList.indexAt(4,own+pickList.contentY);if(row>=0)put(row,column)}
            }
            // Am Rand rollt eine lange Liste weiter.
            const edge=pickList.mapFromItem(sheetColumn,0,to.y).y, most=Math.max(0,pickList.contentHeight-pickList.height)
            if(edge<10)pickList.contentY=Math.max(0,pickList.contentY-10)
            else if(edge>pickList.height-10)pickList.contentY=Math.min(most,pickList.contentY+10)
            brushed=to
        }
        readonly property string result: {
            const n=files.length, some=n===1 ? qsTr("Eine Datei ist fertig."):root.fill(qsTr("%1 Dateien sind fertig."),n)
            if(cancelled)return n ? qsTr("Abgebrochen.")+" "+some:qsTr("Abgebrochen.")
            return problems.length ? (n ? some+" ":"")+(problems.length===1 ? qsTr("Eine Datei gelang nicht."):root.fill(qsTr("%1 Dateien gelangen nicht."),problems.length)):n===1 ? qsTr("Bravo! Deine Datei ist fertig."):root.fill(qsTr("Bravo! %1 Dateien sind fertig."),n)
        }
        onAboutToShow: {
            const own=root.partNames()
            if(own.join("\n")!==names.join("\n")){names=own;picks={score:true,mix:false,notes:[],front:[],without:[],alone:[],more:[]}}
            told=""; root.warning=""
        }
        component PickBox: AbstractButton {
            id: pick
            property bool on: false
            property string name: ""
            width: 110; height: 32
            focusPolicy: Qt.TabFocus; hoverEnabled: true
            Accessible.role: Accessible.CheckBox; Accessible.name: name; Accessible.checkable: true; Accessible.checked: on
            MouseArea {
                id: brushArea
                anchors.fill: parent; preventStealing: true
                onPressed: mouse=>{exportPanel.brush=!pick.on;exportPanel.brushed=mapToItem(sheetColumn,mouse.x,mouse.y);pick.clicked()}
                onPositionChanged: mouse=>exportPanel.paint(mapToItem(sheetColumn,mouse.x,mouse.y))
            }
            background: Rectangle { radius:8; color:pick.hovered ? (root.dark ? "#333333":"#ececec"):"transparent"; border.color:pick.visualFocus ? root.ink:"transparent" }
            contentItem: Item {
                Rectangle {
                    anchors.centerIn: parent; width: 20; height: 20; radius: 6
                    color: pick.on ? root.ink:root.paper; border.color: pick.on ? root.ink:root.separator
                    scale: pick.down || brushArea.pressed && brushArea.containsMouse ? 0.86:1
                    Behavior on scale { enabled: !root.reduce; NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
                    Sketch { visible:pick.on; anchors.fill:parent; plan:Draw.icon("check"); color:root.surface }
                }
            }
        }
        contentItem: Column {
            id: sheetColumn
            spacing: 10
            objectName: "exportSheet"
            Row {
                width: 688
                Text { width:688-packs.width; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Exportieren"); color:root.ink; font.pixelSize:17; font.weight:Font.DemiBold }
                Row {
                    id: packs
                    spacing: 2
                    Tool { objectName:"exportPractice"; text:qsTr("Probenpaket"); hint:qsTr("Partitur, Gesamtklang und für jeden die eigenen Noten mit Übefassung"); onClicked:exportPanel.pack("practice") }
                    Tool { objectName:"exportNotes"; text:qsTr("Alle Noten"); hint:qsTr("Partitur und jede Stimme als PDF"); onClicked:exportPanel.pack("notes") }
                    Tool { objectName:"exportNone"; text:qsTr("Nichts"); hint:qsTr("Auswahl leeren"); onClicked:exportPanel.pack("") }
                }
            }
            Column {
                width: 688
                Row {
                    Item { width:248; height:40 }
                    Repeater {
                        model: exportPanel.several ? exportPanel.columns:exportPanel.columns.slice(0,1)
                        Tool { id:columnHead; required property var modelData; objectName:"exportAll-"+modelData[0]; width:110; height:40; text:""; hint:modelData[1]+": "+modelData[2]; onClicked:exportPanel.toggleAll(modelData[0])
                            Text { y:4; width:110; horizontalAlignment:Text.AlignHCenter; text:columnHead.modelData[1]; color:root.ink; font.pixelSize:13; font.weight:Font.DemiBold }
                            Text { y:21; width:110; horizontalAlignment:Text.AlignHCenter; text:columnHead.modelData[0]==="notes" ? "PDF":"Audio"; color:root.muted; font.pixelSize:11 }
                        }
                    }
                }
                Rectangle {
                    id: totalRow
                    width: 688; height: 40; radius: 9; color: root.dark ? "#2b2b2b":"#efefef"
                    Text { x:12; height:40; width:232; verticalAlignment:Text.AlignVCenter; text:qsTr("Alle zusammen"); color:root.ink; font.pixelSize:13; font.weight:Font.DemiBold }
                    PickBox { objectName:"exportScore"; x:248; y:4; name:qsTr("Partitur als PDF"); on:exportPanel.picks.score; onClicked:exportPanel.pick({score:!on}) }
                    PickBox { id:mixBox; objectName:"exportMix"; x:358; y:4; name:qsTr("Gesamtklang"); on:exportPanel.picks.mix; onClicked:exportPanel.pick({mix:!on}) }
                    Text { x:448; height:40; verticalAlignment:Text.AlignVCenter; text:qsTr("Gesamtklang"); color:root.muted; font.pixelSize:12 }
                }
                ListView {
                    id: pickList
                    objectName: "exportParts"
                    width: 688; clip: true; boundsBehavior: Flickable.StopAtBounds
                    height: Math.min(count*34,Math.max(68,root.height-(exportPanel.sounding ? 410:370)))
                    ScrollBar.vertical: ScrollBar {}
                    model: exportPanel.names
                    delegate: Item {
                        id: musician
                        required property int index
                        required property string modelData
                        width: 688; height: 34
                        Tool { objectName:"exportRow"+musician.index; x:1; y:1; width:240; text:""; hint:root.fill(qsTr("Alles für %1"),musician.modelData); onClicked:exportPanel.toggleRow(musician.index)
                            Text { x:11; width:220; height:32; elide:Text.ElideRight; verticalAlignment:Text.AlignVCenter; text:musician.modelData; color:root.ink; font.pixelSize:13 }
                        }
                        Repeater {
                            model: exportPanel.several ? exportPanel.columns:exportPanel.columns.slice(0,1)
                            PickBox { required property int index; required property var modelData; objectName:"export-"+modelData[0]+musician.index; x:248+index*110; y:1; name:musician.modelData+", "+modelData[1]; on:exportPanel.picks[modelData[0]].includes(musician.index); onClicked:exportPanel.toggle(modelData[0],musician.index) }
                        }
                    }
                }
            }
            // Klangwünsche erscheinen erst, wenn etwas klingen soll.
            Rectangle { width:688; height:1; color:root.separator }
            Column {
                visible: exportPanel.sounding
                spacing: 4
                Row {
                    spacing: 2
                    Text { width:96; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Klang"); color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
                    Repeater {
                        model: exportPanel.formats
                        Tool { required property int index; required property var modelData; objectName:"exportFormat"+index; text:modelData[0]; chosen:exportPanel.habit.format===index; onClicked:exportPanel.keep({format:index}) }
                    }
                }
                Row {
                    visible: exportPanel.practising
                    spacing: 2
                    Text { width:96; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Übefassung"); color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
                    Repeater {
                        model: root.depths
                        Tool { required property var modelData; objectName:"exportDepth"+modelData[1]; text:modelData[0]; hint:qsTr("Wie weit die eigene Stimme vorn steht"); enabled:exportPanel.picks.front.length>0; chosen:exportPanel.habit.depth===modelData[1]; onClicked:exportPanel.keep({depth:modelData[1]}) }
                    }
                    Item { width:10; height:1 }
                    Tool { objectName:"exportCues"; text:qsTr("Einsätze einzählen"); hint:qsTr("Ein Takt vor dem Stück und vor jedem Einsatz nach zwei oder mehr Takten Pause"); chosen:exportPanel.habit.cues; Accessible.checkable:true; Accessible.checked:chosen; onClicked:exportPanel.keep({cues:!chosen}) }
                    Item { width:10; height:1 }
                    Text { height:32; rightPadding:6; verticalAlignment:Text.AlignVCenter; text:qsTr("Tempo"); color:root.ink; font.pixelSize:13 }
                    NumberField { objectName:"exportTempo"; y:1; name:qsTr("Tempo der Übefassung"); now:exportPanel.habit.tempo; unit:" %"; least:25; greatest:200; onChosen:value=>exportPanel.keep({tempo:value}) }
                }
            }
            Row {
                Text { width:96; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Außerdem"); color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
                Flow {
                    width: 592; spacing: 2
                    Repeater {
                        model: exportPanel.others
                        Tool { required property var modelData; objectName:"export-"+modelData[0]; text:modelData[1]; hint:modelData[2]; chosen:exportPanel.picks.more.includes(modelData[0]); Accessible.checkable:true; Accessible.checked:chosen; onClicked:exportPanel.toggle("more",modelData[0]) }
                    }
                }
            }
            Rectangle { width:688; height:1; color:root.separator }
            Row {
                spacing: 2
                Tool { objectName:"exportFolder"; sign:"open"; both:true; text:root.fileName(exportPanel.target)+" …"; hint:root.fill(qsTr("Ziel: %1"),exportPanel.target); onClicked:{exportFolder.currentFolder=velinBridge.fileUrl(exportPanel.target);exportFolder.open()} }
                Tool { objectName:"exportApart"; visible:exportPanel.crowded; text:qsTr("Ordner je Musiker"); hint:qsTr("Noten und Übefassung eines Musikers liegen zusammen, fertig zum Verschicken"); chosen:exportPanel.habit.apart; Accessible.checkable:true; Accessible.checked:chosen; onClicked:exportPanel.keep({apart:!chosen}) }
                Tool { objectName:"exportTogether"; visible:exportPanel.several && exportPanel.picks.notes.length>1; text:qsTr("Stimmen in einem PDF"); hint:qsTr("Eine gemeinsame Datei, etwa zum Drucken"); chosen:exportPanel.habit.together; Accessible.checkable:true; Accessible.checked:chosen; onClicked:exportPanel.keep({together:!chosen}) }
            }
            Item {
                width: 688; height: 32
                Text { width:380; height:32; elide:Text.ElideRight; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:12
                    text: exportPanel.phase==="run" ? qsTr("Ein Export läuft noch."):exportPanel.told ? qsTr(exportPanel.told):!exportPanel.planned.length ? qsTr("Wähle, was entstehen soll."):exportPanel.planned.length===1 ? qsTr("Eine Datei"):root.fill(qsTr("%1 Dateien in einem neuen Ordner"),exportPanel.planned.length) }
                Row {
                    anchors.right: parent.right
                    spacing: 4
                    Tool { objectName:"exportSingle"; text:qsTr("Einzelne Datei …"); hint:qsTr("Name und Format im Dateifenster wählen"); onClicked:{exportPanel.close();exportDialog.open()} }
                    Tool { text:qsTr("Abbrechen"); onClicked:exportPanel.close() }
                    Tool { objectName:"exportStart"; text:qsTr("Exportieren"); primary:true; enabled:exportPanel.planned.length>0 && exportPanel.phase!=="run"; onClicked:exportPanel.start() }
                }
            }
        }
    }
    // Ladebalken als Notenzeile: Eine kleine Achtel hüpft über die ersten Töne
    // des Stücks und schreibt sie dabei.
    component ExportStave: Item {
        id: rail
        property real progress: 0
        property bool running: false
        property bool happy: false
        width: 372; height: 116
        readonly property int count: 16
        readonly property real gap: 9
        readonly property real middle: 66
        readonly property alias air: hero.air
        property var tones: []
        property real shown: 0
        Accessible.role: Accessible.ProgressBar; Accessible.name: root.fill(qsTr("Export, %1 %"),Math.floor(100*progress))
        // Anfang der ersten Stimme, sonst ein Kinderlied.
        function begin() {
            const own=root.stateData.events.filter(e=>e.staff===0 && e.voice===0 && e.pitches.length).slice(0,count).map(e=>Math.max(...e.pitches))
            const song=[0,1,2,3,4,4,5,5,5,5,4,5,5,5,5,4,3,3,3,3], list=own.length>=8 ? own:song
            const mean=(Math.min(...list)+Math.max(...list))/2
            tones=Array.from({length:count},(n,i)=>Math.max(-5,Math.min(5,Math.round(list[i%list.length]-mean))))
            glide.enabled=false; shown=0; glide.enabled=true
        }
        onProgressChanged: shown=progress
        Behavior on shown { id: glide; enabled: true; SmoothedAnimation { velocity: root.reduce ? 100:rail.running ? 0.32:1.1 } }
        function across(i) { return 68+i*((width-108)/count) }
        function high(i) { return middle-tones[Math.max(0,Math.min(count-1,i))]*gap/2 }
        Repeater { model:5; Rectangle { required property int index; x:8; y:rail.middle+(index-2)*rail.gap; width:rail.width-16; height:1; color:root.muted; opacity:0.55 } }
        Sketch { x:-2; y:rail.middle-32.4; width:64.8; height:64.8; grid:72; plan:["g40 14 46 \ue050"]; color:root.ink }
        Repeater {
            model: rail.tones
            Item {
                id: tone
                required property int index
                required property int modelData
                readonly property bool written: rail.shown*rail.count>=index+0.5
                readonly property bool falls: modelData>0
                x: rail.across(index); y: rail.high(index)
                opacity: written ? 1:0.16
                scale: written ? 1:0.55
                Behavior on scale { enabled:!root.reduce; NumberAnimation { duration:320; easing.type:Easing.OutBack; easing.overshoot:3 } }
                Behavior on opacity { enabled:!root.reduce; NumberAnimation { duration:120 } }
                transform: Translate { id: hop }
                Rectangle { x:-6.5; y:-4.5; width:13; height:9; radius:5; rotation:-22; color:root.ink }
                Rectangle { x:tone.falls ? -6.5:5; y:tone.falls ? 1:-28; width:1.6; height:27; color:root.ink }
                // Zum Schluss läuft eine Welle durch die Zeile.
                SequentialAnimation {
                    running: rail.happy && rail.shown>=0.999 && !root.reduce
                    PauseAnimation { duration: 45*tone.index }
                    NumberAnimation { target:hop; property:"y"; to:-13; duration:130; easing.type:Easing.OutQuad }
                    NumberAnimation { target:hop; property:"y"; to:0; duration:320; easing.type:Easing.OutBounce }
                }
            }
        }
        // Schlussstrich
        Row {
            x: rail.width-19; y: rail.middle-2*rail.gap; spacing: 4
            opacity: rail.shown>=0.999 ? 1:0.16
            Rectangle { width:1.6; height:4*rail.gap+1; color:root.ink }
            Rectangle { width:6; height:4*rail.gap+1; color:root.ink }
        }
        Item {
            id: hero
            objectName: "exportHero"
            readonly property real along: Math.min(rail.count-0.001,rail.shown*rail.count)
            readonly property int from: Math.floor(along)
            readonly property real part: along-from
            readonly property real air: root.reduce ? 0:4*part*(1-part)
            readonly property real ground: rail.high(from-1)+(rail.high(from)-rail.high(from-1))*part
            visible: rail.running || rail.happy
            x: rail.across(from-1)+(rail.across(from)-rail.across(from-1))*part
            y: ground-16-24*air
            Quaver {
                awake: rail.running
                rotation: root.reduce ? 0:14*(hero.part-0.5)*hero.air
                squash: root.reduce || rail.shown>=0.999 ? 0:Math.max(0,1-5*hero.air)
            }
        }
    }
    // Die kleine Achtel mit Augen. Ihr Kopf sitzt am Ursprung.
    component Quaver: Item {
        id: quaver
        property real squash: 0
        property bool awake: false
        property real open: 1
        transform: Scale { yScale: 1-0.24*quaver.squash; xScale: 2-yScale; origin.y: 8 }
        Rectangle { x:8.4; y:-30; width:2.2; height:32; radius:1; color:root.glow }
        Sketch { x:8; y:-32; width:18; height:22; grid:18; plan:["f0.6 M1.4 1 C2 7 10 8 8 16 C7.6 11 4 10 1.4 9 Z"]; color:root.glow }
        Rectangle { x:-11; y:-8; width:22; height:17; radius:8.5; rotation:-12; color:root.glow }
        Repeater {
            model: 2
            Rectangle {
                required property int index
                x:-5.5+index*8; y:-5; width:5.5; height:5.5*quaver.open; radius:2.75; color:"white"
                Rectangle { visible:quaver.open>0.6; x:2.4; y:1.6; width:2.6; height:2.6; radius:1.3; color:"#191919" }
            }
        }
        // Blinzelt nur, solange etwas entsteht.
        SequentialAnimation {
            running: quaver.awake && quaver.visible && !root.reduce; loops: Animation.Infinite
            onRunningChanged: if(!running)quaver.open=1
            PauseAnimation { duration: 2300 }
            NumberAnimation { target:quaver; property:"open"; to:0.1; duration:70 }
            NumberAnimation { target:quaver; property:"open"; to:1; duration:110 }
        }
    }
    Panel {
        id: partsDialog
        objectName: "partsDialog"
        width: 420; height: Math.min(root.height-140,188+names.length*34)
        property var names: []
        property var picked: []
        property bool together: false
        property var waiting: []
        function toggle(part) { picked=(picked.includes(part) ? picked.filter(p=>p!==part):picked.concat(part)).sort((a,b)=>a-b) }
        // Danach zeigt das Blatt wieder dieselbe Ansicht wie zuvor.
        function run(files) {
            const frame=root.frame
            const problem=velinBridge.exportParts(files,picked)
            root.send(root.lensOf(frame.part,frame.written))
            root.warning=problem || (files.length===1 ? qsTr("PDF gespeichert."):root.fill(qsTr("%1 PDFs gespeichert."),files.length))
            if(!problem)close()
        }
        function into(folder) {
            const files=velinBridge.partFiles(folder,picked), old=velinBridge.existing(files)
            if(!old.length){run(files);return}
            waiting=files
            replaceDialog.text=old.length===1 ? root.fill(qsTr("„%1“ gibt es dort schon."),root.fileName(old[0])):root.fill(qsTr("%1 dieser Dateien gibt es dort schon."),old.length)
            replaceDialog.open()
        }
        onOpened: {
            root.stopPlayback(); root.warning=""
            names=[qsTr("Partitur")].concat(root.partNames())
            picked=names.map((n,i)=>i-1)
        }
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Stimmen zeigen und drucken"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            ListView {
                width: 388; height: partsDialog.height-186; clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                model: partsDialog.names
                delegate: Tool {
                    required property int index
                    required property string modelData
                    objectName: "pick"+index
                    height: 34
                    text: (partsDialog.picked.includes(index-1) ? "✓   ":"      ")+modelData
                    Accessible.checkable: true
                    Accessible.checked: partsDialog.picked.includes(index-1)
                    onClicked: partsDialog.toggle(index-1)
                }
            }
            Row {
                spacing: 4
                Tool { objectName:"partsApart"; text:qsTr("Je eine Datei"); chosen:!partsDialog.together; onClicked:partsDialog.together=false }
                Tool { objectName:"partsTogether"; text:qsTr("Eine gemeinsame Datei"); chosen:partsDialog.together; onClicked:partsDialog.together=true }
            }
            Row {
                spacing: 8
                Tool { text:partsDialog.together ? qsTr("Speicherort wählen …"):qsTr("Ordner wählen …"); primary:true; enabled:partsDialog.picked.length>0; onClicked:partsDialog.together ? partsFile.open():partsFolder.open() }
                Tool {
                    objectName:"partsShow"; text:qsTr("Zusammen zeigen"); enabled:partsDialog.picked.filter(p=>p>=0).length>1
                    onClicked:if(root.look({parts:partsDialog.picked.filter(p=>p>=0)},true))partsDialog.close()
                }
                Tool { text:qsTr("Abbrechen"); onClicked:partsDialog.close() }
            }
            Text { width:388; color:root.muted; font.pixelSize:12; text:qsTr(root.warning) || qsTr("Jede Stimme behält ihr eigenes Papier und ihre Umbrüche.") }
        }
    }
    FolderDialog { id:partsFolder; title:qsTr("Ordner für die Stimmen"); onAccepted:partsDialog.into(selectedFolder) }
    FileDialog {
        id: partsFile
        fileMode: FileDialog.SaveFile
        defaultSuffix: "pdf"
        nameFilters: [qsTr("PDF (*.pdf)")]
        onAccepted: partsDialog.run([velinBridge.localPath(selectedFile)])
    }
    MessageDialog {
        id: replaceDialog
        title: qsTr("Vorhandene Dateien ersetzen?")
        informativeText: qsTr("Die bisherigen PDFs gehen dabei verloren.")
        buttons: MessageDialog.Save | MessageDialog.Cancel
        onButtonClicked: button=>{if(button===MessageDialog.Save)partsDialog.run(partsDialog.waiting)}
    }
    // Ganze Takte der Auswahl, sonst der Takt der Einfügemarke.
    function removeBars(){
        const bar=barOf(slot)
        send({op:"removebar",bar:bar,last:rangeEnd>slot ? barOf(rangeEnd):bar,full:true})
    }
    function editMeter(input){ if(prepareMeter(input))meterDialog.open() }
    function prepareMeter(input){
        const b=ownMeter ? Object.assign({},currentBar,{face:undefined},ownMeter):currentBar
        if(!b || proof)return false
        meterDialog.alone=!!ownMeter
        const base=b.classic ? (b.denominator===2 ? "C|":"C"):b.numerator+"/"+b.denominator
        meterDialog.wish=null
        meterDialog.first=barOf(slot)
        meterDialog.last=rangeEnd>slot ? barOf(rangeEnd):meterDialog.first
        const face=b.face===undefined || b.face===null ? "":b.face ? " als "+b.face:" frei"
        meterField.text=input || base+(!b.classic && b.denominator>=8 && b.groups.length>1 ? " "+b.groups.map(g=>g*b.denominator/root.whole).join("+"):"")+face
        return true
    }
    Popup {
        onAboutToShow: root.wax(meterDialog)
        onAboutToHide: root.wane(meterDialog)
        id: meterDialog
        readonly property int unit: proposal.bar && proposal.bar.denominator===16 ? root.whole/16:root.whole/8
        objectName:"meterDialog"
        property int first:0
        property int last:0
        property var proposal: ({})
        width:420; height:several && !alone ? 454:414
        // Von Hand gewählt, sonst entscheidet, was die Noten zulassen.
        property var wish:null
        property bool flow:false
        // Gilt nur für die gewählte Zeile, die Taktstriche bleiben gemeinsam.
        property bool alone:false
        readonly property bool several:root.frame.staves.length>1
        x:Math.round((root.width-width)/2); y:Math.min(112,(root.height-height)/2)
        focus:true;modal:true;padding:16
        closePolicy:Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background:Rectangle {radius:14;color:root.surface;border.color:root.separator}
        function request(preview){
            const own={op:"meter",text:meterField.text,first:first,last:last,preview:preview}
            return alone ? Object.assign(own,{alone:root.staff}):Object.assign(own,{flow:flow})
        }
        function validate(){
            const ask=()=>JSON.parse(velinBridge.request(JSON.stringify(request(true))))
            flow=wish===true && !alone
            let answer=ask()
            if(answer.error && wish===null && !alone){
                flow=true
                const other=ask()
                if(other.error)flow=false
                else answer=other
            }
            proposal=answer
        }
        // Aus der Palette gleich setzen: bis zum nächsten Wechsel oder für die
        // Auswahl. Passt der Inhalt so nicht, fragt das Fenster nach.
        function take(text){
            if(!root.prepareMeter(text))return
            if(root.rangeEnd<=root.slot){
                const bars=root.stateData.bars, same=b=>b.numerator===bars[first].numerator && b.denominator===bars[first].denominator
                while(last+1<bars.length && same(bars[last+1]))++last
            }
            validate()
            if(proposal.bar)apply();else open()
        }
        function apply(){
            if(!proposal.bar)return
            if(root.send(request(false)))close()
        }
        onOpened: {validate();meterField.forceActiveFocus();meterField.selectAll()}
        onClosed: area.forceActiveFocus()
        contentItem:Column {
            spacing:10
            Text {text:root.fill(qsTr("Taktart   ·   %1"),root.barSpan(meterDialog.first,meterDialog.last));color:root.ink;font.pixelSize:15;font.weight:Font.DemiBold}
            TextInput {
                id:meterField;objectName:"meterField"
                Accessible.name:qsTr("Taktart und Zählgruppen")
                font.pixelSize:17;color:root.ink;maximumLength:40
                width:388;height:36;leftPadding:10;clip:true;selectByMouse:true
                verticalAlignment:TextInput.AlignVCenter
                Rectangle {z:-1;anchors.fill:parent;radius:8;color:root.paper;border.color:root.muted}
                onTextChanged:if(meterDialog.opened)meterDialog.validate()
                onAccepted:meterDialog.apply()
            }
            Row {
                spacing:2
                Repeater {
                    model:["2/4","3/4","4/4","5/4","6/8","7/8","12/8","C","C|"]
                    delegate:Tool {
                        required property string modelData
                        text:modelData;width:41;chosen:meterField.text.split(" ")[0]===modelData
                        onClicked:{meterField.text=modelData;meterField.forceActiveFocus()}
                    }
                }
            }
            Row {
                spacing:2
                Repeater {
                    // Mensurzeichen ändern nur das Bild, gezählt wird wie eingegeben.
                    model:[["","—",qsTr("Taktart in Zahlen")],["o","\ue911",qsTr("Perfektes Tempus")],["o.","\ue910",qsTr("Perfektes Tempus, perfekte Prolation")],["c","\ue915",qsTr("Imperfektes Tempus")],["c.","\ue914",qsTr("Imperfektes Tempus, perfekte Prolation")],["o|","\ue912",qsTr("Perfektes Tempus, halbiert")],["c|","\ue918",qsTr("Imperfektes Tempus, halbiert")],["ɔ","\ue916",qsTr("Umgekehrter Halbkreis")],["ɔ|","\ue919",qsTr("Umgekehrter Halbkreis, halbiert")]]
                    delegate:Tool {
                        required property var modelData
                        readonly property string sign:(meterField.text.split(" als ")[1] || "").trim()
                        objectName:"mensur-"+modelData[0]
                        music:modelData[0]!=="";glyph:22
                        text:modelData[1];hint:modelData[2];width:41;chosen:sign===modelData[0]
                        onClicked:{
                            const base=meterField.text.split(" als ")[0].trim() || (b=>b.numerator+"/"+b.denominator)(root.stateData.bars[meterDialog.first])
                            meterField.text=base+(modelData[0] ? " als "+modelData[0]:"")
                            meterField.forceActiveFocus()
                        }
                    }
                }
            }
            Row {
                spacing:4
                Tool {text:qsTr("Nur hier");chosen:meterDialog.last===meterDialog.first;onClicked:{meterDialog.first=root.barOf(root.slot);meterDialog.last=meterDialog.first;meterDialog.validate()}}
                Tool {text:qsTr("Bis zum Ende");chosen:meterDialog.first!==0 && meterDialog.last===root.stateData.bars.length-1;onClicked:{meterDialog.first=root.barOf(root.slot);meterDialog.last=root.stateData.bars.length-1;meterDialog.validate()}}
                Tool {text:qsTr("Alle Takte");chosen:meterDialog.first===0 && meterDialog.last===root.stateData.bars.length-1;onClicked:{meterDialog.first=0;meterDialog.last=root.stateData.bars.length-1;meterDialog.validate()}}
            }
            Row {
                spacing:4; visible:meterDialog.several
                Tool {objectName:"meterAll";text:qsTr("Alle Zeilen");chosen:!meterDialog.alone;onClicked:{meterDialog.alone=false;meterDialog.validate()}}
                Tool {objectName:"meterAlone";text:root.fill(qsTr("Nur %1"),root.lineName(root.staff));hint:qsTr("Eigene Taktart zwischen denselben Taktstrichen");chosen:meterDialog.alone;onClicked:{meterDialog.alone=true;meterDialog.validate()}}
            }
            Row {
                spacing:4; visible:!meterDialog.alone
                Tool {objectName:"meterKeep";text:qsTr("Noten im Takt lassen");chosen:!meterDialog.flow;onClicked:{meterDialog.wish=false;meterDialog.validate()}}
                Tool {objectName:"meterFlow";text:qsTr("Noten weiterlaufen lassen");chosen:meterDialog.flow;onClicked:{meterDialog.wish=true;meterDialog.validate()}}
            }
            Row {
                spacing:4;height:22
                Repeater {
                    model:meterDialog.proposal.bar ? meterDialog.proposal.bar.groups:[]
                    delegate:Rectangle {
                        required property int modelData
                        width:Math.max(14,modelData*224/root.whole);height:22;radius:5;color:root.ink
                        Text {anchors.centerIn:parent;text:parent.modelData/meterDialog.unit;color:root.surface;font.pixelSize:12}
                    }
                }
            }
            Text {
                width:388;height:56;wrapMode:Text.Wrap;color:root.muted;font.pixelSize:12
                text:qsTr(meterDialog.proposal.error || "") || (meterDialog.alone ? qsTr("Die Zeile zählt selbst, die Taktstriche bleiben gemeinsam. Dieselbe Taktart wie die anderen löst sie wieder."):meterDialog.flow ? root.fill(qsTr("Alles bleibt zur selben Zeit. Was über einen Taktstrich ragt, wird gebunden, der letzte Takt mit Pausen gefüllt. Neue Takte: %1."),meterDialog.proposal.changed):root.fill(qsTr("%1 Takte ändern sich. Die Taktzahl bleibt erhalten.%2 Die Balkengruppen stehen in %3. Beispiel für eigene Gruppen: 7/8 2+2+3."),meterDialog.proposal.changed,(meterDialog.proposal.released ? root.fill(qsTr(" Haltebögen am Taktstrich werden gelöst: %1."),meterDialog.proposal.released):""),(meterDialog.unit===root.whole/16 ? qsTr("Sechzehnteln"):qsTr("Achteln"))))
            }
            Row {
                spacing:4
                Tool {text:qsTr("Abbrechen");onClicked:meterDialog.close()}
                Tool {text:qsTr("Übernehmen");primary:true;enabled:!!meterDialog.proposal.bar;onClicked:meterDialog.apply()}
            }
        }
    }
    function keyName(bar) { const b=stateData.bars[bar];return b ? b.key_names && b.key_names[staff] || b.key_name:"" }
    function editKey(input){ if(prepareKey(input))keyDialog.open() }
    function prepareKey(input){
        const bars=stateData.bars, here=barOf(slot)
        if(!bars.length || proof)return false
        keyDialog.first=rangeEnd>slot || here>0 ? here:0
        keyDialog.last=rangeEnd>slot ? barOf(rangeEnd):keyDialog.untilChange(keyDialog.first)
        keyDialog.keep=true
        // Steht hier schon eine eigene Tonart, betrifft die Änderung wieder nur sie.
        const names=bars[here].key_names
        keyDialog.only=names && names.filter(n=>n===names[staff]).length<=names.length/2 ? keyDialog.ownLines:null
        keyDialog.minor=/moll|minor/i.test(input || keyName(here))
        keyField.text=qsTr((input || keyName(here)).replace(/^(.)(.*)-dur$/,(all,a,b)=>a.toUpperCase()+b+"-Dur").replace(/-moll$/,"-Moll"))
        return true
    }
    Popup {
        onAboutToShow: root.wax(keyDialog)
        onAboutToHide: root.wane(keyDialog)
        id:keyDialog
        objectName:"keyDialog"
        property int first:0
        property int last:0
        property bool keep:true
        property bool minor:false
        property string direction:"near"
        /// Zeilen der eigenen Tonart, sonst gilt sie für alle.
        property var only:null
        property var proposal:({})
        readonly property var majors:qsTr("Ces Ges Des As Es B F C G D A E H Fis Cis").split(" ")
        readonly property var minors:qsTr("as es b f c g d a e h fis cis gis dis ais").split(" ")
        width:420;height:root.frame.staves.length>1 ? 404:364
        x:Math.round((root.width-width)/2); y:Math.min(112,(root.height-height)/2)
        focus:true;modal:true;padding:16
        closePolicy:Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background:Rectangle {radius:14;color:root.surface;border.color:root.separator}
        function untilChange(from){
            const bars=root.stateData.bars, name=root.keyName(from)
            let end=from
            while(end+1<bars.length && root.keyName(end+1)===name)++end
            return end
        }
        readonly property var ownLines:{const s=root.frame.staves[root.staff];return s ? [root.staff-s.part,root.staff-s.part+s.parts-1]:[0,0]}
        function scope(own){only=own;validate();keyField.forceActiveFocus()}
        function request(preview){
            return Object.assign({op:"key",text:keyField.text,first:first,last:last,notes:keep ? "keep":direction,preview:preview},only ? {staff:only[0],to:only[1]}:{})
        }
        function validate(){proposal=JSON.parse(velinBridge.request(JSON.stringify(request(true))))}
        function range(from,to){first=from;last=to;validate();keyField.forceActiveFocus()}
        // Aus der Palette gleich setzen, die Noten bleiben stehen.
        function take(name){if(root.prepareKey(name)){validate();apply()}}
        function move(value){keep=value==="keep";if(!keep)direction=value;validate();keyField.forceActiveFocus()}
        function pick(index){keyField.text=(minor ? root.fill(qsTr("%1-Moll"),minors[index]):root.fill(qsTr("%1-Dur"),majors[index]));keyField.forceActiveFocus()}
        function shift(by){
            const now=proposal.error ? 0:proposal.fifths
            pick(Math.max(0,Math.min(14,now+by+7)))
        }
        function apply(){
            if(!proposal.name)return
            if(!proposal.changed){close();return}
            if(root.send(request(false)))close()
        }
        onOpened:{validate();keyField.forceActiveFocus();keyField.selectAll()}
        onClosed:area.forceActiveFocus()
        contentItem:Column {
            spacing:10
            Text {text:root.fill(qsTr("Tonart   ·   %1"),root.barSpan(keyDialog.first,keyDialog.last));color:root.ink;font.pixelSize:15;font.weight:Font.DemiBold}
            Row {
                spacing:8
                TextInput {
                    id:keyField;objectName:"keyField"
                    Accessible.name:qsTr("Tonart")
                    font.pixelSize:17;color:root.ink;maximumLength:60
                    width:260;height:36;leftPadding:10;clip:true;selectByMouse:true
                    verticalAlignment:TextInput.AlignVCenter
                    Rectangle {z:-1;anchors.fill:parent;radius:8;color:root.paper;border.color:root.muted}
                    onTextChanged:if(keyDialog.opened)keyDialog.validate()
                    onAccepted:keyDialog.apply()
                    Keys.onUpPressed:keyDialog.shift(1)
                    Keys.onDownPressed:keyDialog.shift(-1)
                }
                Tool {y:2;text:qsTr("Dur");chosen:!keyDialog.minor;onClicked:{const n=keyDialog.proposal.fifths || 0;keyDialog.minor=false;keyDialog.pick(n+7)}}
                Tool {y:2;text:qsTr("Moll");chosen:keyDialog.minor;onClicked:{const n=keyDialog.proposal.fifths || 0;keyDialog.minor=true;keyDialog.pick(n+7)}}
            }
            Grid {
                columns:8;spacing:2
                Repeater {
                    model:15
                    delegate:Tool {
                        required property int index
                        readonly property int count:Math.abs(index-7)
                        width:46;text:(keyDialog.minor ? keyDialog.minors:keyDialog.majors)[index]
                        hint:text+(keyDialog.minor ? qsTr("-Moll"):qsTr("-Dur"))+"   ·   "+(count ? count+(index>7 ? " ♯":" ♭"):qsTr("ohne Vorzeichen"))
                        chosen:!keyDialog.proposal.error && qsTr(keyDialog.proposal.name || "")===text+(keyDialog.minor ? qsTr("-Moll"):qsTr("-Dur"))
                        onClicked:keyDialog.pick(index)
                    }
                }
            }
            Row {
                spacing:4
                Tool {text:qsTr("Bis zum Wechsel");hint:qsTr("Ab hier bis zum nächsten Tonartwechsel");chosen:!keyAll.chosen && keyDialog.last<root.stateData.bars.length-1 && keyDialog.last===keyDialog.untilChange(keyDialog.first);onClicked:{const b=root.barOf(root.slot);keyDialog.range(b,keyDialog.untilChange(b))}}
                Tool {text:qsTr("Bis zum Ende");onClicked:keyDialog.range(root.barOf(root.slot),root.stateData.bars.length-1);chosen:!keyAll.chosen && !!root.stateData.bars.length && keyDialog.last===root.stateData.bars.length-1}
                Tool {id:keyAll;text:qsTr("Alle Takte");onClicked:keyDialog.range(0,root.stateData.bars.length-1);chosen:keyDialog.first===0 && keyDialog.last===root.stateData.bars.length-1}
            }
            Row {
                visible:root.frame.staves.length>1
                spacing:4
                Tool {objectName:"keyEverywhere";text:qsTr("Alle Zeilen");hint:qsTr("Die Tonart gilt für das ganze Ensemble");chosen:!keyDialog.only;onClicked:keyDialog.scope(null)}
                Tool {objectName:"keyLocal";readonly property var own:root.frame.staves[root.staff] || ({name:""});text:root.fill(qsTr("Nur %1"),(own.name || qsTr("dieses Instrument")));hint:qsTr("Eigene Tonart, alle anderen behalten ihre");chosen:!!keyDialog.only && keyDialog.only[0]===keyDialog.ownLines[0] && keyDialog.only[1]===keyDialog.ownLines[1];onClicked:keyDialog.scope(keyDialog.ownLines)}
                Tool {visible:keyDialog.ownLines[0]!==keyDialog.ownLines[1];text:qsTr("Nur diese Zeile");hint:qsTr("Etwa für zwei Tonarten am Klavier");chosen:!!keyDialog.only && keyDialog.only[0]===keyDialog.only[1];onClicked:keyDialog.scope([root.staff,root.staff])}
            }
            Row {
                spacing:4
                Tool {text:qsTr("Klang bleibt");hint:qsTr("Nur die Vorzeichnung ändern");chosen:keyDialog.keep;onClicked:keyDialog.move("keep")}
                Tool {objectName:"keyMove";text:qsTr("Noten mitnehmen");hint:qsTr("In die neue Tonart transponieren, kürzester Weg");chosen:!keyDialog.keep && keyDialog.direction==="near";onClicked:keyDialog.move("near")}
                Tool {text:"↑";hint:qsTr("Aufwärts transponieren");chosen:!keyDialog.keep && keyDialog.direction==="up";onClicked:keyDialog.move("up")}
                Tool {text:"↓";hint:qsTr("Abwärts transponieren");chosen:!keyDialog.keep && keyDialog.direction==="down";onClicked:keyDialog.move("down")}
            }
            Text {
                objectName:"keyDetail"
                width:388;height:52;wrapMode:Text.Wrap;elide:Text.ElideRight;color:keyDialog.proposal.error ? root.ink:root.muted;font.pixelSize:13
                text:{
                    const p=keyDialog.proposal
                    if(p.error)return qsTr(p.error)
                    if(!p.name)return ""
                    if(!p.changed)return root.fill(qsTr("Hier gilt bereits %1."),qsTr(p.name))
                    const signs=p.own ? qsTr("nach dieser Reihenfolge"):p.fifths===0 ? qsTr("ohne Vorzeichen"):Math.abs(p.fifths)+(p.fifths>0 ? " ♯":" ♭")
                    return qsTr(p.from || "")+"   →   "+qsTr(p.name)+", "+signs+"\n"+(keyDialog.keep ? qsTr("Alle Töne klingen wie bisher."):p.heads===1 ? qsTr("1 Ton wandert mit."):root.fill(qsTr("%1 Töne wandern mit."),p.heads))
                }
            }
            Row {
                spacing:4
                Tool {text:qsTr("Abbrechen");onClicked:keyDialog.close()}
                Tool {text:qsTr("Übernehmen");primary:true;enabled:!!keyDialog.proposal.name;onClicked:keyDialog.apply()}
            }
        }
    }
    function editTranspose() {
        if(proof)return
        if(!selected && !many){fail(qsTr("Wähle zuerst eine Note oder einen Bereich."));return}
        writing=false
        transposeDialog.open()
    }
    Popup {
        onAboutToShow: root.wax(transposeDialog)
        onAboutToHide: root.wane(transposeDialog)
        id: transposeDialog
        objectName: "transposeDialog"
        property int first: 0
        property int last: 0
        property int number: 2
        property string quality: "major"
        property bool down: false
        property bool diatonic: false
        property string spelling: "interval"
        property bool symbols: true
        property var proposal: ({})
        readonly property bool valid: !!proposal.token
        readonly property var qualities: [1,4,5,8].includes(number)
            ? (number===1 ? ["augmented"]:["diminished","perfect","augmented"]) : ["diminished","minor","major","augmented"]
        readonly property var labels: ({diminished:qsTr("vermindert"),minor:qsTr("klein"),perfect:qsTr("rein"),major:qsTr("groß"),augmented:qsTr("übermäßig")})
        readonly property var spellings: ["interval","simple","sharps","flats"]
        width:420; height:396
        x:Math.round((root.width-width)/2); y:Math.min(112,Math.round((root.height-height)/2))
        focus:true;modal:true;padding:16
        closePolicy:Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background:Rectangle {radius:14;color:root.surface;border.color:root.separator}
        function request(preview){
            const own=root.many ? root.lanes(true)[0] || {}:{staff:root.staff,voice:root.voice,slot:first,last:last}
            return {op:"transpose",staff:own.staff,voice:own.voice,slot:own.slot,last:own.last,number:number,quality:quality,
                down:down,diatonic:diatonic,spelling:spelling,symbols:symbols,preview:preview,token:proposal.token || ""}
        }
        function validate(){proposal=JSON.parse(velinBridge.request(JSON.stringify(request(true))))}
        function choose(n){
            if(n===1 && diatonic)return
            number=n
            if(!["minor","major"].includes(quality) || !qualities.includes(quality))quality=n===1 ? "augmented":[4,5,8].includes(n) ? "perfect":"major"
            validate()
        }
        function shiftQuality(by){
            if(diatonic)return
            quality=qualities[Math.max(0,Math.min(qualities.length-1,qualities.indexOf(quality)+by))]
            validate()
        }
        function direct(value){down=value;validate()}
        function setDiatonic(value){
            diatonic=value
            if(value && number===1)choose(2)
            else validate()
        }
        function spell(value){if(!diatonic){spelling=value;validate()}}
        function apply(){
            if(!valid)return
            const range=root.rangeEnd
            const moved=(down ? -1:1)*(number-1)
            if(root.many){
                const wish=request(false)
                if(root.sendAll(root.lanes(true).map(l=>Object.assign({},wish,l))))close()
                else proposal={error:root.warning}
                return
            }
            if(root.send(request(false))){
                root.rangeEnd=range
                root.step+=moved
                close()
            } else proposal={error:root.warning}
        }
        onOpened:{
            first=root.slot
            last=Math.max(root.slot,root.rangeEnd)
            validate()
            transposeKeys.forceActiveFocus()
        }
        onClosed:area.forceActiveFocus()
        contentItem:Column {
            id:transposeKeys
            focus:true
            spacing:8
            Keys.onPressed:function(event){
                const d=transposeDialog
                if(event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier))return
                if(event.key===Qt.Key_Up || event.key===Qt.Key_Down)d.direct(event.key===Qt.Key_Down)
                else if(event.key===Qt.Key_Left || event.key===Qt.Key_Right)d.shiftQuality(event.key===Qt.Key_Left ? -1:1)
                else if(event.key>=Qt.Key_1 && event.key<=Qt.Key_8)d.choose(event.key-Qt.Key_0)
                else if(event.key===Qt.Key_T)d.setDiatonic(!d.diatonic)
                else if(event.key===Qt.Key_S)d.spell(d.spellings[(d.spellings.indexOf(d.spelling)+1)%4])
                else if(event.key===Qt.Key_Return || event.key===Qt.Key_Enter){if(!event.isAutoRepeat)d.apply()}
                else return
                event.accepted=true
            }
            Text {
                text:root.fill(qsTr("Transponieren   ·   %1   ·   %2"),root.barSpan(root.barOf(transposeDialog.first),root.barOf(transposeDialog.last)),root.lineName(root.staff))
                color:root.ink;font.pixelSize:15;font.weight:Font.DemiBold
            }
            Row {
                spacing:4
                Tool {text:qsTr("↑ Aufwärts");chosen:!transposeDialog.down;onClicked:transposeDialog.direct(false)}
                Tool {text:qsTr("↓ Abwärts");chosen:transposeDialog.down;onClicked:transposeDialog.direct(true)}
                Divider {}
                Tool {text:qsTr("Genau");hint:qsTr("Festes Intervall");chosen:!transposeDialog.diatonic;onClicked:transposeDialog.setDiatonic(false)}
                Tool {text:qsTr("Tonstufen");hint:qsTr("Innerhalb der Vorzeichnung (T)");chosen:transposeDialog.diatonic;onClicked:transposeDialog.setDiatonic(true)}
            }
            Row {
                spacing:4
                Repeater {
                    model:[qsTr("Prime"),qsTr("Sekunde"),qsTr("Terz"),qsTr("Quarte"),qsTr("Quinte"),qsTr("Sexte"),qsTr("Septime"),qsTr("Oktave")]
                    delegate:Tool {
                        required property int index
                        required property string modelData
                        width:45;text:index+1;hint:modelData+" ("+(index+1)+")"
                        enabled:index>0 || !transposeDialog.diatonic
                        chosen:transposeDialog.number===index+1
                        onClicked:transposeDialog.choose(index+1)
                    }
                }
            }
            Row {
                spacing:4;height:32
                enabled:!transposeDialog.diatonic
                Repeater {
                    model:transposeDialog.qualities
                    delegate:Tool {
                        required property string modelData
                        text:transposeDialog.labels[modelData]
                        chosen:enabled && transposeDialog.quality===modelData
                        onClicked:{transposeDialog.quality=modelData;transposeDialog.validate()}
                    }
                }
            }
            Row {
                spacing:4
                enabled:!transposeDialog.diatonic
                Repeater {
                    model:[qsTr("Wie Intervall"),qsTr("Einfach"),qsTr("Mit ♯"),qsTr("Mit ♭")]
                    delegate:Tool {
                        required property int index
                        required property string modelData
                        text:modelData
                        hint:[qsTr("Tonnamen folgen dem Intervall (S)"),qsTr("Möglichst wenige Vorzeichen (S)"),qsTr("Kreuze bevorzugen (S)"),qsTr("Be bevorzugen (S)")][index]
                        chosen:enabled && transposeDialog.spelling===transposeDialog.spellings[index]
                        onClicked:transposeDialog.spell(transposeDialog.spellings[index])
                    }
                }
            }
            Rectangle {
                width:388;height:112;radius:8;color:root.paper;border.color:root.separator
                Accessible.role:Accessible.StaticText
                Accessible.name:transposeTitle.text+". "+transposeDetail.text
                Column {
                    x:12;y:10;spacing:6
                    Text {
                        id:transposeTitle
                        width:364;elide:Text.ElideRight;color:root.ink;font.pixelSize:14;font.weight:Font.DemiBold
                        text:(transposeDialog.valid ? "":qsTr("Nicht möglich   ·   "))+qsTr(transposeDialog.proposal.name || "Auswahl prüfen")
                    }
                    Text {
                        id:transposeDetail
                        objectName:"transposeDetail"
                        width:364;height:66;wrapMode:Text.Wrap;elide:Text.ElideRight;color:transposeDialog.valid ? root.ink:root.muted;font.pixelSize:13
                        text:{
                            const p=transposeDialog.proposal
                            if(p.error)return qsTr(p.error)
                            if(p.problem)return (p.problem.bar ? root.barTitle(p.problem.bar-1)+": ":"")+qsTr(p.problem.cause)+"\n"+qsTr(p.problem.remedy)
                            if(!p.examples)return ""
                            const count=p.heads+(p.heads===1 ? qsTr(" Ton ändert sich"):qsTr(" Töne ändern sich"))
                            const rests=p.rests ? ", "+p.rests+(p.rests===1 ? qsTr(" Pause bleibt"):qsTr(" Pausen bleiben")):""
                            return p.examples.map(e=>root.barTitle(e.bar-1)+":   "+e.before+"   →   "+e.after).join("\n")+"\n"+count+rests+"."
                        }
                    }
                }
            }
            Text {
                text:qsTr("↑ ↓ Richtung   ·   1–8 Intervall   ·   ← → Qualität   ·   Eingabe übernimmt")
                color:root.muted;font.pixelSize:11
            }
            Row {
                spacing:4
                Tool {text:qsTr("Abbrechen");Keys.onReturnPressed:transposeDialog.close();Keys.onEnterPressed:transposeDialog.close();onClicked:transposeDialog.close()}
                Tool {objectName:"transposeApply";text:qsTr("Übernehmen");primary:true;enabled:transposeDialog.valid;onClicked:transposeDialog.apply()}
                Tool {objectName:"transposeSymbols";visible:(transposeDialog.proposal.symbols || 0)>0;text:root.fill(qsTr("%1Akkordsymbole und Griffe"),(transposeDialog.symbols ? "✓ ":""));hint:transposeDialog.symbols ? qsTr("Sie wandern mit"):qsTr("Sie bleiben stehen");chosen:false;onClicked:transposeDialog.symbols=!transposeDialog.symbols}
            }
        }
    }
    Popup {
        onAboutToShow: root.wax(recoveryDialog)
        onAboutToHide: root.wane(recoveryDialog)
        id: recoveryDialog
        objectName: "recoveryDialog"
        width:420; height:264
        x:Math.round((root.width-width)/2); y:112
        focus:true; modal:true; padding:16
        closePolicy:Popup.CloseOnEscape
        background:Rectangle {radius:14;color:root.surface;border.color:root.separator}
        property var entries: []
        property int index: 0
        readonly property var entry: entries[index] || ({})
        function show(reply){
            entries=reply.recoveries || []
            index=Math.min(index,Math.max(0,entries.length-1))
            if(entries.length)open()
            else close()
        }
        function offer(asked){
            index=0
            const reply=JSON.parse(velinBridge.request('{"op":"recoveries"}'))
            show(reply)
            if(reply.error)root.warning=reply.error
            else if(asked && !entries.length)root.warning=qsTr("Es gibt keine ungespeicherten Sicherungen.")
        }
        function restore(){
            if(entry.error || !root.send({op:"recover",id:entry.id}))return
            close()
            root.resetPosition()
            root.warning=qsTr("Als Kopie wiederhergestellt. Speichere sie unter einem neuen Namen.")
        }
        function original(){
            if(!root.send({op:"open",path:entry.original}))return
            close()
            root.resetPosition()
            root.warning=qsTr("Original geöffnet. Die Sicherung bleibt erhalten.")
        }
        function forget(){
            const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"forget",id:entry.id})))
            if(reply.error)root.warning=reply.error
            else show(reply)
        }
        onOpened:{root.warning="";(entry.error ? recoveryLater:recoveryRestore).forceActiveFocus()}
        onClosed:area.forceActiveFocus()
        contentItem:Column {
            spacing:10
            Text {text:qsTr("Ungespeicherte Arbeit gefunden");color:root.ink;font.pixelSize:15;font.weight:Font.DemiBold}
            Rectangle {
                width:388;height:108;radius:8;color:root.paper;border.color:root.separator
                Accessible.role:Accessible.StaticText
                Accessible.name:recoveryTitle.text+". "+recoveryDetail.text
                Column {
                    x:12;y:10;spacing:6
                    Text {
                        id:recoveryTitle
                        width:364;elide:Text.ElideMiddle;color:root.ink;font.pixelSize:14;font.weight:Font.DemiBold
                        text:recoveryDialog.entry.file || recoveryDialog.entry.title || qsTr("Unlesbare Sicherung")
                    }
                    Text {
                        id:recoveryDetail
                        objectName:"recoveryDetail"
                        width:364;height:64;wrapMode:Text.Wrap;elide:Text.ElideRight;color:root.ink;font.pixelSize:13
                        text:{
                            const e=recoveryDialog.entry
                            const lines=[e.time ? root.fill(qsTr("%1 Uhr"),new Date(e.time).toLocaleString(Qt.locale(qsTr("de")),qsTr("d. MMMM yyyy, HH:mm"))):qsTr("Zeitpunkt unbekannt")]
                            if(e.error)lines.push(e.error)
                            else {
                                lines.push(e.changes+(e.changes===1 ? qsTr(" Änderung"):qsTr(" Änderungen"))+(e.file ? qsTr(" seit dem letzten Speichern"):qsTr(", noch nie gespeichert")))
                                if(e.damaged)lines.push(root.fill(qsTr("Ab Block %1 beschädigt, der Stand davor ist vollständig."),e.damaged))
                            }
                            return lines.join("\n")
                        }
                    }
                }
            }
            Text {
                width:388;wrapMode:Text.Wrap;color:root.muted;font.pixelSize:12
                text:qsTr(root.warning) || qsTr("Die Sicherung öffnet sich als Kopie. Deine Originaldatei bleibt unverändert.")
            }
            Row {
                spacing:4
                Tool {id:recoveryRestore;objectName:"recoveryRestore";text:qsTr("Kopie öffnen");primary:true;enabled:!recoveryDialog.entry.error;Keys.onReturnPressed:recoveryDialog.restore();Keys.onEnterPressed:recoveryDialog.restore();onClicked:recoveryDialog.restore()}
                Tool {visible:!!recoveryDialog.entry.original;text:qsTr("Original");hint:qsTr("Zuletzt gespeicherte Datei öffnen, Sicherung behalten");onClicked:recoveryDialog.original()}
                Tool {id:recoveryLater;text:qsTr("Später");hint:qsTr("Sicherung behalten (Esc)");onClicked:recoveryDialog.close()}
                Tool {objectName:"recoveryForget";sign:"trash"; both:true; text:qsTr("Löschen");hint:qsTr("Diese Sicherung endgültig löschen");onClicked:recoveryForgetDialog.open()}
                Tool {visible:recoveryDialog.entries.length>1;text:(recoveryDialog.index+1)+" / "+recoveryDialog.entries.length+"  ›";hint:qsTr("Nächste Sicherung");onClicked:recoveryDialog.index=(recoveryDialog.index+1)%recoveryDialog.entries.length}
            }
        }
    }
    MessageDialog {
        id: recoveryForgetDialog
        title: qsTr("Sicherung löschen?")
        text: qsTr("Diese ungespeicherten Änderungen lassen sich danach nicht mehr wiederherstellen.")
        buttons: MessageDialog.Discard | MessageDialog.Cancel
        onButtonClicked: function(button, role) { if (button === MessageDialog.Discard) recoveryDialog.forget() }
    }
    function command(text) {
        if(velinBridge.language==="en")text=Acts.german(text)
        text=text.replace(/^\s*(übemarke|probenmarke)(?=\s+\S)/i,"marke")
        const input=text.trim().toLowerCase()
        if(input==="limiter"){
            commands.close()
            mixerOpen=true
            const master=strips.findIndex(strip=>strip.kind==="master")
            if(master>=0)openRack(master)
            return
        }
        if(input==="mischer" || input==="mixer"){
            commands.close()
            root.mixerOpen=!root.mixerOpen
            return
        }
        if(/^(mischer|mixer) +(ablösen|fenster|andocken)$/.test(input)){
            commands.close()
            mixerApart=!input.endsWith("andocken")
            mixerOpen=true
            return
        }
        const changing=/^instrument(?:en)?wechsel(?: +(.+))?$/i.exec(text.trim())
        if(changing){
            const wanted=changing[1] ? catalog(changing[1]).found[0]:null
            if(changing[1] && !wanted){fail(qsTr("Kein passendes Instrument gefunden."));return}
            if(wanted && !send({op:"switch",staff:staff,slot:slot,profile:wanted.id}))return
            commands.close()
            if(!wanted)Qt.callLater(switchPanel.open)
            return
        }
        const tuned=/^stimmung(?: +(\d{3}(?:[.,]\d)?)(?: *hz)?)?(?: +(.+))?$/.exec(input)
        if(tuned){
            const own=tuned[2] ? temperaments.find(t=>means(t[1],tuned[2]) || t[1].toLowerCase().startsWith(tuned[2])):null
            const other=tuned[2] && !own ? tuningsFor(tuned[2])[0]:null
            if(tuned[2] && !own && !other){warning=root.fill(qsTr("Diese Stimmung kenne ich nicht: %1"),tuned[2]);return}
            if((tuned[1] || own || other) && !tune(Object.assign({},tuned[1] ? {reference:Math.round(parseFloat(tuned[1].replace(",","."))*10)}:{},own ? {temperament:own[0]}:other ? (other.id ? {preset:other.id}:{own:other.cents}):{})))return
            commands.close()
            if(!tuned[1] && !own && !other)Qt.callLater(tuningPanel.open)
            return
        }
        const ruled=/^(?:noten)?linien(?: +(\d+))?$/.exec(input)
        if(ruled){
            commands.close()
            Qt.callLater(()=>{if(ruled[1])rulePanel.change({lines:Number(ruled[1])});else rulePanel.open()})
            return
        }
        const shown=/^(?:tabulatur|tab) +(rhythmus|bünde)$/.exec(input) || (strung && input==="rhythmus" ? [input,strung.rhythm ? "bünde":"rhythmus"]:null)
        if(shown){
            if(!strung){fail(qsTr("Wähle zuerst eine Tabulatur."));return}
            commands.close()
            tabRhythm(shown[1]==="rhythmus")
            return
        }
        if(input==="tabulatur" || input==="tab"){
            const at=frame.staves.findIndex(s=>s.instrument===line.instrument && s.tab)
            if(at<0 && !send({op:"ensemble",action:"couple",index:line.instrument,tab:true}))return
            commands.close()
            const own=frame.staves.findIndex(s=>s.instrument===line.instrument && s.tab)
            if(own>=0)selectLine(own)
            return
        }
        if(input==="griff" || input==="griffbild"){
            commands.close()
            Qt.callLater(gripPanel.open)
            return
        }
        const capoed=/^(?:saiten|kapodaster|kapo|capo)(?: +(\d+))?$/.exec(input)
        if(capoed){
            if(!board){fail(qsTr("Dieses Instrument hat kein Griffbrett."));return}
            if(capoed[1] && !send({op:"strings",staff:staff,capo:Number(capoed[1])}))return
            commands.close()
            if(!capoed[1])Qt.callLater(stringPanel.open)
            return
        }
        const cut=input.match(/^ausschnitt(?:\s+(\d+(?:[.,]\d+)?)(?:\s*[x×]\s*(\d+(?:[.,]\d+)?))?)?$/)
        if(cut){commands.close();if(startSnip())sizeSnip(cut[1] ? Number(cut[1].replace(",",".")):0,cut[2] ? Number(cut[2].replace(",",".")):0);return}
        const helped=/^(?:hilfe|\?)(?: +(.+))?$/.exec(input)
        if(helped){commands.close();Qt.callLater(helpDialog.show,helped[1] || "");return}
        if(input==="abbrechen" || input==="export abbrechen"){commands.close();if(exportPanel.phase==="run")exportPanel.cancel();else fail(qsTr("Es läuft kein Export."));return}
        const following=/^bild(?:folge)? +(folgt|läuft mit|mitlaufen|springt|springen|bleibt|steht|aus)$/.exec(input)
        if(following){
            follow=/^(spring)/.test(following[1]) ? "jump":/^(bleibt|steht|aus)/.test(following[1]) ? "off":"glide"
            commands.close()
            warning=root.fill(qsTr("Bild bei der Wiedergabe: %1."),followings.find(f=>f[1]===follow)[0])
            return
        }
        const hop=/^sprung +(sofort|direkt|im takt|takt)$/.exec(input)
        if(hop){
            hopInTime=/takt/.test(hop[1])
            commands.close()
            warning=root.fill(qsTr("Klick beim Abspielen: %1."),hops.find(h=>h[1]===hopInTime)[0])
            return
        }
        if(input==="paletten"){commands.close();palettesOpen=!palettesOpen;return}
        if(input==="tasten"){commands.close();Qt.callLater(keysDialog.open);return}
        if(input==="werkzeuge" || input==="werkzeugleiste"){commands.close();Qt.callLater(toolsDialog.open);return}
        const space=/^arbeitsbereich +(?:(sichern|löschen) +)?(.+)$/i.exec(text.trim())
        if(space){
            const how=(space[1] || "").toLowerCase()
            if(how==="löschen")dropSpace(space[2])
            else if(!(how ? storeSpace(space[2]):useSpace(space[2])))return
            commands.close()
            return
        }
        if(input==="ambitus" || input==="umfang"){commands.close();Qt.callLater(ambitusPanel.open);return}
        if(input==="layout"){commands.close();Qt.callLater(openLayout);return}
        const sparing=/^(?:eine )?seiten? sparen(?: +([0-9]+))?$/.exec(input)
        if(sparing){if(saveSheets(false,Number(sparing[1]) || 0))commands.close();return}
        if(input==="layout für alle"){if(layoutForAll())commands.close();return}
        if(input==="bereinigen"){commands.close();Qt.callLater(cleanPanel.open);return}
        if(input==="übersicht" || input==="seiten"){commands.close();pagesOpen=!pagesOpen;if(pagesOpen && seamless)fail(qsTr("Die Seitenübersicht erscheint in der Seitenansicht."));return}
        if(input==="zeitachse"){commands.close();timeOpen=!timeOpen;return}
        if(input==="fenster"){commands.close();openWindow();return}
        if(input==="braille" || input==="musikbraille" || input==="braillezeile"){commands.close();openBraille();return}
        if(/^(teilen|freigabe|freigabekopie)$/.test(input)){commands.close();Qt.callLater(sharePanel.open);return}
        if(/^(slash|schlag|schrägstrich)$/.test(input)){commands.close();strum();return}
        if(input==="schreibweise"){commands.close();chordWaysOpen=true;propertiesOpen=true;return}
        if(/^(erweiterungen|plugins?)$/.test(input)){commands.close();Qt.callLater(extensionPanel.open);return}
        const extending=/^erweiterung (\S+) (\S+)$/.exec(input)
        if(extending){commands.close();extend(extending[1],extending[2]);return}
        if(/^(abhören|umschrift|transkription)$/.test(input)){commands.close();Qt.callLater(hearDialog.open);return}
        if(input==="klavier"){commands.close();pianoOpen=!pianoOpen;if(pianoOpen && kit)fail(qsTr("Das Klavier erscheint bei Zeilen mit Tonhöhen."));return}
        if(input==="einstellungen"){commands.close();Qt.callLater(settingsDialog.open);return}
        if(input==="pads" || input==="set"){
            if(!kit){fail(qsTr("Wähle zuerst eine Schlagzeugzeile."));return}
            commands.close()
            if(input==="set")Qt.callLater(kitDialog.open)
            else padsOpen=!padsOpen
            return
        }
        if(input.startsWith("schlüssel")){
            if(setClef(input.slice(9)))commands.close()
            return
        }
        const wraps={"umbruch":()=>breakAt("line"),"neue zeile":()=>breakAt("line"),"neue seite":()=>breakAt("page"),"seitenumbruch":()=>breakAt("page"),"zeilen festhalten":()=>send({op:"lock",on:true}),"umbrüche freigeben":()=>send({op:"lock",on:false})}
        if(wraps[input]){
            if(wraps[input]())commands.close()
            return
        }
        if(input==="bild"){commands.close();Qt.callLater(picturePicker.show,false);return}
        const framed=text.trim().match(/^(rahmen|textblock|lücke|satz)(?: +(ende))?(?: +([\s\S]+))?$/i)
        if(framed){
            const kind=framed[1].toLowerCase(), words=framed[3] || "", size=parseFloat(words.replace(",","."))
            const free=kind==="lücke" || kind==="rahmen" && size>0
            const wish=Object.assign({kind:{rahmen:"above",textblock:"text","lücke":"beside"}[kind]},framed[2] ? {end:true}:{},free ? (size>0 ? {size:Math.round(size*100)}:{}):{text:words.replace(/ *\/ */g,"\n")})
            commands.close()
            Qt.callLater(kind==="satz" ? addMovement:addFrame,kind==="satz" ? [framed[2],words].filter(w=>w).join(" "):wish)
            return
        }
        if(input==="drucken"){commands.close();Qt.callLater(printDialog.open);return}
        if(input==="kolumnentitel" || input==="abstände"){commands.close();Qt.callLater(pageDialog.showTab,input==="abstände" ? 1:2);return}
        // Eigener Raum in Linienabständen oder Prozent, ohne Zahl zurück auf üblich.
        const room=input.match(/^(raum vor|raum über|raum oben|raum unter|raum genau|taktbreite)(?: +([+-]?)([0-9]+(?:[.,][0-9])?) *%?)?$/)
        if(room){
            const kind={"raum vor":"note","raum über":"row","raum oben":"over","raum unter":"under","raum genau":"exact",taktbreite:"bar"}[room[1]], value=Math.round(parseFloat((room[3] || "0").replace(",","."))*(kind==="bar" ? 1:100))
            const fresh=!room[3] && ["under","over","exact"].includes(kind)
            const wish=fresh ? (roomOf(kind) ? {to:0}:{by:kind==="exact" ? 1:200}):room[2] ? {by:room[2]==="-" ? -value:value}:{to:kind==="bar" && room[3] ? value-100:value}
            if(makeRoom(kind,wish))commands.close()
            return
        }
        const paging=input.match(/^(notengröße|notenabstand|systemabstand|takte je zeile|rand|papier) +(.+)$/)
        if(paging){
            const names={notengröße:"size",notenabstand:"density",systemabstand:"rowGap","takte je zeile":"bars",rand:"margin",papier:"paper"}, value=paging[2].replace(/ *(%|mm)$/,"")
            const paper=pageDialog.names.find(n=>means(n,value))
            if(send({op:"paging",[names[paging[1]]]:paging[1]==="papier" ? paper || value:paging[1]==="takte je zeile" ? parseInt(value) || 0:parseFloat(value.replace(",",".")) || 0}))commands.close()
            return
        }
        const picks={"akkord wählen":pickChord,"ganzer akkord":pickChord,"ähnliche":pickSimilar,"ausrichten":alignPicked,"alles wählen":selectAll,"filter aus":()=>{skip=[]}}
        if(picks[input]){if(picks[input]()!==false)commands.close();return}
        const windows={angaben:aboutDialog,stimmen:partsDialog,vorlage:templateDialog}
        if(windows[input]){commands.close();Qt.callLater(windows[input].open);return}
        if(input==="stil"){commands.close();Qt.callLater(styleDialog.open);return}
        if(input==="fassungen"){commands.close();if(stateData.path)Qt.callLater(guard,"versions");else fail(qsTr("Speichere die Partitur zuerst."));return}
        if(input==="seite" || input==="seite einrichten"){commands.close();Qt.callLater(pageDialog.open);return}
        const views={fokus:1,druckprobe:2,fortlaufend:3,"fließend":4}
        if(views[input]){viewMode=views[input];commands.close();return}
        if(input==="seiten untereinander" || input==="seiten nebeneinander" || input==="doppelseiten"){viewMode=0;pagesAcross=input==="doppelseiten" ? 2:input.endsWith("nebeneinander") ? 0:1;commands.close();return}
        if(input==="eigenschaften"){commands.close();Qt.callLater(toggleProperties);return}
        if(input==="vollbild"){commands.close();Qt.callLater(toggleFull);return}
        if(/^zoom\b/.test(input)){
            const size=input.slice(4).trim().replace(/ ?%$/,""), kinds={breite:"width",seitenbreite:"width",seite:"page","ganze seite":"page",doppelseite:"spread",alles:"all",partitur:"all","ganze partitur":"all"}
            if(kinds[size])fit(kinds[size])
            else if(/^\d+$/.test(size) && size>=5 && size<=400)zoomAt(size/100,Qt.point(area.width/2,area.height/2))
            else {fail(qsTr("Zum Beispiel: zoom 120, zoom breite, zoom seite, zoom doppelseite oder zoom alles"));return}
            commands.close()
            return
        }
        if(input==="takt teilen" || input==="takte verbinden"){
            if(send(input==="takt teilen" ? {op:"splitbar",slot:slot}:{op:"joinbars",bar:barOf(slot)}))commands.close()
            return
        }
        if(/^taktlänge/.test(input)){
            const size=input.slice(9).trim()
            if(!size){fail(qsTr("Gib die Länge an, zum Beispiel: taktlänge 2/4, oder: taktlänge aus"));return}
            if(send({op:"lasting",bar:barOf(slot),text:size==="aus" ? "":size}))commands.close()
            return
        }
        if(input==="projektordner sichern" || input==="projektordner öffnen"){
            commands.close()
            if(input.endsWith("sichern"))Qt.callLater(projectSave.open)
            else Qt.callLater(guard,"folder")
            return
        }
        if(/^(auftakt|ohne auftakt)/.test(input)){
            const size=input.startsWith("ohne") ? "":input.slice(7).trim()
            if(!size && !input.startsWith("ohne")){fail(qsTr("Gib die Länge an, zum Beispiel: auftakt 1/8"));return}
            if(send({op:"pickup",text:size}))commands.close()
            return
        }
        if(input.startsWith("taktstrich")){
            if(barline(input.slice(10).trim()))commands.close()
            return
        }
        if(/^(enharmonisch|umschreiben)$/.test(input)){
            commands.close()
            nudge(false,true)
            return
        }
        const spelled=input.match(/^(?:umschreiben|enharmonisch) +(b|be|kreuz)$/)
        if(spelled){
            const end=rangeEnd
            if(many){if(sendAll(lanes(true).map(l=>Object.assign({op:"respell",flats:spelled[1]!=="kreuz"},l)),true))commands.close();return}
            if(send({op:"respell",staff:staff,voice:voice,slot:slot,last:Math.max(slot,end),flats:spelled[1]!=="kreuz"})){if(end>slot)rangeEnd=end;commands.close()}
            return
        }
        const act={vereinen:mergeNotes,tauschen:tradeNotes,"alles hören":()=>hearOnly([]),"zeit entfernen":trimTime,wo:tellPlace,ort:tellPlace}[input]
        if(act){commands.close();Qt.callLater(act);return}
        const tool=phraseCommand(input)
        if(tool!==null){
            if(tool)commands.close()
            return
        }
        const again=/^(?:faulenzer|takte? wiederholen)(?: (1|2|4|ein|zwei|vier|aus|weg))?$/.exec(input)
        if(again){
            if(repeatBars({ein:1,zwei:2,vier:4,aus:0,weg:0}[again[1]] ?? Number(again[1] || 1)))commands.close()
            return
        }
        if(input==="einklang" || input==="unison"){
            unison()
            if(!warning)commands.close()
            return
        }
        if(input==="mensurstriche" || input==="mensurstrich"){
            if(send({op:"paging",walls:frame.page.walls ? 0:1}))commands.close()
            return
        }
        if(input==="mensurale köpfe" || input==="mensural"){
            if(send({op:"paging",heads:frame.page.heads===3 ? 0:3}))commands.close()
            return
        }
        if(input==="pause teilen"){
            if(breakRest())commands.close()
            return
        }
        if(transportCommand(input) || recordCommand(input)){
            commands.close()
            return
        }
        const formed=formCommand(input,text.trim())
        if(formed!==null){
            if(formed)commands.close()
            return
        }
        if(input==="symbol" || input==="symbole" || input==="zeichen"){
            commands.close()
            Qt.callLater(symbolPicker.show,null)
            return
        }
        if(/^(linie|textlinie|pfeil)( |$)/.test(input)){
            if(utter(text.trim()))commands.close()
            return
        }
        if(/^(liedtext|silben) +(für )?lilypond$/.test(input)){
            const ranged=rangeEnd>slot
            const reply=JSON.parse(velinBridge.request(JSON.stringify({op:"lilypond",staff:staff,voice:voice,slot:ranged ? slot:0,last:ranged ? rangeEnd:null})))
            commands.close()
            if(reply.text)velinBridge.copyText(reply.text)
            warning=reply.error || qsTr("Liedtext für LilyPond kopiert.")
            return
        }
        const written=text.trim().match(/^(liedtext|akkord|text|stimmentext|systemtext|alle|ausdruck|marke|analyse|stufe|generalbass)(?: +([\s\S]+))?$/i)
        if(written){
            const kind={liedtext:"lyric",akkord:"chord",text:"text",stimmentext:"text",systemtext:"score",alle:"score",ausdruck:"expression",marke:"mark",analyse:"analysis",stufe:"analysis",generalbass:"figures"}[written[1].toLowerCase()]
            if(kind==="mark" && !written[2])toggleMark()
            else if(!written[2]){commands.close();Qt.callLater(root.editText,kind);return}
            else if(kind==="lyric"){if(!send({op:"lyrics",staff:staff,voice:voice,slot:signed ? signed.slot:slot,text:written[2]}))return}
            else if(!inscribe(kind,written[2]))return
            if(kind==="chord")hearChord(markAt("chord"))
            commands.close()
            return
        }
        if(/^akkorde +(hören|stumm|ausschreiben)$/.test(input)){
            if(!send(input.endsWith("ausschreiben") ? {op:"realize",staff:staff,voice:voice,slot:slot}:{op:"listen",on:input.endsWith("hören")}))return
            commands.close()
            return
        }
        if(/^(wiederherst|sicherung)/.test(input)){
            commands.close()
            Qt.callLater(root.guard,"recover")
            return
        }
        if(/^(transpo|intervall)/.test(input)){
            commands.close()
            Qt.callLater(root.editTranspose)
            return
        }
        const swap=input.match(/^stimmen +([1-4]) *(?:und|,|-)? *([1-4])(?: +tauschen)?$/)
        if(swap){
            if(!swapVoices(Number(swap[1]),Number(swap[2])))return
            commands.close()
            return
        }
        if(/^stimme +[1-4]$/.test(input)){
            commands.close()
            root.setVoice(Number(input.slice(-1))-1)
            return
        }
        if(input==="verteilen" || input==="zusammenfassen"){
            commands.close()
            Qt.callLater(root.arrange,input==="zusammenfassen")
            return
        }
        if(input==="partitur" || input==="klingend" || input==="geschrieben"){
            if(!root.look(input==="partitur" ? null:frame.part,input==="geschrieben"))return
            commands.close()
            return
        }
        if(input.startsWith("auszug")){
            const names=partNames(), only=/^(.*?)[\s,]*stimme ([1-4])$/.exec(input.slice(6).trim())
            const wanted=only ? only[1]:input.slice(6).trim()
            const found=wanted ? wanted.split(/\s*[+,]\s*/).map(w=>names.findIndex(n=>w && n.toLowerCase().startsWith(w))):[line.instrument]
            if(found.includes(-1)){warning=root.fill(qsTr("Kein Instrument heißt so. Zum Beispiel: auszug %1"),names[0].toLowerCase());return}
            if(!root.look(only ? {parts:found,voice:Number(only[2])}:found.length>1 ? {parts:found}:found[0],true))return
            commands.close()
            return
        }
        if(input==="besetzung" || input==="instrumente"){
            commands.close()
            Qt.callLater(ensembleDialog.open)
            return
        }
        const named=root.divisions.find(d=>means(d[2],input)), free=input.match(/^([0-9]{1,2}) *: *([0-9]{1,2})$/)
        if(named || free){
            commands.close()
            root.divide(named ? named.slice(0,2):[Number(free[1]),Number(free[2])])
            return
        }
        if(input==="ton allein höher" || input==="ton allein tiefer"){
            commands.close()
            root.partNote(input.endsWith("höher") ? 1:-1)
            return
        }
        if(input==="haltebogen"){
            commands.close()
            root.toggleTie()
            return
        }
        if(input==="tonart" || /^(tonart +)?([a-h](is|es|s)?[ -]+(dur|moll|.*isch)|atonal|frei|ohne vorz.*)/.test(input)){
            commands.close()
            Qt.callLater(function(){root.editKey(input.replace(/^tonart */,""))})
            return
        }
        if(input.includes("/") && !/^(swing|(pre)?bend|bending|vorziehen|dive)\b/.test(input)){
            commands.close()
            Qt.callLater(function(){root.editMeter(input)})
            return
        }
        if(/^\+[0-9]+(?: takte?)?$/.test(input)){
            if(!insertBars(barOf(slot),Number(input.split(" ")[0])))return
        } else if(/^(takte? *[0-9]|seite +[0-9]|zu +|suche +)/.test(input)){
            if(!find(input.replace(/^(zu|suche) +/,"")))return
        } else if(!utter(text.trim()))return
        else {commands.close();return}
        warning=""
        commands.close()
    }
    // Das Menü auf „/“: Es öffnet sich bei dem, was gewählt ist, der erste
    // Treffer gilt sofort, und oft Benutztes steht oben.
    Popup {
        id: commands
        objectName: "commandMenu"
        onAboutToShow: { place(); root.wax(commands) }
        onAboutToHide: root.wane(commands)
        readonly property int line: 36
        readonly property int most: 7
        readonly property var found: visible ? root.suggest(query.text):[]
        property alias pick: foundList.currentIndex
        // Über der Auswahl steht das Feld unten, damit es beim Tippen ruht.
        property bool over: false
        property real edge: 112
        property real tall: Math.min(most,found.length)*line+(found.length ? 12:0)
        Behavior on tall { enabled: commands.opened && !root.reduce; NumberAnimation { duration: root.swift(150); easing.type: Easing.OutCubic } }
        width: Math.min(420,root.width-24); height: 46+tall+27
        y: over ? edge-height:edge
        focus: true; modal: true; dim: false; padding: 0
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        function place() {
            const full=46+most*line+12+27, box=root.chosenBox()
            over=false
            if(!box){x=Math.round((root.width-width)/2);edge=Math.max(12,Math.min(112,root.height-full-12));return}
            x=Math.round(Math.max(12,Math.min(root.width-width-12,box.left-30)))
            if(box.bottom+10+full<=root.height-12)edge=Math.round(box.bottom+10)
            else if(box.top-10-full>=60){over=true;edge=Math.round(box.top-10)}
            else{
                // Weder darunter noch darüber ist Platz, also daneben.
                edge=Math.max(12,Math.min(root.height-full-12,Math.round(box.top)))
                x=Math.round(box.right+24+width<=root.width-12 ? box.right+24:Math.max(12,box.left-24-width))
            }
        }
        function step(by) { const n=found.length; if(n)pick=(pick+(over ? -by:by)+n)%n }
        function take(index) {
            const own=found[index]
            if(!own)return
            if(own.typed){run(own.go);return}
            root.favour(Acts.keyOf(own))
            close()
            Qt.callLater(root.stamp,own)
        }
        // Wie getippt. Was gelang und kurz ist, wird beim nächsten Mal angeboten.
        function run(text) {
            if(!text.trim())return
            root.command(text)
            if(!visible && Acts.lasting(text))root.favour("!"+text.trim())
        }
        onOpened: { root.warning=""; query.clear(); root.loadSymbols(); query.forceActiveFocus() }
        onClosed: { area.forceActiveFocus(); root.warning="" }
        background: Rectangle {
            radius: 13; color: root.surface; border.color: root.separator
            Rectangle { z:-1; x:-1; y:3; width:parent.width+2; height:parent.height+1; radius:14; color:"#000000"; opacity:0.08 }
            Rectangle { z:-2; x:-4; y:6; width:parent.width+8; height:parent.height+5; radius:17; color:"#000000"; opacity:0.045 }
        }
        contentItem: Item {
            clip: true
            Item {
                id: queryLine
                y: commands.over ? parent.height-46:0
                width: parent.width; height: 46
                Sketch { x: 15; y: 14; width: 18; height: 18; plan: Draw.icon("search"); color: root.muted }
                TextInput {
                    id: query
                    objectName: "commandInput"
                    x: 44; width: parent.width-60; height: parent.height
                    verticalAlignment: TextInput.AlignVCenter
                    font.pixelSize: 16; color: root.ink; clip: true; selectByMouse: true
                    Accessible.name: qsTr("Musikbefehl oder Takt")
                    onTextEdited: root.warning=""
                    Keys.onPressed: function(event) {
                        if(event.key===Qt.Key_Down || event.key===Qt.Key_Tab)commands.step(1)
                        else if(event.key===Qt.Key_Up || event.key===Qt.Key_Backtab)commands.step(-1)
                        else if(event.key===Qt.Key_Return || event.key===Qt.Key_Enter){
                            if(event.modifiers & Qt.ControlModifier || commands.pick<0)commands.run(text)
                            else commands.take(commands.pick)
                        }
                        else return
                        event.accepted=true
                    }
                    Text { visible: !query.text; height: parent.height; verticalAlignment: Text.AlignVCenter; text: qsTr("Zeichen, Befehl oder Takt …"); color: root.muted; font.pixelSize: 16 }
                }
            }
            Rectangle { y: commands.over ? queryLine.y:45; width: parent.width; height: 1; color: root.separator; opacity: 0.7 }
            ListView {
                id: foundList
                objectName: "foundList"
                x: 6; y: commands.over ? parent.height-46-height-6:52
                width: parent.width-12; height: Math.min(commands.most,count)*commands.line
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                verticalLayoutDirection: commands.over ? ListView.BottomToTop:ListView.TopToBottom
                ScrollBar.vertical: ScrollBar {}
                model: commands.found
                onModelChanged: { currentIndex=count ? 0:-1; if(count)positionViewAtIndex(0,ListView.Beginning) }
                onCurrentIndexChanged: if(currentIndex>=0)positionViewAtIndex(currentIndex,ListView.Contain)
                highlightFollowsCurrentItem: true
                highlightMoveDuration: root.reduce ? 0:root.swift(120)
                highlightMoveVelocity: -1; highlightResizeDuration: 0
                highlight: Rectangle { radius: 8; color: root.band; border.width: root.strong ? 2:0; border.color: root.ink }
                delegate: Item {
                    id: foundRow
                    required property int index
                    required property var modelData
                    readonly property var picture: Draw.plan(modelData)
                    readonly property string keys: modelData.id ? velinBridge.keyLabel(root.keyOf(modelData.id)):""
                    width: foundList.width; height: commands.line
                    Sketch {
                        readonly property bool own: foundRow.picture.length>0
                        x: own ? 4:17; anchors.verticalCenter: parent.verticalCenter
                        width: own ? 46:20; height: own ? parent.height:20; grid: own ? 0:24
                        plan: own ? foundRow.picture:Draw.icon(foundRow.modelData.typed ? "command":Draw.icon(foundRow.modelData.id).length ? foundRow.modelData.id:"history")
                        color: root.ink
                    }
                    Text {
                        x: 58; width: groupName.x-x-12; height: parent.height; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight
                        textFormat: Text.StyledText; text: Acts.marked(qsTr(foundRow.modelData.name),query.text); font.pixelSize: 14; color: root.ink
                    }
                    Text {
                        id: groupName
                        x: (keyCap.visible ? keyCap.x:parent.width-2)-width-10; height: parent.height; verticalAlignment: Text.AlignVCenter
                        width: Math.min(implicitWidth,120); elide: Text.ElideRight
                        text: qsTr(foundRow.modelData.group); font.pixelSize: 11; color: root.muted
                    }
                    Rectangle {
                        id: keyCap
                        visible: !!foundRow.keys
                        x: parent.width-width-10; anchors.verticalCenter: parent.verticalCenter
                        width: keyText.implicitWidth+12; height: 20; radius: 5
                        color: "transparent"; border.color: root.separator
                        Text { id: keyText; anchors.centerIn: parent; text: foundRow.keys; font.pixelSize: 11; color: root.muted }
                    }
                    MouseArea {
                        anchors.fill: parent; hoverEnabled: true
                        // Erst eine echte Bewegung der Maus wählt aus, nicht
                        // eine Liste, die unter ihr erscheint.
                        onPositionChanged: function(mouse) {
                            const at=mapToItem(null,mouse.x,mouse.y), was=foundList.pointer
                            foundList.pointer=at
                            if(was && Math.hypot(at.x-was.x,at.y-was.y)>1)commands.pick=foundRow.index
                        }
                        onClicked: commands.take(foundRow.index)
                    }
                    Accessible.role: Accessible.ListItem
                    Accessible.name: qsTr(modelData.name)
                    Accessible.onPressAction: commands.take(index)
                }
                property var pointer: null
            }
            Text {
                x: 16; y: commands.over ? 2:parent.height-27; width: parent.width-32-asTyped.implicitWidth-12; height: 24
                verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight
                color: root.warning ? root.ink:root.muted; font.pixelSize: 11
                text: qsTr(root.warning) || root.fill(qsTr("%1   ·   %2"),root.barTitle(root.barOf(root.slot)),root.lineName(root.staff))
            }
            Text {
                id: asTyped
                visible: !!query.text.trim() && commands.found.length>0 && !commands.found[0].typed
                anchors.right: parent.right; anchors.rightMargin: 16; y: commands.over ? 2:parent.height-27; height: 24
                verticalAlignment: Text.AlignVCenter; color: root.muted; font.pixelSize: 11
                text: qsTr("⌘⏎ wie getippt")
            }
        }
    }
    // Werkzeug mit Zeichnung, Worten oder beidem. Eine Zeichnung allein nennt
    // ihren Namen im Hinweis.
    component Tool: AbstractButton {
        id: control
        property bool chosen: false
        // Der eine Knopf, der eine Sache auslöst.
        property bool primary: false
        property bool music: false
        property bool small: false
        property int glyph: 19
        property string sign: ""
        property var plan: []
        property real grid: 24
        // Zeichnung und Worte nebeneinander.
        property bool both: false
        // Kleiner Pfeil: Hier öffnet sich eine Liste.
        property bool lists: false
        readonly property var drawing: plan.length ? plan:Draw.icon(sign || Draw.marks[text] || "")
        readonly property bool wordy: both || !drawing.length
        readonly property bool filled: primary || root.strong && chosen
        readonly property color face: filled ? (root.dark ? "#171717":"white"):root.ink
        property string hint: text
        // Kennung eines Werkzeugs, das sich aus der Leiste nehmen lässt.
        property string tag: ""
        width: (wordy ? Math.max(32,label.implicitWidth+(both ? 40:22)):34)+(lists ? 10:0)
        height: 32
        onClicked: root.pop(puff)
        // Auch wer die Taste drückt, sieht den Knopf antworten.
        onChosenChanged: if(chosen && Date.now()-root.deedAt<120)root.pop(puff)
        TapHandler { enabled: !!control.tag; acceptedButtons: Qt.RightButton; onTapped: {tuckMenu.tag=control.tag;tuckMenu.popup()} }
        hoverEnabled: true
        focusPolicy: Qt.TabFocus
        Accessible.name: hint
        ToolTip.text: hint
        ToolTip.visible: hovered && !pressed && !root.haul
        ToolTip.delay: 520
        opacity: enabled || root.strong ? 1 : 0.35
        background: Rectangle {
            radius: 7
            // Mit hohem Kontrast: Umriss heißt bereit, gefüllt und fett gewählt,
            // durchgestrichen nicht verfügbar.
            Rectangle {
                visible: root.strong && !control.enabled
                anchors.centerIn: parent; width: parent.width-8; height: 1.5; rotation: -Math.atan2(parent.height-10,parent.width)*180/Math.PI
                color: root.ink
            }
            color: control.filled ? (root.dark?"#f1f1f1":"#222222") : control.chosen ? (root.dark ? "#4c4c4c":"#dcdcdc")
                   : control.down ? (root.dark ? "#494949":"#dedede") : control.hovered ? (root.dark ? "#333333":"#ececec") : "transparent"
            border.width: control.visualFocus ? (root.strong ? 3:2):root.strong && control.enabled ? 1:0
            border.color: root.strong && control.visualFocus ? root.glow:root.muted
            Behavior on color { ColorAnimation { duration: root.reduce ? 0 : root.swift(90) } }
        }
        contentItem: Item {
            implicitWidth: label.implicitWidth; implicitHeight: 32
            transform: [
                Translate {
                    y: root.reduce ? 0 : control.down ? 0.5 : control.hovered ? -0.5 : 0
                    Behavior on y { NumberAnimation { duration: root.reduce ? 0 : control.down ? root.swift(55):root.swift(105) } }
                },
                Scale { id: puff; property real own: 1; origin.x: control.width/2; origin.y: control.height/2; xScale: own; yScale: own }
            ]
            scale: root.reduce ? 1 : control.down ? 0.93 : control.hovered ? 1.03 : 1
            Behavior on scale {
                NumberAnimation { duration: root.reduce ? 0 : control.down ? root.swift(55) : control.hovered ? root.swift(160):root.swift(105); easing.type: control.down ? Easing.OutQuad : Easing.OutBack }
            }
            Sketch {
                visible: control.drawing.length>0
                height: control.grid ? 22:parent.height
                width: control.grid ? 22:parent.width-(control.lists ? 10:0)
                x: control.both ? 8:Math.round((parent.width-(control.lists ? 10:0)-width)/2)
                y: Math.round((parent.height-height)/2)
                plan: control.drawing; grid: control.grid; color: control.face
            }
            Text {
                id: label
                visible: control.wordy
                x: control.both ? 33:0
                width: parent.width-(control.both ? 40:0)-(control.lists ? 10:0); height: parent.height
                text: control.text
                color: control.face
                font.family: control.music ? "Bravura" : "Inter"
                font.pixelSize: control.music ? control.glyph : control.small ? 11 : 13
                font.weight: control.music ? Font.Normal : root.strong && control.chosen ? Font.Bold : Font.Medium
                horizontalAlignment: control.both ? Text.AlignLeft:Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            Sketch { visible: control.lists; x: parent.width-15; y: Math.round(parent.height/2)-6; width: 13; height: 13; plan: Draw.icon("open_"); color: control.filled ? control.face:root.muted }
        }
    }
    // Liste mit Zeichnungen links und Tasten oder Befehlen rechts. Text und
    // Kürzel trennen drei oder mehr Leerzeichen.
    component List: T.Menu {
        id: listing
        margins: 6; padding: 5
        popupType: Popup.Item
        // So breit wie der längste Eintrag, kurze Listen stehen trotzdem ruhig.
        implicitWidth: {
            let own=168-2*padding
            for(let i=0;i<count;++i){const item=itemAt(i);if(item)own=Math.max(own,item.implicitWidth)}
            return Math.min(460,own+2*padding)
        }
        implicitHeight: Math.min(contentHeight+2*padding,root.height-24)
        delegate: Command {}
        contentItem: ListView {
            implicitHeight: contentHeight
            model: listing.contentModel
            currentIndex: listing.currentIndex
            clip: true; interactive: contentHeight>height
            boundsBehavior: Flickable.StopAtBounds
        }
        background: Rectangle {
            radius: 11; color: root.surface; border.color: root.separator
            Rectangle { z:-1; x:-1; y:2; width:parent.width+2; height:parent.height+1; radius:12; color:"#000000"; opacity:0.07 }
            Rectangle { z:-2; x:-3; y:4; width:parent.width+6; height:parent.height+3; radius:14; color:"#000000"; opacity:0.04 }
        }
        // Listen wachsen aus dem Knopf, zu dem sie gehören.
        transformOrigin: y<0 ? Popup.BottomLeft:Popup.TopLeft
        enter: Arrive {}
        exit: Depart {}
    }
    component Command: T.MenuItem {
        id: order
        property string sign: ""
        property var plan: []
        readonly property bool ticked: checkable ? checked:text.startsWith("✓")
        readonly property var words: text.replace(/^✓ */,"").split(/ {3,}/).filter(w=>w)
        implicitHeight: 30
        implicitWidth: orderName.implicitWidth+orderKey.implicitWidth+(orderKey.text ? 28:0)+(subMenu ? 24:0)+50
        spacing: 0; padding: 0
        opacity: enabled || root.strong ? 1:0.4
        Accessible.name: words.join(", ")
        indicator: null
        arrow: null
        background: Rectangle { radius: 7; color: order.highlighted ? (root.dark ? "#3c3c3c":"#e8e8e8"):"transparent"; border.width: root.strong && order.highlighted ? 2:0; border.color: root.ink }
        contentItem: Item {
            Sketch { x: 8; y: 6; width: 18; height: 18; color: root.ink; plan: order.ticked ? Draw.icon("check"):order.plan.length ? order.plan:Draw.icon(order.sign) }
            Text { id: orderName; x: 34; width: parent.width-x-(orderKey.text ? orderKey.implicitWidth+18:0)-(order.subMenu ? 22:8); height: parent.height; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; text: order.words[0] ?? ""; font.pixelSize: 13; font.weight: root.strong && order.ticked ? Font.Bold:Font.Normal; color: root.ink }
            Text { id: orderKey; anchors.right: parent.right; anchors.rightMargin: 12; height: parent.height; verticalAlignment: Text.AlignVCenter; text: order.words.slice(1).join("  "); font.pixelSize: 12; color: root.muted }
            Sketch { visible: !!order.subMenu; x: parent.width-21; y: 8; width: 14; height: 14; color: root.muted; plan: Draw.icon("fold") }
        }
    }
    component Gap: T.MenuSeparator {
        implicitHeight: 9; implicitWidth: 60
        contentItem: Item { Rectangle { x: 8; y: 4; width: parent.width-16; height: 1; color: root.separator } }
    }
    // Knopf mit einer kurzen Liste, der geltende Eintrag trägt einen Haken.
    component Choice: Tool {
        id: choice
        property var options: []
        property string change
        property string field: change
        readonly property var now: root.selected ? root.lookOf(field):undefined
        chosen: root.selected!==null && root.selected!==undefined && now!==options[0][1]
        onClicked: list.open()
        List {
            id: list
            y: choice.height
            Repeater {
                model: choice.options
                Command {
                    required property var modelData
                    objectName: choice.objectName+"-"+modelData[1]
                    text: modelData[0]; checkable: true; checked: choice.now===modelData[1]
                    onTriggered: root.dress(choice.change,{[choice.field]:modelData[1]})
                }
            }
        }
    }
    component Signs: Flow {
        spacing: 2
        enabled: !!root.signed
        Repeater {
            model: [
                ["staccato","\ue4a2",qsTr("Staccato (⇧S)")],["tenuto","\ue4a4",qsTr("Tenuto (⇧N)")],
                ["accent","\ue4a0",qsTr("Akzent (⇧V)")],["marcato","\ue4ac",qsTr("Marcato (⇧O)")],
                ["staccatissimo","\ue4a8",qsTr("Staccatissimo")],["down-bow","\ue610",qsTr("Abstrich")],["up-bow","\ue612",qsTr("Aufstrich")],
                ["trill","\ue566",qsTr("Triller")],["short-trill","\ue56c",qsTr("Praller")],["mordent","\ue56d",qsTr("Mordent")],["turn","\ue567",qsTr("Doppelschlag")],
                ["tremolo 3","\ue222",qsTr("Tremolo, 1 bis 4 Striche mit /tremolo 2")],["breath","\ue4ce",qsTr("Atemzeichen")],["caesura","\ue4d1",qsTr("Zäsur")],["laissez-vibrer","\ue4ba",qsTr("Laissez vibrer, der Ton klingt aus")],
                ["vorschlag","\ue560",qsTr("Vorschlag, eigene Töne mit /vorschlag cis d")],["vorschlag lang","\ue562",qsTr("Langer Vorschlag, eigene Töne mit /vorschlag lang e")]
            ]
            delegate: Tool {
                required property var modelData
                objectName: "sign-"+modelData[0]
                width: 34; grid: 0; plan: ["g26 0 0 "+modelData[1]]
                text: modelData[1]; hint: Acts.byId[modelData[0]] ? root.tip(modelData[0],modelData[2].replace(/ \(⇧.\)/,"")):modelData[2]
                chosen: root.hasSign(modelData[0])
                onClicked: root.sign(modelData[0])
            }
        }
        // Vorzeichen der Nebennote, sobald eine Verzierung mit einer steht.
        Repeater {
            model: root.graced ? [["b","\ue260",qsTr("Nebennote mit b")],["n","\ue261",qsTr("Nebennote ohne Vorzeichen")],["#","\ue262",qsTr("Nebennote mit Kreuz")]]:[]
            delegate: Tool {
                required property var modelData
                objectName: "near-"+modelData[0]
                width: 34; grid: 0; plan: ["g22 0 0 "+modelData[1]]
                text: modelData[1]; hint: modelData[2]
                onClicked: root.sign(root.graced+" "+modelData[0])
            }
        }
    }
    // Zahl mit Einheit, in Schritten oder getippt. Leer heißt üblich.
    component Dose: Row {
        id: dose
        property string name: ""
        property string label: ""
        property string unit: ""
        property string hint: ""
        property real amount: 0
        property real stride: 1
        property real low: 0
        property real high: 100
        property int digits: 0
        signal picked(real value)
        signal cleared()
        readonly property string shown: (digits ? amount.toFixed(digits).replace(".",qsTr(",")):Math.round(amount))+" "+unit
        function take(value) { picked(Math.max(low,Math.min(high,value))) }
        spacing: 2
        Text { width: 104; height: 38; verticalAlignment: Text.AlignVCenter; text: dose.label; color: root.ink; font.pixelSize: 13 }
        Tool { objectName: dose.name+"Less"; y: 3; text: "−"; hint: root.fill(qsTr("%1 verringern"),dose.label); onClicked: dose.take(dose.amount-dose.stride) }
        FormField {
            id: doseField
            objectName: dose.name+"Field"
            width: 84; maximumLength: 7; horizontalAlignment: TextInput.AlignHCenter
            activeFocusOnTab: true
            Accessible.name: dose.label+", "+dose.hint
            readonly property string own: dose.shown
            onOwnChanged: text=own
            Component.onCompleted: text=own
            onAccepted: {
                const n=parseFloat(text.replace(",","."))
                if(!text.trim())dose.cleared()
                else if(n>=0)dose.take(n)
                text=Qt.binding(()=>own); area.forceActiveFocus()
            }
            HoverHandler { id: doseHover }
            ToolTip.text: dose.hint; ToolTip.visible: doseHover.hovered && !activeFocus; ToolTip.delay: 520
        }
        Tool { objectName: dose.name+"More"; y: 3; text: "+"; hint: root.fill(qsTr("%1 erhöhen"),dose.label); onClicked: dose.take(dose.amount+dose.stride) }
    }
    component Control: T.Slider {
        id: knob
        property int now: 0
        property int home: 0
        property string label: ""
        // Wert als Text, sichtbar beim Zeigen und Ziehen.
        property string shown: ""
        signal picked(int amount,bool live)
        hoverEnabled: true
        ToolTip.text: shown; ToolTip.visible: shown && (hovered || pressed || visualFocus); ToolTip.delay: pressed ? 0:300
        padding: 0
        focusPolicy: Qt.TabFocus
        stepSize: 1
        Accessible.name: label
        Binding on value { value: knob.now; when: !knob.pressed; restoreMode: Binding.RestoreNone }
        onMoved: picked(Math.round(value),pressed)
        onPressedChanged: if(!pressed && !homing && Math.round(value)!==now)picked(Math.round(value),false)
        // Das Loslassen des zweiten Klicks darf die Vorgabe nicht überschreiben.
        property bool homing: false
        TapHandler { onDoubleTapped: { knob.homing=true; Qt.callLater(()=>{ knob.homing=false; knob.picked(knob.home,false) }) } }
        background: Rectangle {
            x: knob.horizontal ? 0:(knob.width-width)/2; y: knob.horizontal ? (knob.height-height)/2:0
            width: knob.horizontal ? knob.width:3; height: knob.horizontal ? 3:knob.height
            radius: 1.5; color: root.separator
            Rectangle {
                readonly property real own: knob.horizontal ? knob.visualPosition*parent.width:0
                visible: knob.vertical || knob.from>=0
                width: knob.horizontal ? own:parent.width; height: knob.horizontal ? parent.height:(1-knob.visualPosition)*parent.height
                anchors.bottom: parent.bottom; radius: 1.5; color: root.muted; opacity: 0.6
            }
        }
        handle: Rectangle {
            x: knob.horizontal ? knob.visualPosition*(knob.width-width):(knob.width-width)/2
            y: knob.horizontal ? (knob.height-height)/2:knob.visualPosition*(knob.height-height)
            width: knob.horizontal ? 13:22; height: knob.horizontal ? 13:12; radius: 6.5
            color: root.dark ? "#d8d8d8":"#ffffff"; border.width: knob.visualFocus ? 2:1; border.color: root.strong || knob.visualFocus ? root.ink:root.dark ? "#d8d8d8":"#9a9a9a"
            Rectangle { visible: knob.vertical; anchors.centerIn: parent; width: 10; height: 1.5; color: root.dark ? "#555555":"#8a8a8a" }
        }
    }
    // Ein Kanalzug des Mischers, 88 breit.
    Popup {
        onAboutToShow: root.wax(voicePicker)
        onAboutToHide: root.wane(voicePicker)
        id: voicePicker
        objectName: "voicePicker"
        property var units: []
        /// Leer zeigt alles, sonst nur eine Datei oder die Audio Units.
        property string source: ""
        readonly property var all: {
            const files=voicePicker.effects ? []:root.fonts.filter(f=>!voicePicker.source || f.path===voicePicker.source)
            const own=files.reduce((sum,f)=>sum.concat(f.presets),[])
            return !voicePicker.source || voicePicker.source==="au" ? own.concat(voicePicker.units):own
        }
        property string search: ""
        /// Sucht Effekte statt Instrumente.
        property bool effects: false
        readonly property var own: root.strips[root.voiceStrip] || {name:"",plugin:null}
        readonly property var found: voicePicker.all.filter(p=>(p.name+" "+p.maker).toLowerCase().includes(voicePicker.search.trim().toLowerCase()))
        parent: Overlay.overlay; anchors.centerIn: parent
        width: 420; height: 500; padding: 16; modal: true; focus: true
        background: Rectangle { radius: 14; color: root.surface; border.color: root.separator }
        onOpened: voiceSearch.forceActiveFocus()
        onClosed: area.forceActiveFocus()
        function pick(id,name) { close(); if(effects)root.addEffect("plugin",id,name); else root.assignVoice(id,name) }
        contentItem: Item {
            Text { text: (voicePicker.effects ? qsTr("Effekt für "):qsTr("Instrument für "))+voicePicker.own.name; color: root.ink; font.pixelSize: 15; font.weight: Font.DemiBold; width: parent.width; elide: Text.ElideRight }
            Row {
                y: 28; spacing: 6; visible: !voicePicker.effects
                Tool { objectName: "ownVoice"; sign:"reset"; both:true; text: qsTr("Klang von Vélin"); hint: qsTr("Eingebauten Klang verwenden"); chosen: !voicePicker.own.plugin; onClicked: voicePicker.pick("","") }
                Tool { objectName: "addFont"; sign:"plus"; both:true; text: qsTr("SoundFont laden …"); hint: qsTr("Klänge aus einer SF2- oder SF3-Datei"); onClicked: fontDialog.open() }
                Tool { visible: !!voicePicker.own.plugin && !(voicePicker.own.voice || "").startsWith("sf:"); text: qsTr("Fenster öffnen"); hint: root.fill(qsTr("Klänge und Regler von %1"),voicePicker.own.plugin); onClicked: {voicePicker.close();root.warning=velinBridge.showInstrument(root.voiceStrip)} }
            }
            Flickable {
                id: voiceSources
                visible: !voicePicker.effects && root.fonts.length>0
                y: 66; width: parent.width; height: 28; clip: true; contentWidth: sourceRow.width; boundsBehavior: Flickable.StopAtBounds
                Row {
                    id: sourceRow
                    spacing: 6
                    Repeater {
                        model: [{name:qsTr("Alle"),path:""}].concat(root.fonts,voicePicker.units.length ? [{name:qsTr("Audio Units"),path:"au"}]:[])
                        Tool {
                            required property int index
                            required property var modelData
                            objectName: "voiceSource"+index
                            small: true; height: 26; text: modelData.name; hint: modelData.path && modelData.path!=="au" ? modelData.path:""
                            chosen: voicePicker.source===modelData.path
                            onClicked: { voicePicker.source=modelData.path; voiceList.currentIndex=0; voiceSearch.forceActiveFocus() }
                        }
                    }
                }
            }
            FormField {
                id: voiceSearch
                objectName: "voiceSearch"
                readonly property int place: voicePicker.effects ? 34:voiceSources.visible ? 102:68
                y: place; width: parent.width; height: 34; text: voicePicker.search; onTextEdited: voicePicker.search=text
                Text { visible: !voiceSearch.text; x: 10; height: parent.height; verticalAlignment: Text.AlignVCenter; text: voicePicker.effects ? qsTr("Effekt suchen"):qsTr("Klang suchen"); color: root.muted; font.pixelSize: 13 }
                Keys.onDownPressed: voiceList.incrementCurrentIndex()
                Keys.onUpPressed: voiceList.decrementCurrentIndex()
                Keys.onReturnPressed: { const p=voicePicker.found[voiceList.currentIndex]; if(p)voicePicker.pick(p.id,p.name) }
            }
            ListView {
                id: voiceList
                objectName: "voiceList"
                y: voiceSearch.place+42; width: parent.width; height: parent.height-y; clip: true
                model: voicePicker.found; currentIndex: 0
                ScrollBar.vertical: ScrollBar {}
                delegate: Rectangle {
                    required property int index
                    required property var modelData
                    width: ListView.view.width; height: 40; radius: 8
                    color: ListView.isCurrentItem || voiceHover.hovered ? root.band:"transparent"
                    Text { x: 10; y: 4; width: parent.width-20; elide: Text.ElideRight; text: parent.modelData.name; color: root.ink; font.pixelSize: 13; font.weight: parent.modelData.id===voicePicker.own.voice ? Font.DemiBold:Font.Normal }
                    Text { x: 10; y: 21; width: parent.width-20; elide: Text.ElideRight; text: parent.modelData.maker; color: root.muted; font.pixelSize: 11 }
                    HoverHandler { id: voiceHover }
                    TapHandler { onTapped: voicePicker.pick(parent.modelData.id,parent.modelData.name) }
                }
                Text { visible: voicePicker.found.length===0; anchors.centerIn: parent; text: voicePicker.effects ? qsTr("Kein Effekt gefunden"):qsTr("Kein Instrument gefunden"); color: root.muted; font.pixelSize: 13 }
            }
        }
    }
    FileDialog {
        id: fontDialog
        title: qsTr("SoundFont wählen")
        nameFilters: [qsTr("SoundFonts (*.sf2 *.sf3)")]
        onAccepted: { root.addFont(velinBridge.localPath(selectedFile)); voiceSearch.forceActiveFocus() }
    }
    // Effektkette eines Zugs. Das Fenster bleibt beim Hören offen.
    Popup {
        onAboutToShow: root.wax(rackDialog)
        onAboutToHide: root.wane(rackDialog)
        id: rackDialog
        objectName: "rackDialog"
        readonly property var own: root.strips[root.rackStrip] || {name:""}
        parent: Overlay.overlay
        x: Math.round((parent.width-width)/2); y: Math.max(108,Math.round((parent.height-height)/2)-60)
        width: Math.min(parent.width-24,own.kind==="master" ? 536:440)
        // Oberer Rand mindestens 108, unten 20. Die Höhe bestimmt y.
        height: Math.min(parent.height-128,Math.max(200,rackList.contentHeight+132)); padding: 16
        focus: true; closePolicy: Popup.CloseOnEscape
        background: Rectangle { radius: 14; color: root.surface; border.color: root.separator }
        onClosed: area.forceActiveFocus()
        contentItem: Item {
            Text { text: root.fill(qsTr("Effekte  ·  %1"),(rackDialog.own.kind==="part" ? rackDialog.own.name:qsTr(rackDialog.own.name))); color: root.ink; font.pixelSize: 15; font.weight: Font.DemiBold; width: parent.width-40; elide: Text.ElideRight }
            Tool { objectName: "rackClose"; anchors.right: parent.right; y: -6; text: "×"; hint: qsTr("Schließen"); onClicked: rackDialog.close() }
            Text { visible: root.rack.length===0; y: 44; width: parent.width; text: qsTr("Der Klang läuft von oben nach unten durch die Effekte und dann in den Regler."); wrapMode: Text.WordWrap; color: root.muted; font.pixelSize: 13 }
            ListView {
                id: rackList
                objectName: "rackList"
                y: 34; width: parent.width; height: parent.height-y-44; clip: true; spacing: 8
                boundsBehavior: Flickable.StopAtBounds
                model: root.rack.length
                ScrollBar.vertical: ScrollBar {}
                delegate: Rectangle {
                    id: unit
                    required property int index
                    readonly property var insert: root.rack[index] || {kind:"",name:"",on:true,values:[]}
                    readonly property var knobs: (root.effects.find(e=>e.kind===insert.kind) || {knobs:[]}).knobs
                    objectName: "unit"+index
                    readonly property bool limiter: insert.kind==="limiter"
                    width: ListView.view.width; height: 40+(knobs.length ? knobs.length*28+6:0)+(limiter ? 52:0); radius: 10
                    Item {
                        id: reductionRow; visible: unit.limiter; width: parent.width; height: 52; y: 40+unit.knobs.length*28
                        readonly property int cut: visible && unit.insert.on && root.playing && !root.paused ? (root.reductions[unit.index] || 0):0
                        Text { x: 14; height: 28; text: qsTr("Absenkung"); color: root.muted; font.pixelSize: 12; verticalAlignment: Text.AlignVCenter }
                        Rectangle {
                            x: 110; y: 11; width: parent.width-x-90; height: 6; radius: 3; color: root.separator
                            Rectangle { anchors.right: parent.right; width: parent.width*Math.min(1,reductionRow.cut/240); height: parent.height; radius: 3; color: root.ink }
                        }
                        Text {
                            objectName: "reduction"+unit.index
                            anchors.right: parent.right; anchors.rightMargin: 14; height: 28
                            text: root.knobText({unit:"dB"},-reductionRow.cut)
                            color: root.ink; font.pixelSize: 12; verticalAlignment: Text.AlignVCenter
                            Accessible.name: qsTr("Absenkung")+" "+text
                        }
                        Text {
                            x: 14; y: 30; width: parent.width-28; elide: Text.ElideRight
                            text: qsTr("Schwelle senken macht lauter. Die Grenze gilt vor dem Summenregler.")
                            color: root.muted; font.pixelSize: 11
                        }
                    }
                    color: root.dark ? "#363636":"#f0f0f0"
                    Tool { objectName: "power"+unit.index; x: 4; y: 4; width: 44; text: unit.insert.on ? qsTr("An"):qsTr("Aus"); chosen: unit.insert.on; hint: unit.insert.on ? qsTr("Überbrücken"):qsTr("Einschalten"); onClicked: root.changeRack("bypass",{place:unit.index,on:unit.insert.on}) }
                    Text { x: 58; height: 40; width: parent.width-x-(ends.width+8); text: qsTr(unit.insert.name); elide: Text.ElideRight; color: unit.insert.on ? root.ink:root.muted; font.pixelSize: 13; font.weight: Font.DemiBold; verticalAlignment: Text.AlignVCenter }
                    Row {
                        id: ends
                        anchors.right: parent.right; anchors.rightMargin: 4; y: 4
                        Tool { visible: unit.insert.kind==="plugin"; text: qsTr("Öffnen"); hint: root.fill(qsTr("Fenster von %1"),qsTr(unit.insert.name)); onClicked: {root.stopPlayback();root.warning=velinBridge.showInstrument(root.rackStrip,unit.index)} }
                        Tool { objectName: "up"+unit.index; text: "↑"; hint: qsTr("Früher im Klangweg"); enabled: unit.index>0; onClicked: root.changeRack("move",{place:unit.index,to:unit.index-1}) }
                        Tool { objectName: "down"+unit.index; text: "↓"; hint: qsTr("Später im Klangweg"); enabled: unit.index<root.rack.length-1; onClicked: root.changeRack("move",{place:unit.index,to:unit.index+1}) }
                        Tool { objectName: "drop"+unit.index; text: "×"; hint: root.fill(qsTr("%1 entfernen"),qsTr(unit.insert.name)); onClicked: root.changeRack("remove",{place:unit.index}) }
                    }
                    Repeater {
                        model: unit.knobs.length
                        delegate: Item {
                            id: turn
                            required property int index
                            readonly property var knob: unit.knobs[index]
                            readonly property int amount: unit.insert.values[index] ?? knob.home
                            y: 40+index*28; width: unit.width; height: 28; opacity: unit.insert.on ? 1:0.5
                            Text { x: 14; height: 28; text: qsTr(turn.knob.name,"Effekt"); color: root.muted; font.pixelSize: 12; verticalAlignment: Text.AlignVCenter }
                            Control {
                                id: dial
                                objectName: "knob"+unit.index+"-"+turn.index
                                x: 110; width: parent.width-x-90; height: 28
                                from: turn.knob.least; to: turn.knob.most; now: turn.amount; home: turn.knob.home
                                label: qsTr(turn.knob.name,"Effekt")+" "+qsTr(unit.insert.name)
                                onPicked: (amount,live)=>root.changeRack("knob",{place:unit.index,knob:turn.index,value:amount},live)
                            }
                            Text { anchors.right: parent.right; anchors.rightMargin: 14; height: 28; text: root.knobText(turn.knob,Math.round(dial.value)); color: root.ink; font.pixelSize: 12; verticalAlignment: Text.AlignVCenter }
                        }
                    }
                }
            }
            Row {
                anchors.bottom: parent.bottom; spacing: 2; enabled: root.rack.length<16
                Repeater {
                    model: root.effects.filter(e=>e.kind!=="limiter" || rackDialog.own.kind==="master")
                    delegate: Tool { required property var modelData; objectName: "add-"+modelData.kind; text: "+ "+qsTr(modelData.name); hint: root.fill(qsTr("%1 anhängen"),qsTr(modelData.name)); onClicked: root.addEffect(modelData.kind) }
                }
                Tool { objectName: "add-plugin"; text: qsTr("+ Audio Unit …"); hint: qsTr("Installierten Effekt anhängen"); onClicked: root.chooseVoice(root.rackStrip,true) }
            }
        }
    }
    component Channel: Item {
        id: channel
        required property int index
        // Instrumente heißen wie in der Partitur, die übrigen Züge nach der Sprache.
        readonly property string title: strip.kind==="part" ? strip.name:qsTr(strip.name)
        readonly property var strip: root.strips[index] || {name:"",kind:"part",volume:0,home:0,pan:0,hall:null,hall_home:-180,mute:false,solo:false,front:false,depth:100,plugin:null,inserts:[]}
        readonly property var peaks: root.levels[index] || []
        function decibels(tenths) { return root.fill(qsTr("%1 dB"),(tenths>0 ? "+":"")+(tenths/10).toFixed(1).replace(".",qsTr(","))) }
        width: 88; height: mixerBody.height-32
        // Was der Mischer an Höhe gewinnt, bekommen Regler und Anzeige.
        readonly property real more: Math.max(0,height-258)
        Text {
            id: channelName
            x: 8; width: parent.width-16; height: 28
            text: channel.title; elide: Text.ElideRight; color: root.ink; font.pixelSize: 12
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
            HoverHandler { id: nameHover }
            ToolTip.text: text; ToolTip.visible: nameHover.hovered && truncated; ToolTip.delay: 520
        }
        Tool {
            objectName: "voice"+channel.index
            visible: channel.strip.kind==="part" || channel.strip.kind==="chords"
            x: 4; y: 28; width: parent.width-8; height: 24; small: true
            text: channel.strip.plugin || qsTr("Vélin"); chosen: !!channel.strip.plugin && !channel.strip.missing; opacity: channel.strip.missing ? 0.6:1
            hint: channel.strip.missing ? root.fill(qsTr("Die Klangdatei fehlt, %1 spielt mit dem Klang von Vélin"),channel.title):root.fill(qsTr("Instrument von %1 wählen"),channel.title)
            onClicked: root.chooseVoice(channel.index)
        }
        Tool {
            id: knockButton
            objectName: "clickSound"
            visible: channel.strip.kind==="click"
            x: 4; y: 28; width: parent.width-8; height: 24; small: true
            text: (root.clickSounds.find(c=>c[1]===root.clickSound) || [""])[0]
            hint: qsTr("Klang des Metronoms wählen")
            onClicked: { const menu=root.mixerApart ? apartClick:clickMenu; menu.parent=knockButton; menu.y=knockButton.height; menu.open() }
        }
        Tool {
            objectName: "rack"+channel.index
            readonly property int count: channel.strip.inserts.length
            readonly property bool off: count>0 && channel.strip.inserts.every(e=>!e.on)
            x: 4; y: 54; width: parent.width-8; height: 24; small: true
            sign: count ? "":"plus"
            text: count===0 ? qsTr("Effekte"):count===1 ? channel.strip.inserts[0].name:root.fill(qsTr("%1 Effekte"),count)
            chosen: count>0 && !off; opacity: count>0 && !off ? 1:0.6
            hint: count ? channel.strip.inserts.map(e=>qsTr(e.name)+(e.on ? "":qsTr(" (aus)"))).join(" → "):root.fill(qsTr("Effekte für %1"),channel.title)
            onClicked: root.openRack(channel.index)
        }
        Control {
            objectName: "pan"+channel.index
            x: 10; y: 108; width: parent.width-20; height: 24
            from: -100; to: 100; now: channel.strip.pan
            label: root.fill(qsTr("Panorama %1"),channel.title)
            shown: value===0 ? qsTr("Mitte"):(value<0 ? "L ":"R ")+Math.abs(Math.round(value))
            onPicked: (amount,live)=>root.mix(channel.index,{pan:amount},live)
        }
        Control {
            objectName: "hall"+channel.index
            visible: channel.strip.hall!==null
            x: Math.max(38,hallName.x+hallName.implicitWidth+6); y: 82; width: parent.width-10-x; height: 24
            from: -600; to: 120; now: channel.strip.hall ?? -600; home: channel.strip.hall_home
            label: root.fill(qsTr("Hall %1"),channel.title)
            shown: value<=-600 ? qsTr("Hall aus"):root.fill(qsTr("Hall %1"),channel.decibels(Math.round(value)))
            onPicked: (amount,live)=>root.mix(channel.index,{hall:amount},live)
        }
        Text { id: hallName; visible: channel.strip.hall!==null; x: 10; y: 82; height: 24; text: qsTr("Hall"); color: root.muted; font.pixelSize: 11; verticalAlignment: Text.AlignVCenter }
        Control {
            objectName: "fader"+channel.index
            orientation: Qt.Vertical
            x: 14; y: 134; width: 28; height: 70+channel.more
            from: -600; to: 120; now: channel.strip.volume; home: channel.strip.home
            label: root.fill(qsTr("Pegel %1"),channel.title)
            onPicked: (amount,live)=>root.mix(channel.index,{volume:amount},live)
        }
        Repeater {
            model: 2
            delegate: Rectangle {
                id: bar
                required property int index
                readonly property var side: channel.peaks[index] || {level:-600,top:-600,over:false}
                x: 54+index*8; y: 134; width: 5; height: 70+channel.more; radius: 2
                color: root.separator
                Rectangle {
                    anchors.bottom: parent.bottom; width: parent.width; radius: 2
                    height: parent.height*(Math.min(120,bar.side.level)+600)/720; color: root.muted
                }
                Rectangle { visible: bar.side.top>-600; width: parent.width; height: 1; y: parent.height*(1-(Math.min(120,bar.side.top)+600)/720); color: root.ink }
                Rectangle { visible: bar.side.over; width: parent.width; height: 5; radius: 2; color: "#c4302b" }
                TapHandler { onTapped: root.clearLevels() }
            }
        }
        Text {
            y: 206+channel.more; width: parent.width; height: 22
            text: channel.decibels(channel.strip.volume); color: root.muted; font.pixelSize: 11
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
        }
        Row {
            anchors.horizontalCenter: parent.horizontalCenter; y: 229+channel.more; spacing: channel.strip.kind==="part" ? 1:4
            Tool { objectName: "mute"+channel.index; width: channel.strip.kind==="part" ? 24:32; height: 26; text: "M"; sign: channel.strip.mute ? "mute":"speaker"; hint: root.fill(qsTr("%1 stumm"),channel.title); chosen: channel.strip.mute; onClicked: root.mix(channel.index,{mute:!channel.strip.mute},false) }
            Tool { objectName: "solo"+channel.index; visible: channel.strip.kind==="part" || channel.strip.kind==="chords"; width: channel.strip.kind==="part" ? 24:32; height: 26; text: "S"; sign: "listen"; hint: root.fill(qsTr("%1 allein"),channel.title); chosen: channel.strip.solo; onClicked: root.mix(channel.index,{solo:!channel.strip.solo},false) }
            Tool {
                id: frontButton
                objectName: "front"+channel.index
                readonly property string degree: (root.depths.find(d=>d[1]===channel.strip.depth) || [channel.strip.depth+" %"])[0]
                visible: channel.strip.kind==="part"
                width: 36; height: 26; small: true
                text: qsTr("Vorn"); chosen: channel.strip.front
                hint: root.fill(qsTr("%1 steht vorn, die anderen machen Platz (%2). Rechtsklick wählt, wie weit."),channel.title,degree)
                Accessible.checkable: true; Accessible.checked: chosen
                onClicked: root.mix(channel.index,{front:!channel.strip.front},false)
                TapHandler { acceptedButtons: Qt.RightButton; onTapped: root.askDepth(channel.index,frontButton) }
                Keys.onMenuPressed: root.askDepth(channel.index,frontButton)
            }
        }
    }
    component Divider: Rectangle { width: 1; height: 20; y: 6; color: root.separator }
    Rectangle {
        width: parent.width; height: 100; color: root.surface
        // Freie Stellen der Leiste bewegen das Fenster wie eine Titelzeile.
        Item {
            objectName: "topGrip"
            anchors.fill: parent; enabled: root.knobsShown>0
            DragHandler { target: null; onActiveChanged: if(active)root.startSystemMove() }
            TapHandler { onDoubleTapped: velinBridge.tapped(root) }
        }
        Text {
            objectName: "topName"
            x: fileTools.x+fileTools.width+14; y: 10; height: 32; width: playTools.x-14-x
            visible: root.knobsShown>0 && width>=60
            text: root.name; elide: Text.ElideMiddle; verticalAlignment: Text.AlignVCenter
            color: root.muted; font.pixelSize: 13
        }
        Row {
            id: fileTools
            objectName: "fileTools"
            x: Math.max(12,root.knobsShown); y: 10; spacing: 4
            Behavior on x { enabled: root.ready && !root.reduce; NumberAnimation { duration: root.swift(210); easing.type: Easing.OutCubic } }
            Tool { sign:"new"; text: qsTr("Neu"); hint:root.tip("new",qsTr("Neu")); onClicked: root.guard("new") }
            Tool {
                objectName: "openButton"; sign:"open"; lists:true
                text: qsTr("Öffnen"); hint:root.tip("open",qsTr("Öffnen"))
                onClicked: root.recent.length || root.stateData.path ? openMenu.open():root.guard("open")
                List {
                    id: openMenu
                    objectName: "openMenu"
                    y: parent.height+4; width: 420
                    Command { sign:"open"; text:qsTr("Datei wählen …   ⌘O"); onTriggered:root.guard("open") }
                    Command { objectName:"windowItem"; sign:"window"; text:qsTr("In neuem Fenster …   ⇧⌘O"); onTriggered:windowDialog.open() }
                    Command { objectName:"blankItem"; sign:"new"; text:qsTr("Leeres neues Fenster   ⇧⌘N"); onTriggered:root.openWindow() }
                    Command { objectName:"versionsItem"; sign:"history"; text:qsTr("Frühere Fassungen dieser Datei …"); enabled:!!root.stateData.path; onTriggered:root.guard("versions") }
                    Gap {}
                    Repeater {
                        model: root.recent
                        Command {
                            required property string modelData
                            text: root.fileName(modelData)+"     "+modelData.replace(/^\/Users\/[^/]+/,"~").replace(/\/[^/]*$/,"")
                            onTriggered: root.guard("open:"+modelData)
                        }
                    }
                }
            }
            Tool { sign:"save"; text: qsTr("Speichern"); hint:root.tip("save",qsTr("Speichern")); onClicked: root.save() }
            Tool { tag:"export"; sign:"export"; visible:root.shows(tag); text: qsTr("Export"); hint: root.tip("export",qsTr("Als Noten, Bild, Audio, MusicXML oder MIDI exportieren")); onClicked: exportPanel.open() }
            Divider { visible: !root.proof }
            Tool { visible: !root.proof; sign:"undo"; text:qsTr("Rückgängig"); hint:root.tip("undo",qsTr("Rückgängig")); enabled: !!root.stateData.undo; onClicked: root.send({op:"undo"}) }
            Tool { visible: !root.proof; sign:"redo"; text:qsTr("Wiederholen"); hint:root.tip("redo",qsTr("Wiederholen")); enabled: !!root.stateData.redo; onClicked: root.send({op:"redo"}) }
        }
        Row {
            id: playTools
            objectName: "playTools"
            // In der Mitte, solange links genug Platz bleibt.
            x: Math.max(Math.round((parent.width-width)/2),fileTools.x+fileTools.width+12)
            y: 10; spacing: 4
            Tool { text: "|◀"; hint: qsTr("An den Anfang"); onClicked: {root.stopPlayback();root.slot=0;root.keepVisible()} }
            Tool { text: root.playing && !root.paused ? "Ⅱ":"▶"; hint:qsTr("Wiedergabe oder Pause (Leertaste)"); enabled:!root.proof; primary:true; width:36; onClicked: root.play(false) }
            Tool { text:"■"; hint:qsTr("Stopp"); enabled:root.playing || root.recording; onClicked:root.recording ? root.finishTake():root.stopPlayback() }
            Tool {
                objectName:"recordButton"; visible:root.shows("record"); text:"●"; enabled:!root.proof; chosen:root.recording
                hint:root.recording ? qsTr("Aufnahme beenden (Leertaste oder Esc)"):root.fill(qsTr("%1, Rechtsklick für eigenen Puls und Vorzähler"),root.tip("record",qsTr("Aufnehmen")))
                onClicked:root.record(false)
                TapHandler { acceptedButtons: Qt.RightButton; onTapped: recordMenu.popup() }
                List {
                    id: recordMenu
                    objectName: "recordMenu"
                    width: 300
                    Command { text:qsTr("Zum Klick aufnehmen"); onTriggered:root.record(false) }
                    Command { objectName:"pulseItem"; text:qsTr("Mit eigenem Puls aufnehmen"); onTriggered:root.record(true) }
                    Gap {}
                    Repeater {
                        model: [qsTr("Ohne Vorzähler"),qsTr("Einen Takt vorzählen"),qsTr("Zwei Takte vorzählen"),qsTr("Drei Takte vorzählen"),qsTr("Vier Takte vorzählen")]
                        Command { required property int index; required property string modelData; text:(root.recordCount===index ? "✓  ":"")+modelData; onTriggered:root.recordCount=index }
                    }
                    Gap {}
                    Command { text:qsTr("Aus der Leiste nehmen"); onTriggered:root.tuck("record",true) }
                }
            }
            Tool {
                tag:"click"; visible: root.width>=900 && root.shows(tag); sign:"metronome"; both:true; lists:true
                text: Math.round(root.speed*100)+" %"; hint:qsTr("Übetempo, Schleife und Metronom")
                chosen: root.looped || root.click || root.countIn>0
                onClicked: speedMenu.open()
                List {
                    id: speedMenu
                    objectName: "speedMenu"
                    Repeater {
                        model: [0.5,0.75,1,1.25,1.5]
                        delegate: Command {
                            required property real modelData
                            // Schleife und Vorzähler gelten ab dem nächsten Start, alles andere sofort.
                            objectName: "speed"+Math.round(modelData*100)
                            text: (root.speed===modelData ? "✓  ":"")+Math.round(modelData*100)+" %"; enabled: !root.recording
                            onTriggered: root.speed=modelData
                        }
                    }
                    Gap {}
                    Command {
                        objectName:"repeatsItem"
                        text:qsTr("Wiederholungen spielen");enabled:!root.recording;checkable:true;checked:root.stateData.repeats!==false
                        onTriggered:root.toggleRepeats()
                    }
                    List {
                        objectName: "hopMenu"
                        title: qsTr("Klick beim Abspielen")
                        Repeater {
                            model: root.hops
                            Command { required property var modelData; objectName:modelData[1] ? "hopBeat":"hopNow"; text:(root.hopInTime===modelData[1] ? "✓  ":"")+modelData[0]; onTriggered:root.hopInTime=modelData[1] }
                        }
                    }
                    List {
                        objectName: "followMenu"
                        title: qsTr("Bild bei der Wiedergabe")
                        Repeater {
                            model: root.followings
                            Command { required property var modelData; text:root.fill(qsTr("%1Bild %2"),(root.follow===modelData[1] ? "✓  ":""),modelData[0]); onTriggered:root.follow=modelData[1] }
                        }
                    }
                    List {
                        id: midiMenu
                        title: root.fill(qsTr("MIDI-Tastatur%1"),(root.midiDevices.length ? "":qsTr("   ·   keine gefunden")))
                        Repeater {
                            model: [{id:"",name:qsTr("Alle Geräte")}].concat(root.midiDevices,[{id:"off",name:qsTr("Aus")}])
                            Command { required property var modelData; text:(root.midiDevice===modelData.id ? "✓  ":"")+modelData.name; onTriggered:root.midiDevice=modelData.id }
                        }
                        Gap {}
                        Repeater {
                            model: [[qsTr("Schreibweise nach Tonart"),""],[qsTr("Kreuze bevorzugen"),"sharps"],[qsTr("Be bevorzugen"),"flats"]]
                            Command { required property var modelData; text:(root.midiSpelling===modelData[1] ? "✓  ":"")+modelData[0]; onTriggered:root.midiSpelling=modelData[1] }
                        }
                        Gap {}
                        Command { objectName:"machineItem"; text:qsTr("Maschinensteuerung (MMC) folgen"); checkable:true; checked:root.machined; onTriggered:root.machined=!root.machined }
                    }
                    Command {
                        objectName:"loopItem"
                        text:qsTr("Schleife");enabled:!root.playing;checkable:true;checked:root.looped
                        onTriggered:root.toggleLoop()
                    }
                    Command { objectName:"previewItem"; text:qsTr("Noten klingen beim Schreiben und Anklicken"); checkable:true; checked:root.preview; onTriggered:root.preview=!root.preview }
                    Command {
                        objectName:"clickItem"
                        text:qsTr("Metronom");enabled:!root.recording;checkable:true;checked:root.click
                        onTriggered:root.click=!root.click
                    }
                    Command {
                        text:qsTr("Einen Takt vorzählen");enabled:!root.playing;checkable:true;checked:root.countIn>0
                        onTriggered:root.countIn=root.countIn ? 0:1
                    }
                }
            }
        }
        Row {
            id: viewTools
            objectName: "viewTools"
            anchors.right: parent.right; anchors.rightMargin: 12; y: 10; spacing: 4
            Tool { tag:"theme"; sign:root.dark ? "sun":"moon"; visible:root.shows(tag); text: root.dark ? qsTr("Hell"):qsTr("Dunkel"); hint:root.dark ? qsTr("Helle Oberfläche"):qsTr("Dunkle Oberfläche"); onClicked: root.fadeOver(()=>{root.scheme=root.dark ? "light":"dark"}) }
            Divider {}
            Tool { objectName:"palettesButton"; sign:"palettes"; text:qsTr("Paletten"); hint:root.tip("palettes",qsTr("Zeichen nach Gruppen und eigene Sammlungen")); enabled:!root.proof; chosen:root.palettesOpen; onClicked:root.palettesOpen=!root.palettesOpen }
            Tool { tag:"mixer"; objectName:"mixerButton"; sign:"mixer"; visible:root.shows(tag); text:qsTr("Mischer"); hint:qsTr("Mischer mit Pegel, Panorama, Stumm und Solo (/mischer)"); enabled:!root.proof; chosen:root.mixerOpen; onClicked:root.mixerOpen=!root.mixerOpen }
            Tool { sign:"properties"; text:qsTr("Eigenschaften"); hint:root.tip("properties",qsTr("Eigenschaften")); enabled:!root.proof; chosen: root.propertiesOpen; onClicked: root.propertiesOpen=!root.propertiesOpen }
        }
        Row {
            x: 12; y: 56; spacing: 3; visible: !root.proof
            Tool { sign:"cursor"; text: qsTr("Auswahl"); hint:qsTr("Auswählen und bearbeiten (Esc)"); chosen: !root.writing; onClicked: root.writing=false }
            Tool {
                objectName: "writeButton"; sign:"pen"; lists:true; both:root.entry!=="normal"
                text: root.entry==="normal" ? qsTr("Schreiben"):root.entries.find(e=>e[0]===root.entry)[1]
                chosen: root.writing; hint: root.writing ? qsTr("Eingabeart wählen"):qsTr("Schreiben (N), ein zweiter Klick wählt die Eingabeart")
                onClicked: { if(root.writing)entryMenu.open(); else root.writing=true }
                List {
                    id: entryMenu
                    objectName: "entryMenu"
                    y: parent.height+4; width: 430
                    Repeater {
                        model: root.entries
                        Command {
                            required property int index
                            required property var modelData
                            text: (root.entry===modelData[0] ? "✓  ":"")+modelData[1]+[qsTr("   Wert wählen, Töne setzen"),qsTr("   Töne vormerken, 1–7 setzt"),qsTr("   1–7 setzt sofort"),qsTr("   Töne ersetzen, Rhythmus bleibt"),qsTr("   Töne schieben alles Folgende weiter")][index]
                            onTriggered: root.enterBy(modelData[0])
                        }
                    }
                }
            }
            Tool { tag:"rest"; sign:"rest"; visible:root.shows(tag); text: qsTr("Pause"); hint:root.tip("rest",qsTr("Pause")); chosen: root.rest && root.writing; onClicked: {root.rest=!root.rest; root.writing=true} }
            Divider {}
            Repeater {
                model: ["\ue1d1","\ue1d0","\ue1d2","\ue1d3","\ue1d5","\ue1d7","\ue1d9","\ue1db","\ue1dd"]
                delegate: Tool {
                    required property int index
                    required property string modelData
                    readonly property int power: 2-index
                    // Longa und Brevis brauchen einen Takt, der sie fasst.
                    visible: power>0 ? root.currentBar && root.currentBar.ticks>=root.whole*Math.pow(2,power) || chosen
                                     : index<6 || root.width>=[860,900,940][index-6]+(root.currentBar && root.currentBar.ticks>=2*root.whole ? 80:0) || chosen
                    text: modelData; width: 32; plan: ["g20 "+(index<3 ? [7.4,7,8][index]:9)+" "+(index<3 ? 14:18)+" "+modelData]
                    hint: [qsTr("Longa (9)"),qsTr("Brevis (8)"),qsTr("Ganze (7)"),qsTr("Halbe (6)"),qsTr("Viertel (5)"),qsTr("Achtel (4)"),qsTr("Sechzehntel (3)"),qsTr("Zweiunddreißigstel (2)"),qsTr("Vierundsechzigstel (1)")][index]
                    chosen: root.length === power
                    onClicked: root.selectDuration(power)
                }
            }
            Divider {}
            Repeater {
                model: ["\ue260","\ue261","\ue262"]
                delegate: Tool {
                    required property int index
                    required property string modelData
                    tag: "flat"; visible: root.width>=960 && root.shows(tag)
                    text: modelData; width: 30; plan: ["g19 "+[9.6,9.9,9.3][index]+" "+[14.6,12,12][index]+" "+modelData]
                    hint: root.tip(["flat","natural","sharp"][index])
                    chosen: root.writing && root.accidental===index-1
                    onClicked: root.alter(index-1)
                }
            }
            Tool {tag:"dot";visible:root.shows(tag);text:"·";sign:"dot";hint:root.tip("dot");chosen:root.dots===1; onClicked:root.toggleDot()}
            Tool {objectName:"doubleDotButton";tag:"doubleDot";visible:root.width>=1000 && root.shows(tag);text:"··";sign:"dots";hint:qsTr("Zwei Punkte (⇧.)");chosen:root.dots===2; onClicked:root.toggleDot(2)}
            Tool {tag:"tie";visible:root.shows(tag);text:"‿";sign:"tie";objectName:"tieButton";hint:root.tip("tie");chosen:!!root.selected && root.selected.tied;onClicked:root.toggleTie()}
            Tool {tag:"slash";visible:!!root.board && root.shows(tag);text:"𝄍";sign:"slash";objectName:"slashButton";hint:root.tip("slash",qsTr("Rhythmus als Schrägstrich, spielt das Akkordsymbol darüber"));chosen:!!root.selected && root.lookOf("slash")!=="none";onClicked:root.strum()}
            Tool {tag:"group3";lists:true;visible:root.shows(tag);plan:Draw.tuplet((root.groupShown || root.ratio)[0]);text:String((root.groupShown || root.ratio)[0]);objectName:"tripletButton";hint:qsTr("Teilung wählen (⌘3 Triole, ⌘5 Quintole …)");chosen:!!root.groupShown;onClicked:tupletMenu.open()
                List {
                    id: tupletMenu
                    objectName: "tupletMenu"
                    y: parent.height+4
                    Repeater {
                        model: root.divisions
                        Command { required property var modelData; text:(root.isGroup(modelData) ? "✓  ":"")+modelData[2]+"   "+modelData[0]+":"+modelData[1]+"   ⌘"+modelData[0]; onTriggered:root.divide(modelData.slice(0,2)) }
                    }
                    Gap {}
                    Command { text:qsTr("Anderes Verhältnis, etwa 7:5 …"); onTriggered:commands.open() }
                    List {
                        objectName: "nestMenu"
                        title: qsTr("Nur diesen Wert teilen"); enabled: !!root.selected && root.selected.triplet
                        Repeater {
                            model: root.divisions
                            Command { required property var modelData; text:modelData[2]+"   "+modelData[0]+":"+modelData[1]; onTriggered:root.group(modelData.slice(0,2),true) }
                        }
                    }
                    Gap { visible: !!root.selected && root.selected.triplet }
                    Repeater {
                        model: !!root.selected && root.selected.triplet ? [[qsTr("Zahl zeigen"),{number:"Normal"}],[qsTr("Verhältnis zeigen"),{number:"Ratio"}],[qsTr("Zahl verstecken"),{number:"None"}],[qsTr("Klammer zeigen"),{bracket:true}],[qsTr("Klammer verstecken"),{bracket:false}],[qsTr("Zahl darüber"),{side:"above"}],[qsTr("Zahl darunter"),{side:"below"}],[qsTr("Lage automatisch"),{side:"auto"}]]:[]
                        Command { required property var modelData; text:modelData[0]; onTriggered:root.send(Object.assign({op:"tupletnumber",staff:root.staff,voice:root.voice,slot:root.slot},modelData[1])) }
                    }
                }
            }
            Divider {}
            Tool { tag:"meter"; visible:root.shows(tag); objectName:"meterButton"; width:Math.max(34,18+8*text.length/2); grid:0; plan:Draw.meter(text,4.6); readonly property var own:root.ownMeter || root.currentBar;text:!own ? "4/4":own.classic ? (own.denominator===2 ? "C|":"C"):own.numerator+"/"+own.denominator;hint:qsTr("Taktart ändern");onClicked:root.editMeter("") }
            Tool { tag:"key"; visible:root.width>=900 && root.shows(tag); objectName:"keyButton"; readonly property var fifths:root.fifthsOf(root.currentBar ? root.currentBar.key_name:""); width:fifths===null ? Math.max(32,implicitContentWidth+22):46+4*Math.abs(fifths); grid:0; plan:fifths===null ? []:["= 4","g16 -13 4 \ue050"].concat(Draw.key(fifths,4)); text:root.currentBar ? qsTr(root.currentBar.key_name):qsTr("C-Dur");hint:text+"   ·   "+(root.frame.written ? qsTr("Klingende Tonart ändern (/tonart)"):qsTr("Tonart ändern (/tonart)"));onClicked:root.editKey("") }
            Divider {}
            Tool { sign:"command"; text:"/"; hint:qsTr("Zeichen, Ausdruck oder Befehl eingeben (/)"); onClicked: commands.open() }
            Tool { tag:"transpose"; sign:"transpose"; objectName:"transposeButton"; visible:root.width>=820 && root.shows(tag); text:qsTr("Transponieren"); hint:root.tip("transpose",qsTr("Akkord oder Bereich transponieren")); enabled:!!root.selected; onClicked:root.editTranspose() }
            Tool { tag:"letters"; sign:"piano"; objectName:"lettersButton"; visible:root.shows(tag); text:qsTr("Noten tippen"); hint:qsTr("Noten mit den Buchstaben C bis H schreiben. Ausgeschaltet wechselt F die Ansicht"); chosen:root.spelt; onClicked:root.toggleLetters() }
            Tool { tag:"erase"; sign:"trash"; objectName:"eraseButton"; visible:root.shows(tag); text: qsTr("Löschen"); hint: qsTr("Notenkopf oder Pause entfernen"); onClicked: root.erase() }
        }
        Row {
            visible: root.proof; x:12; y:56; spacing:12
            Tool {sign:"back";both:true;text:qsTr("Zurück"); hint:qsTr("Zurück zur vorigen Ansicht (P)"); primary:true; onClicked:root.toggleProof()}
            Text { y:8; text:qsTr("Druckprobe   ·   A4   ·   Doppelklick auf eine Note zum Bearbeiten"); color:root.muted }
        }
        Rectangle { y: 99; width: parent.width; height: 1; color: root.separator }
    }

    // Layout der gezeigten Ansicht. Das Fenster liegt neben dem Blatt, damit
    // jede Änderung sofort zu sehen ist.
    Rectangle {
        id: layoutPanel
        objectName: "layoutPanel"
        width: 340; height: area.height; y: 100; x: root.width-width
        z: 2
        visible: layoutGlide.seen
        transform: Glide { id: layoutGlide; open: root.layoutOpen; dx: 340 }
        Keys.onEscapePressed: root.closeLayout()
        color: root.surface
        property var names: []
        // Seiten jeder Stimme, erst auf Wunsch gezählt.
        property var counted: null
        // Änderungen gelten für alle Stimmen statt nur für die gezeigte.
        property bool every: false
        readonly property bool single: typeof root.frame.part==="number"
        readonly property bool wide: every && single
        readonly property int lastRows: root.stateData.systems.filter(s=>s[0]===root.pages-1).length
        readonly property int lastBars: root.stateData.bars.length-root.systems[root.systems.length-1]
        readonly property var ready: [
            [qsTr("Standard"),{}],
            [qsTr("Kompakt"),{size:90,density:80,rowGap:85,staffGap:90,topGap:85,balance:1}],
            [qsTr("Sehr eng"),{size:80,density:65,air:75,rowGap:70,staffGap:80,handGap:85,topGap:75,balance:1}],
            [qsTr("Luftig"),{density:125,rowGap:125,staffGap:115,balance:1}],
            [qsTr("Groß"),{size:130,density:105,rowGap:110,balance:1}]
        ]
        function show() { names=root.partNames(); counted=null }
        function change(wish) { counted=null; return root.send(Object.assign({op:"paging"},wide ? {all:true}:{},wish)) }
        function apply(values) { return change(Object.assign({reset:true},values)) }
        function save(pages) { counted=null; return root.saveSheets(wide,pages) }
        function go(by) {
            const at=(single ? root.frame.part:-1)+by
            if(at<-1 || at>=names.length)return
            visit(at)
        }
        function visit(at) { root.look(at<0 ? null:at,at>=0); area.contentY=0 }
        function count() {
            const reply=JSON.parse(velinBridge.request('{"op":"sheets"}'))
            if(reply.error)root.fail(reply.error);else counted=reply
        }
        function store(name) {
            if(!name)return
            const page=root.sheetPage, own={size:page.wish}
            for(const key of ["density","air","bars","exact","balance","last","indent","rowGap","staffGap","handGap","rows","foot","firstGap","topGap","tailGap","margin","outer","mirror","weight","face","spread","most"])if(page[key]!==undefined)own[key]=page[key]
            if(pageDialog.names.includes(page.paper))own.paper=page.paper;else own.mm=page.mm
            root.ownLayouts=root.ownLayouts.filter(l=>l.name!==name).concat([{name:name,values:own}])
        }
        component LayoutHeading: Text { width:308; topPadding:8; color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
        // Name, kleiner, Wert zum Tippen, größer.
        component LayoutMeasure: Item {
            id: gauge
            required property var modelData
            width: 308; height: 32
            Text { width:168; height:32; elide:Text.ElideRight; verticalAlignment:Text.AlignVCenter; text:gauge.modelData.name; color:root.ink; font.pixelSize:13
                HoverHandler { id: gaugeHover }
                ToolTip.text: gauge.modelData.tip || ""; ToolTip.visible: !!gauge.modelData.tip && gaugeHover.hovered; ToolTip.delay: 520
            }
            Tool { x:170; objectName:"layout-"+gauge.modelData.key+"-less"; text:"−"; hint:root.fill(qsTr("%1 verkleinern"),gauge.modelData.name); enabled:gaugeField.now>gaugeField.least; onClicked:gaugeField.put(Math.max(gaugeField.least,gaugeField.now-gauge.modelData.by)) }
            NumberField {
                id: gaugeField
                objectName: "layout-"+gauge.modelData.key
                x: 206; y: 1
                name: gauge.modelData.name; now: root.sheetPage[gauge.modelData.key==="size" ? "wish":gauge.modelData.key] ?? 0
                unit: gauge.modelData.unit; none: gauge.modelData.auto || ""; whole: !!gauge.modelData.auto
                least: gauge.modelData.from; greatest: gauge.modelData.to
                onChosen: value => layoutPanel.change({[gauge.modelData.key]:value})
            }
            Tool { x:274; objectName:"layout-"+gauge.modelData.key+"-more"; text:"+"; hint:root.fill(qsTr("%1 vergrößern"),gauge.modelData.name); enabled:gaugeField.now<gaugeField.greatest; onClicked:gaugeField.put(Math.min(gaugeField.greatest,gaugeField.now+gauge.modelData.by)) }
        }
        component LayoutChoice: Row {
            id: choice
            required property var modelData
            spacing: 2
            Text { width:choice.modelData.wide ?? 128; height:32; verticalAlignment:Text.AlignVCenter; text:choice.modelData.name; color:root.ink; font.pixelSize:13 }
            Repeater {
                model: choice.modelData.all
                delegate: Tool {
                    required property var modelData
                    objectName: "layout-"+choice.modelData.key+modelData[1]
                    text: modelData[0]; chosen: root.sheetPage[choice.modelData.key]===modelData[1]
                    onClicked: layoutPanel.change({[choice.modelData.key]:modelData[1]})
                }
            }
        }
        Rectangle { width: 1; height: parent.height; color: root.separator }
        MouseArea { anchors.fill: parent; onClicked: layoutPanel.forceActiveFocus() }
        Flickable {
            anchors.fill: parent; clip: true; contentHeight: layoutColumn.height+32
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            Column {
                id: layoutColumn
                x: 16; y: 16; spacing: 4
                Row {
                    Text { text:qsTr("Layout"); width:276; height:32; font.pixelSize:15; font.weight:Font.DemiBold; verticalAlignment:Text.AlignVCenter; color:root.ink }
                    Tool { id:layoutClose; objectName:"layoutClose"; text:"×"; hint:qsTr("Panel schließen"); onClicked:root.closeLayout() }
                }
                Row {
                    spacing: 2
                    Tool { objectName:"layoutBack"; text:"‹"; hint:qsTr("Vorige Stimme"); enabled:layoutPanel.single; onClicked:layoutPanel.go(-1) }
                    Tool {
                        objectName:"layoutView"; width:236; lists:true
                        text:root.frame.part===null ? qsTr("Partitur"):root.frame.title || qsTr("Auszug")
                        hint:qsTr("Partitur oder Stimme wählen, deren Layout du änderst")
                        onClicked:layoutViews.popup(0,height)
                        List {
                            id: layoutViews
                            objectName: "layoutViews"
                            Command { text:qsTr("Partitur"); checkable:true; checked:root.frame.part===null; onTriggered:layoutPanel.visit(-1) }
                            Repeater {
                                model: layoutPanel.names
                                Command { required property int index; required property string modelData; text:modelData; checkable:true; checked:root.frame.part===index; onTriggered:layoutPanel.visit(index) }
                            }
                        }
                    }
                    Tool { objectName:"layoutNext"; text:"›"; hint:qsTr("Nächste Stimme"); enabled:root.frame.part===null || layoutPanel.single && root.frame.part<layoutPanel.names.length-1; onClicked:layoutPanel.go(1) }
                }
                Text {
                    objectName:"layoutFacts"; width:308; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12
                    text:(root.pages===1 ? qsTr("Eine Seite"):root.fill(qsTr("%1 Seiten"),root.pages))
                        +(root.pages>1 ? "   ·   "+(layoutPanel.lastRows===1 ? qsTr("auf der letzten nur eine Zeile"):root.fill(qsTr("auf der letzten %1 Zeilen"),layoutPanel.lastRows)):"")
                        +(root.systems.length>1 && layoutPanel.lastBars===1 ? "   ·   "+qsTr("in der letzten Zeile nur ein Takt"):"")
                }
                Row {
                    visible: layoutPanel.single && layoutPanel.names.length>1
                    spacing: 2
                    Text { width:70; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Gilt für"); color:root.ink; font.pixelSize:13 }
                    Tool { objectName:"layoutOne"; text:qsTr("diese Stimme"); chosen:!layoutPanel.every; onClicked:layoutPanel.every=false }
                    Tool { objectName:"layoutEvery"; text:qsTr("alle Stimmen"); hint:qsTr("Jede Änderung in diesem Fenster gilt für die Auszüge aller Instrumente, die Partitur bleibt"); chosen:layoutPanel.every; onClicked:layoutPanel.every=true }
                }
                LayoutHeading { text:qsTr("Fertige Layouts") }
                Flow {
                    width: 308; spacing: 2
                    Repeater {
                        model: layoutPanel.ready
                        delegate: Tool { required property int index; required property var modelData; objectName:"layoutReady"+index; text:modelData[0]; onClicked:layoutPanel.apply(modelData[1]) }
                    }
                    Repeater {
                        model: root.ownLayouts
                        delegate: Row {
                            id: ownLayout
                            required property int index
                            required property var modelData
                            Tool { objectName:"layoutOwn"+ownLayout.index; text:ownLayout.modelData.name; hint:qsTr("Eigenes Layout anwenden"); onClicked:layoutPanel.apply(ownLayout.modelData.values) }
                            Tool { width:24; text:"×"; hint:root.fill(qsTr("„%1“ nicht mehr anbieten"),ownLayout.modelData.name); onClicked:root.ownLayouts=root.ownLayouts.filter(l=>l.name!==ownLayout.modelData.name) }
                        }
                    }
                }
                Row {
                    spacing: 4
                    FormField {
                        id: layoutName; objectName:"layoutName"; width:190; height:32; maximumLength:40; font.pixelSize:13
                        activeFocusOnTab:true; Accessible.name:qsTr("Name für dieses Layout")
                        Text { x:10; anchors.verticalCenter:parent.verticalCenter; visible:!layoutName.text; text:qsTr("Name für dieses Layout"); color:root.muted; font.pixelSize:13 }
                        onAccepted: {layoutPanel.store(text.trim());text=""}
                    }
                    Tool { objectName:"layoutStore"; text:qsTr("Merken"); hint:qsTr("Dieses Layout für alle Partituren merken"); enabled:!!layoutName.text.trim(); onClicked:{layoutPanel.store(layoutName.text.trim());layoutName.text=""} }
                }
                LayoutHeading { text:qsTr("Seiten sparen") }
                Flow {
                    width: 308; spacing: 2
                    Tool { objectName:"layoutLess"; text:qsTr("Eine Seite weniger"); hint:qsTr("Rückt erst Noten und Zeilen zusammen und verkleinert die Noten nur, wenn das nicht reicht"); enabled:layoutPanel.wide || root.pages>1; onClicked:layoutPanel.save() }
                    Tool { objectName:"layoutOnto"; lists:true; text:qsTr("Auf höchstens …"); hint:qsTr("Seitenzahl wählen, auf die alles passen soll"); enabled:layoutPanel.wide || root.pages>1; onClicked:layoutCounts.popup(0,height)
                        List {
                            id: layoutCounts
                            Repeater {
                                model: layoutPanel.wide ? 8:Math.min(12,root.pages-1)
                                Command { required property int index; text:index ? root.fill(qsTr("%1 Seiten"),index+1):qsTr("Eine Seite"); onTriggered:layoutPanel.save(index+1) }
                            }
                        }
                    }
                }
                Text { width:308; topPadding:8; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr("Klicke auf einen Wert und tippe ihn ein, auch mit Komma wie 87,5. ↑ und ↓ ändern um 1, mit ⇧ um 0,1.") }
                LayoutHeading { text:qsTr("Noten") }
                Repeater {
                    model: [{key:"size",name:qsTr("Notengröße"),unit:" %",by:5,from:20,to:400},
                        {key:"density",name:qsTr("Notenabstand"),unit:" %",by:5,from:20,to:1000,tip:qsTr("Wie weit die Noten von sich aus auseinander stehen. Weniger bringt mehr Takte in eine Zeile.")},
                        {key:"air",name:qsTr("Engster Abstand"),unit:" %",by:25,from:0,to:1000,tip:qsTr("Luft, die zwischen den engsten Noten immer frei bleibt")},
                        {key:"weight",name:qsTr("Linienstärke"),unit:" %",by:10,from:10,to:500}]
                    delegate: LayoutMeasure {}
                }
                Text {
                    width:308; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12
                    visible:root.sheetPage.size<root.sheetPage.wish
                    text:root.fill(qsTr("Damit das größte System auf die Seite passt, sind es jetzt %1 %. Größeres Papier schafft Platz."),root.decimals(root.sheetPage.size))
                }
                LayoutHeading { text:qsTr("Zeilen") }
                Repeater {
                    model: [{key:"bars",name:qsTr("Takte je Zeile"),unit:"",auto:qsTr("auto"),by:1,from:0,to:100,tip:qsTr("0 oder auto richtet sich nach dem Platz")}]
                    delegate: LayoutMeasure {}
                }
                Repeater {
                    model: [{key:"exact",name:qsTr("Diese Zahl ist"),all:[[qsTr("Höchstzahl"),0],[qsTr("genau"),1]]}]
                    delegate: LayoutChoice { visible:root.sheetPage.bars>0 }
                }
                Repeater {
                    model: [{key:"balance",name:qsTr("Takte verteilen"),all:[[qsTr("normal"),0],[qsTr("gleichmäßig"),1]],wide:120},{key:"last",name:qsTr("Letzte Zeile"),all:[[qsTr("volle Breite"),0],[qsTr("so weit nötig"),1]],wide:84}]
                    delegate: LayoutChoice {}
                }
                Repeater {
                    model: [{key:"indent",name:qsTr("Einzug am Anfang"),unit:" mm",by:5,from:0,to:150}]
                    delegate: LayoutMeasure {}
                }
                LayoutHeading { text:qsTr("Abstände") }
                Repeater {
                    model: [{key:"rowGap",name:root.frame.staves.length>1 ? qsTr("Zwischen Systemen"):qsTr("Zwischen Zeilen"),unit:" %",by:5,from:5,to:1000,tip:qsTr("Zeichen halten sich auch bei kleinem Wert auseinander")}]
                        .concat(root.frame.staves.length>1 ? [{key:"staffGap",name:qsTr("Zwischen Instrumenten"),unit:" %",by:5,from:10,to:1000},{key:"handGap",name:qsTr("Innerhalb eines Instruments"),unit:" %",by:5,from:10,to:1000,tip:qsTr("Etwa zwischen linker und rechter Hand")}]:[])
                    delegate: LayoutMeasure {}
                }
                Repeater {
                    model: [{key:"spread",name:qsTr("Seite füllen"),all:[[qsTr("nein"),0],[qsTr("Systeme"),1],[qsTr("auch Zeilen"),2]],wide:78}]
                    delegate: LayoutChoice {}
                }
                LayoutHeading { text:qsTr("Seite") }
                Row {
                    spacing: 4
                    Text { width:130; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Blatt"); color:root.ink; font.pixelSize:13 }
                    NumberField { objectName:"layoutWide"; y:1; width:72; name:qsTr("Breite in Millimetern"); now:root.sheetPage.mm[0]; unit:" mm"; least:90; greatest:1200; onChosen:value=>layoutPanel.change({mm:[value,root.sheetPage.mm[1]]}) }
                    Text { width:16; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:"×"; color:root.muted; font.pixelSize:13 }
                    NumberField { objectName:"layoutHigh"; y:1; width:72; name:qsTr("Höhe in Millimetern"); now:root.sheetPage.mm[1]; unit:" mm"; least:90; greatest:1200; onChosen:value=>layoutPanel.change({mm:[root.sheetPage.mm[0],value]}) }
                }
                Repeater {
                    model: [{key:"rows",name:root.frame.staves.length>1 ? qsTr("Systeme je Seite"):qsTr("Zeilen je Seite"),unit:"",auto:qsTr("auto"),by:1,from:0,to:100,tip:qsTr("Höchstzahl. 0 oder auto richtet sich nach dem Platz")},
                        {key:"margin",name:root.sheetPage.mirror ? qsTr("Rand innen"):qsTr("Rand links"),unit:" mm",by:1,from:0,to:80},
                        {key:"outer",name:root.sheetPage.mirror ? qsTr("Rand außen"):qsTr("Rand rechts"),unit:" mm",by:1,from:0,to:80},
                        {key:"foot",name:qsTr("Rand unten"),unit:" mm",by:1,from:0,to:100},
                        {key:"tailGap",name:qsTr("Unter der letzten Zeile"),unit:" %",by:5,from:25,to:1000,tip:qsTr("Raum für tiefe Noten und Zeichen über dem unteren Rand. Was tiefer reicht, bekommt seinen Platz trotzdem.")},
                        {key:"firstGap",name:qsTr("Raum für den Titel"),unit:" %",by:5,from:10,to:1000},
                        {key:"topGap",name:qsTr("Oben auf Folgeseiten"),unit:" %",by:5,from:0,to:1000}]
                    delegate: LayoutMeasure {}
                }
                Flow {
                    width: 308; spacing: 2
                    Tool { objectName:"layoutPage"; text:qsTr("Papier, Schrift, Taktzahlen …"); hint:qsTr("Seite einrichten"); onClicked:pageDialog.open() }
                    Tool { text:qsTr("Alle Umbrüche freigeben"); onClicked:root.send({op:"lock",on:false}) }
                }
                Column {
                    visible: layoutPanel.names.length>1
                    spacing: 4
                    LayoutHeading { text:qsTr("Alle Stimmen") }
                    Tool { objectName:"layoutAll"; primary:true; text:qsTr("Dieses Layout für alle Stimmen"); hint:qsTr("Papier, Größe und Abstände dieser Ansicht gehen an die Auszüge aller Instrumente"); onClicked:{layoutPanel.counted=null;root.layoutForAll()} }
                    Tool { objectName:"layoutCount"; text:qsTr("Seiten aller Stimmen zählen"); onClicked:layoutPanel.count() }
                    Repeater {
                        model: layoutPanel.counted ? layoutPanel.counted.parts:[]
                        delegate: Tool {
                            required property int index
                            required property int modelData
                            objectName: "layoutPart"+index
                            text: (layoutPanel.names[index] ?? "")+"   ·   "+(modelData===1 ? qsTr("Eine Seite"):root.fill(qsTr("%1 Seiten"),modelData))
                            hint: qsTr("Diese Stimme zeigen"); chosen: root.frame.part===index
                            onClicked: layoutPanel.visit(index)
                        }
                    }
                }
                Text { width:308; topPadding:8; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:12; text:qsTr("Jede Änderung wirkt sofort und ist ein Schritt für ⌘Z.") }
            }
        }
    }

    Rectangle {
        id: propertiesPanel
        objectName: "propertiesPanel"
        width: root.propertiesWide; height: area.height; y: 100; x: root.width-width
        z: 1
        visible: propertiesGlide.seen
        transform: Glide { id: propertiesGlide; open: root.propertiesOpen; peek: propertiesBrink.warm ? 44/propertiesPanel.width:0; dx: propertiesPanel.width }
        Keys.onEscapePressed: root.closeProperties()
        color: root.surface
        Rectangle { width: 1; height: parent.height; color: root.separator }
        readonly property real inner: width-34
        MouseArea { anchors.fill: parent }
        Edge {
            objectName: "propertiesEdge"
            x: -5; width: 8; height: parent.height
            now: propertiesPanel.width; least: 304; most: root.propertiesMost
            label: qsTr("Breite der Eigenschaften")
            onSized: to=>root.propertiesWish=to
        }
        Flickable {
            anchors.fill: parent;clip:true;contentHeight:inspector.height+32
            boundsBehavior:Flickable.StopAtBounds
            ScrollBar.vertical:ScrollBar {}
        Column {
            id:inspector
            x: 16; y: 16; spacing: 12
            Row {
                Text { text: qsTr("Eigenschaften"); width: propertiesPanel.inner-30; height: 32; font.pixelSize: 15; font.weight: Font.DemiBold; verticalAlignment: Text.AlignVCenter; color: root.ink }
                Tool { text: "×"; id: propertiesClose; objectName: "propertiesClose"; hint: qsTr("Panel schließen"); onClicked: root.closeProperties() }
            }
            Text { text: root.slot<root.stateData.end ? root.barTitle(root.barOf(root.slot))+"   ·   "+root.lineName(root.staff):qsTr("Ende des Stücks"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Text {
                text: !root.selected ? qsTr("Kein Einsatz ausgewählt"):root.chosenPitch===null ? qsTr("Pause"):root.slashed ? qsTr("Schrägstrich"):root.selected.pitches.map(root.pitchName).join("  ")
                color: root.ink; font.pixelSize: 18; width: propertiesPanel.inner; wrapMode: Text.Wrap
            }
            Row {
                visible: !!root.strung
                Text { width:68; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Tabulatur"); color:root.ink; font.pixelSize:13 }
                Tool { objectName:"showFrets"; text:qsTr("Nur Bünde"); hint:qsTr("Zahlen ohne Notenwerte (/tabulatur bünde)"); chosen:!!root.strung && !root.strung.rhythm; onClicked:root.tabRhythm(false) }
                Tool { objectName:"showRhythm"; text:qsTr("Mit Rhythmus"); hint:qsTr("Hälse, Balken und Pausen zu den Zahlen (/tabulatur rhythmus)"); chosen:!!root.strung && root.strung.rhythm; onClicked:root.tabRhythm(true) }
            }
            Text {
                objectName:"rangeHint"
                visible:!!root.selected && root.selected.beyond>0
                text:!root.selected || root.selected.beyond<2 ? qsTr("Außerhalb der bequemen Lage"):qsTr("Außerhalb des Tonumfangs")
                color:root.ink;font.pixelSize:13;font.weight:Font.Medium
            }
            Row {
                visible: root.chosenPitch!==null && !root.kit && !root.slashed
                Tool { sign:"octaveDown";text:qsTr("− Oktave"); onClicked: root.moveNote(-7) }
                Tool { text: "↓"; hint: qsTr("Eine Stufe tiefer"); onClicked: root.moveNote(-1) }
                Tool { text: "↑"; hint: qsTr("Eine Stufe höher"); onClicked: root.moveNote(1) }
                Tool { sign:"octaveUp";text:qsTr("+ Oktave"); onClicked: root.moveNote(7) }
            }
            Row {
                visible: !!root.selected && !!root.selected.strings && root.chosenPitch!==null && !root.slashed
                Text { objectName:"placeText"; width:140; height:32; verticalAlignment:Text.AlignVCenter; text:root.chosenPlace ? root.fill(qsTr("Saite %1, Bund %2"),root.chosenPlace[0],root.chosenPlace[1]):qsTr("Auf keiner Saite"); color:root.ink; font.pixelSize:13 }
                Tool { objectName:"stringUp"; text:"↑"; hint:qsTr("Auf einer höheren Saite, gleicher Ton (⇧↑)"); onClicked:root.shiftString(-1) }
                Tool { objectName:"stringDown"; text:"↓"; hint:qsTr("Auf einer tieferen Saite, gleicher Ton (⇧↓)"); onClicked:root.shiftString(1) }
                Tool { text:qsTr("Saiten …"); hint:qsTr("Stimmung und Kapodaster (/saiten)"); onClicked:stringPanel.open() }
            }
            Row {
                id: reaches
                objectName: "reachRow"
                readonly property var own: root.partMark && ["dynamic","hairpin"].includes(root.partMark.kind) ? root.partMark:null
                visible: !!own
                Text { width:62; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Gilt für"); color:root.ink; font.pixelSize:13 }
                Repeater {
                    model: [["part",qsTr("Instrument"),qsTr("Alle Zeilen und Stimmen des Instruments")],["staff",qsTr("Zeile"),qsTr("Nur diese Notenzeile, etwa die linke Hand (/zeile p)")],["voice",qsTr("Stimme"),qsTr("Nur eine Stimme dieser Zeile (/stimme 2 p)")]]
                    delegate: Tool {
                        required property var modelData
                        objectName:"reach-"+modelData[0]; text:modelData[1]; hint:modelData[2]
                        chosen:!!reaches.own && (reaches.own.reach || "part")===modelData[0]
                        onClicked:root.send({op:"reach",id:reaches.own.id,staff:reaches.own.staff,voice:reaches.own.voice ?? root.voice,to:modelData[0]})
                    }
                }
            }
            Column {
                id: chordPanel
                objectName: "chordPanel"
                readonly property var own: root.chordMark
                readonly property var now: root.frame.page.chords || {}
                visible: !!own || root.chordWaysOpen
                width: propertiesPanel.inner; spacing: 6
                Item {
                    width:propertiesPanel.inner; height:30
                    Text { width:200; height:parent.height; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:chordPanel.own ? root.fill(qsTr("Akkordsymbol   ·   %1"),chordPanel.own.shown):qsTr("Akkordsymbole"); color:root.ink; font.pixelSize:13; font.weight:Font.DemiBold }
                    Tool { x:propertiesPanel.inner-width; objectName:"chordAll"; text:root.chordWaysOpen ? qsTr("Weniger"):qsTr("Alle"); hint:qsTr("Schreibweise jeder Akkordart (/schreibweise)"); onClicked:root.chordWaysOpen=!root.chordWaysOpen }
                }
                // Griffe des Akkords. Der gewählte bestimmt den Klang, sein Bild
                // steht nur auf Wunsch über der Zeile.
                Column {
                    id: gripChoice
                    objectName: "gripChoice"
                    readonly property var own: chordPanel.own
                    readonly property var hold: own ? own.hold:null
                    property var open: []
                    property var shapes: []
                    property var texts: []
                    readonly property string spot: chordPanel.visible && own && root.frame.staves[own.staff] ? [own.staff,own.slot,own.value,hold ? hold.value:"",JSON.stringify(root.frame.staves[own.staff].board || root.frame.staves[own.staff].tab || 0)].join("/"):""
                    readonly property int now: hold ? shapes.findIndex(g=>g.strings.join()===hold.grip.strings.join()):0
                    readonly property int others: own ? (root.stateData.marks || []).filter(m=>m.kind==="chord" && m.staff===own.staff && m.value===own.value).length-1:0
                    onSpotChanged: Qt.callLater(load)
                    function load() {
                        if(!spot){shapes=[];texts=[];return}
                        const answer=JSON.parse(velinBridge.request(JSON.stringify({op:"grips",staff:own.staff,slot:own.slot})))
                        open=answer.open || []
                        // Ein selbst gebauter Griff steht vorn.
                        const strange=hold && !(answer.shapes || []).some(g=>g.strings.join()===hold.grip.strings.join())
                        texts=(strange ? [hold.value]:[]).concat(answer.grips || [])
                        const list=(strange ? [hold.grip]:[]).concat(answer.shapes || [])
                        if(JSON.stringify(list)!==JSON.stringify(shapes))shapes=list
                        gripGrid.positionViewAtIndex(Math.max(0,now),GridView.Contain)
                    }
                    function put(more) {
                        const keep=root.slot
                        const done=root.send(Object.assign({op:"grip",staff:own.staff,slot:own.slot},more))
                        root.slot=keep
                        return done
                    }
                    function take(index) {
                        const grip=shapes[index]
                        if(!put({text:texts[index],shown:!!hold && hold.shown}) || !root.preview || root.playing)return
                        const held=grip.strings.map((f,i)=>f===null ? null:{midi:open[i]+f,string:grip.strings.length-i}).filter(h=>h)
                        velinBridge.request(JSON.stringify({op:"audition",midi:held.map(h=>h.midi),strings:held.map(h=>h.string)}))
                        root.warning=velinBridge.play(0,1,own.staff)
                    }
                    visible: !!own && shapes.length>0
                    width: propertiesPanel.inner; spacing: 4
                    Item {
                        width: propertiesPanel.inner; height: 32
                        Text { width:150; height:parent.height; verticalAlignment:Text.AlignVCenter; text:root.fill(qsTr("Griff   ·   %1 zur Wahl"),gripChoice.shapes.length); color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
                        Tool { x:propertiesPanel.inner-width; objectName:"gripShown"; text:qsTr("Griff anzeigen"); hint:qsTr("Griffbild über das Akkordsymbol drucken"); chosen:!!gripChoice.hold && gripChoice.hold.shown; onClicked:gripChoice.put({text:gripChoice.hold ? undefined:gripChoice.texts[0],shown:!chosen}) }
                    }
                    GridView {
                        id: gripGrid
                        objectName: "gripGrid"
                        visible: !!gripChoice.hold || !!gripChoice.own && root.corded(gripChoice.own.staff)
                        width: propertiesPanel.inner; height: Math.min(3,Math.ceil(count/Math.floor(width/cellWidth)))*cellHeight
                        cellWidth: 65; cellHeight: 68
                        clip: true; boundsBehavior: Flickable.StopAtBounds; interactive: contentHeight>height
                        ScrollBar.vertical: ScrollBar { policy: gripGrid.interactive ? ScrollBar.AlwaysOn:ScrollBar.AlwaysOff }
                        model: gripChoice.shapes
                        delegate: AbstractButton {
                            id: gripTile
                            required property int index
                            required property var modelData
                            readonly property bool chosen: gripChoice.now===index
                            objectName: "gripTile-"+index
                            width: 62; height: 65
                            hoverEnabled: true
                            focusPolicy: Qt.TabFocus
                            Accessible.name: root.fill(qsTr("Griff %1"),gripChoice.texts[index] || "")
                            ToolTip.text: gripChoice.texts[index] || ""; ToolTip.visible: hovered && !pressed; ToolTip.delay: 520
                            onClicked: gripChoice.take(index)
                            background: Rectangle {
                                radius: 7
                                color: gripTile.chosen ? (root.dark ? "#4c4c4c":"#dcdcdc"):gripTile.hovered ? (root.dark ? "#333333":"#ececec"):"transparent"
                                border.width: gripTile.visualFocus || root.strong && gripTile.chosen ? 2:0; border.color: root.muted
                                Behavior on color { ColorAnimation { duration: root.reduce ? 0:root.swift(90) } }
                            }
                            contentItem: Item {
                                Sketch { anchors.centerIn:parent; width:58; height:58; grid:48; color:root.ink; plan:Draw.grip(gripTile.modelData) }
                            }
                        }
                    }
                    Flow {
                        visible: gripGrid.visible
                        width: propertiesPanel.inner; spacing: 2
                        Tool { objectName:"gripOwn"; text:qsTr("Eigener …"); hint:qsTr("Griff selbst zusammenstellen (/griff)"); onClicked:{const m=gripChoice.own;root.staff=m.staff;root.slot=m.slot;gripPanel.quiet=true;gripPanel.open()} }
                        Tool { objectName:"gripSame"; visible:gripChoice.others>0; text:root.fill(qsTr("Für alle %1"),gripChoice.own ? gripChoice.own.shown:""); hint:qsTr("Diesen Griff für jedes gleiche Akkordsymbol übernehmen"); onClicked:gripChoice.put({same:true,text:gripChoice.texts[Math.max(0,gripChoice.now)],shown:!!gripChoice.hold && gripChoice.hold.shown}) }
                        Tool { objectName:"gripAuto"; visible:!!gripChoice.hold; text:qsTr("Automatisch"); hint:qsTr("Wieder den üblichen Griff spielen"); onClicked:gripChoice.put({text:""}) }
                    }
                }
                Repeater {
                    model: root.chordWays
                    delegate: Column {
                        id: way
                        required property var modelData
                        visible: root.chordWaysOpen || modelData[0]==="place" || !!chordPanel.own && chordPanel.own.quality===modelData[0]
                        width: propertiesPanel.inner; spacing: 2
                        Text { text:way.modelData[1]; color:root.muted; font.pixelSize:12 }
                        Flow {
                            width: propertiesPanel.inner; spacing: 2
                            Repeater {
                                model: way.modelData[2]
                                delegate: Tool {
                                    required property int index
                                    required property string modelData
                                    objectName: "chord-"+way.modelData[0]+"-"+index
                                    text: modelData; chosen: chordPanel.now[way.modelData[0]]===index
                                    onClicked: root.spellChords({[way.modelData[0]]:index})
                                }
                            }
                        }
                    }
                }
                Text { width:propertiesPanel.inner; wrapMode:Text.Wrap; text:qsTr("Gilt für alle Akkordsymbole des Stücks und wird für das nächste gemerkt."); color:root.muted; font.pixelSize:12 }
            }
            Text { visible: techniques.visible; width:propertiesPanel.inner; text:root.fill(qsTr("Klang: %1"),(root.partMark ? root.partMark.technique || "":"")); color:root.ink; font.pixelSize:13; elide:Text.ElideRight }
            Row {
                id: techniques
                visible: !!root.partMark && !!root.partMark.technique
                spacing: 2
                Tool { objectName:"techniquePrinted"; text:qsTr("Gedruckt"); hint:qsTr("Ohne Druck bleibt der Text blass am Bildschirm"); chosen:!!root.partMark && !root.partMark.hidden; onClicked:root.send({op:"voicing",id:root.partMark.id,hidden:!root.partMark.hidden}) }
                Tool { objectName:"techniqueSounds"; text:qsTr("Klingt"); hint:qsTr("Die Wiedergabe folgt dieser Angabe"); chosen:!!root.partMark && !root.partMark.silent; onClicked:root.send({op:"voicing",id:root.partMark.id,silent:!root.partMark.silent}) }
            }
            Text { visible: easeDose.visible || holdDose.visible || breathDose.visible; text: qsTr("Wiedergabe"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Dose {
                id: easeDose
                readonly property var pace: root.partMark && root.partMark.kind==="gradual" && root.partMark.pace || [100,100]
                visible: !!root.partMark && root.partMark.kind==="gradual"
                name: "ease"; label: qsTr("Tempo am Ende"); unit: "%"; stride: 5; low: 10; high: 400
                amount: visible && root.partMark.share || Math.round(100*pace[1]/pace[0])
                hint: qsTr("Anteil des Tempos am Beginn. 100 % ändert nichts, leer richtet sich nach dem Wort.")
                onPicked: value=>root.ease({share:Math.round(value)})
                onCleared: root.ease({share:0})
            }
            Text { objectName: "easeSpan"; visible: easeDose.visible; text: root.fill(qsTr("Von %1 auf %2 Viertel je Minute"),easeDose.pace[0],easeDose.pace[1]); color: root.muted; font.pixelSize: 12 }
            Dose {
                id: holdDose
                visible: !!root.heldMark
                name: "hold"; label: qsTr("Fermate"); unit: "%"; stride: 10; low: 100; high: 1600
                amount: visible ? Number(root.heldMark.value):150
                hint: qsTr("Dauer des Tons im Verhältnis zur geschriebenen, in Schritten von 5 %")
                onPicked: value=>root.holdFor(value)
                onCleared: root.holdFor(150)
            }
            Dose {
                id: breathDose
                visible: !!root.breather
                name: "breath"; label: root.breather.startsWith("caesura") ? qsTr("Zäsur"):qsTr("Atempause"); unit: "s"; digits: 2; stride: 0.1; low: 0; high: 10
                amount: root.breathing
                hint: qsTr("So lange warten alle vor der nächsten Note. Leer stellt die übliche Dauer her.")
                onPicked: value=>root.breatheFor(value)
                onCleared: root.breatheFor(null)
            }
            Row {
                visible: root.sized.length>0
                spacing: 2
                Text { width:118; height:38; verticalAlignment:Text.AlignVCenter; text:root.sized.length>1 ? root.fill(qsTr("Größe, %1 Zeichen"),root.sized.length):qsTr("Größe"); color:root.ink; font.pixelSize:13 }
                Tool { objectName:"sizeLess"; y:3; text:"−"; hint:qsTr("Kleiner (−)"); onClicked:root.resizeParts(0,-10) }
                FormField {
                    id: sizeField
                    objectName: "sizeField"
                    width: 84; maximumLength: 5; horizontalAlignment: TextInput.AlignHCenter
                    Accessible.name: root.sizeNow===null ? qsTr("Größe in Prozent, gemischt"):qsTr("Größe in Prozent")
                    readonly property string own: root.sizeNow===null ? "":root.sizeNow+" %"
                    onOwnChanged: text=own
                    Component.onCompleted: text=own
                    onAccepted: { const n=parseInt(text); if(n>0)root.resizeParts(n,0); text=own; area.forceActiveFocus() }
                    Text { objectName:"mixedHint"; visible:!sizeField.text && root.sizeNow===null; anchors.centerIn:parent; text:qsTr("gemischt"); color:root.muted; font.pixelSize:13 }
                }
                Tool { objectName:"sizeMore"; y:3; text:"+"; hint:qsTr("Größer (+)"); onClicked:root.resizeParts(0,10) }
            }
            Text { visible: !!root.selected; text: qsTr("Dauer"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Row {
                visible: !!root.selected
                Repeater {
                    model: ["4","2","1","1/2","1/4","1/8","1/16","1/32","1/64"]
                    delegate: Tool {
                        required property int index
                        required property string modelData
                        readonly property int power: 2-index
                        visible: power<1 || root.currentBar && root.currentBar.ticks>=root.whole*Math.pow(2,power) || chosen
                        text: modelData; width: 34; plan: ["g20 "+(index<3 ? [7.4,7,8][index]:9)+" "+(index<3 ? 14:18)+" "+["\ue1d1","\ue1d0","\ue1d2","\ue1d3","\ue1d5","\ue1d7","\ue1d9","\ue1db","\ue1dd"][index]]
                        hint: root.tip("long"+(9-index))
                        chosen: !!root.selected && root.selected.length===power
                        onClicked: root.resizeTo(power,null)
                    }
                }
            }
            Row {
                visible: !!root.selected
                Tool {sign:"dot";text:qsTr("Punkt");hint:qsTr("Punktierung (.)");chosen:!!root.selected && root.selected.dotted===1;onClicked:root.toggleDot()}
                Tool {text:"··";sign:"dots";hint:qsTr("Doppelte Punktierung (⇧.)");chosen:!!root.selected && root.selected.dotted===2;onClicked:root.toggleDot(2)}
                Tool {sign:"tuplet";text:qsTr("Teilung");hint:qsTr("Teilung wählen (⌘3 Triole, ⌘5 Quintole …)");chosen:!!root.selected && root.selected.triplet;onClicked:tupletMenu.open()}
                Tool {sign:"tie";text:qsTr("Haltebogen");hint:qsTr("Haltebogen (T)");enabled:root.chosenPitch!==null;chosen:!!root.selected && root.selected.tied;onClicked:root.toggleTie()}
            }
            Text { text: root.rangeEnd>root.slot ? qsTr("Zeichen für die Auswahl"):qsTr("Zeichen"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Signs { width: propertiesPanel.inner-2 }
            Flow {
                width: propertiesPanel.inner+5; enabled: !!root.signed
                Tool {sign:"slur";text:qsTr("Legatobogen");objectName:"slurButton";hint:root.tip("bogen",qsTr("Legatobogen zur nächsten Note oder über die Auswahl"));chosen:root.slurred;onClicked:root.sign("bogen")}
                Tool {sign:"arpeggio";text:qsTr("Arpeggio");objectName:"arpeggioButton";hint:qsTr("Akkord brechen (/arpeggio auf, ab, beide für beide Hände)");chosen:root.hasSign("arpeggio") || root.hasSign("arpeggio auf") || root.hasSign("arpeggio ab");onClicked:root.sign(root.hasSign("arpeggio auf") ? "arpeggio auf":root.hasSign("arpeggio ab") ? "arpeggio ab":"arpeggio")}
                Tool {text:"(  )";sign:"round";objectName:"roundButton";hint:qsTr("Runde Klammern um den ganzen Akkord (/einklammern)");chosen:root.hasSign("einklammern");onClicked:root.sign("einklammern")}
                Tool {text:"[ :";sign:"bracket";objectName:"bracketButton";hint:qsTr("Eckige Klammer vor dem Akkord (/akkordklammer)");chosen:root.hasSign("akkordklammer");onClicked:root.sign("akkordklammer")}
                Tool {sign:"glissando";text:qsTr("Glissando");objectName:"glissandoButton";hint:qsTr("In Halbtönen zur nächsten Note (/glissando)");chosen:root.hasSign("glissando");onClicked:root.sign("glissando")}
                Tool {sign:"portamento";text:qsTr("Portamento");objectName:"portamentoButton";hint:qsTr("Stufenlos zur nächsten Note (/portamento)");chosen:root.hasSign("portamento");onClicked:root.sign("portamento")}
                Tool {sign:"line";text:qsTr("Linie");objectName:"lineButton";hint:qsTr("Linie mit Text über der Auswahl (/linie rit. … a tempo, /pfeil)");onClicked:root.addLine()}
                Tool {sign:"symbol";text:qsTr("Symbol …");objectName:"symbolButton";hint:qsTr("Zeichen der Musikschrift an die Note hängen (/symbol coda)");onClicked:symbolPicker.show(null)}
                Tool {sign:"pair";text:qsTr("Wechseltremolo");objectName:"pairButton";hint:qsTr("Mit der nächsten Note im Wechsel (/wechseltremolo 2)");chosen:root.pairOf()>0;onClicked:root.sign("wechseltremolo "+(root.pairOf() || 3))}
            }
            Text { visible: !!root.selected && root.chosenPitch!==null; text: qsTr("Notenbild"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Flow {
                visible: !!root.selected && root.chosenPitch!==null
                width: propertiesPanel.inner+5
                Choice {objectName:"headChoice";sign:"head";lists:true;text:qsTr("Kopf");hint:qsTr("Kopfform (/kopf kreuz)");change:"head";field:"shape";options:root.shapes}
                Tool {visible:root.corded(root.staff);objectName:"muffleButton";sign:"muffle";text:qsTr("Gedämpft");hint:root.tip("muffle",qsTr("Kreuz statt Notenkopf, die Saiten klingen nur als kurzer Schlag"));chosen:root.muffled;onClicked:root.muffle()}
                Choice {objectName:"stemChoice";sign:"stem";lists:true;text:qsTr("Hals");hint:qsTr("Halsrichtung (/hals ab), Länge mit /hals länger");change:"stem";options:root.stems}
                Choice {objectName:"beamChoice";sign:"beam";lists:true;text:qsTr("Balken");hint:qsTr("Balken zur vorigen Note (/balken trennen)");change:"beam";options:root.beams}
                Choice {objectName:"tiltChoice";sign:"tilt";lists:true;text:qsTr("Balkenneigung");hint:qsTr("Neigung des ganzen Balkens (/balken steigend, /balken waagerecht)");change:"tilt";options:root.tilts}
                Choice {objectName:"fanChoice";sign:"fan";lists:true;text:qsTr("Fächer");hint:qsTr("Balken, die auseinander- oder zusammenlaufen (/fächer auf)");change:"fan";options:root.fans}
                Tool {visible:root.severalStaves;objectName:"staffButton";sign:"staves";text:root.lookOf("staff") ? qsTr("Auf eigene Zeile"):root.frame.staves[root.staff].part ? qsTr("Zeile darüber"):qsTr("Zeile darunter");hint:qsTr("Noten auf der anderen Klavierzeile zeigen, der Balken verbindet beide");chosen:!!root.selected && root.lookOf("staff")!==0;onClicked:root.toStaff(root.lookOf("staff") || (root.frame.staves[root.staff].part ? -1:1))}
                Choice {visible:!root.kit;objectName:"signChoice";sign:"accidental";lists:true;text:qsTr("Vorzeichen");hint:qsTr("Vorzeichen zeigen, klammern oder ausblenden (/vorzeichen klammer)");change:"sign";options:root.warnings}
                Choice {objectName:"colorChoice";sign:"color";lists:true;text:qsTr("Farbe");hint:qsTr("Farbe der Köpfe (/farbe blau, /tonklassen)");change:"color";options:root.colors}
                Choice {visible:!root.kit;objectName:"slashChoice";sign:"slash";lists:true;text:qsTr("Schrägstriche");hint:qsTr("Rhythmus oder Puls statt Tonhöhen, spielt das Akkordsymbol darüber (V)");change:"slash";options:root.slashes}
                Tool {visible:!!root.selected && root.lookOf("slash")!=="none";objectName:"slashSound";text:qsTr("Spielt Akkord");hint:qsTr("Der Schrägstrich spielt das Akkordsymbol darüber mit");chosen:!root.lookOf("silent");onClicked:root.dress("sound",{on:!!root.lookOf("silent")})}
                Tool {objectName:"flipButton";sign:"flip";text:qsTr("Spiegeln");hint:qsTr("Kopf auf die andere Seite des Halses");chosen:!!root.selected && root.lookOf("flipped");onClicked:root.dress("flip")}
                Tool {objectName:"cueButton";sign:"cue";text:qsTr("Stichnoten");hint:qsTr("Kleine Noten, bei Akkorden nur der gewählte Kopf (/stichnoten)");chosen:!!root.selected && root.lookOf("small")===true;onClicked:root.dress("small")}
                Tool {visible:!!root.selected && !!root.selected.look && root.selected.look.small===true;objectName:"cueSound";text:qsTr("Klingt");hint:qsTr("Stichnoten mitspielen oder nur zeigen (/stichnoten stumm)");chosen:!root.lookOf("silent");onClicked:root.dress("sound",{on:!!root.lookOf("silent")})}
                Tool {objectName:"hideButton";sign:"hide";text:qsTr("Ausblenden");hint:qsTr("Nur beim Bearbeiten blass sichtbar, klingt weiter (/ausblenden)");chosen:!!root.selected && root.lookOf("hidden");onClicked:root.dress("hide")}
                Tool {visible:!!root.selected && !!root.selected.look;objectName:"plainButton";sign:"reset";text:qsTr("Zurücksetzen");hint:qsTr("Notenbild wieder automatisch");onClicked:root.dress("reset")}
            }
            Text { text: qsTr("Text"); color: root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Flow {
                width: propertiesPanel.inner+5
                Tool {sign:"lyric";text:qsTr("Liedtext");objectName:"lyricButton";hint:root.tip("lyric",qsTr("Liedtext unter die Noten schreiben"));enabled:!!root.signed;onClicked:root.editText("lyric")}
                Tool {sign:"chord";text:qsTr("Akkord");objectName:"chordButton";hint:root.tip("chord",qsTr("Akkordsymbol über der Zeile"));onClicked:root.editText("chord")}
                Tool {sign:"text";text:qsTr("Text");objectName:"textButton";hint:root.tip("text",qsTr("Spielanweisung oder Ausdruck"));onClicked:root.editText("text")}
                Tool {sign:"stage";text:qsTr("Stufe");objectName:"stageButton";hint:qsTr("Stufen und Funktionen unter dem System, Leertaste zum nächsten Schlag (/analyse V7)");onClicked:root.editText("analysis")}
                Tool {sign:"mark";text:qsTr("Marke");objectName:"markButton";hint:root.tip("mark",qsTr("Übemarke am Taktanfang"));chosen:!!root.markAt("mark");onClicked:root.toggleMark()}
            }
            Row {
                visible:root.hasChords
                Tool {sign:"listen";text:qsTr("Akkorde hören");objectName:"listenButton";hint:qsTr("Akkordsymbole begleiten die Wiedergabe");chosen:root.chordsHeard;onClicked:root.send({op:"listen",on:!root.chordsHeard})}
                Tool {sign:"ink";text:qsTr("Ausschreiben");objectName:"realizeButton";hint:qsTr("Akkorde ab hier als Noten in diese Stimme schreiben");onClicked:root.send({op:"realize",staff:root.staff,voice:root.voice,slot:root.slot})}
            }
            Row {
                spacing:2
                Text {text:qsTr("Stimme");width:72;height:32;verticalAlignment:Text.AlignVCenter;color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
                Repeater {
                    model:4
                    delegate:Tool {
                        required property int index
                        objectName:"voice"+(index+1)
                        text:index+1; width:38
                        hint:(root.selected && !root.writing ? qsTr("In Stimme "):qsTr("Stimme "))+(index+1)+" (⌥"+(index+1)+")"
                        chosen:root.voice===index
                        onClicked:root.setVoice(index)
                    }
                }
            }
            Text { text:qsTr("Abstand"); color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Repeater {
                model: [{kind:"note",name:qsTr("Vor der Note"),by:50,unit:" sp",hint:qsTr("Raum vor der Note (/raum vor 2)")},{kind:"bar",name:qsTr("Taktbreite"),by:10,unit:" %",hint:qsTr("Breite des Takts (/taktbreite 120)")},{kind:"row",name:qsTr("Über dem System"),by:100,unit:" sp",hint:qsTr("Mindestens so viel mehr Raum über dieser Zeile (/raum über 3)")},{kind:"over",name:qsTr("Über der Zeile"),by:100,unit:" sp",hint:qsTr("Mindestens so viel Raum über der Notenzeile (/raum oben 12)")},{kind:"under",name:qsTr("Unter der Zeile"),by:100,unit:" sp",hint:qsTr("Mindestens so viel Raum unter der Notenzeile (/raum unter 12)")},{kind:"exact",name:qsTr("Genau darunter"),by:100,unit:" sp",hint:qsTr("Genau so viel Raum unter der Notenzeile, auch wenn sich Zeichen berühren (/raum genau 9)")}]
                delegate: Row {
                    id: roomRow
                    required property var modelData
                    readonly property real now: root.roomNow[modelData.kind]
                    visible: modelData.kind!=="note" || !!root.selected
                    spacing: 2
                    Text { width:118; height:32; verticalAlignment:Text.AlignVCenter; text:roomRow.modelData.name; color:root.ink; font.pixelSize:13 }
                    Tool { objectName:"room-"+roomRow.modelData.kind+"-less"; text:"−"; hint:roomRow.modelData.hint; onClicked:root.makeRoom(roomRow.modelData.kind,{by:-roomRow.modelData.by}) }
                    Tool { objectName:"room-"+roomRow.modelData.kind+"-reset"; width:64; text:roomRow.now+roomRow.modelData.unit; hint:qsTr("Zurück auf üblich"); onClicked:root.makeRoom(roomRow.modelData.kind,{to:0}) }
                    Tool { objectName:"room-"+roomRow.modelData.kind+"-more"; text:"+"; hint:roomRow.modelData.hint; onClicked:root.makeRoom(roomRow.modelData.kind,{by:roomRow.modelData.by}) }
                }
            }
            Text {text:root.stateData.clip?root.fill(qsTr("Zwischenablage   ·   %1 kopiert"),root.stateData.clip.count):qsTr("Zwischenablage");color:root.muted; font.pixelSize:12; font.weight:Font.DemiBold }
            Row {
                Tool {sign:"cut";text:qsTr("Ausschneiden");hint:qsTr("Auswahl ausschneiden (⌘X)");enabled:!!root.selected || root.picked.length>0 || root.loose.length>0;onClicked:root.cutNotes()}
                Tool {sign:"copy";text:qsTr("Kopieren");hint:qsTr("Noten oder gewählte Zeichen kopieren (⌘C)");enabled:!!root.selected || root.picked.length>0 || root.loose.length>0;onClicked:root.copyNotes()}
                Tool {sign:"paste";text:qsTr("Einsetzen");hint:qsTr("An der gewählten Note einsetzen (⌘V)");enabled:!!root.stateData.clip;onClicked:root.pasteNotes(0)}
            }
            Row {
                Tool {
                    objectName:"pickButton"
                    sign:"pick";lists:true;text:qsTr("Auswahl");hint:qsTr("Ganzen Akkord, Ähnliches oder alles wählen")
                    onClicked:pickMenu.open()
                    List {
                        id:pickMenu
                        y:parent.height;width:280
                        Command {text:qsTr("Ganzer Akkord     /akkord wählen");enabled:root.chosenPitch!==null;onTriggered:root.pickChord()}
                        Command {text:qsTr("Ähnliche     /ähnliche");onTriggered:root.pickSimilar()}
                        Command {text:qsTr("Alles     ⌘A");onTriggered:root.selectAll()}
                        Command {text:qsTr("Zeile dazu     ⌥⇧↓");enabled:root.frame.staves.length>1;onTriggered:root.growBlock(1)}
                        Gap {}
                        Command {text:qsTr("Zeichen auf eine Höhe     /ausrichten");enabled:root.pickedMarks.length>1;onTriggered:root.alignPicked()}
                    }
                }
                Tool {
                    objectName:"filterButton"
                    sign:"filter";lists:true;text:qsTr("Filter");chosen:root.skip.length>0
                    hint:qsTr("Was Kopieren, Ausschneiden und Einsetzen auslassen")
                    onClicked:filterMenu.open()
                    List {
                        id:filterMenu
                        y:parent.height
                        Repeater {
                            model:root.filters
                            Command { required property var modelData; text:modelData[0]; checkable:true; checked:!root.skip.includes(modelData[1]); onTriggered:root.sift(modelData[1]) }
                        }
                        Gap {}
                        Command {text:qsTr("Nur Zeichen übertragen");onTriggered:root.skip=["notes"]}
                        Command {text:qsTr("Alles übertragen");onTriggered:root.skip=[]}
                    }
                }
            }
            Row {
                enabled:!!root.selected
                Tool {text:"←";hint:qsTr("Früher (⌥←)");onClicked:root.shiftNotes({step:-1})}
                Tool {text:"→";hint:qsTr("Später (⌥→)");onClicked:root.shiftNotes({step:1})}
                Tool {sign:"swap";visible:root.line.parts===2;text:qsTr("Andere Hand");hint:qsTr("In die andere Hand verschieben (⌥↑ ⌥↓)");onClicked:root.shiftNotes({to:root.staff+(root.line.part===0 ? 1:-1)})}
                Tool {visible:root.line.parts!==2 && root.staff>0;text:qsTr("Zeile ↑");hint:qsTr("In die Zeile darüber verschieben (⌥↑)");onClicked:root.shiftNotes({to:root.staff-1})}
                Tool {visible:root.line.parts!==2 && root.staff<root.frame.staves.length-1;text:qsTr("Zeile ↓");hint:qsTr("In die Zeile darunter verschieben (⌥↓)");onClicked:root.shiftNotes({to:root.staff+1})}
                Tool {sign:"duplicate";text:qsTr("Wiederholen");hint:root.tip("duplicate",qsTr("Direkt dahinter noch einmal"));onClicked:root.doubleUp(false)}
            }
            Tool {sign:"transpose";text:qsTr("Transponieren …");hint:qsTr("Akkord oder Bereich transponieren (⇧⌘T)");enabled:!!root.selected;onClicked:root.editTranspose()}
            Row {
                enabled:!!root.selected
                Tool {objectName:"doubleButton";sign:"double";text:qsTr("Doppelt");hint:qsTr("Dauern verdoppeln (/doppelt)");onClicked:root.phrase("double")}
                Tool {objectName:"halveButton";sign:"halve";text:qsTr("Halb");hint:qsTr("Dauern halbieren (/halb)");onClicked:root.phrase("halve")}
                Tool {objectName:"reverseButton";sign:"reverse";text:qsTr("Krebs");hint:qsTr("Von hinten nach vorn (/krebs)");onClicked:root.phrase("reverse")}
                Tool {visible:!root.kit;objectName:"mirrorButton";sign:"mirror";text:qsTr("Spiegeln");hint:qsTr("Intervalle am ersten Ton umkehren (/spiegeln)");onClicked:root.phrase("mirror")}
            }
            Row {
                enabled:!!root.selected
                Tool {objectName:"regroupButton";sign:"regroup";text:qsTr("Zählzeiten zeigen");hint:qsTr("Werte an den Zählzeiten teilen und binden, Klang bleibt (/zählzeiten)");onClicked:root.phrase("regroup")}
                Tool {objectName:"legatoButton";sign:"hold";text:qsTr("Bis Folgeton");hint:qsTr("Töne bis zum nächsten Einsatz halten (/halten)");onClicked:root.phrase("legato")}
                Tool {
                    visible:!root.kit;objectName:"intervalButton";sign:"interval";lists:true;text:qsTr("Intervall …");hint:qsTr("Leitereigenen Ton ergänzen (/terz, /quarte darunter)")
                    onClicked:intervalMenu.open()
                    List {
                        id:intervalMenu
                        y:parent.height
                        Repeater {
                            model:[[qsTr("Terz darüber"),3],[qsTr("Sexte darüber"),6],[qsTr("Oktave darüber"),8],[qsTr("Dezime darüber"),10],[qsTr("Terz darunter"),-3],[qsTr("Quarte darunter"),-4],[qsTr("Sexte darunter"),-6],[qsTr("Oktave darunter"),-8]]
                            Command { required property var modelData; text:modelData[0]; onTriggered:root.phrase("add",{number:modelData[1]}) }
                        }
                    }
                }
            }
            Row {
                visible:root.frame.staves.length>1
                Tool {sign:"distribute";text:qsTr("Verteilen …");hint:qsTr("Takte auf mehrere Zeilen verteilen (/verteilen)");onClicked:root.arrange(false)}
                Tool {sign:"gather";text:qsTr("Zusammenfassen …");hint:qsTr("Mehrere Zeilen in dieser vereinen (/zusammenfassen)");onClicked:root.arrange(true)}
            }
            Row {
                visible:!!root.stateData.clip
                Tool {objectName:"mergeButton";text:qsTr("Vereinen");hint:qsTr("Zu den Noten dazusetzen, bei anderem Rhythmus in die nächste freie Stimme (⇧⌘V)");onClicked:root.mergeNotes()}
                Tool {text:qsTr("Halb einsetzen");onClicked:root.pasteNotes(-1)}
                Tool {text:qsTr("Doppelt einsetzen");onClicked:root.pasteNotes(1)}
            }
            Row {
                enabled:!!root.selected
                Tool {objectName:"tradeButton";visible:!!root.stateData.clip;sign:"swap"; both:true; text:qsTr("Tauschen");hint:qsTr("Auswahl gegen die gleich lange Zwischenablage tauschen (⌥⌘V)");onClicked:root.tradeNotes()}
                Tool {objectName:"trimButton";sign:"trim"; both:true; text:qsTr("Zeit entfernen");hint:qsTr("Diese Zeit aus allen Zeilen schneiden, der Rest des Takts rückt vor (⇧⌘X)");onClicked:root.trimTime()}
            }
            Text {
                width:propertiesPanel.inner-5; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:13
                text:qsTr("Ziehen neben den Noten spannt ein Auswahlrechteck auf. Umschalt-Klick wählt bis zum letzten Einsatz einer Zeile. Ziehen an einer Note verschiebt die Auswahl. R wiederholt Noten und Pausen. Artikulationen und Bögen gehen mit, Dynamik und Tempo bleiben an ihrer Position.")
            }
        }
        }
    }
    // Seitenübersicht links und Zeitachse unten.
    property bool pagesOpen: false
    property bool timeOpen: false
    readonly property bool pagesShown: pagesOpen && !seamless
    // Seite in der Mitte des Fensters.
    readonly property int pageInView: {
        const y=area.contentY+area.height/2-sheet.y, x=area.contentX+area.width/2-sheet.x
        const row=Math.max(0,Math.floor(y/(sheet.pageHeight+24))), column=Math.max(0,Math.min(sheet.across-1,Math.floor(x/(sheet.pageWidth+24))))
        return Math.max(0,Math.min(pages-1,row*sheet.across+column))
    }
    function showPage(page) {
        root.roam()
        area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,sheet.y+sheet.pageTop(page)-12))
        area.contentX=sheet.pageWidth+48<area.width ? Math.max(0,Math.min(area.contentWidth-area.width,sheet.x+sheet.columnLeft(page)-(area.width-sheet.pageWidth)/2)):sheet.x+sheet.columnLeft(page)-24
    }
    Rectangle {
        id: pagesPanel
        objectName: "pagesPanel"
        width: 168; height: area.height; y: 100; z: 1
        visible: pagesGlide.seen
        transform: Glide { id: pagesGlide; open: root.pagesShown; dx: -168 }
        color: root.surface
        // Neue Bilder erst, wenn die Eingabe kurz ruht.
        property int revision: 0
        Timer { id: pagesTimer; interval: 300; onTriggered: ++pagesPanel.revision }
        Connections { target: root; enabled: pagesPanel.visible; function onStateDataChanged() { pagesTimer.restart() } }
        onVisibleChanged: if(visible){++revision;Qt.callLater(()=>pageList.positionViewAtIndex(root.pageInView,ListView.Contain))}
        MouseArea { anchors.fill: parent }
        ListView {
            id: pageList
            objectName: "pageList"
            x: 20; width: parent.width-x-1; height: parent.height; clip: true; spacing: 10; topMargin: 10; bottomMargin: 10
            model: pagesPanel.visible ? root.pages:0
            currentIndex: root.pageInView
            onCurrentIndexChanged: if(!moving)positionViewAtIndex(currentIndex,ListView.Contain)
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            delegate: AbstractButton {
                id: pageThumb
                required property int index
                objectName: "thumb"+(index+1)
                width: 128; height: sheet128.height+20
                Accessible.name: root.fill(qsTr("Seite %1"),(index+1))
                Accessible.selected: index===root.pageInView
                onClicked: root.showPage(index)
                contentItem: Item {
                    Rectangle {
                        id: sheet128
                        width: 128; height: Math.round(128*root.sheetPage.height/root.sheetPage.width)
                        color: root.sheetPaper; border.width: pageThumb.index===root.pageInView || pageThumb.visualFocus ? 2:1
                        border.color: pageThumb.index===root.pageInView || pageThumb.visualFocus ? root.ink:root.separator
                        clip: true
                        Image { anchors.fill: parent; anchors.margins: 1; cache: false; sourceSize.width: 256; source: "image://page/"+pageThumb.index+"/"+pagesPanel.revision+"/"+(root.darkPaper ? 1:0) }
                        // Sichtbarer Ausschnitt des Fensters.
                        Rectangle {
                            objectName: "thumbView"+(pageThumb.index+1)
                            readonly property real rate: sheet128.width/sheet.pageWidth
                            readonly property real across: area.contentX-sheet.x-sheet.columnLeft(pageThumb.index)
                            readonly property real down: area.contentY-sheet.y-sheet.pageTop(pageThumb.index)
                            x: Math.max(0,across*rate); y: Math.max(0,down*rate)
                            width: Math.min(sheet128.width,(across+area.width)*rate)-x; height: Math.min(sheet128.height,(down+area.height)*rate)-y
                            visible: width>0 && height>0
                            color: Qt.alpha(root.ink,0.08); border.color: Qt.alpha(root.ink,0.5); radius: 2
                        }
                    }
                    Text { y: sheet128.height+3; width: 128; horizontalAlignment: Text.AlignHCenter; text: pageThumb.index+1; color: pageThumb.index===root.pageInView ? root.ink:root.muted; font.pixelSize: 11; font.weight: pageThumb.index===root.pageInView ? Font.DemiBold:Font.Normal }
                }
            }
        }
        Rectangle { x: parent.width-1; width: 1; height: parent.height; color: root.separator }
    }
    // Zeitachse: Metazeilen in eigener Reihenfolge, darunter je Instrument eine
    // Zeile. Ein gefülltes Feld enthält Noten, ein leeres nur Pausen.
    readonly property var timeKinds: ({tempo:qsTr("Tempo"),meter:qsTr("Taktart"),key:qsTr("Tonart"),mark:qsTr("Marken")})
    property var timeMeta: ["tempo","meter","key","mark"]
    property bool timeFolded: false
    property var timeHidden: []
    property real timeWidth: 26
    readonly property var timeLines: {
        const list=[]
        frame.staves.forEach((s,i)=>{
            const last=list[list.length-1]
            if(last && last.instrument===s.instrument)last.to=i
            else list.push({instrument:s.instrument,name:s.name,from:i,to:i})
        })
        return list
    }
    readonly property var timeRows: timeLines.filter(l=>!timeHidden.includes(l.instrument))
    // Angaben und gefüllte Felder je Takt, nur solange die Achse offen ist.
    readonly property var timeFacts: {
        if(!timeOpen || !stateData.bars)return {notes:[],tempo:{},meter:{},key:{},mark:{}}
        const notes=frame.staves.map(()=>({})), facts={notes:notes,tempo:{},meter:{},key:{},mark:{}}
        for(const e of stateData.events)if(e.pitches.length)notes[e.staff][barOf(e.slot)]=true
        for(const m of stateData.marks){
            if(m.kind==="tempo")facts.tempo[barOf(Math.min(m.slot,stateData.end-1))]=m.text || (/^\d+$/.test(m.value) ? "♩="+m.value:m.value)
            else if(m.kind==="gradual"){const bar=barOf(m.slot);facts.tempo[bar]=facts.tempo[bar] ? facts.tempo[bar]+", "+m.value:m.value}
            else if(["mark","segno","coda","movement"].includes(m.kind))facts.mark[barOf(Math.min(m.slot,stateData.end-1))]=m.kind==="segno" ? "Segno":m.kind==="coda" ? "Coda":m.value
        }
        stateData.bars.forEach((b,i)=>{
            const old=stateData.bars[i-1]
            if(!old || old.numerator!==b.numerator || old.denominator!==b.denominator)facts.meter[i]=b.numerator+"/"+b.denominator
            if(!old || old.key_name!==b.key_name)facts.key[i]=qsTr(b.key_name)
        })
        return facts
    }
    function moveMeta(kind,by) {
        const list=timeMeta.slice(), at=list.indexOf(kind), to=Math.max(0,Math.min(list.length-1,at+by))
        list.splice(at,1)
        list.splice(to,0,kind)
        timeMeta=list
    }
    function zoomTime(factor) {
        const at=barOf(Math.min(slot,stateData.end-1)), before=at*timeWidth-timeView.contentX
        timeWidth=Math.max(6,Math.min(120,timeWidth*factor))
        timeView.contentX=Math.max(0,Math.min(timeView.contentWidth-timeView.width,at*timeWidth-before))
    }
    // Wählt ein Rechteck aus Zeilen und Takten auf der Seite.
    function selectCells(one,two,first,last) {
        const rows=[timeRows[Math.min(one,two)],timeRows[Math.max(one,two)]], bars=[stateData.bars[Math.min(first,last)],stateData.bars[Math.max(first,last)]]
        if(!rows[0] || !rows[1] || !bars[0] || !bars[1] || proof)return
        staff=rows[0].from; voice=0; slot=bars[0].start
        blockTo(rows[1].to,bars[0].start,bars[1].start+bars[1].ticks)
        block={from:rows[0].from,to:rows[1].to,slot:bars[0].start,end:bars[1].start+bars[1].ticks}
        Qt.callLater(keepVisible)
    }
    // Läuft eine Aufnahme oder ist sie gerade fertig, steht hier ihr Raster.
    Rectangle {
        id: takePanel
        objectName: "takePanel"
        anchors.horizontalCenter: area.horizontalCenter
        y: area.y+area.height-height-14; z: 2
        width: takeRow.width+16; height: 40; radius: 12
        visible: opacity>0; opacity: root.takeShown ? 1:0
        Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(120) } }
        color: root.surface; border.color: root.separator
        MouseArea { anchors.fill: parent }
        Row {
            id: takeRow
            x: 8; y: 4; spacing: 3
            Text {
                height: 32; rightPadding: 8; leftPadding: 6; verticalAlignment: Text.AlignVCenter; color: root.ink; font.pixelSize: 13
                text: !root.recording ? root.take && root.take.heard ? root.fill(qsTr("Abgehört   ·   ♩ = %1"),Math.round(root.take.tempo)):qsTr("Aufnahme"):root.pulsing ? qsTr("●  Leertaste oder Pedal zählt weiter"):qsTr("●  Aufnahme läuft")
            }
            Repeater {
                model: root.take && !root.take.pulse ? root.rasters:[]
                Tool { required property var modelData; objectName:"raster"+modelData[0].slice(2); text:modelData[0]; hint:qsTr("Kleinster Wert der Aufnahme"); chosen:root.raster===modelData[1]; onClicked:{root.raster=modelData[1];area.forceActiveFocus()} }
            }
            Tool { objectName:"heardSlower"; visible:!!root.take && !!root.take.heard; text:"½"; hint:qsTr("Halbes Tempo, kürzere Notenwerte"); onClicked:root.paceHeard(0.5) }
            Tool { objectName:"heardFaster"; visible:!!root.take && !!root.take.heard; text:"×2"; hint:qsTr("Doppeltes Tempo, längere Notenwerte"); onClicked:root.paceHeard(2) }
            Tool { objectName:"heardTempo"; visible:!!root.take && !!root.take.heard; sign:"metronome"; both:true; text:qsTr("Tempo übernehmen"); hint:qsTr("Schreibt dieses Tempo an den Anfang der Melodie"); onClicked:{const own=root.take;if(root.send({op:"expression",staff:own.staff,voice:own.voice,slot:own.slot,text:"tempo "+Math.round(own.tempo)}))root.take=null;area.forceActiveFocus()} }
            Tool { objectName:"takeDone"; text:qsTr("Fertig"); hint:root.recording ? qsTr("Aufnahme beenden (Esc)"):qsTr("Raster übernehmen (Esc)"); onClicked:{if(root.recording)root.finishTake();else root.take=null;area.forceActiveFocus()} }
        }
    }
    Rectangle {
        id: timePanel
        objectName: "timePanel"
        readonly property int rowHeight: 20
        readonly property int side: 148
        readonly property int metas: root.timeFolded ? 0:root.timeMeta.length
        width: parent.width; height: Math.min(250,56+(metas+root.timeRows.length)*rowHeight+14)
        y: parent.height-32-height-(mixerPanel.open ? mixerPanel.height:0)-root.padsHeight-root.pianoHeight-root.brailleHeight; z: 1
        readonly property bool open: root.timeOpen && !root.proof
        visible: timeGlide.seen
        transform: Glide { id: timeGlide; open: timePanel.open; dy: timePanel.height }
        color: root.surface
        Rectangle { width: parent.width; height: 1; color: root.separator }
        MouseArea { anchors.fill: parent }
        Row {
            x: 8; y: 1; spacing: 2
            Tool { objectName:"timeFold"; sign:root.timeFolded ? "fold":"open_"; both:true; text:qsTr("Zeitachse"); hint:root.timeFolded ? qsTr("Tempo, Taktart, Tonart und Marken zeigen"):qsTr("Tempo, Taktart, Tonart und Marken einklappen"); onClicked:root.timeFolded=!root.timeFolded }
            Tool { objectName:"timeAll"; visible:root.timeHidden.length>0; text:root.timeHidden.length===1 ? qsTr("1 ausgeblendet"):root.fill(qsTr("%1 ausgeblendet"),root.timeHidden.length); hint:qsTr("Alle Instrumente zeigen"); onClicked:root.timeHidden=[] }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 8; y: 1; spacing: 2
            Tool { objectName:"timeOut"; text:"−"; hint:qsTr("Mehr Takte zeigen"); onClicked:root.zoomTime(1/1.4) }
            Tool { objectName:"timeIn"; text:"+"; hint:qsTr("Takte breiter zeigen"); onClicked:root.zoomTime(1.4) }
            Tool { text:"×"; hint:qsTr("Zeitachse schließen (/zeitachse)"); onClicked:root.timeOpen=false }
        }
        Flickable {
            id: timeSide
            y: 34; width: timePanel.side; height: parent.height-y; clip: true
            contentHeight: timeView.contentHeight; contentY: timeView.contentY; interactive: false
            Column {
                y: 20
                Repeater {
                    model: root.timeFolded ? []:root.timeMeta
                    delegate: Item {
                        id: metaRow
                        required property string modelData
                        required property int index
                        objectName: "meta-"+modelData
                        width: timePanel.side; height: timePanel.rowHeight; z: metaDrag.active ? 2:0
                        Text { x:16; height:parent.height; verticalAlignment:Text.AlignVCenter; text:root.timeKinds[metaRow.modelData]; color:root.muted; font.pixelSize:12; opacity:metaDrag.active ? 0.5:1 }
                        HoverHandler { id: metaHover; cursorShape: Qt.SizeVerCursor }
                        // Ziehen ordnet die Zeilen, die Pfeile tun dasselbe.
                        DragHandler { id: metaDrag; target: null; xAxis.enabled: false
                            // Beim Loslassen ist der Weg schon gelöscht.
                            property real way: 0
                            onActiveTranslationChanged: if(active)way=activeTranslation.y
                            onActiveChanged: if(active)way=0;else {const by=Math.round(way/timePanel.rowHeight);if(by)Qt.callLater(root.moveMeta,metaRow.modelData,by)} }
                        Row {
                            anchors.right: parent.right; visible: metaHover.hovered && !metaDrag.active
                            Tool { objectName:"metaUp-"+metaRow.modelData; width:20; height:20; small:true; text:"↑"; hint:qsTr("Zeile nach oben"); enabled:metaRow.index>0; onClicked:root.moveMeta(metaRow.modelData,-1) }
                            Tool { objectName:"metaDown-"+metaRow.modelData; width:20; height:20; small:true; text:"↓"; hint:qsTr("Zeile nach unten"); enabled:metaRow.index<root.timeMeta.length-1; onClicked:root.moveMeta(metaRow.modelData,1) }
                        }
                    }
                }
                Repeater {
                    model: root.timeRows
                    delegate: Item {
                        id: nameRow
                        required property var modelData
                        width: timePanel.side; height: timePanel.rowHeight
                        HoverHandler { id: nameRowHover }
                        Text { x:16; width:parent.width-44; height:parent.height; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; text:nameRow.modelData.name; color:root.staff>=nameRow.modelData.from && root.staff<=nameRow.modelData.to ? root.ink:root.muted; font.pixelSize:12; font.weight:root.staff>=nameRow.modelData.from && root.staff<=nameRow.modelData.to ? Font.DemiBold:Font.Normal }
                        Tool { objectName:"timeHide-"+nameRow.modelData.name; anchors.right:parent.right; anchors.rightMargin:4; width:20; height:20; small:true; text:"–"; hint:qsTr("In der Zeitachse ausblenden"); opacity:nameRowHover.hovered || visualFocus ? 1:0; enabled:root.timeRows.length>1; onClicked:root.timeHidden=root.timeHidden.concat(nameRow.modelData.instrument) }
                    }
                }
            }
        }
        Flickable {
            id: timeView
            objectName: "timeView"
            x: timePanel.side; y: 34; width: parent.width-x; height: parent.height-y; clip: true
            contentWidth: Math.max(width,root.stateData.bars.length*root.timeWidth+12)
            contentHeight: 20+(timePanel.metas+root.timeRows.length)*timePanel.rowHeight+12
            boundsBehavior: Flickable.StopAtBounds; interactive: false
            ScrollBar.horizontal: ScrollBar {}
            ScrollBar.vertical: ScrollBar {}
            onContentXChanged: cells.requestPaint()
            onContentYChanged: cells.requestPaint()
            WheelHandler {
                acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
                onWheel: event=>{
                    const dx=event.pixelDelta.x || event.angleDelta.x/2, dy=event.pixelDelta.y || event.angleDelta.y/2
                    if(event.modifiers & Qt.ControlModifier){root.zoomTime(Math.exp(dy*0.01));return}
                    const side=Math.abs(dx)>Math.abs(dy) || timeView.contentHeight<=timeView.height
                    if(side)timeView.contentX=Math.max(0,Math.min(timeView.contentWidth-timeView.width,timeView.contentX-(dx || dy)))
                    else timeView.contentY=Math.max(0,Math.min(timeView.contentHeight-timeView.height,timeView.contentY-dy))
                }
            }
            Canvas {
                id: cells
                objectName: "timeCells"
                x: timeView.contentX; y: timeView.contentY; width: timeView.width; height: timeView.height
                readonly property var facts: root.timeFacts
                readonly property var look: [facts,root.timeRows,root.timeMeta,root.timeFolded,root.timeWidth,root.dark,root.block,root.slot,root.staff]
                onLookChanged: requestPaint()
                onPaint: {
                    const c=getContext("2d"), w=root.timeWidth, h=timePanel.rowHeight, bars=root.stateData.bars, left=timeView.contentX, top=timeView.contentY
                    c.reset()
                    c.translate(-left,-top)
                    const first=Math.max(0,Math.floor(left/w)), last=Math.min(bars.length-1,Math.ceil((left+width)/w))
                    c.font="11px Inter"
                    c.textBaseline="middle"
                    const every=[1,2,5,10,20,50].find(n=>n*w>=28) || 100
                    c.fillStyle=String(root.muted)
                    for(let i=first;i<=last;++i)if(i%every===0)c.fillText(String(bars[i].number || ""),i*w+3,10)
                    const metas=root.timeFolded ? []:root.timeMeta
                    metas.forEach((kind,row)=>{
                        const y=20+row*h, own=facts[kind]
                        c.fillStyle=String(root.separator)
                        c.fillRect(left,y+h-1,width,1)
                        // Eine lange Angabe reicht bis zur nächsten.
                        const at=Object.keys(own).map(Number)
                        at.forEach((bar,k)=>{
                            const next=at[k+1]===undefined ? bars.length:at[k+1], room=(next-bar)*w-6
                            if(next<first || bar>last)return
                            c.fillStyle=String(root.ink)
                            c.fillRect(bar*w,y+3,2,h-7)
                            let text=String(own[bar])
                            while(text.length>1 && c.measureText(text).width>room)text=text.slice(0,-1)
                            if(room>8)c.fillText(text,bar*w+5,y+h/2)
                        })
                    })
                    root.timeRows.forEach((line,row)=>{
                        const y=20+(metas.length+row)*h
                        for(let i=first;i<=last;++i){
                            let full=false
                            for(let s=line.from;s<=line.to;++s)full=full || !!(facts.notes[s] || {})[i]
                            if(full){c.fillStyle=root.dark ? "#9a9a9a":"#6d6d6d";c.fillRect(i*w+1,y+2,w-2,h-4)}
                            else {c.strokeStyle=root.dark ? "#484848":"#d2d2d2";c.lineWidth=1;c.strokeRect(i*w+1.5,y+2.5,w-3,h-5)}
                        }
                    })
                    // Auswahl oder Ort des Cursors.
                    const own=root.block, y0=20+metas.length*h
                    const rows=root.timeRows.map((l,i)=>i).filter(i=>own ? root.timeRows[i].to>=own.from && root.timeRows[i].from<=own.to:root.timeRows[i].from<=root.staff && root.timeRows[i].to>=root.staff)
                    const from=root.barOf(own ? own.slot:Math.min(root.slot,root.stateData.end-1)), to=own ? root.barOf(own.end-1):from
                    if(rows.length){c.strokeStyle=String(root.ink);c.lineWidth=2;c.strokeRect(from*w+1,y0+rows[0]*h+1,(to-from+1)*w-2,(rows[rows.length-1]-rows[0]+1)*h-2)}
                }
            }
            MouseArea {
                objectName: "timeMouse"
                width: timeView.contentWidth; height: timeView.contentHeight
                property var from: null
                function cell(mouse) {
                    return {row:Math.max(0,Math.min(root.timeRows.length-1,Math.floor((mouse.y-20)/timePanel.rowHeight)-timePanel.metas)),bar:Math.max(0,Math.min(root.stateData.bars.length-1,Math.floor(mouse.x/root.timeWidth)))}
                }
                onPressed: function(mouse) {
                    const at=cell(mouse)
                    area.forceActiveFocus()
                    if(mouse.y<20+timePanel.metas*timePanel.rowHeight){
                        from=null
                        root.release()
                        root.idle=false
                        root.slot=root.stateData.bars[at.bar].start
                        Qt.callLater(root.keepVisible)
                        return
                    }
                    from=mouse.modifiers & Qt.ShiftModifier && root.block ? {row:Math.max(0,root.timeRows.findIndex(l=>l.to>=root.block.from)),bar:root.barOf(root.block.slot)}:at
                    root.selectCells(from.row,at.row,from.bar,at.bar)
                }
                onPositionChanged: function(mouse) { if(from){const at=cell(mouse);root.selectCells(from.row,at.row,from.bar,at.bar)} }
                onReleased: from=null
                onCanceled: from=null
            }
        }
        Rectangle { x: timePanel.side-1; y: 34; width: 1; height: parent.height-34; color: root.separator }
    }
    Rectangle {
        id: mixerPanel
        objectName: "mixerPanel"
        x: 0; y: parent.height-32-height; z: 1
        width: parent.width; height: root.mixerHigh
        readonly property bool open: root.mixerOpen && !root.proof && !root.mixerApart
        visible: mixerGlide.seen
        transform: Glide { id: mixerGlide; open: mixerPanel.open; dy: mixerPanel.height }
        color: root.surface
        Item {
        id: mixerBody
        objectName: "mixerBody"
        parent: root.mixerApart ? mixerWindow.contentItem:mixerPanel
        anchors.fill: parent
        Rectangle { width: parent.width; height: 1; color: root.separator }
        MouseArea { anchors.fill: parent }
        Text { x: 16; height: 32; text: qsTr("Mischer"); font.pixelSize: 13; font.weight: Font.DemiBold; verticalAlignment: Text.AlignVCenter; color: root.ink }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 8
            Tool { objectName: "tuningButton"; sign: "fork"; both: true; text: root.hertz(root.tuning.reference); hint: qsTr("Kammerton und Temperatur (/stimmung)"); onClicked: { root.ahead(); tuningPanel.open() } }
            Tool { objectName: "mixerApart"; sign: root.mixerApart ? "import":"window"; text: root.mixerApart ? qsTr("Andocken"):qsTr("Ablösen"); hint: root.mixerApart ? qsTr("Zurück ins Hauptfenster"):qsTr("In ein eigenes Fenster, etwa auf einen zweiten Bildschirm"); onClicked: root.mixerApart=!root.mixerApart }
            Tool { sign: "reset"; text: qsTr("Anzeige zurücksetzen"); hint: qsTr("Übersteuerung und Spitzen löschen"); enabled: root.levels.length>0; onClicked: root.clearLevels() }
            Tool { text: "×"; hint: qsTr("Mischer schließen (/mischer)"); onClicked: root.mixerOpen=false }
        }
        Flickable {
            objectName: "mixerStrips"
            y: 32; width: parent.width-88; height: parent.height-32
            contentWidth: channels.width; clip: true
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.horizontal: ScrollBar {}
            Row {
                id: channels
                Repeater { model: Math.max(0,root.strips.length-1); delegate: Channel {} }
            }
        }
        Channel {
            index: root.strips.length-1
            visible: root.strips.length>0
            x: parent.width-width; y: 32
            Rectangle { width: 1; height: parent.height; color: root.separator }
        }
        }
        DepthMenu { id: depthMenu; objectName: "depthMenu" }
        ClickMenu { id: clickMenu; objectName: "clickMenu" }
        Edge {
            objectName: "mixerEdge"
            x: 0; y: -4; width: parent.width; height: 8
            upright: false; now: mixerPanel.height; least: 290; most: root.mixerMost
            label: qsTr("Höhe des Mischers")
            onSized: to=>root.mixerWish=to
        }
    }
    component ClickMenu: List {
        Repeater {
            model: root.clickSounds
            Command { required property var modelData; objectName: "click-"+modelData[1]; text: (root.clickSound===modelData[1] ? "✓  ":"")+modelData[0]; onTriggered: root.hearClick(modelData[1]) }
        }
    }
    component DepthMenu: List {
        id: degrees
        property int strip: 0
        readonly property var own: root.strips[strip] || ({depth:100,front:false})
        Repeater {
            model: root.depths
            Command {
                required property var modelData
                objectName: "depth"+modelData[1]
                text: (degrees.own.depth===modelData[1] ? "✓  ":"     ")+modelData[0]
                onTriggered: root.mix(degrees.strip,{front:true,depth:modelData[1]},false)
            }
        }
    }
    Window {
        id: mixerWindow
        objectName: "mixerWindow"
        title: root.fill(qsTr("Mischer — %1"),root.name)
        transientParent: null
        width: 960; height: 290
        minimumWidth: 420; minimumHeight: 290
        DepthMenu { id: apartDepth }
        ClickMenu { id: apartClick }
        color: root.surface
        visible: root.visible && root.mixerApart && root.mixerOpen && !root.proof
        onVisibleChanged: if(visible)root.seatMixer()
        // Was das Fenster selbst verschiebt, merkt sich der Mischer.
        function keep() { if(visible && active)root.mixerSpot=[x,y] }
        function keepSize() { if(visible && active)root.mixerSize=[width,height] }
        onWidthChanged: keepSize()
        onHeightChanged: keepSize()
        onXChanged: keep()
        onYChanged: keep()
        onClosing: function(close) { close.accepted=false; root.mixerOpen=false }
        Shortcut { sequences: [StandardKey.Close,"Esc"]; onActivated: root.mixerOpen=false }
        Shortcut { sequence: "Space"; onActivated: root.play(false) }
        Shortcut { sequences: [StandardKey.Undo]; onActivated: root.send({op:"undo"}) }
        Shortcut { sequences: [StandardKey.Redo]; onActivated: root.send({op:"redo"}) }
    }
    component Pad: AbstractButton {
        id: padButton
        property var pad: ({})
        property bool chosen: false
        height: 42; opacity: pad.hidden ? 0.45:1
        focusPolicy: Qt.NoFocus; hoverEnabled: true
        Accessible.name: pad.name
        ToolTip.text: pad.name+(pad.letter ? root.fill(qsTr("   ·   Taste %1"),pad.letter):"")
        ToolTip.visible: hovered && !pressed; ToolTip.delay: 520
        background: Rectangle {
            radius: 8
            color: padButton.down ? (root.dark ? "#5a5a5a":"#cfcfcf"):padButton.hovered ? (root.dark ? "#424242":"#e2e2e2"):(root.dark ? "#363636":"#ececec")
            border.width: padButton.chosen ? 1.5:0; border.color: root.ink
            Behavior on color { ColorAnimation { duration: root.reduce ? 0:root.swift(90) } }
        }
        contentItem: Item {
            Text {
                visible: !root.padNotes
                x: 10; width: parent.width-34; height: parent.height
                text: padButton.pad.name || ""; color: root.ink; font.pixelSize: 13; font.weight: Font.Medium
                elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter
            }
            // Kleines System mit dem Kopf an seinem Platz.
            Item {
                visible: root.padNotes
                x: 12; width: parent.width-40; height: parent.height
                Repeater {
                    model: 5
                    Rectangle { required property int index; y: 13+index*4; width: parent.width; height: 1; color: root.muted }
                }
                Text {
                    x: Math.round((parent.width-width)/2); y: 13.5+(padButton.pad.position || 0)*2-baselineOffset
                    text: (padButton.pad.glyphs || ["","",""])[2]; font.family: "Bravura"; font.pixelSize: 16; color: root.ink
                }
            }
            Text { anchors.right: parent.right; anchors.rightMargin: 9; height: parent.height; text: padButton.pad.letter || ""; color: root.muted; font.pixelSize: 11; verticalAlignment: Text.AlignVCenter }
        }
        scale: root.reduce ? 1:down ? 0.97:1
        Behavior on scale { NumberAnimation { duration: root.reduce ? 0:root.swift(80); easing.type: Easing.OutQuad } }
    }
    Rectangle {
        id: padPanel
        objectName: "padPanel"
        x: 0; z: 1
        y: parent.height-32-height-(mixerPanel.open ? mixerPanel.height:0)
        width: parent.width; height: root.padsHeight
        visible: padGlide.seen
        transform: Glide { id: padGlide; open: root.padsShown; dy: 160 }
        color: root.surface
        readonly property var pads: root.kit ? root.kit.pads.filter(p=>!p.hidden):[]
        Rectangle { width: parent.width; height: 1; color: root.separator }
        MouseArea { anchors.fill: parent }
        Row {
            x: 12; y: 4; spacing: 2
            Tool { objectName:"padListen"; sign:"listen"; both:true; text:qsTr("Anhören"); hint:qsTr("Pads klingen, ohne zu schreiben (N)"); chosen:!root.writing; onClicked:root.writing=false }
            Tool { objectName:"padWrite"; sign:"pen"; both:true; text:qsTr("Schreiben"); hint:qsTr("Pads setzen den gewählten Notenwert (N)"); chosen:root.writing; onClicked:{root.writing=true;root.rest=false} }
            Rectangle { width:1; height:18; y:7; color:root.separator }
            Tool { objectName:"padChord"; text:qsTr("Akkord"); hint:qsTr("Weitere Schläge an derselben Stelle, einzeln auch mit ⇧"); chosen:root.padChord; enabled:root.writing; onClicked:root.padChord=!root.padChord }
            Tool { objectName:"padNext"; visible:root.padChord && root.writing; sign:"right"; both:true; text:qsTr("Weiter"); hint:qsTr("Zur nächsten Stelle (→)"); onClicked:root.slot=Math.min(root.stateData.end,root.slot+root.stride) }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 8; y: 4; spacing: 2
            Tool { objectName:"padView"; text:root.padNotes ? qsTr("Namen zeigen"):qsTr("Noten zeigen"); hint:qsTr("Beschriftung der Pads"); onClicked:root.padNotes=!root.padNotes }
            Tool { objectName:"kitButton"; sign:"gear"; both:true; text:qsTr("Set anpassen …"); hint:qsTr("Schläge, Tasten und Anordnung ändern (/set)"); onClicked:kitDialog.open() }
            Tool { text:"×"; hint:qsTr("Pads schließen (/pads)"); onClicked:root.padsOpen=false }
        }
        Flickable {
            objectName: "padGrid"
            x: 12; y: 40; width: parent.width-24; height: parent.height-40
            contentHeight: grid.height; clip: true; boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            Grid {
                id: grid
                columns: root.kit ? root.kit.columns:8; spacing: 4
                Repeater {
                    model: padPanel.pads
                    delegate: Pad {
                        required property var modelData
                        objectName: "pad-"+modelData.name
                        pad: modelData
                        width: Math.min(150,(padPanel.width-24)/grid.columns-4)
                        chosen: root.lastHit.ids.includes(modelData.id)
                        onPressed: root.hitPad(modelData,false)
                        onClicked: area.forceActiveFocus()
                    }
                }
            }
        }
    }
    Rectangle {
        id: pianoPanel
        objectName: "pianoPanel"
        x: 0; z: 1
        y: parent.height-32-height-(mixerPanel.open ? mixerPanel.height:0)
        width: parent.width; height: root.pianoHeight
        visible: pianoGlide.seen
        transform: Glide { id: pianoGlide; open: root.pianoShown; dy: 160 }
        color: root.surface
        // Sieben Oktaven, bei wenig Platz die mittleren.
        readonly property int octaves: Math.max(3,Math.min(7,Math.floor((width-24)/7/18)))
        readonly property int low: 60-12*Math.ceil((octaves-1)/2)
        readonly property real keyWidth: (width-24)/(7*octaves)
        Rectangle { width: parent.width; height: 1; color: root.separator }
        MouseArea { anchors.fill: parent }
        Text {
            x: 16; height: 34; verticalAlignment: Text.AlignVCenter; color: root.muted; font.pixelSize: 13
            text: root.writing ? qsTr("Klick setzt den gewählten Notenwert   ·   ⇧ baut einen Akkord"):root.fill(qsTr("%1   ·   N schreibt"),(root.preview ? qsTr("Klick lässt den Ton hören"):qsTr("Ton bei Eingabe ist aus")))
        }
        Tool { anchors.right:parent.right; anchors.rightMargin:8; y:2; text:"×"; hint:qsTr("Klavier schließen (/klavier)"); onClicked:root.pianoOpen=false }
        Repeater {
            model: pianoPanel.visible ? 12*pianoPanel.octaves:0
            delegate: AbstractButton {
                id: pianoKey
                required property int index
                readonly property int tone: index%12
                readonly property bool black: [1,3,6,8,10].includes(tone)
                readonly property int key: pianoPanel.low+index
                readonly property bool lit: root.soundingKeys.includes(key)
                readonly property real place: [0,0.65,1,1.75,2,3,3.6,4,4.7,5,5.8,6][tone]
                objectName: "key-"+key
                focusPolicy: Qt.NoFocus; z: black ? 1:0
                x: 12+(7*Math.floor(index/12)+place)*pianoPanel.keyWidth; y: 36
                width: black ? pianoPanel.keyWidth*0.6:pianoPanel.keyWidth-1; height: black ? 54:88
                Accessible.name: (root.english ? ["C","C♯","D","D♯","E","F","F♯","G","G♯","A","B♭","B"]:["C","Cis","D","Dis","E","F","Fis","G","Gis","A","B","H"])[tone]+(Math.floor(key/12)-1)
                Accessible.selected: lit
                background: Rectangle {
                    radius: 4; border.width: pianoKey.lit ? 2:1; border.color: pianoKey.lit ? root.ink:pianoKey.black ? "#191919":root.dark ? "#191919":"#c9c9c9"
                    color: pianoKey.down ? "#9a9a9a":pianoKey.lit ? "#b9b9b9":pianoKey.black ? (pianoKey.hovered ? "#444444":"#222222"):root.dark ? "#d4d4d4":"#ffffff"
                    Behavior on color { ColorAnimation { duration: root.reduce ? 0:root.swift(90) } }
                }
                contentItem: Text {
                    visible: !pianoKey.black && (pianoKey.tone===0 || pianoKey.lit)
                    text: pianoKey.Accessible.name; color: "#333333"; font.pixelSize: 10
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignBottom; bottomPadding: 4
                }
                MouseArea {
                    anchors.fill: parent; hoverEnabled: true
                    onPressed: function(mouse) { root.pressKey(pianoKey.key,!!(mouse.modifiers & Qt.ShiftModifier)) }
                    onReleased: if(root.recording)root.recordKey(pianoKey.key,0)
                    onCanceled: if(root.recording)root.recordKey(pianoKey.key,0)
                }
            }
        }
    }
    Rectangle {
        id: braillePanel
        objectName: "braillePanel"
        x: 0; z: 1
        y: parent.height-32-height-(mixerPanel.open ? mixerPanel.height:0)-root.padsHeight-root.pianoHeight
        width: parent.width; height: root.brailleHeight
        visible: brailleGlide.seen
        transform: Glide { id: brailleGlide; open: root.brailleShown; dy: 160 }
        color: root.surface
        Rectangle { width: parent.width; height: 1; color: root.separator }
        MouseArea { anchors.fill: parent }
        Text {
            objectName: "brailleHint"
            x: 16; width: parent.width-200; height: 34; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter; color: root.muted; font.pixelSize: 13
            text: root.brailleWriting ? root.fill(qsTr("F D S und J K L sind die Punkte 1 bis 6   ·   Leertaste nächster Takt   ·   ⌫ zurück%1"),(root.brailleHere && root.brailleState.pend ? "   ·   "+Braille.shown(root.brailleState.pend):""))
                :root.brailleLine.error || brailleCells.where+(root.brailleLine.missing.length ? root.fill(qsTr("   ·   ohne %1"),root.brailleLine.missing.map(l=>qsTr(l)).join(", ")):"")
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 8; y: 2; spacing: 2
            Tool { objectName:"brailleWrite"; sign:"pen"; both:true; text:qsTr("Eingabe"); hint:qsTr("Mit sechs Punkten schreiben (Return)"); chosen:root.brailleWriting; onClicked:{brailleCells.toggle();brailleCells.forceActiveFocus()} }
            Tool { text:"×"; hint:qsTr("Musikbraille schließen (/braille)"); onClicked:root.openBraille() }
        }
        Rectangle { x: 10; y: 36; width: parent.width-20; height: 52; radius: 8; color: root.paper; border.color: brailleCells.activeFocus ? root.ink:root.separator }
        // Aus der Schriftfamilie des Systems nimmt Qt sonst die mit acht Punkten.
        FontLoader { id: sixDots; source: root.brailleOpen ? "file:///System/Library/Fonts/Apple%20Braille%20Pinpoint%206%20Dot.ttf":"" }
        // Ein gewöhnliches Textfeld: Hilfstechnik liest dieselben Zellen und
        // gibt sie unverändert an eine Braillezeile weiter.
        TextInput {
            id: brailleCells
            objectName: "brailleCells"
            readonly property string where: (root.brailleTo-root.brailleFrom>1 ? root.fill(qsTr("%1 bis %2"),root.barTitle(root.brailleFrom),root.barTitle(root.brailleTo-1).replace("Takt ","")):root.barTitle(root.brailleFrom))+", "+root.lineName(root.staff)
            property int held: 0
            property int chord: 0
            property bool stepping: false
            x: 16; y: 38; width: parent.width-32; height: 48
            readOnly: true; clip: true; selectByMouse: false; persistentSelection: true
            activeFocusOnTab: true
            font.family: sixDots.status===FontLoader.Ready ? sixDots.font.family:"Apple Braille"; font.pixelSize: 32; verticalAlignment: TextInput.AlignVCenter
            color: root.ink; selectionColor: root.ink; selectedTextColor: root.surface
            text: root.brailleLine.cells
            Accessible.role: Accessible.EditableText
            Accessible.readOnly: true
            Accessible.name: root.fill(qsTr("Musikbraille, %1"),where)
            function mark() {
                if(stepping)return
                const own=root.brailleSpan
                if(own[0]>=0)select(own[1],own[0])
                else deselect()
            }
            function toggle() {
                if(root.brailleWriting)root.endBraille()
                else root.brailleWriting=true
                held=0; chord=0
            }
            // Geht zu einer Zelle und wählt ihre Note.
            function go(cell) {
                const slots=root.brailleLine.slots
                if(cell<0 || cell>=slots.length){root.navigate(cell<0 ? -1:1);return}
                stepping=true
                if(slots[cell]!==null && slots[cell]!==root.slot || root.rangeEnd>root.slot){
                    root.rangeEnd=-1; root.release()
                    if(slots[cell]!==null)root.slot=slots[cell]
                    root.keepVisible()
                }
                stepping=false
                select(cell+1,cell)
            }
            onTextChanged: Qt.callLater(mark)
            Connections { target: root; function onBrailleSpanChanged() { brailleCells.mark() } }
            onActiveFocusChanged: { held=0; chord=0 }
            Keys.onPressed: function(event) {
                const dots={[Qt.Key_F]:1,[Qt.Key_D]:2,[Qt.Key_S]:4,[Qt.Key_J]:8,[Qt.Key_K]:16,[Qt.Key_L]:32}
                if(event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier))return
                event.accepted=true
                if(root.brailleWriting && dots[event.key]){
                    if(!event.isAutoRepeat){held|=dots[event.key];chord|=dots[event.key]}
                }
                else if(root.brailleWriting && event.key===Qt.Key_Space){if(!event.isAutoRepeat)root.brailleCell(0)}
                else if(root.brailleWriting && event.key===Qt.Key_Backspace)root.brailleBack()
                else if(event.key===Qt.Key_Left)go(Math.min(selectionStart,selectionEnd)-1)
                else if(event.key===Qt.Key_Right)go(selectionEnd>selectionStart ? selectionStart+1:cursorPosition)
                else if(event.key===Qt.Key_Home)go(0)
                else if(event.key===Qt.Key_End)go(length-1)
                else if(event.key===Qt.Key_Up || event.key===Qt.Key_Down)root.selectLine(root.staff+(event.key===Qt.Key_Up ? -1:1))
                else if(event.key===Qt.Key_Return || event.key===Qt.Key_Enter)toggle()
                else if(event.key===Qt.Key_Space && !event.isAutoRepeat)root.play(false)
                else if(event.key===Qt.Key_Escape){if(root.brailleWriting)toggle();else area.forceActiveFocus()}
                else event.accepted=false
            }
            Keys.onReleased: function(event) {
                const dots={[Qt.Key_F]:1,[Qt.Key_D]:2,[Qt.Key_S]:4,[Qt.Key_J]:8,[Qt.Key_K]:16,[Qt.Key_L]:32}
                if(event.isAutoRepeat || !dots[event.key] || !held)return
                event.accepted=true
                held&=~dots[event.key]
                if(held || !chord)return
                const cell=chord
                chord=0
                root.brailleCell(cell)
            }
            MouseArea {
                anchors.fill: parent
                onPressed: function(mouse) {
                    brailleCells.forceActiveFocus()
                    brailleCells.go(Math.min(brailleCells.length-1,brailleCells.positionAt(mouse.x,0,TextInput.CursorOnCharacter)))
                }
            }
        }
    }
    FolderDialog { id:folderDialog; title:qsTr("Standardordner wählen"); onAccepted:root.folder=velinBridge.localPath(selectedFolder) }
    MessageDialog {
        id: resetDialog
        title: qsTr("Voreinstellungen zurücksetzen?")
        text: qsTr("Partituren, Vorlagen, Sicherungen, eigene Paletten und Arbeitsbereiche bleiben erhalten.")
        buttons: MessageDialog.Reset | MessageDialog.Cancel
        onButtonClicked: function(button, role) { if (button === MessageDialog.Reset) root.resetHabits() }
    }
    Popup {
        onAboutToShow: root.wax(settingsDialog)
        onAboutToHide: root.wane(settingsDialog)
        id: settingsDialog
        objectName: "settingsDialog"
        width: 560; height: 628
        x: Math.round((root.width-width)/2); y: Math.min(112,(root.height-height)/2)
        focus: true; modal: true; padding: 16
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onClosed: area.forceActiveFocus()
        contentItem: Column {
            spacing: 10
            Text { text:qsTr("Voreinstellungen"); color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold }
            Repeater {
                model: [
                    {key:"scheme",name:qsTr("Farbschema"),all:[[qsTr("Hell"),"light"],[qsTr("Dunkel"),"dark"],[qsTr("System"),"system"]]},
                    {key:"contrast",name:qsTr("Kontrast"),all:[[qsTr("normal"),"normal"],[qsTr("hoch"),"strong"],[qsTr("System"),"system"]]},
                    {key:"whitePaper",name:qsTr("Papier im Dunkeln"),all:[[qsTr("dunkel"),false],[qsTr("weiß"),true]]},
                    {key:"language",name:qsTr("Sprache"),all:[["Deutsch","de"],["English","en"]]},
                    {key:"english",name:qsTr("Notennamen"),all:[[qsTr("H und B"),false],[qsTr("B und B♭"),true]]},
                    {key:"preview",name:qsTr("Ton bei Eingabe und Klick"),all:[[qsTr("an"),true],[qsTr("aus"),false]]},
                    {key:"reduce",name:qsTr("Animationen"),all:[[qsTr("an"),false],[qsTr("aus"),true]]},
                    {key:"remind",name:qsTr("Zeilenanfang am Rand"),all:[[qsTr("an"),true],[qsTr("aus"),false]]},
                    {key:"follow",name:qsTr("Bild bei der Wiedergabe"),all:root.followings},
                    {key:"saveDelay",name:qsTr("Sicherung spätestens nach"),all:[["½ s",500],["5 s",5000],["30 s",30000],[qsTr("2 min"),120000]]},
                    {key:"taking",name:qsTr("Aus MusicXML mitnehmen"),all:[[qsTr("nur Musik"),"music"],[qsTr("Umbrüche"),"breaks"],[qsTr("auch Hälse und Lagen"),"look"]]}
                ]
                delegate: Row {
                    id: preference
                    required property var modelData
                    spacing: 2
                    Text { width:200; height:32; verticalAlignment:Text.AlignVCenter; text:preference.modelData.name; color:root.ink; font.pixelSize:14 }
                    Repeater {
                        model: preference.modelData.all
                        delegate: Tool {
                            required property var modelData
                            objectName: preference.modelData.key+"-"+modelData[1]
                            text: modelData[0]; chosen: root[preference.modelData.key]===modelData[1]
                            onClicked: root[preference.modelData.key]=modelData[1]
                        }
                    }
                }
            }
            Row {
                spacing: 2
                Text { width:200; height:32; verticalAlignment:Text.AlignVCenter; text:qsTr("Standardordner"); color:root.ink; font.pixelSize:14 }
                Tool { objectName:"folderButton"; text:root.folder ? root.fileName(root.folder)+" …":qsTr("Wählen …"); hint:qsTr("Öffnen, Speichern und Export beginnen hier"); onClicked:folderDialog.open() }
                Tool { visible:!!root.folder; text:"×"; hint:qsTr("Kein fester Ordner"); onClicked:root.folder="" }
            }
            Row {
                spacing: 4
                Tool { text:qsTr("Fertig"); primary:true; onClicked:settingsDialog.close() }
                Tool { objectName:"keysButton"; sign:"command"; both:true; text:qsTr("Tasten …"); hint:qsTr("Jeden Befehl auf eine eigene Taste legen (/tasten)"); onClicked:{settingsDialog.close();keysDialog.open()} }
                Tool { objectName:"toolsButton"; sign:"palettes"; both:true; text:qsTr("Werkzeugleiste …"); hint:qsTr("Werkzeuge zeigen oder ausblenden (/werkzeuge)"); onClicked:{settingsDialog.close();toolsDialog.open()} }
                Tool { objectName:"resetButton"; sign:"reset"; both:true; text:qsTr("Zurücksetzen …"); onClicked:resetDialog.open() }
            }
            Text { width:488; wrapMode:Text.Wrap; color:root.muted; font.pixelSize:13; text:qsTr(root.warning) || qsTr("Gilt für alle Partituren und bleibt nach dem Beenden.") }
        }
    }
    Popup {
        onAboutToShow: root.wax(kitDialog)
        onAboutToHide: root.wane(kitDialog)
        id: kitDialog
        objectName: "kitDialog"
        width: 760; height: 500
        x: Math.round((root.width-width)/2); y: 108
        focus: true; modal: true; padding: 16
        closePolicy: Popup.CloseOnEscape
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        property string own: ""
        property bool learning: false
        property var drums: []
        readonly property var pads: root.kit ? root.kit.pads:[]
        readonly property var pad: pads.find(p=>p.id===own) || pads[0] || ({name:"",key:38,position:0,head:"oval",voice:0,stem:"up",damping:0,hidden:false,letter:null,trigger:null,glyphs:["","",""]})
        onOpened: {
            root.warning=""; learning=false
            drums=root.catalog("").drums
            if(!pads.some(p=>p.id===own))own=root.lastHit.ids[0] || pads[0].id
            if(!pads.some(p=>p.id===own))own=pads[0].id
        }
        onClosed: { root.warning=""; area.forceActiveFocus() }
        onOwnChanged: { learning=false; root.warning="" }
        function set(change) {
            const p=pad
            const stroke=Object.assign({name:p.name,key:p.key,trigger:p.trigger,letter:p.letter,position:p.position,head:p.head,voice:p.voice,stem:p.stem,damping:p.damping,hidden:p.hidden},change)
            return root.editKit({action:"set",id:p.id,stroke:stroke})
        }
        function learn(key) { learning=false; set({trigger:key}) }
        function add() {
            const known=pads.map(p=>p.id)
            const free=drums.find(d=>!pads.some(p=>p.trigger===d.key || p.key===d.key)) || drums[3]
            const taken=pads.some(p=>p.trigger===free.key)
            if(root.editKit({action:"set",stroke:{name:free.name,key:free.key,trigger:taken ? null:free.key,letter:null,position:4,head:"oval",voice:0,stem:"up"}}))
                own=pads.find(p=>!known.includes(p.id)).id
        }
        function remove(instead) {
            const at=pads.findIndex(p=>p.id===pad.id)
            if(root.editKit({action:"remove",id:pad.id,instead:instead})){own=pads[Math.min(at,pads.length-1)].id;return}
            if(root.warning.includes("Ersatz") && !instead)insteadMenu.open()
        }
        contentItem: Item {
            Text { text:root.fill(qsTr("Set anpassen   ·   %1"),root.lineName(root.staff)); color:root.ink; font.pixelSize:17; font.weight:Font.DemiBold }
            // Links die Pads: antippen wählt und klingt, ziehen tauscht.
            Flickable {
                y: 34; width: 400; height: 360; clip: true
                contentHeight: kitGrid.height; boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {}
                interactive: !kitMouse.pressed
                Grid {
                    id: kitGrid
                    columns: root.kit ? root.kit.columns:8; spacing: 4
                    readonly property real cell: 400/columns-4
                    Repeater {
                        model: kitDialog.pads
                        delegate: Pad {
                            required property var modelData
                            required property int index
                            objectName: "kit-"+modelData.name
                            pad: modelData; width: kitGrid.cell
                            chosen: modelData.id===kitDialog.pad.id
                            opacity: kitMouse.target===index ? 0.6:modelData.hidden ? 0.45:1
                        }
                    }
                }
                MouseArea {
                    id: kitMouse
                    objectName: "kitMouse"
                    width: kitGrid.width; height: kitGrid.height
                    preventStealing: true
                    property int from: -1
                    property int target: -1
                    function at(m) {
                        const i=Math.floor(m.y/46)*kitGrid.columns+Math.floor(m.x/(kitGrid.cell+4))
                        return m.x>=0 && m.y>=0 && m.x<kitGrid.width && i<kitDialog.pads.length ? i:-1
                    }
                    onPressed: function(m) {
                        from=at(m)
                        if(from<0)return
                        kitDialog.own=kitDialog.pads[from].id
                        root.hear([kitDialog.pads[from]])
                    }
                    onPositionChanged: function(m) { const i=at(m); target=i!==from ? i:-1 }
                    onReleased: {
                        const a=from,b=target
                        from=-1; target=-1
                        if(a>=0 && b>=0)root.editKit({action:"swap",a:kitDialog.pads[a].id,b:kitDialog.pads[b].id})
                    }
                    onCanceled: { from=-1; target=-1 }
                }
            }
            Row {
                y: 402
                Text { text:qsTr("Spalten"); width:64; height:32; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:13 }
                Tool { objectName:"kitLess"; text:"−"; hint:qsTr("Weniger Spalten"); onClicked:root.editKit({action:"columns",count:root.kit.columns-1}) }
                Text { width:28; height:32; horizontalAlignment:Text.AlignHCenter; verticalAlignment:Text.AlignVCenter; text:root.kit ? root.kit.columns:""; color:root.ink; font.pixelSize:13 }
                Tool { text:"+"; hint:qsTr("Mehr Spalten"); onClicked:root.editKit({action:"columns",count:root.kit.columns+1}) }
                Tool { objectName:"kitAdd"; sign:"plus"; both:true; text:qsTr("Neuer Schlag"); onClicked:kitDialog.add() }
                Tool { text:qsTr("Zurücksetzen"); hint:qsTr("Grundausstattung herstellen, Noten bleiben"); onClicked:root.editKit({action:"reset"}) }
            }
            Column {
                x: 424; y: 34; spacing: 6
                component Line: Row {
                    property string name: ""
                    spacing: 2
                    Text { text:parent.name; width:84; height:32; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:13 }
                }
                Line {
                    name: qsTr("Name")
                    FormField {
                        objectName: "kitName"
                        width: 220; height: 32; maximumLength: 40; Accessible.name: qsTr("Name des Schlags")
                        text: kitDialog.pad.name
                        onEditingFinished: if(text.trim() && text!==kitDialog.pad.name)kitDialog.set({name:text})
                    }
                }
                Line {
                    name: qsTr("Klang")
                    Tool {
                        objectName: "kitSound"
                        text: qsTr((kitDialog.drums.find(d=>d.key===kitDialog.pad.key) || {name:root.fill(qsTr("Klang %1"),kitDialog.pad.key)}).name); lists: true
                        hint: qsTr("Klang des Schlags")
                        onClicked: soundMenu.open()
                        List {
                            id: soundMenu
                            height: Math.min(implicitHeight,320)
                            Repeater {
                                model: soundMenu.visible ? kitDialog.drums:[]
                                Command { required property var modelData; text:(modelData.key===kitDialog.pad.key ? "✓  ":"")+qsTr(modelData.name); onTriggered:{if(kitDialog.set({key:modelData.key}))root.hear([kitDialog.pad])} }
                            }
                        }
                    }
                }
                Line {
                    name: qsTr("Taste")
                    FormField {
                        objectName: "kitLetter"
                        width: 40; height: 32; maximumLength: 1; horizontalAlignment: TextInput.AlignHCenter; leftPadding: 4; rightPadding: 4
                        Accessible.name: qsTr("Buchstabe der Rechnertastatur")
                        text: kitDialog.pad.letter || ""
                        onEditingFinished: { const own=text.trim().toUpperCase() || null; if(own!==kitDialog.pad.letter && !kitDialog.set({letter:own}))text=kitDialog.pad.letter || "" }
                    }
                    Text { leftPadding:12; text:qsTr("MIDI"); width:50; height:32; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:13 }
                    Tool { objectName:"kitLearn"; text:kitDialog.learning ? qsTr("Taste spielen …"):kitDialog.pad.trigger===null ? qsTr("Zuordnen"):root.fill(qsTr("Taste %1"),kitDialog.pad.trigger); hint:qsTr("Die nächste gespielte MIDI-Taste löst diesen Schlag aus"); chosen:kitDialog.learning; onClicked:kitDialog.learning=!kitDialog.learning }
                    Tool { visible:kitDialog.pad.trigger!==null; text:"×"; hint:qsTr("MIDI-Taste lösen"); onClicked:kitDialog.set({trigger:null}) }
                }
                Line {
                    name: qsTr("Platz")
                    Tool { objectName:"kitUp"; text:"↑"; hint:qsTr("Höher setzen"); onClicked:kitDialog.set({position:kitDialog.pad.position-1}) }
                    Tool { text:"↓"; hint:qsTr("Tiefer setzen"); onClicked:kitDialog.set({position:kitDialog.pad.position+1}) }
                    Item {
                        width: 72; height: 32
                        Repeater { model:5; Rectangle { required property int index; x:8; y:8+index*4; width:56; height:1; color:root.muted } }
                        Text { x:Math.round((72-width)/2); y:8.5+kitDialog.pad.position*2-baselineOffset; text:kitDialog.pad.glyphs[2]; font.family:"Bravura"; font.pixelSize:16; color:root.ink }
                    }
                }
                Line {
                    name: qsTr("Kopf")
                    Repeater {
                        model: [["oval","\ue0a4",qsTr("Oval")],["cross","\ue0a9",qsTr("Kreuz")],["circled","\ue0b3",qsTr("Kreuz im Kreis")],["diamond","\ue0db",qsTr("Raute")],["triangle","\ue0be",qsTr("Dreieck")]]
                        delegate: Tool { required property var modelData; objectName:"head-"+modelData[0]; music:true; glyph:22; text:modelData[1]; hint:modelData[2]; chosen:kitDialog.pad.head===modelData[0]; onClicked:kitDialog.set({head:modelData[0]}) }
                    }
                }
                Line {
                    name: qsTr("Stimme")
                    Repeater {
                        model: 4
                        delegate: Tool { required property int index; objectName:"kitVoice"+index; text:index+1; hint:root.fill(qsTr("Stimme %1"),(index+1)); chosen:kitDialog.pad.voice===index; onClicked:kitDialog.set({voice:index}) }
                    }
                }
                Line {
                    name: qsTr("Hals")
                    Repeater {
                        model: [["auto",qsTr("Nach Lage")],["up",qsTr("Auf")],["down",qsTr("Ab")]]
                        delegate: Tool { required property var modelData; objectName:"stem-"+modelData[0]; text:modelData[1]; chosen:kitDialog.pad.stem===modelData[0]; onClicked:kitDialog.set({stem:modelData[0]}) }
                    }
                }
                Line {
                    name: qsTr("Dämpfung")
                    Repeater {
                        model: 4
                        delegate: Tool { required property int index; text:index || qsTr("Keine"); hint:index ? root.fill(qsTr("Schläge der Gruppe %1 beenden einander"),index):qsTr("Klingt frei aus"); chosen:kitDialog.pad.damping===index; onClicked:kitDialog.set({damping:index}) }
                    }
                }
                Row {
                    Tool { objectName:"kitHide"; text:kitDialog.pad.hidden ? qsTr("Pad zeigen"):qsTr("Pad ausblenden"); hint:qsTr("Noten mit diesem Schlag bleiben"); onClicked:kitDialog.set({hidden:!kitDialog.pad.hidden}) }
                    Tool {
                        objectName: "kitRemove"
                        text: qsTr("Entfernen"); hint: qsTr("Schlag aus dem Set nehmen"); enabled: kitDialog.pads.length>1
                        onClicked: kitDialog.remove(null)
                        List {
                            id: insteadMenu
                            objectName: "insteadMenu"
                            height: Math.min(implicitHeight,320)
                            Command { text:qsTr("Vorhandene Noten übernimmt …"); enabled:false }
                            Repeater {
                                model: insteadMenu.visible ? kitDialog.pads.filter(p=>p.id!==kitDialog.pad.id):[]
                                Command { required property var modelData; text:modelData.name; onTriggered:kitDialog.remove(modelData.id) }
                            }
                        }
                    }
                }
            }
            Text {
                y: 442; width: 600; color: root.muted; font.pixelSize: 13; elide: Text.ElideRight
                text: qsTr(root.warning) || qsTr("Ziehen tauscht zwei Pads. Jede Änderung ist ein Schritt für ⌘Z.")
            }
            Tool { objectName:"kitDone"; anchors.right:parent.right; y:434; text:qsTr("Fertig"); primary:true; onClicked:kitDialog.close() }
        }
    }
    Flickable {
        id: area
        objectName: "scoreArea"
        // Das Loslassen von S käme sonst nicht mehr hier an.
        onActiveFocusChanged: if(!activeFocus)root.soloKey=false
        // Öffnet sich links eine Leiste, läuft das Blatt mit ihr mit.
        property real lastX: x
        onXChanged: {
            const by=areaShift.x+lastX-x
            lastX=x
            areaRide.stop()
            areaShift.x=root.reduce || !root.ready || root.sizing ? 0:by
            if(areaShift.x)areaRide.start()
        }
        transform: Translate { id: areaShift }
        NumberAnimation { id: areaRide; target: areaShift; property: "x"; to: 0; duration: root.swift(210); easing.type: Easing.OutCubic }
        // Das Blatt weicht einer Leiste erst, wenn sie angekommen ist.
        x: (root.pagesShown ? pagesPanel.width:0)+(root.palettesShown ? palettePanel.width:0); y: 100; width: parent.width-x-Math.max(root.propertiesOpen && propertiesGlide.off<=0 ? propertiesPanel.width:0,root.layoutOpen && layoutGlide.off<=0 ? layoutPanel.width:0); height: parent.height-132-(mixerPanel.open && mixerGlide.off<=0 ? mixerPanel.height:0)-(padGlide.off<=0 ? root.padsHeight:0)-(pianoGlide.off<=0 ? root.pianoHeight:0)-(brailleGlide.off<=0 ? root.brailleHeight:0)-(timePanel.open && timeGlide.off<=0 ? timePanel.height:0)
        Accessible.name: qsTr("Noten")
        // Zuletzt angesagter Text.
        property string told: ""
        function tell(text) { told=text; Accessible.announce(text) }
        function updateViewport(){velinBridge.viewport(Qt.rect(contentX-sheet.x,contentY-sheet.y,width,height),sheet.unit,root.seamless ? Qt.size(root.frame.endless ? sheet.span:root.sheetPage.width,sheet.tall):Qt.size(0,0),sheet.across)}
        onContentYChanged:updateViewport()
        onContentXChanged:updateViewport()
        // Eine neue Fenstergröße lässt das Blatt nicht seitlich wegrutschen.
        function recentre() {contentX=Math.max(0,Math.min(contentWidth-width,contentX));updateViewport()}
        onWidthChanged:{updateViewport();Qt.callLater(recentre)}
        onHeightChanged:updateViewport()
        // Zwei Finger schieben frei in jede Richtung, auch über den Rand.
        flickableDirection: Flickable.HorizontalAndVerticalFlick
        leftMargin: Math.round(width*0.7); rightMargin: leftMargin; topMargin: Math.round(height*0.7); bottomMargin: topMargin
        PinchHandler {
            target: null
            onScaleChanged: delta=>root.zoomAt(root.zoom*delta,area.mapFromItem(null,centroid.scenePosition))
        }
        // Beide Achsen folgen den Fingern unmittelbar, ohne Einrasten.
        onMovementStarted: root.roam()
        function push(dx,dy) {
            root.roam()
            const clamp=(at,size,span,before,after)=>Math.max(-before,Math.min(Math.max(0,size-span)+after,at))
            if(dx)contentX=clamp(contentX-dx,contentWidth,width,leftMargin,rightMargin)
            if(dy)contentY=clamp(contentY-dy,contentHeight,height,topMargin,bottomMargin)
        }
        WheelHandler {
            id: fingers
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            onWheel: event=>{
                if(crown.scroll(event,fingers.point.scenePosition,false))return
                const by=event.pixelDelta.y || event.angleDelta.y/2
                if(event.modifiers & Qt.ControlModifier)root.zoomAt(root.zoom*Math.exp(by*0.01),area.mapFromItem(null,fingers.point.scenePosition))
                else area.push(0,by)
            }
        }
        WheelHandler {
            id: sideways
            orientation: Qt.Horizontal
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            onWheel: event=>{if(!crown.scroll(event,sideways.point.scenePosition,true) && !(event.modifiers & Qt.ControlModifier))area.push(event.pixelDelta.x || event.angleDelta.x/2,0)}
        }
        contentWidth: Math.max(width,sheet.width+48)
        contentHeight: Math.max(height,sheet.height+sheet.y+24)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        focus: true
        ScrollBar.vertical: ScrollBar { onPressedChanged: root.roam() }
        ScrollBar.horizontal: ScrollBar { onPressedChanged: root.roam() }
        Keys.onReleased: function(event) {
            if(event.key!==Qt.Key_S || event.isAutoRepeat || !root.soloKey)return
            root.soloKey=false
            event.accepted=true
            // Ohne zu ziehen beendet S zuerst ein Solo, sonst setzt es den Bogen.
            if(root.soloUsed)return
            if(root.solo.length)root.hearOnly([])
            else if(Date.now()-root.soloAt<450){root.meddle();root.sign("bogen")}
        }
        Keys.onPressed: function(event) {
            root.hasten()
            const key = event.key
            // Mit gehaltenem S läuft das Blatt weiter mit.
            const lamp=key===Qt.Key_S && event.modifiers===Qt.NoModifier
            const turns=!root.spelt && key===Qt.Key_F || [Qt.Key_P,Qt.Key_Tab,Qt.Key_Backtab].includes(key)
            if(root.afloat && !lamp && !turns && ![Qt.Key_Space,Qt.Key_Shift,Qt.Key_Control,Qt.Key_Meta,Qt.Key_Alt,Qt.Key_Escape].includes(key))root.meddle()
            if(root.snip){event.accepted=root.snipKey(event);return}
            if(key===Qt.Key_S && pointer.redden()){event.accepted=true;return}
            if(root.freed.length && !(root.spelt && /^[A-H]$/.test(velinBridge.keyName(key,event.modifiers))) && root.freed.includes(velinBridge.keyName(key,event.modifiers))){event.accepted=true;return}
            if(event.modifiers & Qt.AltModifier && !root.proof){
                if(root.chosenPart && root.partInfo.boxes && root.partKey(event)){event.accepted=true;return}
                if(key===Qt.Key_Left || key===Qt.Key_Right)root.shiftNotes({step:key===Qt.Key_Left ? -1:1})
                else if(key===Qt.Key_Up || key===Qt.Key_Down)root.shiftNotes({to:Math.max(0,Math.min(root.frame.staves.length-1,root.staff+(key===Qt.Key_Up ? -1:1)))})
                else if(key>=Qt.Key_1 && key<=Qt.Key_4)root.setVoice(key-Qt.Key_1)
                else if(key===Qt.Key_Space && !event.isAutoRepeat)root.resume()
                else if(key===Qt.Key_R && !event.isAutoRepeat)root.record(false)
                else if(key===Qt.Key_E && !event.isAutoRepeat)root.unison()
                else return
                event.accepted=true
                return
            }
            if((event.modifiers & Qt.ControlModifier) && !root.proof && (key===Qt.Key_Up || key===Qt.Key_Down)){
                const up=key===Qt.Key_Up
                if(event.modifiers & Qt.ShiftModifier)root.selectLine(root.staff+(up ? -1:1))
                else if(root.chosenPart){}
                else if(root.many || (root.writing ? !!root.signed:root.chosenPitch!==null))root.moveNote(up ? 7:-7)
                else root.selectLine(root.staff+(up ? -1:1))
                event.accepted=true
                return
            }
            if (event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier)) return
            if(key===Qt.Key_PageUp || key===Qt.Key_PageDown){
                root.turnPage(key===Qt.Key_PageUp?-1:1)
                event.accepted=true
                return
            }
            if(root.viewKey(event)){event.accepted=true;return}
            if(root.chosenPart && root.partInfo.boxes && root.partKey(event)){event.accepted=true;return}
            if(root.spelt && root.kit && !root.proof && root.padKey(event)){event.accepted=true;return}
            if(root.proof) {
                if(key===Qt.Key_Escape){root.toggleProof();event.accepted=true}
                return
            }
            if(root.nothing && root.arrows[key]){root.takeUp();event.accepted=true;root.keepVisible();return}
            if(root.strung && !root.pickedMarks.length && root.fretKey(event)){event.accepted=true;root.keepVisible();return}
            // Anhalten lässt den Ausschnitt, wie er ist. Der Start sucht selbst.
            if(key===Qt.Key_Space){if(!event.isAutoRepeat)root.play(!!(event.modifiers & Qt.ShiftModifier));event.accepted=true;return}
            if(key===Qt.Key_Escape && root.recording)root.finishTake()
            else if(key===Qt.Key_Escape && root.takeShown)root.take=null
            else if(key===Qt.Key_Escape && root.solo.length)root.hearOnly([])
            else if(key===Qt.Key_Escape && root.meddled && (root.writing || root.picked.length || root.block || root.rangeEnd>root.slot || root.chosenPart)){root.writing=false;root.warning="";root.rangeEnd=-1;root.release()}
            else if(key===Qt.Key_Escape && root.playing){root.stopPlayback();event.accepted=true;return}
            else if((key===Qt.Key_Return || key===Qt.Key_Enter) && root.playing)root.stopAndSelect()
            else if(key===Qt.Key_W && !event.isAutoRepeat)root.tellPlace()
            else if (key===Qt.Key_Slash) commands.open()
            else if ((event.modifiers & Qt.ShiftModifier) && [Qt.Key_S,Qt.Key_N,Qt.Key_V,Qt.Key_O].includes(key))
                root.sign({[Qt.Key_S]:"staccato",[Qt.Key_N]:"tenuto",[Qt.Key_V]:"accent",[Qt.Key_O]:"marcato"}[key])
            else if (key===Qt.Key_S){
                // Kurz gedrückt ein Bogen, gehalten die Taschenlampe, gezogen das Solo.
                if(!event.isAutoRepeat){root.soloKey=true;root.soloUsed=false;root.soloAt=Date.now()}
            }
            else if (key===Qt.Key_N && !event.isAutoRepeat) root.writing=!root.writing
            else if (key===Qt.Key_Escape && (root.waiting.length || root.waitingKeys.length)) root.forget()
            else if (key===Qt.Key_Backspace && root.waiting.length) root.waiting=root.waiting.slice(0,-1)
            // Der erste Druck beendet nur das Schreiben, der nächste löst die Auswahl.
            else if (key===Qt.Key_Escape && root.writing) {root.writing=false;root.warning="";root.rest=false;root.accidental=null}
            else if (key===Qt.Key_Escape) {root.writing=false;root.warning="";root.rest=false;root.accidental=null;root.rangeEnd=-1;root.release()}
            else if(key===Qt.Key_R && !event.isAutoRepeat)root.doubleUp()
            else if(key===Qt.Key_M && !event.isAutoRepeat)root.toggleMark()
            else if(key===Qt.Key_J && !event.isAutoRepeat)root.nudge(false,true)
            else if([Qt.Key_L,Qt.Key_K].includes(key) && !event.isAutoRepeat)root.editText({[Qt.Key_L]:"lyric",[Qt.Key_K]:"chord"}[key])
            else if(key===Qt.Key_X){if(!event.isAutoRepeat){if(event.modifiers & Qt.ShiftModifier && root.keeps("muffle"))root.muffle();else root.flipOver()}}
            else if(key===Qt.Key_V){if(!event.isAutoRepeat)root.strum()}
            else if(root.pickedMarks.length && (key===Qt.Key_Plus || key===Qt.Key_Minus))root.resizeParts(0,key===Qt.Key_Plus ? 10:-10)
            else if(root.pickedMarks.length && root.arrows[key]){
                const far=event.modifiers & Qt.ShiftModifier ? 10:1
                root.movePicked(root.arrows[key][0]*far,root.arrows[key][1]*far)
            }
            else if(root.block && (key===Qt.Key_Left || key===Qt.Key_Right) && (event.modifiers & Qt.ShiftModifier))root.stretchBlock(key===Qt.Key_Left ? -1:1)
            else if((key===Qt.Key_Left || key===Qt.Key_Right) && (event.modifiers & Qt.ShiftModifier))root.extendSelection(key===Qt.Key_Left?-1:1)
            else if (key===Qt.Key_Left) root.navigate(-1)
            else if (key===Qt.Key_Right) root.navigate(1)
            else if (key===Qt.Key_Up || key===Qt.Key_Down) {
                if(!root.writing && !root.many && root.rangeEnd<=root.slot && (root.silence || root.selected && !root.selected.pitches.length) && event.modifiers & Qt.ShiftModifier)root.moveRest({by:key===Qt.Key_Up ? 1:-1})
                else if(event.modifiers & Qt.ShiftModifier) root.moveNote(key===Qt.Key_Up ? 1:-1)
                else if(root.many || (root.writing ? !!root.signed:root.chosenPitch!==null))root.nudge(key===Qt.Key_Down)
                else root.selectLine(root.staff+(key===Qt.Key_Up ? -1:1))
            }
            else if (key===Qt.Key_Delete || key===Qt.Key_Backspace) root.erase()
            else if (key===Qt.Key_T && !event.isAutoRepeat) root.toggleTie()
            else if (key>=Qt.Key_1 && key<=Qt.Key_9) root.selectDuration(key-Qt.Key_7)
            else if (key===Qt.Key_Period || key===Qt.Key_Colon)root.toggleDot(event.modifiers & Qt.ShiftModifier ? 2:1)
            else if (key===Qt.Key_Plus || key===Qt.Key_Equal || key===Qt.Key_Minus) root.alter(key===Qt.Key_Plus ? 1:key===Qt.Key_Minus ? -1:0)
            else if (root.writing && key===Qt.Key_0) root.writeAt(root.staff,root.slot,0,true,true)
            else if (root.spelt && event.text.length===1 && "CDEFGAHB".includes(event.text.toUpperCase())) {
                const letter=event.text.toUpperCase()
                const k=letter==="B" ? 6:"CDEFGAH".indexOf(letter)
                const sign=letter==="B" ? -1:letter==="H" ? 0:null
                const p=k+7*Math.round((root.step-k)/7)
                if(root.entry==="pitch"){
                    const top=Math.max(...root.waiting.map(w=>w.pitch))
                    root.waitingKeys=[]
                    root.waiting=root.waiting.concat([{pitch:root.waiting.length ? k+7*(1+Math.floor((top-k)/7)):p,sign:sign===null ? root.accidental:sign}])
                    root.accidental=null
                } else if (event.modifiers & Qt.ShiftModifier) {
                    // Eine gewählte Note bekommt den Ton, sonst die vor dem Cursor.
                    const next=root.slot, last=root.fresh ? root.fresh.slot:root.replaced
                    const previous=root.stateData.events.filter(e=>e.staff===root.staff && e.voice===root.voice && (last>=0 ? e.slot===last:e.slot+e.ticks===root.slot))[0]
                    if (previous && previous.pitches.length) {
                        const upper=k+7*(1+Math.floor((Math.max(...previous.pitches)-k)/7))
                        root.joining=true
                        root.writeAt(root.staff,previous.slot,upper,false,true,sign)
                        root.joining=false
                        if(root.replaced>=0 || last===next){root.slot=next;root.replaced=root.replaced>=0 ? last:-1}
                    }
                    else root.warning=qsTr("Vor dem Cursor steht kein Akkord.")
                } else root.writeAt(root.staff,root.slot,p,false,true,sign)
            } else return
            event.accepted=true
            root.keepVisible()
        }
        // Auch neben dem Blatt löst ein Klick die Auswahl.
        MouseArea {
            z: -1
            x: -area.leftMargin; y: -area.topMargin
            width: area.contentWidth+2*area.leftMargin; height: area.contentHeight+2*area.topMargin
            onClicked: {
                area.forceActiveFocus()
                if(root.proof || root.snip || root.writing)return
                root.chosenPart=""
                root.letGo()
            }
        }
        Item {
            id: sheet
            objectName: "sheet"
            // Beim Wechsel der Ansicht kommt das neue Blatt herein.
            transform: [
                Scale {
                    origin.x: area.contentX+area.width/2-sheet.x; origin.y: area.contentY+area.height/2-sheet.y
                    xScale: !turning.running ? 1:1+(formerSheet.kind==="flow" ? -0.16:-0.07)*formerSheet.way*(1-formerSheet.at)
                    yScale: turning.running && formerSheet.kind==="print" ? xScale:1
                },
                Scale {
                    origin.x: area.contentX-sheet.x+(root.lastSeat ? root.lastSeat.x:0); origin.y: area.contentY-sheet.y+(root.lastSeat ? root.lastSeat.y:0)
                    xScale: sheet.snap; yScale: sheet.snap
                }
            ]
            property real snap: 1
            NumberAnimation { id: snapIn; objectName: "snapIn"; target: sheet; property: "snap"; from: 0.965; to: 1; duration: root.swift(260); easing.type: Easing.OutBack; easing.overshoot: 1.6 }
            // Breite und Höhe der Endloszeile in Seiteneinheiten.
            readonly property real span: root.stateData.bars.length ? root.stateData.bars[root.stateData.bars.length-1].right+80:root.sheetPage.width
            readonly property real tall: {const last=root.placeOf(root.frame.flow ? root.stateData.systems.length-1:0);return last.top+last.height+150}
            readonly property real unit: root.frame.flow ? root.zoom*root.sheetPage.size/100:Math.round(Math.max(680,Math.min(area.width-64,1120))*root.sheetPage.mm[0]/210*root.zoom)/root.sheetPage.width
            // Seiten nebeneinander. Fokus und Ansichten ohne Seiten brauchen keine.
            readonly property int across: root.seamless || root.viewMode===1 ? 1:Math.max(1,Math.min(root.pages,root.pagesAcross || root.pages))
            readonly property real pageWidth: root.frame.endless ? span*unit:root.sheetPage.width*unit
            readonly property int pageHeight: Math.round(root.seamless ? tall*unit:pageWidth*root.sheetPage.height/root.sheetPage.width)
            width: across*(pageWidth+24)-24
            function columnLeft(page) { return page%across*(pageWidth+24) }
            // Im beidseitigen Satz rückt der Satzspiegel gerader Seiten.
            function pageLeft(page) { return columnLeft(page)+(page%2 ? root.sheetPage.turn*unit:0) }
            function pageTop(page) { return Math.floor(page/across)*(pageHeight+24) }
            function pageOf(px,py) {
                const column=Math.max(0,Math.min(across-1,Math.floor(px/(pageWidth+24))))
                return Math.floor(py/(pageHeight+24))*across+column
            }
            onAcrossChanged:area.updateViewport()
            onSpanChanged:area.updateViewport()
            onTallChanged:area.updateViewport()
            height: Math.ceil(root.pages/across)*(pageHeight+24)-24
            onHeightChanged:area.updateViewport()
            onWidthChanged:area.updateViewport()
            onYChanged:area.updateViewport()
            x: Math.round((area.contentWidth-width)/2)
            y: root.viewMode===1 ? Math.max(24,area.height/2-(root.placeOf(0).top+root.placeOf(0).height/2)*unit):24
            property var ghost: null
            property var drop: null
            // Gehört die Stelle zu einem gewählten Bereich?
            function gathered(pos) {
                if(root.block)return pos.staff>=root.block.from && pos.staff<=root.block.to && pos.slot>=root.block.slot && pos.slot<root.block.end
                if(root.picked.length>1){
                    const own=root.picked.filter(n=>n.startsWith("note/") || n.startsWith("rest/")).map(n=>n.split("/")), all=i=>own.map(n=>Number(n[i]))
                    const within=(value,i)=>value>=Math.min(...all(i)) && value<=Math.max(...all(i))
                    return within(pos.staff,1) && within(pos.slot,3)
                }
                return !root.nothing && pos.staff===root.staff && root.rangeEnd>root.slot && pos.slot>=root.slot && pos.slot<=root.rangeEnd
            }
            function offer(x,y) {
                if(root.proof)return
                root.meddle()
                area.forceActiveFocus()
                const part=headNear(x,y,0) ? {}:partAt(x,y), wide=spotAt(x,y,true), pos=hit(x,y) || (wide && gathered(wide) ? wide:null)
                if(part.name){if(root.chosenPart!==part.name && !root.picked.includes(part.name)){root.writing=false;root.release();root.choosePart(part.name)}}
                // Freier Raum gehört der Seite, nicht einer Note.
                else if(!pos || !gathered(pos) && bare(x,y,pos) && !onStaff(y,pos)){pageMenu.popup();return}
                else {
                    const free=root.nothing
                    root.idle=false
                    // Was schon gewählt ist, bleibt gewählt.
                    const inside=gathered(pos) || (root.block ? pos.staff>=root.block.from && pos.staff<=root.block.to && pos.slot>=root.block.slot && pos.slot<root.block.end
                        :root.picked.length ? root.picked.some(n=>n.startsWith(["note",pos.staff,pos.voice,pos.slot].join("/")))
                        :pos.staff===root.staff && pos.slot>=root.slot && pos.slot<=Math.max(root.slot,root.rangeEnd))
                    if(free || !inside || root.chosenPart){
                        root.writing=false;root.rangeEnd=-1;root.release();root.chosenPart=""
                        if(bare(x,y,pos) && onStaff(y,pos))root.takeBar(pos)
                        else {root.staff=pos.staff;root.voice=pos.voice;root.slot=pos.slot;root.step=pos.pitch;root.headAt=pos.head}
                    }
                }
                contextMenu.popup()
            }
            // Stufen, um die das Gewählte beim Ziehen steigt.
            property int climb: 0
            // Waagerechte Lage eines Zeitpunkts im Blatt und auf seiner Seite.
            function xPos(t) { return xIn(t)+pageLeft(root.placeOf(root.rowOf(t)).page)/unit }
            function xIn(t) {
                const b=root.stateData.bars[root.barOf(t)]
                if(!b)return 190
                const c=b.columns, at=t-b.start
                let i=1
                while(i<c.length-1 && c[i][0]<=at)++i
                return c[i-1][1]+(c[i][1]-c[i-1][1])*(at-c[i-1][0])/(c[i][0]-c[i-1][0])
            }
            // Weg der Wiedergabelinie: ohne Sprung am Taktstrich und mit
            // weichen Übergängen zwischen engen und weiten Notenabständen.
            // Zwischenspeicher, am Ort geändert, damit keine Bindung ihn beobachtet.
            readonly property var track: ({state:null})
            // Nur die Takte um diesen herum, eine lange Zeile entsteht stückweise.
            // Je ein Takt mehr an den Enden hält die Übergänge gleich.
            function trackOf(bar) {
                const bars=root.stateData.bars, row=bars[bar].row
                let a=bar, z=bar+1
                while(a>0 && bars[a-1].row===row && bar-a<4)--a
                while(z<bars.length && bars[z].row===row && z-bar<20)++z
                const points=[], from=bars[a].start, to=root.barStart(z)
                const heard=new Set()
                for(let l=0;l<root.stateData.frame.staves.length;++l)
                    for(let i=root.firstEvent(l,from), stop=root.firstEvent(l,to);i<stop;++i){const e=root.stateData.events[i];if(e.pitches.length)heard.add(e.slot)}
                const starts=Array.from(heard).sort((l,r)=>l-r)
                let next=0
                for(let k=a;k<z;++k){
                    const b=bars[k], stop=b.start+b.ticks, columns=b.columns, last=columns.length-1
                    // Gleichmäßige Abstände fehlen in den Spalten, deshalb zählen
                    // auch die Einsätze der Noten. Beide Listen sind geordnet und
                    // laufen einmal durch.
                    let c=0, i=1
                    while(true){
                        const column=c<=last ? b.start+columns[c][0]:stop, onset=next<starts.length ? starts[next]:stop, t=Math.min(column,onset)
                        if(t>=stop)break
                        if(column===t)++c
                        if(onset===t)++next
                        while(i<last && columns[i][0]<=t-b.start)++i
                        const f=columns[i-1], g=columns[i]
                        points.push([t,f[1]+(g[1]-f[1])*(t-b.start-f[0])/(g[0]-f[0])])
                    }
                    if(k===z-1)points.push([stop,columns[last][1]])
                }
                const pace=points.slice(1).map((p,i)=>(p[1]-points[i][1])/(p[0]-points[i][0]))
                const slope=points.map((p,i)=>i===0 ? pace[0]:i===pace.length ? pace[i-1]:
                    pace[i-1]>0 && pace[i]>0 ? 2*pace[i-1]*pace[i]/(pace[i-1]+pace[i]):0)
                const opens=a===0 || bars[a-1].row!==row, closes=z===bars.length || bars[z].row!==row
                return {state:root.stateData,low:opens ? a:a+1,high:closes ? z:z-1,points:points,slope:slope}
            }
            function flow(t) {
                const bar=root.barOf(Math.floor(t)), row=root.rowOf(Math.floor(t))
                if(!root.stateData.bars.length)return 0
                if(track.state!==root.stateData || bar<track.low || bar>=track.high)Object.assign(track,trackOf(bar))
                const p=track.points, m=track.slope
                if(!p.length)return 0
                let low=0, high=p.length-1
                while(high-low>1){const mid=(low+high)>>1; if(p[mid][0]<=t)low=mid; else high=mid}
                const h=p[high][0]-p[low][0], u=Math.max(0,Math.min(1,(t-p[low][0])/h)), v=u*u
                return pageLeft(root.placeOf(row).page)/unit+p[low][1]*(1-3*v+2*v*u)+p[high][1]*(3*v-2*v*u)+h*((u-2*v+v*u)*m[low]+(v*u-v)*m[high])
            }
            function tickAt(b,x) {
                const c=b.columns
                let i=1
                while(i<c.length-1 && c[i][1]<=x)++i
                return c[i-1][0]+(c[i][0]-c[i-1][0])*(x-c[i-1][1])/(c[i][1]-c[i-1][1])
            }
            function yPos(t,l) {
                const place=root.placeOf(root.rowOf(t))
                return place.lines[Math.min(l,place.lines.length-1)]+pageTop(place.page)/unit
            }
            Repeater {
                model:root.viewMode===1 ? root.systems.length:0
                delegate: Rectangle {
                    required property int index
                    readonly property var place: root.placeOf(index)
                    y: (place.top-65)*sheet.unit+sheet.pageTop(place.page)
                    width: sheet.width; height:(place.height+130)*sheet.unit
                    color:root.sheetPaper; opacity:index===root.activeRow ? 0:0.55
                    Behavior on opacity { NumberAnimation { duration:root.reduce?0:root.swift(105) } }
                }
            }
            Rectangle {
                id: placeCursor
                objectName: "placeCursor"
                visible: root.marksShown && !root.nothing && !root.chosenPart && root.slot<root.stateData.end && (root.writing || !root.many && root.rangeEnd<=root.slot && (!root.selected && !root.silence || root.lookOf("hidden")))
                x: (sheet.xPos(root.slot)-6)*sheet.unit
                readonly property real half: root.reachOf(root.staff,root.slot)
                y: (sheet.yPos(root.slot,root.staff+(root.selected ? root.lookOf("staff"):0))-half)*sheet.unit
                height: 2*half*sheet.unit
                opacity: root.veiled ? 0.3:1
                width: (root.writing ? 2:24)*sheet.unit
                // Innerhalb einer Zeile gleitet die Marke zur nächsten Stelle.
                property var last: null
                onXChanged: slip.follow()
                onVisibleChanged: slip.follow()
                transform: Translate {
                    id: slip
                    function follow() {
                        const own=placeCursor.last, now={x:placeCursor.x,row:root.rowOf(root.slot),unit:sheet.unit,seen:placeCursor.visible}
                        placeCursor.last=now
                        const near=own && own.seen && now.seen && own.row===now.row && own.unit===now.unit && Math.abs(own.x-now.x)<420
                        const from=near && !root.reduce ? x+own.x-now.x:0
                        slide.stop()
                        x=from
                        if(from)slide.start()
                    }
                }
                NumberAnimation { id: slide; target: slip; property: "x"; to: 0; duration: root.swift(130); easing.type: Easing.OutCubic }
                radius: root.writing ? 0:4; color: root.writing ? root.sheetInk:Qt.alpha(root.glow,0.22)
            }
            Rectangle {
                objectName: "stringCursor"
                visible: root.writing && !!root.strung && root.marksShown && root.slot<root.stateData.end
                x: (sheet.xPos(root.slot)-3)*sheet.unit; width: 18*sheet.unit; height: 14*sheet.unit; radius: 3
                y: visible ? (sheet.yPos(root.slot,root.staff)+root.stringY(root.staff,root.barOf(root.slot),root.stringAt)-7)*sheet.unit:0
                color: "transparent"; border.color: root.sheetInk; border.width: 1.5
            }
            Repeater {
                model: root.marksShown && root.block ? root.systems.length:0
                delegate: Rectangle {
                    required property int index
                    readonly property int first: Math.max(root.block ? root.block.slot:0,root.rowStart(index))
                    readonly property int last: Math.min(root.block ? root.block.end:0,index+1<root.systems.length ? root.rowStart(index+1):root.stateData.end)
                    readonly property var closing: root.stateData.bars[root.barOf(Math.max(0,last-1))]
                    readonly property real head: root.block ? sheet.yPos(first,root.block.from):0
                    objectName: "blockFrame"
                    visible: first<last
                    x: (sheet.xPos(first)-8)*sheet.unit
                    width: visible ? Math.max(0,((last===closing.start+closing.ticks ? closing.right-3:sheet.xIn(last)-6)-sheet.xIn(first)+8)*sheet.unit):0
                    y: (head-32)*sheet.unit
                    height: root.block ? (sheet.yPos(first,root.block.to)-head+64)*sheet.unit:0
                    radius: 6; color: Qt.alpha(root.glow,0.10)
                }
            }
            Repeater {
                model: sheet.drop ? root.systems.length:0
                delegate: Rectangle {
                    required property int index
                    readonly property int first: sheet.drop ? Math.max(sheet.drop.first,root.rowStart(index)):0
                    readonly property int last: sheet.drop ? Math.min(sheet.drop.last,root.rowStart(index+1)-root.grain):-1
                    visible: first<=last
                    x: (sheet.xPos(first)-6)*sheet.unit
                    width: Math.max(0,(sheet.xPos(last)-sheet.xPos(first)+24)*sheet.unit)
                    y: sheet.drop ? (sheet.yPos(first,sheet.drop.staff)-32)*sheet.unit:0
                    height: 64*sheet.unit; radius:6; color:Qt.alpha(root.glow,0.18)
                }
            }
            // Das gezogene Zeichen steht schon blass an seinem Platz.
            Repeater {
                model: sheet.stamps
                delegate: Sketch {
                    objectName: "stampGhost"
                    required property var modelData
                    z: 3; width: Math.ceil(220*zoom); height: Math.ceil(60*zoom); grid: 0
                    zoom: Math.max(0.05,modelData.k*sheet.unit); side: modelData.side; plan: modelData.plan
                    color: root.sheetInk; opacity: 0.45
                    x: modelData.x*sheet.unit-width/2; y: modelData.y*sheet.unit-height/2
                }
            }
            // Die Linie beim Abspielen trägt die Farbe der Noten und einen ruhigen,
            // zarten Schein. Nach dem Stopp verblasst sie, wo sie zuletzt stand.
            Item {
                id: playhead
                objectName: "playhead"
                width: 2
                visible: opacity>0
                property real seen: root.playing ? 1:0
                opacity: seen*fresh
                Behavior on seen { NumberAnimation { duration: root.reduce ? 0:root.playing ? 160:280; easing.type: Easing.InOutQuad } }
                // Nur beim Abspielen berechnet, danach bleibt der letzte Platz.
                readonly property rect spot: root.playing ? Qt.rect((sheet.flow(root.playingAt)-5)*sheet.unit,(sheet.yPos(Math.max(0,root.playingSlot),0)-26)*sheet.unit,2,(root.placeOf(root.activeRow).height+52)*sheet.unit):Qt.rect(0,0,0,0)
                onSpotChanged: if(spot.width>0){x=spot.x;y=spot.y;height=spot.height}
                // Nach einem Sprung erscheint die Linie weich am neuen Ort.
                property real fresh: 1
                function land() { if(!root.reduce)arrival.restart() }
                NumberAnimation { id: arrival; target: playhead; property: "fresh"; from: 0; to: 1; duration: root.swift(240); easing.type: Easing.OutCubic }
                Rectangle {
                    objectName: "playheadGlow"
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: Math.max(14,22*sheet.unit); height: parent.height; radius: width/2
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop { position: 0; color: Qt.alpha(root.sheetInk,0) }
                        GradientStop { position: 0.3; color: Qt.alpha(root.sheetInk,0.05) }
                        GradientStop { position: 0.5; color: Qt.alpha(root.sheetInk,0.2) }
                        GradientStop { position: 0.7; color: Qt.alpha(root.sheetInk,0.05) }
                        GradientStop { position: 1; color: Qt.alpha(root.sheetInk,0) }
                    }
                }
                Rectangle { objectName: "playheadLine"; anchors.fill: parent; radius: 1; antialiasing: true; color: root.sheetInk; opacity: 0.8 }
            }
            Text {
                readonly property var pos: sheet.ghost
                visible: root.writing && !!pos && !pos.string
                text: root.rest ? ["\ue4e1","\ue4e2","\ue4e3","\ue4e4","\ue4e5","\ue4e6","\ue4e7","\ue4e8","\ue4e9"][2-root.length]
                     : pos && pos.glyphs ? pos.glyphs[Math.max(0,Math.min(2,-root.length))]:root.length===2 ? "\ue0a1":root.length===1 ? "\ue0a0":root.length===0 ? "\ue0a2":root.length===-1 ? "\ue0a3":"\ue0a4"
                font.family: "Bravura"; font.pixelSize: Math.round(37.333*sheet.unit)
                color: root.sheetInk; opacity: 0.4
                x: pos ? sheet.xPos(pos.slot)*sheet.unit : 0
                y: pos ? (sheet.yPos(pos.slot,pos.staff)+(root.rest ? (root.length===0?-9:0):(root.middleOf(pos.staff,root.barOf(pos.slot))-pos.pitch)*(14/3)*root.ruleOf(pos.staff,root.barOf(pos.slot)).gap))*sheet.unit-baselineOffset:0
            }
            // Vorgemerkte Töne stehen blass an der Eingabestelle.
            Repeater {
                model: root.waiting
                delegate: Text {
                    required property var modelData
                    objectName: "waiting"
                    text: ({"-1":"\ue260","0":"\ue261","1":"\ue262"}[String(modelData.sign)] || "")+"\ue0a4"
                    font.family: "Bravura"; font.pixelSize: Math.round(37.333*sheet.unit)
                    color: root.sheetInk; opacity: 0.4
                    x: sheet.xPos(root.slot)*sheet.unit
                    y: (sheet.yPos(root.slot,root.staff)+(root.middleOf(root.staff,root.barOf(root.slot))-modelData.pitch)*(14/3)*root.ruleOf(root.staff,root.barOf(root.slot)).gap)*sheet.unit-baselineOffset
                }
            }
            // Alles, was ein Rechteck des Blatts berührt, als Namen der Auswahl.
            function namesIn(box) {
                const names=[], heads={}
                const last=Math.min(root.pages-1,pageOf(box.x+box.width,box.y+box.height)), first=Math.max(0,pageOf(box.x,box.y))
                for(let page=first;page<=last;++page){
                    const own=velinBridge.within(page,(box.x-pageLeft(page))/unit,(box.y-pageTop(page))/unit,box.width/unit,box.height/unit)
                    for(const n of own.notes){
                        const key=n.slice(0,3).join("/")
                        if(!heads[key])heads[key]={at:n,own:[]}
                        heads[key].own.push([n[3],n[4]])
                    }
                    for(const r of own.rests)names.push(root.restName(...r))
                    for(const g of own.graces){
                        const e=root.eventAt(g[0],g[1],g[2]), note=e ? root.graceOf(e,g[3],g[4]):null
                        if(note)names.push(["grace",g[0],g[1],g[2],g[3],g[4],Math.max(0,note[2].indexOf(root.middleOf(g[0],root.barOf(g[2]))-g[5]))].join("/"))
                    }
                    for(const p of own.parts)if(/^(mark|sign)\//.test(p) && !names.includes(p))names.push(p)
                }
                const all=Object.values(heads).map(h=>{
                    const e=root.eventAt(h.at[0],h.at[1],h.at[2])
                    if(!e)return []
                    const hit=e.pitches.map((p,i)=>i).filter(i=>h.own.some(o=>root.stepOf(e,i)===o[0] && Math.max(0,root.rankOf(e,i))===o[1]))
                    return e.pitches.length<2 || !hit.length || hit.length===e.pitches.length ? [["note",e.staff,e.voice,e.slot].join("/")]:hit.map(i=>root.noteName(e.staff,e.voice,e.slot,i))
                }).reduce((a,b)=>a.concat(b),[])
                const at=n=>{const p=n.split("/");return Number(p[3]) || 0}
                return names.filter(n=>/^(mark|sign)\//.test(n)).concat(names.filter(n=>!/^(mark|sign)\//.test(n)).concat(all).sort((a,b)=>at(a)-at(b)))
            }
            // Pause oder kleine Note genau unter dem Zeiger.
            function smallNear(px,py) {
                const page=pageOf(px,py), own=velinBridge.within(page,(px-pageLeft(page))/unit-2,(py-pageTop(page))/unit-2,4,4)
                if(own.graces.length){
                    const g=own.graces[0], e=root.eventAt(g[0],g[1],g[2]), note=e ? root.graceOf(e,g[3],g[4]):null
                    if(note)return {grace:{staff:g[0],voice:g[1],slot:g[2],side:g[3],note:g[4],head:Math.max(0,note[2].indexOf(root.middleOf(g[0],root.barOf(g[2]))-g[5]))}}
                }
                if(own.rests.length && !own.notes.length)return {rest:own.rests[0]}
                return {any:own.notes.length>0}
            }
            // Steht an diesem Punkt nichts, was sich wählen lässt? Knapp neben
            // einem Kopf gilt noch als getroffen.
            function bare(px,py,pos) {
                if(pos.rest)return false
                if(!root.eventAt(pos.staff,pos.voice,pos.slot))return true
                const page=pageOf(px,py), own=velinBridge.within(page,(px-pageLeft(page))/unit-7,(py-pageTop(page))/unit-7,14,14)
                return !own.notes.length && !own.rests.length && !own.graces.length
            }
            // Liegt der Punkt auf den Notenlinien oder dicht daran?
            function onStaff(py,pos) { return Math.abs(py/unit-yPos(pos.slot,pos.staff))<=root.reachOf(pos.staff,pos.slot)-4 }
            // Freie Stelle einer Notenzeile: ihre Linie und der nächste Einsatz.
            // Über Noten, Pausen und Zeichen gibt es keine, über und unter ihnen mit
            // demselben Rand wie bei `bare`, seitlich bleibt mehr Platz.
            function freeAt(px,py) {
                const page=pageOf(px,py), x=(px-pageLeft(page))/unit, y=(py-pageTop(page))/unit, row=root.rowNear(page,y)
                if(row<0)return null
                const place=root.placeOf(row), bars=root.stateData.bars.slice(root.systems[row],root.systems[row+1]), last=bars[bars.length-1]
                if(!last || x<bars[0].origin || x>last.right)return null
                const open=place.lines.map((l,i)=>i).filter(i=>!place.hidden.includes(i))
                const line=open.reduce((a,b)=>Math.abs(y-place.lines[b])<Math.abs(y-place.lines[a]) ? b:a,open[0])
                if(root.solo.length && !root.solo.includes(line))return null
                const near=slotAt(px,py,line), end=last.start+last.ticks
                // Am Ende der Zeile zählt deren letzter Schlag, nicht die nächste Zeile.
                const slot=near>=end ? Math.max(last.start,end-root.whole/last.denominator):near
                if(slot<0 || Math.abs(y-place.lines[line])>root.reachOf(line,slot)-4)return null
                const own=velinBridge.within(page,x-4,y-7,8,14)
                return own.notes.length || own.rests.length || own.graces.length || partAt(px,py).name ? null:{line:line,slot:slot}
            }
            // Zeilen, die ein Rechteck berührt, für das Solo.
            function linesIn(box) {
                const found=[], first=Math.max(0,pageOf(box.x,box.y)), last=pageOf(box.x+box.width,box.y+box.height)
                for(let row=0;row<root.systems.length;++row){
                    const place=root.placeOf(row)
                    if(place.page<first || place.page>last)continue
                    const top=(box.y-pageTop(place.page))/unit, bottom=top+box.height/unit
                    place.lines.forEach((y,l)=>{if(!place.hidden.includes(l) && !found.includes(l) && y+20>top && y-20<bottom)found.push(l)})
                }
                return found
            }
            // Die Zeile unter einem Punkt, zwischen zwei Zeilen beide.
            function linesNear(px,py) {
                const page=pageOf(px,py), y=(py-pageTop(page))/unit, row=root.rowNear(page,y)
                if(row<0)return []
                const place=root.placeOf(row), open=place.lines.map((y,l)=>l).filter(l=>!place.hidden.includes(l))
                const reach=l=>root.reachOf(l,root.rowStart(row))-8
                const on=open.find(l=>Math.abs(y-place.lines[l])<=reach(l))
                if(on!==undefined)return [on]
                const below=open.findIndex(l=>place.lines[l]>y)
                return below<0 ? open.slice(-1):open.slice(Math.max(0,below-1),below+1)
            }
            // Auswahlrechteck in Bildpunkten des Blatts.
            property var band: null
            property var bandHeld: []
            function stretch(x,y) {
                const from=band.from
                const box={x:Math.min(from.x,x),y:Math.min(from.y,y),width:Math.abs(x-from.x),height:Math.abs(y-from.y)}
                band=Object.assign({},band,box)
                if(band.solo){
                    const lines=linesIn(box)
                    if(lines.join()!==(band.lines || []).join())band=Object.assign({},band,{lines:lines})
                    return
                }
                const names=namesIn(box), next=bandHeld.concat(names.filter(n=>!bandHeld.includes(n)))
                if(next.join()!==root.picked.join())root.picked=next
            }
            Rectangle {
                id: bandBox
                objectName: "selectionBand"
                property var last: ({x:0,y:0,width:0,height:0,solo:false})
                property color hue: last.solo ? "#e5484d":"#4aa8ff"
                Behavior on hue { enabled: !root.reduce && bandBox.opacity===1; ColorAnimation { duration: root.swift(180) } }
                Connections { target: sheet; function onBandChanged() { if(sheet.band)bandBox.last=sheet.band } }
                z: 4
                x: last.x; y: last.y; width: last.width; height: last.height
                visible: opacity>0
                opacity: sheet.band ? 1:0
                Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(140); easing.type: Easing.OutCubic } }
                radius: 6
                color: Qt.alpha(hue,0.13)
                border.color: Qt.alpha(hue,0.9); border.width: 1.5
                // Ein weicher Rand hebt es vom Papier ab.
                Rectangle { anchors.fill: parent; anchors.margins: -3; radius: 9; color: "transparent"; border.width: 3; border.color: Qt.alpha(bandBox.hue,0.18) }
            }
            // Beim Solo treten die übrigen Zeilen zurück. Die Streifen bleiben
            // danach unsichtbar stehen, damit sie auch weich verschwinden.
            readonly property var loud: band && band.solo && band.lines.length ? band.lines:root.torch.length ? root.torch:root.solo
            property bool soloSeen: false
            onLoudChanged: if(loud.length)soloSeen=true
            Repeater {
                model: sheet.soloSeen ? root.systems.length:0
                delegate: Repeater {
                    id: veil
                    required property int index
                    readonly property var place: root.placeOf(index)
                    readonly property var open: place.lines.map((y,l)=>l).filter(l=>!place.hidden.includes(l))
                    model: open.length
                    delegate: Rectangle {
                        id: strip
                        required property int index
                        readonly property int row: veil.open[index] ?? 0
                        readonly property real middle: veil.place.lines[row] ?? 0
                        readonly property real from: index ? (veil.place.lines[veil.open[index-1]]+middle)/2:middle-62
                        readonly property real to: index+1<veil.open.length ? (middle+veil.place.lines[veil.open[index+1]])/2:middle+62
                        readonly property real edge: Math.round(from*sheet.unit)
                        objectName: "soloVeil"
                        parent: sheet
                        z: 2
                        // Klingt nur eine Hand, bleibt der Name des Instruments ganz.
                        readonly property bool shared: root.frame.staves.some((s,l)=>sheet.loud.includes(l) && root.frame.staves[row] && s.instrument===root.frame.staves[row].instrument)
                        readonly property real inset: shared ? Math.max(0,root.frame.left[veil.index ? 1:0]-20)*sheet.unit:1
                        x: sheet.columnLeft(veil.place.page)+inset; width: sheet.pageWidth-1-inset
                        y: edge+sheet.pageTop(veil.place.page); height: Math.round(to*sheet.unit)-edge
                        color: root.sheetPaper
                        visible: opacity>0
                        opacity: sheet.loud.length && !sheet.loud.includes(row) ? 0.68:0
                        Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(180); easing.type: Easing.OutCubic } }
                    }
                }
            }
            // Der gezeichnete Kopf unter dem Zeiger, gleich wie hoch er steht oder
            // wohin ihn ein Cluster rückt.
            function headNear(px,py,reach) {
                const page=pageOf(px,py), own=velinBridge.headAt(page,(px-pageLeft(page))/unit,(py-pageTop(page))/unit,reach)
                if(own.slot===undefined)return null
                const e=root.eventsOn(own.staff,root.stateData.bars[root.barOf(own.slot)]).find(e=>e.slot===own.slot && e.voice===own.voice && e.pitches.length && !e.strings)
                if(!e)return null
                const middle=root.middleOf(own.staff,root.barOf(own.slot)), same=e.pitches.map((p,i)=>i).filter(i=>middle-e.pitches[i]===own.step)
                if(!same.length)return null
                const at=same[Math.min(own.rank,same.length-1)]
                return {staff:e.staff,voice:e.voice,slot:e.slot,pitch:e.pitches[at],glyphs:null,string:0,head:at}
            }
            // Nächster Taktstrich: der Takt davor und seine Lage. Eine
            // Wiederholung darf auch am Zeilenanfang beginnen.
            function wallAt(px,py,opens) {
                const page=pageOf(px,py), x=(px-pageLeft(page))/unit, y=(py-pageTop(page))/unit, row=root.rowNear(page,y)
                if(row<0)return null
                const place=root.placeOf(row), bars=root.stateData.bars, from=root.systems[row], to=root.systems[row+1] ?? bars.length
                if(y<place.lines[0]-90 || y>place.lines[place.lines.length-1]+90)return null
                const all=opens ? [{bar:from-1,x:bars[from].open_x}]:[]
                for(let i=from;i<to;++i)if(!opens || i+1<to)all.push({bar:i,x:bars[i].right})
                const best=all.reduce((a,b)=>!a || Math.abs(b.x-x)<Math.abs(a.x-x) ? b:a,null)
                return best ? Object.assign(best,{row:row}):null
            }
            // Wo ein gezogenes Zeichen stehen wird, in Einheiten des Blatts.
            property var stamps: []
            function ghostsOf(item,pos,wall,drop) {
                const plan=Draw.plan(item).length ? Draw.plan(item):["t15 0 0 "+qsTr(item.name)], ruled=plan.some(s=>s.startsWith("= "))
                const glyph=/^g(\d+)/.exec(plan[0]), k=ruled ? 28/3/5.5:glyph ? 112/3/Number(glyph[1]):1.25
                const all=[], put=(row,x,y,side,own,size)=>{const page=root.placeOf(row).page;all.push({plan:own || plan,k:size || k,x:x+pageLeft(page)/unit,y:y+pageTop(page)/unit,side:side})}
                const lines=(row,each)=>{const place=root.placeOf(row);place.lines.forEach((y,l)=>{if(!place.hidden.includes(l))each(y,l)})}
                if(wall){lines(wall.row,y=>put(wall.row,wall.x,y,item.id==="repeatStart" ? -1:item.id==="repeatBoth" ? 0:1));return all}
                if(!pos)return all
                const id=item.id || "", kin=(Acts.byId[id] || item).group || "", at=drop ? drop.first:pos.slot, row=root.rowOf(at), bar=root.stateData.bars[root.barOf(at)]
                const place=root.placeOf(row), line=place.lines[pos.staff], x=xIn(at)
                if(id==="repeatBars" && drop){
                    const from=root.barOf(drop.first), to=root.barOf(drop.last), a=root.stateData.bars[from], b=root.stateData.bars[to]
                    lines(a.row,y=>put(a.row,a.open_x,y,-1,Draw.plan({id:"repeatStart"})))
                    lines(b.row,y=>put(b.row,b.right,y,1,Draw.plan({id:"repeatEnd"})))
                    return all
                }
                if(root.barItem(item)){put(row,(bar.origin+bar.right)/2,line,0);return all}
                if(kin==="Schlüssel"){put(row,x-6,line,1);return all}
                if(kin==="Tonarten" || kin==="Taktarten"){lines(row,y=>put(row,bar.first ? bar.origin-6:bar.left+10,y,bar.first ? 1:-1));return all}
                const e=root.eventAt(pos.staff,pos.voice,at), middle=root.middleOf(pos.staff,root.barOf(at)), gap=root.ruleOf(pos.staff,root.barOf(at)).gap
                const tall=p=>line+(middle-p)*14/3*gap, heads=e && e.pitches.length && !e.strings ? e.pitches.map(tall):[line]
                const high=Math.min(line-19,...heads), low=Math.max(line+19,...heads)
                if(kin==="Vorzeichen"){put(row,x-4,tall(pos.pitch),1);return all}
                if(["arpeggio","akkordklammer","akkordklammer oben","akkordklammer unten"].includes(id)){put(row,x-4,(Math.min(...heads)+Math.max(...heads))/2,1);return all}
                if(kin==="Artikulation"){
                    // Bei einer Stimme gegenüber dem Hals, Bogen und Atem darüber.
                    const down=!/^(marcato|bogen|breath|caesura|open|stopped|harmonic|snap|down-bow|up-bow)/.test(id) && heads.reduce((a,b)=>a+b)/heads.length>line
                    put(row,x+5,down ? low+12:high-12,0)
                    return all
                }
                if(kin==="Dynamik" || /^(pedal.*|8vb|15mb|expressionText)$/.test(id)){put(row,x-4,Math.max(line+42,low+16),-1);return all}
                put(row,x-(kin==="Layout" || kin==="Takt und Form" ? 12:4),Math.min(line-42,high-18),-1)
                return all
            }
            // Triller, Praller oder Mordent unter dem Zeiger oder über seiner Note.
            function trillAt(px,py,pos) {
                const near=n=>{const p=n.split("/");return p[0]==="sign" && root.nearSigns.includes(p[4].split(" ")[0])}
                const found=partsAt(px,py).find(near)
                if(found)return found
                const e=root.eventAt(pos.staff,pos.voice,pos.slot), own=e && e.pitches.length ? (e.signs || []).map(n=>n.split(" ")[0]).find(n=>root.nearSigns.includes(n)):""
                if(!own)return ""
                const name=["sign",pos.staff,pos.voice,pos.slot,own].join("/"), box=(velinBridge.part(name).boxes || [])[0]
                return box && Math.abs((py-pageTop(box.page))/unit-box.box.y-box.box.height/2)<24 ? name:""
            }
            function ghostAt(item,name) {
                const own=(velinBridge.part(name).boxes || [])[0]
                return own ? [{plan:Draw.plan(item),k:1,x:own.box.x+own.box.width/2+pageLeft(own.page)/unit,y:own.box.y-12+pageTop(own.page)/unit,side:0}]:[]
            }
            function hit(px,py) { return spotAt(px,py,false) }
            // `far` reicht auch ohne Schreiben weit über die Hilfslinien.
            function spotAt(px,py,far) {
                const page=pageOf(px,py)
                const x=(px-pageLeft(page))/unit, y=(py-pageTop(page))/unit
                const head=root.writing ? null:headNear(px,py,3)
                if(head)return head
                const rest=root.writing || far ? null:smallNear(px,py).rest
                const f=root.frame
                const row=root.rowNear(page,y)
                if(row<0)return null
                const place=root.placeOf(row)
                const away=l=>Math.abs(y-place.lines[l])
                const open=f.staves.map((s,l)=>l).filter(l=>!place.hidden.includes(l))
                const line=open.reduce((best,l)=>away(l)<away(best) ? l:best,open[0])
                const dy=y-place.lines[line]
                const last=root.stateData.bars[(root.systems[row+1] || root.stateData.bars.length)-1]
                if (x>last.right || Math.abs(dy)>(far || root.writing ? 112:52)) return null
                const lead=root.stateData.bars[root.systems[row]]
                if (!lead || x<lead.left) return null
                const bar=root.stateData.bars.slice(root.systems[row],root.systems[row+1]).find(b=>x<=b.right)
                if(!bar)return null
                const own=root.ruleOf(line,root.barOf(bar.start)), tab=f.staves[line].tab
                const height=root.middleOf(line,root.barOf(bar.start))+Math.round(-dy*3/14/own.gap)
                const string=tab ? Math.max(1,Math.min(tab.open.length,Math.round(dy*3/28/own.gap+(own.lines-1)/2)+1)):0
                // In einer Tabulatur zählt die Saite, nicht die Tonhöhe.
                const onString=e=>e.strings ? e.pitches.map((p,i)=>[Math.abs((e.strings[i] || [99])[0]-string),p]).reduce((a,b)=>b[0]<a[0] ? b:a,[99,e.pitches[0] ?? height]):[0,height]
                // Beim Schreiben rastet der Zeiger auf den Schlägen des Sets ein.
                const pad=root.writing && f.staves[line].kit ? root.padNear(line,height):null
                const pitch=pad ? pad.height:height, glyphs=pad ? pad.glyphs:null
                if(rest)return {staff:rest[0],voice:rest[1],slot:rest[2],pitch:height,glyphs:null,string:0,head:-1,rest:true}
                const raw=tickAt(bar,x-5)
                // Jeder Wert darf auf jedem Schlag beginnen, kurze auch dazwischen.
                const pulse=Math.round(root.whole/Math.max(4,bar.denominator || 4)*root.pace)
                const snap=!root.writing ? root.grain:Math.min(pulse,root.triplet ? root.ratio[0]*root.stride:root.stride)
                const near=e=>Math.abs(x-xIn(e.slot)-5)
                // Bei gleichem Einsatz entscheidet die Höhe über die Stimme.
                const cost=e=>near(e)+Math.min(8,...(tab ? [2*onString(e)[0]]:e.pitches.map(p=>0.8*Math.abs(p-pitch))))
                const hit=root.eventsOn(line,bar).filter(e=>!root.writing || e.voice===root.voice).reduce((a,b)=>a && cost(a)<=cost(b) ? a:b,null)
                // Gleiche Köpfe stehen nebeneinander, der Zeiger meint den darunter.
                const goal=!hit ? 0:tab ? onString(hit)[1]:pitch
                const tone=hit && hit.pitches.length ? hit.pitches.reduce((a,b)=>Math.abs(b-goal)<Math.abs(a-goal) ? b:a):null
                const equal=tone===null ? []:hit.pitches.map((p,i)=>i).filter(i=>hit.pitches[i]===tone)
                const side=tab ? 0:Math.max(0,equal.length-1)*11
                if(hit && near(hit)<side+Math.min(12,(xPos(hit.slot+Math.min(root.eighth,hit.ticks))-xPos(hit.slot))/2))return {staff:hit.staff,voice:hit.voice,slot:hit.slot,pitch:goal,glyphs:glyphs,string:string,head:tone===null ? -1:equal[tab ? 0:Math.min(equal.length-1,Math.round(near(hit)/11))]}
                const t=Math.max(0,Math.min(bar.ticks-snap,Math.round(raw/snap)*snap))
                return {staff:line,voice:line===root.staff ? root.voice:0,slot:bar.start+t,pitch:pitch,glyphs:glyphs,string:string,head:-1}
            }
            // Kleine Zeichen über den Takten mit gewünschtem Umbruch.
            Repeater {
                model: root.proof || root.frame.endless || root.playing ? []:root.stateData.bars.map((b,i)=>i).filter(i=>["line","page"].includes(root.stateData.bars[i].wrap))
                delegate: Text {
                    required property var modelData
                    readonly property var bar: root.stateData.bars[modelData] || {first:true,left:0,start:0}
                    readonly property var place: root.placeOf(root.rowOf(bar.start)-1)
                    x: (root.sheetPage.right+12)*sheet.unit+sheet.pageLeft(place.page)
                    y: sheet.pageTop(place.page)+(place.lines[0]-9)*sheet.unit
                    text: bar.wrap==="page" ? "⤓":"↵"
                    visible: !!bar.wrap; color: root.muted; font.pixelSize: Math.max(9,Math.round(17*sheet.unit))
                    Accessible.name: bar.wrap==="page" ? qsTr("Seitenumbruch"):qsTr("Zeilenumbruch")
                }
            }
            // Raum an einer Notenzeile: ziehen ändert ihn, Doppelklick entfernt ihn.
            Repeater {
                model: root.proof || root.frame.endless || root.playing ? []:root.staffRooms
                delegate: Item {
                    id: roomMark
                    objectName: "roomMark"
                    z: 2
                    required property var modelData
                    readonly property var bar: root.stateData.bars[modelData.bar] || {start:0}
                    readonly property var place: root.placeOf(modelData.row)
                    readonly property bool above: modelData.kind==="over"
                    property real pull: 0
                    readonly property real size: Math.max(0,modelData.size+pull)
                    readonly property real line: (place.lines[modelData.staff] || 0)+(above ? -56:56)/3
                    visible: !place.hidden.includes(modelData.staff)
                    x: sheet.pageLeft(place.page)+(sheet.xIn(bar.start)-16)*sheet.unit-9
                    y: sheet.pageTop(place.page)+line*sheet.unit-(above ? height:0)
                    width: 18; height: Math.max(10,size*28/3*sheet.unit)
                    Accessible.role: Accessible.Slider
                    Accessible.name: ({under:qsTr("Mindestraum unter der Zeile"),over:qsTr("Mindestraum über der Zeile"),exact:qsTr("Genauer Raum unter der Zeile")})[modelData.kind]+" "+Math.round(size*10)/10+" sp"
                    Rectangle { x:8; width:2; height:parent.height; radius:1; color:root.glow; opacity:grab.containsMouse || grab.pressed ? 0.9:0.5 }
                    Rectangle { visible:!roomMark.above || roomMark.modelData.kind==="exact"; x:3; y:parent.height-2; width:12; height:2; radius:1; color:root.glow; opacity:0.8 }
                    Rectangle { visible:roomMark.above || roomMark.modelData.kind==="exact"; x:3; width:12; height:2; radius:1; color:root.glow; opacity:0.8 }
                    Rectangle {
                        visible: grab.containsMouse || grab.pressed
                        x:20; y:Math.round(parent.height/2-10); width:roomLabel.width+10; height:20; radius:5; color:root.surface; border.color:root.separator
                        Text { id:roomLabel; x:5; anchors.verticalCenter:parent.verticalCenter; text:Math.round(roomMark.size*10)/10+" sp"; color:root.ink; font.pixelSize:11 }
                    }
                    MouseArea {
                        id: grab
                        property real from: 0
                        anchors.fill: parent; hoverEnabled: true; preventStealing: true; cursorShape: Qt.SizeVerCursor
                        onPressed: function(mouse) { from=mapToItem(sheet,0,mouse.y).y }
                        onPositionChanged: function(mouse) {
                            if(!pressed)return
                            const way=(mapToItem(sheet,0,mouse.y).y-from)/(28/3*sheet.unit)
                            roomMark.pull=Math.round((roomMark.above ? -way:way)*2)/2
                        }
                        onReleased: root.still(()=>roomMark.keep(roomMark.size))
                        onDoubleClicked: roomMark.keep(0)
                    }
                    function keep(size) {
                        if(size===modelData.size)return
                        root.send({op:"room",kind:modelData.kind,staff:modelData.staff,voice:0,slot:bar.start,to:Math.round(size*100)})
                    }
                }
            }
            // Versatz während des Ziehens und eingerastete Achsen.
            property var carry: null
            Repeater {
                model: !root.proof && !inlineEdit.visible && !textEntry.visible ? root.partInfo.boxes || []:[]
                delegate: Rectangle {
                    objectName: "partOutline"
                    required property var modelData
                    readonly property var by: sheet.carry || {x:0,y:0}
                    x: (modelData.box.x+by.x-5)*sheet.unit+sheet.pageLeft(modelData.page)
                    y: sheet.pageTop(modelData.page)+(modelData.box.y+by.y-5)*sheet.unit
                    width: (modelData.box.width+10)*sheet.unit; height: (modelData.box.height+10)*sheet.unit
                    // Räume und Bilder haben keinen Umriss, den die Farbe füllen könnte.
                    readonly property bool flat: !!root.partMark && ["frame","picture"].includes(root.partMark.kind)
                    radius: 4; color: flat ? Qt.alpha(root.glow,0.16):"transparent"
                }
            }
            Rectangle {
                visible: !!sheet.carry && sheet.carry.guideX!==null
                x: visible ? sheet.carry.guideX*sheet.unit+sheet.pageLeft(sheet.carry.page):0; y: visible ? sheet.pageTop(sheet.carry.page):0
                width: 1; height: sheet.pageHeight; color: root.sheetInk; opacity: 0.45
            }
            Rectangle {
                visible: !!sheet.carry && sheet.carry.guideY!==null
                x: visible ? sheet.columnLeft(sheet.carry.page):0
                y: visible ? sheet.pageTop(sheet.carry.page)+sheet.carry.guideY*sheet.unit:0
                width: sheet.pageWidth; height: 1; color: root.sheetInk; opacity: 0.45
            }
            // Einrasten: ursprüngliche Lage, Blattmitte, Ränder und die
            // Grundlinie gleicher Zeichen im selben System.
            function settle(grip,dx,dy,free) {
                const box=grip.box, near=7/unit
                const best=(list,at)=>list.reduce((a,c)=>Math.abs(c.at-at)<Math.abs((a ? a.at:1e9)-at) ? c:a,null)
                const middle=root.frame.endless ? (area.contentX+area.width/2-sheet.x)/unit:root.pageMiddle
                const xs=[{at:-grip.part.x,line:box.x-grip.part.x+box.width/2},{at:middle-box.x-box.width/2,line:middle},
                    {at:root.frame.left[0]-box.x,line:root.frame.left[0]},{at:root.sheetPage.left-box.x,line:root.sheetPage.left},{at:root.sheetPage.right-box.x-box.width,line:root.sheetPage.right}]
                const ys=[{at:-grip.part.y,line:box.y-grip.part.y+box.height}]
                for(const y of grip.levels)ys.push({at:y,line:box.y+y+box.height})
                const x=best(xs,dx), y=best(ys,dy)
                const holdX=!free && x && Math.abs(x.at-dx)<near, holdY=!free && y && Math.abs(y.at-dy)<near
                return {x:holdX ? x.at:dx,y:holdY ? y.at:dy,guideX:holdX ? x.line:null,guideY:holdY ? y.line:null,page:grip.page}
            }
            // Abstände zu den Grundlinien gleicher Zeichen.
            function levels(name) {
                const own=root.stateData.marks.find(m=>"mark/"+m.id===name)
                if(!own || own.y===undefined)return []
                const row=root.rowOf(own.slot), at=velinBridge.part(name).y
                const same=root.stateData.marks.filter(m=>m.kind===own.kind && m.id!==own.id && m.staff===own.staff && root.rowOf(m.slot)===row)
                return same.map(m=>m.y+(velinBridge.part("mark/"+m.id).y || 0)-own.y-at)
            }
            function partsAt(px,py) {
                const page=pageOf(px,py)
                return velinBridge.partsAt(page,(px-pageLeft(page))/unit,(py-pageTop(page))/unit,3/unit)
            }
            function partAt(px,py) {
                const page=pageOf(px,py)
                return velinBridge.partAt(page,(px-pageLeft(page))/unit,(py-pageTop(page))/unit,3/unit)
            }
            // Lage eines Vorschlags und der Enden einer Gabel in Bildpunkten.
            function offerSpot(offer) {
                const own=root.partMark, place=root.placeOf(offer.at[0])
                return {x:pageLeft(place.page)+(offer.at[1]+(root.partInfo.x || 0))*unit,y:pageTop(place.page)+(place.lines[own.staff]+offer.at[2]+(root.partInfo.y || 0))*unit}
            }
            function tipSpots(own,info) {
                return (own.edges || []).map(([row,x,y])=>{const place=root.placeOf(row);return {x:pageLeft(place.page)+(x+(info.x || 0))*unit,y:pageTop(place.page)+(place.lines[own.staff]+y+(info.y || 0))*unit}})
            }
            function tipNear(px,py,id) {
                const own=root.stateData.marks.find(m=>m.id===id), all=own ? tipSpots(own,velinBridge.part("mark/"+id)):[]
                if(all.length<2)return ""
                const [a,b]=all.map(p=>Math.hypot(px-p.x,py-p.y))
                return Math.min(a,b)>Math.max(11,8*unit) ? "":a<b ? "start":"end"
            }
            // Nächster Taktstrich, dort beginnen und enden Klammern.
            function edgeAt(px,py) {
                const page=pageOf(px,py), x=(px-pageLeft(page))/unit, row=root.rowNear(page,(py-pageTop(page))/unit)
                if(row<0)return -1
                const bars=root.stateData.bars.slice(root.systems[row],root.systems[row+1])
                const at=bars.findIndex(b=>x<=b.right), bar=bars[at<0 ? bars.length-1:at]
                if(!bar)return -1
                const left=at>0 ? bars[at-1].right:bar.origin
                return x<(left+bar.right)/2 ? bar.start:bar.start+bar.ticks
            }
            // Nächster Einsatz oder Schlag des Instruments, auch das Taktende.
            function slotAt(px,py,line) {
                const page=pageOf(px,py), x=(px-pageLeft(page))/unit, row=root.rowNear(page,(py-pageTop(page))/unit)
                if(row<0)return -1
                const bars=root.stateData.bars.slice(root.systems[row],root.systems[row+1])
                const bar=bars.find(b=>x<=b.right) || bars[bars.length-1]
                if(!bar)return -1
                // Ohne Zeile zählen die Einsätze aller Instrumente.
                const end=bar.start+bar.ticks, part=line<0 ? -1:root.frame.staves[line].instrument, slots=[bar.start,end]
                for(let t=bar.start;t<end;t+=root.whole/(bar.denominator || 4))slots.push(t)
                for(const e of root.stateData.events)if(e.slot>bar.start && e.slot<end && (part<0 || root.frame.staves[e.staff].instrument===part))slots.push(e.slot)
                const far=t=>Math.abs(x-(t===end ? bar.right:xIn(t)+5))
                return slots.reduce((a,b)=>far(b)<far(a) ? b:a)
            }
            // Griffe an beiden Enden der gewählten Gabel oder Linie.
            Repeater {
                model: 2
                delegate: Rectangle {
                    required property int index
                    readonly property var spot: root.marksShown && root.partMark && root.spanOps[root.partMark.kind] && root.partInfo.boxes ? sheet.tipSpots(root.partMark,root.partInfo)[index]:null
                    readonly property bool hot: pointer.tip===["start","end"][index] || !!pointer.grip && pointer.grip.side===["start","end"][index]
                    objectName: "wedgeTip"+index
                    z: 2
                    visible: !!spot
                    width: 10; height: 10; radius: 5
                    x: spot ? spot.x-5:0; y: spot ? spot.y-5:0
                    scale: !spot ? 0.2:hot ? 1.45:1
                    color: hot ? root.glow:root.sheetPaper; border.color: root.glow; border.width: 2
                    Behavior on scale { NumberAnimation { duration: root.reduce ? 0:root.swift(130); easing.type: Easing.OutBack } }
                }
            }
            // Vorgeschlagene Stufen: blass, bis ein Klick oder das Rädchen sie setzt.
            Repeater {
                model: ["from","to"]
                delegate: Text {
                    id: offer
                    required property string modelData
                    readonly property var now: root.offers[modelData] && root.offers[modelData].at ? root.offers[modelData]:null
                    property var own: null
                    property var spot: ({x:0,y:0})
                    readonly property bool worded: !!own && own.value==="a tempo"
                    objectName: "offer-"+modelData
                    onNowChanged: if(now){own=now;spot=sheet.offerSpot(now)}
                    Connections { target: sheet; function onUnitChanged() { if(offer.now)offer.spot=sheet.offerSpot(offer.now) } }
                    z: 2
                    text: !own ? "":worded ? own.value:crown.signs(own.value)
                    font.family: !worded ? "Bravura":root.sheetPage.face ? "Inter":"Source Serif 4"; font.italic: worded; font.pixelSize: Math.max(1,Math.round((worded ? 18:37.333)*sheet.unit))
                    color: root.sheetInk
                    x: worded ? spot.x:spot.x-width/2; y: spot.y-baselineOffset
                    opacity: !now ? 0:root.ghostOver===modelData ? 0.55:0.24
                    visible: opacity>0.01
                    Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(170); easing.type: Easing.OutCubic } }
                    Item {
                        // Nach außen größer, innen bleibt der Griff der Gabel frei.
                        width: parent.width+14; height: 36
                        x: offer.modelData==="from" ? -14:0; y: parent.baselineOffset-24
                        MouseArea {
                            anchors.fill: parent
                            enabled: !!offer.now && !pointer.pressed; hoverEnabled: enabled
                            cursorShape: Qt.PointingHandCursor
                            Accessible.role: Accessible.Button
                            Accessible.name: offer.own ? root.fill(qsTr("Vorschlag %1 übernehmen"),offer.own.value):""
                            onEntered: root.ghostOver=offer.modelData
                            onPositionChanged: root.ghostOver=offer.modelData
                            onClicked: {
                                area.forceActiveFocus()
                                root.ghostOver=offer.modelData
                                if(offer.worded)root.ease({restore:true})
                                else if(root.setLevel(offer.own.value))root.finishDial()
                            }
                        }
                    }
                }
            }
            // Das Rädchen. Scrollen, Ziehen, Klicken und ⌥↑↓ drehen es.
            Item {
                id: crown
                objectName: "dial"
                z: 4
                // Beim Tempo zählt das Rad Viertel je Minute statt der Stufen.
                property bool pace: false
                property int origin: 120
                readonly property bool paced: !!root.dialOwn && !!root.dialOwn.pace
                readonly property real pitch: pace ? 0.085:0.42
                readonly property real radius: 134
                readonly property int low: pace ? 10:0
                readonly property int high: pace ? 400:7
                readonly property real travel: pace ? 8:28
                Connections {
                    target: root
                    function onDialOwnChanged() {
                        const own=root.dialOwn
                        if(!own)return
                        crown.pace=!!own.pace
                        const mark=own.pace ? root.stateData.marks.find(m=>m.id===own.pace):null
                        if(mark && mark.pace)crown.origin=mark.pace[0]
                    }
                }
                // Stelle auf dem Rad, gerastete Stufe und Weg der Finger.
                property real spin: 4
                property int aim: 4
                property real raw: 4
                property bool rolling: false
                property real turnedAt: 0
                property var spot: ({x:0,top:0,bottom:0})
                readonly property string value: {
                    const own=root.dialOwn
                    if(!own)return ""
                    if(own.pace){const mark=root.stateData.marks.find(m=>m.id===own.pace);return mark && mark.pace ? String(mark.pace[1]):""}
                    if(own.mark){const mark=root.stateData.marks.find(m=>m.id===own.mark);return mark ? mark.value:""}
                    return root.dialing ? root.shades[aim]:root.offers[own.side].value
                }
                readonly property int level: paced ? (value ? Math.max(10,Math.min(400,Number(value))):-1):["sfz","sf","fz","rf","rfz","pf"].includes(value) ? 5:["sff","sffz"].includes(value) ? 6:["fp","sfp"].includes(value) ? 2:root.shades.indexOf(value)
                readonly property var wanted: root.dialOwn && !root.dialing ? place():null
                onWantedChanged: if(wanted)spot=wanted
                onLevelChanged: if(level>=0 && !rolling){if(Math.abs(level-spin)>12){back.stop();aim=level;raw=level;spin=level}else rest(level)}
                readonly property bool shown: !!root.dialOwn
                onShownChanged: if(shown && level>=0){aim=level;raw=level;back.stop();spin=root.reduce ? level:level-(paced ? 5:0.7);rest(level)}
                function signs(value) { return value.split("").map(c=>({p:"\ue520",m:"\ue521",f:"\ue522",r:"\ue523",s:"\ue524",z:"\ue525"})[c]).join("") }
                function place() {
                    const own=root.dialOwn
                    if(own.pace){
                        const tip=root.partInfo.boxes ? sheet.tipSpots(root.partMark,root.partInfo)[1]:null
                        return tip ? {x:tip.x,top:tip.y-14*sheet.unit,bottom:tip.y+12*sheet.unit}:null
                    }
                    if(own.hairpin){
                        const at=sheet.offerSpot(root.offers[own.side])
                        return {x:at.x,top:at.y-24*sheet.unit,bottom:at.y+10*sheet.unit}
                    }
                    const first=(root.partInfo.boxes || [])[0]
                    if(!first)return null
                    const box=first.box
                    return {x:sheet.pageLeft(first.page)+(box.x+box.width/2)*sheet.unit,top:sheet.pageTop(first.page)+box.y*sheet.unit,bottom:sheet.pageTop(first.page)+(box.y+box.height)*sheet.unit}
                }
                function rest(to) { aim=to; raw=to; back.stop(); back.to=to; back.start() }
                NumberAnimation { id: back; target: crown; property: "spin"; duration: root.reduce ? 0:root.swift(260); easing.type: Easing.OutBack; easing.overshoot: 1.4 }
                // Positive Wege machen lauter. Nahe einer Stufe rastet das Rad.
                function turn(by) {
                    if(!rolling)raw=aim
                    rolling=true
                    back.stop()
                    raw=Math.max(low-0.45,Math.min(high+0.45,raw+by/travel))
                    const next=Math.max(low,Math.min(high,Math.round(raw))), off=raw-next
                    spin=next+1.7*off*Math.abs(off)
                    if(next!==aim){aim=next;put(next)}
                    else if(root.dialing)dialRest.restart()
                    still.restart()
                }
                Timer { id: still; interval: 150; onTriggered: {crown.rolling=false;crown.rest(crown.aim)} }
                function put(next) { root.setLevel(pace ? next:root.shades[next]) }
                function step(by) {
                    const next=Math.max(low,Math.min(high,aim+by))
                    // Der erste Schritt am Vorschlag nimmt ihn schon verändert an.
                    if(next===aim && !root.dialOwn.hairpin)return
                    rest(next)
                    put(next)
                }
                function scroll(event,scene,across) {
                    const at=mapFromItem(null,scene), middle=Qt.point(spot.x-x,(spot.top+spot.bottom)/2-y)
                    const over=at.x>-14 && at.y>-14 && at.x<width+14 && at.y<height+14 || Math.hypot(at.x-middle.x,at.y-middle.y)<70
                    const after=Date.now()-turnedAt<900
                    if(event.modifiers & Qt.ControlModifier)return false
                    // Der Nachlauf der Finger dreht weder das Rad noch das Blatt.
                    if(event.phase===Qt.ScrollMomentum && after){turnedAt=Date.now();return true}
                    if(!shown || !(over || rolling))return false
                    const dx=event.pixelDelta.x || event.angleDelta.x*28/120, dy=event.pixelDelta.y || event.angleDelta.y*28/120
                    turnedAt=Date.now()
                    if(across===Math.abs(dx)>Math.abs(dy) && (dx || dy))turn(across ? (event.inverted ? dx:-dx):event.inverted ? -dy:dy)
                    return true
                }
                width: 300; height: 122
                x: Math.max(area.contentX-sheet.x+8,Math.min(area.contentX-sheet.x+area.width-width-8,spot.x-width/2))
                // Unter dem Tempo lägen die Noten, das Rad steht dort lieber darüber.
                readonly property bool above: pace ? spot.top-14-height>area.contentY-sheet.y+4:spot.bottom+14+height>area.contentY-sheet.y+area.height
                y: above ? spot.top-height-14:spot.bottom+14
                opacity: shown ? 1:0
                visible: opacity>0.01
                scale: shown ? 1:0.9
                transformOrigin: above ? Item.Bottom:Item.Top
                Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(150) } }
                Behavior on scale { NumberAnimation { duration: root.reduce ? 0:root.swift(220); easing.type: Easing.OutBack } }
                Accessible.role: Accessible.Dial
                Accessible.name: pace ? root.fill(qsTr("Zieltempo %1 Viertel je Minute"),value):root.fill(qsTr("Dynamik %1"),value)
                Accessible.description: pace ? qsTr("⌥ Pfeil hoch schneller, ⌥ Pfeil runter langsamer"):qsTr("⌥ Pfeil hoch lauter, ⌥ Pfeil runter leiser")
                Rectangle { anchors.fill: parent; anchors.margins: -1; anchors.topMargin: 3; anchors.bottomMargin: -5; radius: 21; color: "#000000"; opacity: 0.07 }
                Rectangle { anchors.fill: parent; radius: 20; color: root.surface; border.color: root.separator }
                MouseArea { anchors.fill: parent; hoverEnabled: true; onPressed: area.forceActiveFocus() }
                Item {
                    id: drum
                    width: parent.width; height: 64; clip: true
                    readonly property real middle: width/2
                    Rectangle {
                        // Die Lupe wächst mit der Lautstärke ein wenig.
                        width: crown.pace ? 84:50+2*crown.spin; height: 40; radius: 13; x: drum.middle-width/2; y: 6
                        color: Qt.alpha(root.glow,root.dark ? 0.22:0.17)
                        border.width: 1.5; border.color: Qt.alpha(root.glow,crown.rolling ? 1:0.55)
                        Behavior on border.color { ColorAnimation { duration: root.reduce ? 0:root.swift(120) } }
                    }
                    Repeater {
                        model: root.shades
                        delegate: Text {
                            required property int index
                            required property string modelData
                            readonly property real angle: (index-crown.spin)*crown.pitch
                            readonly property real front: Math.abs(angle)<1.5 ? Math.cos(angle):0
                            objectName: "level-"+modelData
                            text: crown.signs(modelData)
                            font.family: "Bravura"; font.pixelSize: 31
                            color: root.ink
                            visible: !crown.pace && front>0
                            opacity: front*front
                            scale: 0.42+0.6*front*front*front
                            x: drum.middle+Math.sin(angle)*crown.radius-width/2; y: 33-baselineOffset
                        }
                    }
                    // Tempo: die Zahl in der Lupe, daneben jede fünfte auf dem Rand.
                    Row {
                        visible: crown.pace
                        x: drum.middle-width/2; y: 6; height: 40; spacing: 5
                        Text { text: "\ue1d5"; font.family: "Bravura"; font.pixelSize: 24; color: root.ink; y: 31-baselineOffset }
                        Text { objectName: "paceNumber"; text: Math.round(crown.spin); font.family: "Inter"; font.pixelSize: 22; font.weight: Font.DemiBold; font.features: ({tnum:1}); color: root.ink; y: 28-baselineOffset }
                    }
                    Repeater {
                        model: 9
                        delegate: Text {
                            required property int index
                            readonly property int at: 5*(Math.round(crown.spin/5)+index-4)
                            readonly property real angle: (at-crown.spin)*crown.pitch
                            readonly property real front: Math.abs(angle)<1.5 ? Math.cos(angle):0
                            text: at
                            font.family: "Inter"; font.pixelSize: 15; font.features: ({tnum:1})
                            color: root.ink
                            visible: crown.pace && front>0 && at>=crown.low && at<=crown.high
                            opacity: front*front*Math.max(0,Math.min(1,(Math.abs(Math.sin(angle))*crown.radius-52)/14))
                            scale: 0.5+0.5*front
                            x: drum.middle+Math.sin(angle)*crown.radius-width/2; y: 31-baselineOffset
                        }
                    }
                    // Die Riffelung am Rand zeigt die Drehung zwischen den Stufen.
                    Repeater {
                        model: 41
                        delegate: Rectangle {
                            required property int index
                            readonly property real at: crown.pace ? Math.round(crown.spin)+index-20:(Math.round(crown.spin*5)+index-20)/5
                            readonly property real angle: (at-crown.spin)*crown.pitch
                            readonly property bool full: crown.pace ? at%5===0:Math.abs(at-Math.round(at))<0.01
                            visible: at>crown.low-0.01 && at<crown.high+0.01 && Math.abs(angle)<1.45
                            width: 1.5; radius: 1; height: full ? 9:5
                            x: drum.middle+Math.sin(angle)*crown.radius-0.75; y: 52
                            color: (full || crown.pace) && Math.abs(at-crown.spin)<0.5 ? root.glow:root.muted
                            opacity: Math.cos(angle)*(full ? 1:0.55)
                        }
                    }
                    MouseArea {
                        property real from: 0
                        property bool moved: false
                        anchors.fill: parent; preventStealing: true; hoverEnabled: true
                        cursorShape: pressed ? Qt.ClosedHandCursor:Qt.PointingHandCursor
                        onPressed: mouse=>{area.forceActiveFocus();from=mouse.x;moved=false}
                        onPositionChanged: mouse=>{
                            if(!pressed || !moved && Math.abs(mouse.x-from)<4)return
                            moved=true
                            crown.turn((from-mouse.x)*crown.travel/(crown.radius*crown.pitch))
                            from=mouse.x
                        }
                        onReleased: mouse=>{
                            if(moved)return
                            const wide=Math.max(-1,Math.min(1,(mouse.x-drum.middle)/crown.radius))
                            const next=Math.round(crown.spin+Math.asin(wide)/crown.pitch)
                            if(next>=crown.low && next<=crown.high)crown.step(next-crown.aim)
                        }
                    }
                }
                Canvas {
                    // Keil von leise nach laut, gefüllt bis zur jetzigen Stufe. Beim
                    // Tempo reicht er vom Anfang links bis zum Ziel rechts.
                    id: swell
                    x: 22; y: 68; width: parent.width-44; height: 12
                    readonly property real part: (crown.spin+0.5)/8
                    readonly property color full: root.glow
                    readonly property color rail: root.separator
                    readonly property real origin: crown.pace ? crown.origin:0
                    onOriginChanged: requestPaint(); onPartChanged: requestPaint(); onFullChanged: requestPaint(); onRailChanged: requestPaint()
                    onPaint: {
                        const c=getContext("2d")
                        c.clearRect(0,0,width,height)
                        const shape=to=>{const h=(1+(height-1)*to/width)/2;c.beginPath();c.moveTo(0,height/2-0.5);c.lineTo(to,height/2-h);c.lineTo(to,height/2+h);c.lineTo(0,height/2+0.5);c.closePath();c.fill()}
                        if(crown.pace){
                            const most=Math.max(origin,crown.spin), h=v=>(1.5+(height-1.5)*Math.pow(v/most,2))/2
                            const a=h(origin), b=h(crown.spin)
                            c.fillStyle=full;c.beginPath();c.moveTo(0,height/2-a);c.lineTo(width,height/2-b);c.lineTo(width,height/2+b);c.lineTo(0,height/2+a);c.closePath();c.fill()
                            return
                        }
                        c.fillStyle=rail; shape(width)
                        c.fillStyle=full; shape(Math.max(2,Math.min(width,width*part)))
                    }
                }
                Tool {
                    objectName: "dialAuto"
                    readonly property var own: crown.paced && root.partMark && root.partMark.kind==="gradual" ? root.partMark:null
                    x: 14; y: 85; visible: crown.pace
                    text: qsTr("Auto"); small: true; chosen: !!own && !own.goal && !own.share
                    hint: qsTr("Ziel aus dem Wort oder dem folgenden Tempo ableiten")
                    onClicked: {root.finishDial();root.ease({share:0});area.forceActiveFocus()}
                }
                Row {
                    x: 14; y: 85; spacing: 2; visible: !crown.pace
                    Repeater {
                        model: ["sfz","fp"]
                        delegate: Tool { required property string modelData; objectName:"level-"+modelData; music:true; glyph:20; text:crown.signs(modelData); hint:modelData==="sfz" ? qsTr("Sforzato"):qsTr("Fortepiano"); chosen:crown.value===modelData; onClicked:{root.setLevel(modelData);area.forceActiveFocus()} }
                    }
                }
                Text { anchors.horizontalCenter: parent.horizontalCenter; y: 94; text: crown.pace ? crown.origin+" → "+Math.round(crown.spin):qsTr("scrollen zum Drehen"); color: root.muted; font.pixelSize: 11 }
                Tool {
                    objectName: "dialRemove"
                    anchors.right: parent.right; anchors.rightMargin: 14; y: 85
                    visible: !!root.dialOwn && (!!root.dialOwn.mark || !!root.dialOwn.pace)
                    text: qsTr("Entfernen"); small: true; hint: crown.pace ? qsTr("Tempoverlauf löschen (⌫)"):qsTr("Dynamik löschen (⌫)")
                    onClicked: {root.finishDial();root.discardPart();area.forceActiveFocus()}
                }
            }
            // Titel, Namen, Tempo und Dynamik werden an Ort und Stelle getippt.
            Rectangle {
                id: inlineEdit
                objectName: "inlineEdit"
                property string part: ""
                property var spot: ({x:0,y:0,page:0,align:0,size:17,face:"Inter",weight:400,italic:false})
                property string original: ""
                visible: part!==""
                z: 3
                width: Math.max(30*sheet.unit,typing.contentWidth)+14; height: typing.height+6
                radius: 4; color: root.sheetPaper; border.color: root.sheetInk; border.width: 1.5
                x: sheet.pageLeft(spot.page)+spot.x*sheet.unit-(spot.align===0 ? 7:spot.align===1 ? width/2:width-7)
                y: sheet.pageTop(spot.page)+spot.y*sheet.unit-typing.baselineOffset-3
                function show(name) {
                    if(root.proof)return
                    if(root.playing && !root.afloat)root.stopPlayback()
                    root.meddle()
                    root.writing=false; root.warning=""
                    const kind=name.split("/")[0], info=velinBridge.part(name), first=(info.boxes || [])[0]
                    const box=first ? first.box:Qt.rect(root.sheetPage.right,120,0,17), dx=info.x || 0, dy=info.y || 0
                    const mid=box.x+box.width/2, serif=root.sheetPage.face ? "Inter":"Source Serif 4"
                    const base={page:first ? first.page:0,weight:400,italic:false}
                    const mark=root.stateData.marks.find(m=>"mark/"+m.id===name)
                    const all=["label","name","brief"].includes(kind) ? JSON.parse(velinBridge.request('{"op":"instruments"}')).instruments:[]
                    const index=kind==="label" ? root.frame.staves[0].instrument:all.length ? root.frame.staves.find(s=>s.id===name.split("/")[1]).instrument:-1
                    if(kind==="title")spot=Object.assign(base,{x:root.pageMiddle+dx,y:104+dy,align:1,size:45,face:serif,weight:Font.DemiBold})
                    else if(kind==="running")spot=Object.assign(base,{x:root.pageMiddle+dx,y:94+dy,align:1,size:22,face:serif})
                    else if(kind==="author")spot=Object.assign(base,{x:root.sheetPage.right+dx,y:137+dy,align:2,size:20,face:serif})
                    else if(kind==="lyricist")spot=Object.assign(base,{x:root.sheetPage.left+dx,y:137+dy,align:0,size:20,face:serif})
                    else if(kind==="subtitle")spot=Object.assign(base,{x:root.pageMiddle+dx,y:137+dy,align:1,size:23,face:serif})
                    else if(kind==="rights")spot=Object.assign(base,{x:root.pageMiddle+dx,y:root.sheetPage.height-42+dy,align:1,size:14,face:serif})
                    else if(kind==="label")spot=Object.assign(base,{x:root.pageMiddle+dx,y:(root.sheetPage.texts[0] ? 164:137)+dy,align:1,size:17,face:"Inter"})
                    else if(index>=0)spot=Object.assign(base,{x:box.x+box.width,y:box.y+box.height,align:2,size:14,face:"Inter"})
                    else if(mark && ["tempo","gradual"].includes(mark.kind))spot=Object.assign(base,{x:box.x,y:root.placeOf(root.rowOf(mark.slot)).lines[0]+mark.y+dy,align:0,size:18,face:serif,italic:true})
                    else if(mark)spot=Object.assign(base,{x:mid,y:root.placeOf(root.rowOf(mark.slot)).lines[mark.staff]+mark.y+dy,align:1,size:20,face:serif,weight:Font.DemiBold,italic:true})
                    else return
                    original=mark && mark.kind==="gradual" ? mark.value+(mark.goal ? " "+mark.goal:mark.share ? " "+mark.share+"%":""):mark ? mark.text || mark.value:index>=0 ? (kind==="brief" ? all[index].short:all[index].long):kind==="author" ? root.stateData.author:["subtitle","lyricist","rights"].includes(kind) ? root.about()[kind]:root.stateData.title
                    velinBridge.lift(name,0,0,false)
                    part=name; root.chosenPart=name
                    typing.text=original
                    typing.forceActiveFocus(); typing.selectAll()
                }
                function close(back) {
                    velinBridge.lift("",0,0,true)
                    part=""
                    if(back)area.forceActiveFocus()
                }
                // Liefert falsch, wenn der Kern den Text ablehnt.
                function store() {
                    const text=typing.text.trim(), kind=part.split("/")[0]
                    if(text===original)return true
                    if(kind==="title" || kind==="running")return !text || root.send({op:"credits",title:text,author:root.stateData.author})
                    if(kind==="author")return root.send({op:"credits",title:root.stateData.title,author:text})
                    if(["subtitle","lyricist","rights"].includes(kind))return root.describe({[kind]:text})
                    const mark=root.partMark
                    if(mark){
                        if(!text)return root.send({op:"remove",id:mark.id})
                        if(mark.kind==="gradual")return root.send({op:"gradual",id:mark.id,text:text})
                        // Aus einer festen Angabe wird ein Verlauf an ihrer Stelle.
                        if(mark.kind==="tempo" && /^((un )?poco |(poco )?a poco |molto )?(rit|rall|accel|string|allarg|calando|morendo|smorz)/i.test(text))
                            return root.send({op:"each",list:[{op:"remove",id:mark.id},{op:"expression",staff:mark.staff,voice:root.voice,slot:mark.slot,end:null,text:text}]})
                        return root.send({op:"expression",staff:mark.staff,voice:root.voice,slot:mark.slot,end:null,text:mark.kind==="tempo" && !/^(rit|accel|a tempo|swing|gerade|tempo )/i.test(text) ? "tempo "+text:text})
                    }
                    if(!text)return true
                    const index=kind==="label" ? root.frame.staves[0].instrument:root.frame.staves.find(s=>s.id===part.split("/")[1]).instrument
                    const own=JSON.parse(velinBridge.request('{"op":"instruments"}')).instruments[index]
                    return root.send({op:"ensemble",action:"name",index:index,name:kind==="brief" ? own.long:text,short:kind==="brief" ? text:own.short})
                }
                function finish(back) {
                    if(!visible)return false
                    const name=part, chord=root.partMark && root.partMark.kind==="chord" && typing.text.trim()!==original
                    if(!store())return false
                    if(chord)root.hearChord(root.markAt("chord"))
                    close(back)
                    root.chosenPart=velinBridge.part(name).boxes ? name:""
                    return true
                }
                TextInput {
                    id: typing
                    objectName: "inlineField"
                    x: 7; y: 3; width: parent.width-14
                    color: root.sheetInk; selectByMouse: true; maximumLength: 128
                    font.family: inlineEdit.spot.face; font.pixelSize: Math.max(1,Math.round(inlineEdit.spot.size*sheet.unit))
                    font.weight: inlineEdit.spot.weight; font.italic: inlineEdit.spot.italic
                    horizontalAlignment: [TextInput.AlignLeft,TextInput.AlignHCenter,TextInput.AlignRight][inlineEdit.spot.align]
                    Accessible.name: root.partName
                    onActiveFocusChanged: if(!activeFocus && inlineEdit.visible && root.active && !inlineEdit.finish(false))inlineEdit.close(false)
                    Keys.onPressed: function(event) {
                        if(event.key===Qt.Key_Escape)inlineEdit.close(true)
                        // Hier angenommen, sonst öffnet dieselbe Taste das Feld gleich wieder.
                        else if(event.key===Qt.Key_Return || event.key===Qt.Key_Enter)inlineEdit.finish(true)
                        else if((event.key===Qt.Key_Tab || event.key===Qt.Key_Backtab) && ["title","author"].includes(inlineEdit.part)){
                            const next=inlineEdit.part==="title" ? "author":"title"
                            if(inlineEdit.finish(false))inlineEdit.show(next)
                        }
                        else return
                        event.accepted=true
                    }
                }
            }
            Text {
                objectName: "authorHint"
                visible: !root.proof && !root.writing && !root.stateData.author && !inlineEdit.visible && pointer.containsMouse && pointer.mouseY<150*sheet.unit
                x: root.sheetPage.right*sheet.unit-width; y: 137*sheet.unit-baselineOffset
                text: qsTr("Name hinzufügen"); color: root.muted
                font.family: "Source Serif 4"; font.pixelSize: Math.max(1,Math.round(20*sheet.unit))
            }
            Rectangle {
                id: textEntry
                objectName: "textEntry"
                property string kind: ""
                property int verse: 1
                property string original: ""
                readonly property var kinds: ({lyric:qsTr("Liedtext"),chord:qsTr("Akkord"),text:qsTr("Stimmentext"),score:qsTr("Systemtext"),expression:qsTr("Ausdruck"),mark:qsTr("Übemarke"),analysis:qsTr("Stufe oder Funktion"),figures:qsTr("Generalbass")})
                // Diese Arten haben Zeilen und Auszeichnungen.
                readonly property bool rich: ["text","score","expression"].includes(kind)
                property bool filling: false
                property bool picking: false
                readonly property var place: { root.stateData; return root.placeOf(root.rowOf(root.slot)) }
                visible: kind!==""
                z: 3
                // Ein vorhandener Text wird genau dort bearbeitet, wo er steht.
                property var own: null
                readonly property bool sung: kind==="lyric"
                readonly property var spot: {
                    if(own)return own
                    const under=sung || ["expression","analysis","figures"].includes(kind), v=sung ? 22*(verse-1):0
                    const line=kind==="analysis" ? root.staff-root.line.part+root.frame.staves.filter(s=>s.instrument===root.line.instrument).length-1:root.staff
                    return {x:sheet.xIn(root.slot),y:place.lines[Math.min(line,place.lines.length-1)]+(under ? 50+v:-42),size:kind==="score" ? 21:kind==="chord" || kind==="mark" ? 19:17}
                }
                width: Math.max(36*sheet.unit,field.contentWidth)+14; height: field.height+6
                radius: 4; color: root.sheetPaper; border.color: root.sheetInk; border.width: 1.5
                x: Math.max(8,Math.min(sheet.width-width-8,sheet.pageLeft(place.page)+spot.x*sheet.unit-7))
                y: visible ? sheet.pageTop(place.page)+spot.y*sheet.unit-field.baselineOffset-3:0
                function load() {
                    const old=kind==="lyric" ? root.stateData.marks.find(m=>m.kind==="lyric" && m.staff===root.staff && m.voice===root.voice && m.verse===verse && m.slot===root.slot):root.markAt(kind)
                    const info=old ? velinBridge.part("mark/"+old.id):{}
                    own=null
                    if(info.boxes && old.runs && old.runs.length){
                        const run=old.runs[0]
                        own={x:run[0]+info.x,y:place.lines[old.staff]+run[1]+info.y,size:run[2]}
                    }
                    velinBridge.lift(old ? "mark/"+old.id:"",0,0,false)
                    original=old && !old.auto ? old.value+(old.hyphen ? "-":old.extend ? "_":""):""
                    filling=true
                    field.text=original
                    filling=false
                    field.forceActiveFocus()
                    field.selectAll()
                }
                function show(wanted) {
                    if(wanted==="lyric"){
                        if(!root.signed){root.fail(qsTr("Wähle zuerst eine Note für den Liedtext."));return}
                        root.slot=root.signed.slot
                    }
                    if(root.slot>=root.stateData.end)root.slot=Math.max(0,root.stateData.end-root.grain)
                    root.writing=false;root.rangeEnd=-1;root.warning=""
                    moved=""
                    kind=wanted
                    load()
                }
                onKindChanged: if(!kind){velinBridge.lift("",0,0,true);own=null}
                // Aus einem Stimmentext wird ein Systemtext und umgekehrt.
                property string moved: ""
                function turn(next) {
                    const kept=field.text
                    if(original && !moved)moved=kind
                    kind=next
                    load()
                    if(kept && !field.text)field.text=kept
                }
                function close() {
                    moved=""
                    kind=""
                    area.forceActiveFocus()
                }
                // Übernimmt den Inhalt. Liefert falsch, wenn er abgelehnt wurde.
                function store(text) {
                    if(text===original && !moved)return true
                    // Das erste Symbol eines Stücks bringt die letzte Schreibweise mit.
                    const usual=root.chordHabit, now=root.frame.page.chords
                    if(kind==="chord" && text && !root.hasChords && Object.keys(usual).some(k=>usual[k]!==now[k]))root.send(Object.assign({op:"chords"},usual))
                    if(kind!=="lyric" && !root.send({op:"text",kind:kind,staff:root.staff,slot:root.slot,text:text}))return false
                    if(kind==="lyric" && !root.send({op:"lyrics",staff:root.staff,voice:root.voice,slot:root.slot,verse:verse,text:text}))return false
                    // Ein umgewandelter Text verlässt seinen alten Platz.
                    const old=moved
                    moved=""
                    if(old && old!==kind)root.send({op:"text",kind:old,staff:root.staff,slot:root.slot,text:""})
                    const unknown=kind==="chord" ? (root.markAt("chord") || {}).unknown:""
                    if(unknown)root.warning=root.fill(qsTr("„%1“ ist kein bekannter Akkordzusatz. Das Symbol bleibt stehen und klingt nicht."),unknown)
                    else if(kind==="chord" && text)root.hearChord(root.markAt("chord"))
                    return true
                }
                // Eine Silbe endet mit Leerzeichen, Bindestrich oder Unterstrich.
                function sing() {
                    if(!/[ \-_\n]/.test(field.text))return
                    const text=/^[ \-_]$/.test(field.text) ? "_":field.text
                    if(!root.send({op:"lyrics",staff:root.staff,voice:root.voice,slot:root.slot,verse:verse,text:text}))return
                    const next=root.stateData.selection || {}
                    if(next.rest)root.warning=root.fill(qsTr("Ohne Note blieb: %1"),next.rest)
                    if(next.slot===null || next.slot===undefined){close();return}
                    root.slot=next.slot
                    root.keepVisible()
                    load()
                }
                function step(direction) {
                    if(!store(field.text))return
                    const bar=root.currentBar
                    if(kind==="lyric"){
                        const own=root.stateData.events.filter(e=>e.staff===root.staff && e.voice===root.voice && e.pitches.length && !e.held)
                        const next=direction>0 ? own.find(e=>e.slot>root.slot):own.filter(e=>e.slot<root.slot).pop()
                        if(next)root.slot=next.slot
                    } else {
                        const beat=root.whole/bar.denominator, at=root.slot-bar.start
                        const next=bar.start+(direction>0 ? Math.floor(at/beat)+1:Math.ceil(at/beat)-1)*beat
                        root.slot=Math.max(0,Math.min(root.stateData.end-beat,next))
                    }
                    root.keepVisible()
                    load()
                }
                Text {
                    x:2; y:-height-3; color:root.muted; font.pixelSize:11
                    text:textEntry.kinds[textEntry.kind]===undefined ? "":textEntry.kinds[textEntry.kind]+(textEntry.kind==="lyric" ? root.fill(qsTr("   ·   Strophe %1"),textEntry.verse):"")
                }
                // Auszeichnung der Auswahl, sonst der Stelle am Cursor.
                function mark(sign) { root.markUp(field,sign) }
                function symbol() {
                    const from=field.selectionStart, to=field.selectionEnd
                    picking=true
                    symbolPicker.show(function(name){
                        textEntry.picking=false
                        field.forceActiveFocus()
                        if(!name){field.select(from,to);return}
                        field.remove(from,to)
                        field.insert(from,"{"+name+"}")
                        field.cursorPosition=from+name.length+2
                    })
                }
                Rectangle {
                    objectName: "formatBar"
                    visible: textEntry.rich
                    width: formatRow.width+8; height: 32
                    x: Math.min(0,sheet.width-textEntry.x-width-8); y: textEntry.height+4
                    radius: 8; color: root.surface; border.color: root.separator
                    Row {
                        id: formatRow
                        x: 4; y: 2
                        Tool { objectName:"formatStaff"; height:28; text:qsTr("Stimmentext"); hint:qsTr("Nur für dieses Instrument und seinen Auszug (Tab)"); chosen:textEntry.kind!=="score"; onClicked:if(textEntry.kind==="score")textEntry.turn("text") }
                        Tool { objectName:"formatSystem"; height:28; text:qsTr("Systemtext"); hint:qsTr("Für alle: über der obersten Zeile und in jedem Auszug (Tab)"); chosen:textEntry.kind==="score"; onClicked:if(textEntry.kind!=="score")textEntry.turn("score") }
                        Tool { objectName:"formatItalic"; height:28; plan:["t18bi 6.6 18 K"]; text:"K"; hint:qsTr("Kursiv oder aufrecht (⌘I), auch *so*"); onClicked:textEntry.mark("*") }
                        Tool { objectName:"formatBold"; height:28; plan:["t18b 5.4 18 F"]; text:"F"; hint:qsTr("Fett (⌘B), auch **so**"); onClicked:textEntry.mark("**") }
                        Tool { objectName:"formatLined"; height:28; plan:["t16b 5.4 16 U", "s1.4 M5 19.6 L19 19.6"]; text:"U̲"; hint:qsTr("Unterstrichen (⌘U), auch __so__"); onClicked:textEntry.mark("__") }
                        Tool { objectName:"formatRaised"; height:28; plan:["t16bi 4 18 x", "t11b 13.6 11 2"]; text:"x²"; hint:qsTr("Hochgestellt (⌘.), auch ^so^"); onClicked:textEntry.mark("^") }
                        Tool { objectName:"formatSymbol"; height:28; plan:["g19 9 18 \ue1d5"]; text:"\ue1d5"; music:true; glyph:16; hint:qsTr("Musikzeichen einfügen (⌘J)"); onClicked:textEntry.symbol() }
                    }
                }
                TextEdit {
                    id: field
                    objectName: "textField"
                    x:7; y:3; width:parent.width-14
                    color:root.sheetInk; selectByMouse:true; textFormat:TextEdit.PlainText; font.family:"Source Serif 4"; font.pixelSize:Math.max(1,Math.round(textEntry.spot.size*sheet.unit))
                    font.italic:["text","expression"].includes(textEntry.kind); font.weight:["score","mark"].includes(textEntry.kind) ? Font.DemiBold:Font.Normal
                    Accessible.name:textEntry.kinds[textEntry.kind] || ""
                    onTextChanged: if(!textEntry.filling && textEntry.visible){root.warning="";if(textEntry.kind==="lyric")textEntry.sing()}
                    onActiveFocusChanged: if(!activeFocus && textEntry.visible && root.active && !textEntry.picking){if(textEntry.store(text))textEntry.kind=""}
                    Keys.onPressed: function(event) {
                        const free=["text","score","expression"]
                        const key=event.key
                        if(key===Qt.Key_Escape)textEntry.close()
                        else if(key===Qt.Key_Return || key===Qt.Key_Enter){
                            if(textEntry.rich && event.modifiers & Qt.ShiftModifier)return
                            if(textEntry.store(text))textEntry.close()
                        }
                        else if(textEntry.rich && event.modifiers===Qt.ControlModifier && [Qt.Key_I,Qt.Key_B,Qt.Key_U,Qt.Key_Period].includes(key))textEntry.mark({[Qt.Key_I]:"*",[Qt.Key_B]:"**",[Qt.Key_U]:"__",[Qt.Key_Period]:"^"}[key])
                        else if(textEntry.rich && event.modifiers===Qt.ControlModifier && key===Qt.Key_J)textEntry.symbol()
                        else if(key===Qt.Key_Space && ["chord","analysis"].includes(textEntry.kind))textEntry.step(1)
                        else if((key===Qt.Key_Tab || key===Qt.Key_Backtab) && free.includes(textEntry.kind)){
                            textEntry.turn(free[(free.indexOf(textEntry.kind)+1)%3])
                        }
                        else if(key===Qt.Key_Tab || key===Qt.Key_Backtab)textEntry.step(key===Qt.Key_Tab ? 1:-1)
                        else if(key===Qt.Key_Left && cursorPosition===0 && !selectedText)textEntry.step(-1)
                        else if(key===Qt.Key_Right && cursorPosition===length && !selectedText)textEntry.step(1)
                        else if(textEntry.kind==="lyric" && (key===Qt.Key_Up || key===Qt.Key_Down)){
                            if(!textEntry.store(text))return
                            textEntry.verse=Math.max(1,Math.min(9,textEntry.verse+(key===Qt.Key_Up ? -1:1)))
                            textEntry.load()
                        }
                        else return
                        event.accepted=true
                    }
                }
            }
            // Griff an der Ecke für Raum und Bildgröße.
            Rectangle {
                id: sizer
                objectName: "partSizer"
                property var from: null
                readonly property var own: root.partMark && ["frame","picture"].includes(root.partMark.kind) && (root.partMark.picture || root.partMark.frame!=="text") && !root.proof ? (root.partInfo.boxes || [])[0]:null
                visible: !!own && !framePanel.visible && !sheet.carry
                z: 4; width: 12; height: 12; radius: 3
                color: root.sheetPaper; border.color: root.sheetInk; border.width: 1.5
                x: own ? (own.box.x+own.box.width)*sheet.unit+sheet.pageLeft(own.page)-6+(from ? from.dx:0):0
                y: own ? sheet.pageTop(own.page)+(own.box.y+own.box.height)*sheet.unit-6+(from ? from.dy:0):0
                MouseArea {
                    anchors.fill: parent; anchors.margins: -5
                    cursorShape: Qt.SizeFDiagCursor; preventStealing: true
                    onPressed: function(mouse) { const at=mapToItem(sheet,mouse.x,mouse.y);sizer.from={x:at.x,y:at.y,dx:0,dy:0} }
                    onPositionChanged: function(mouse) { if(!sizer.from)return;const at=mapToItem(sheet,mouse.x,mouse.y);sizer.from=Object.assign({},sizer.from,{dx:at.x-sizer.from.x,dy:at.y-sizer.from.y}) }
                    onCanceled: sizer.from=null
                    onReleased: {
                        const by=sizer.from
                        sizer.from=null
                        if(by && Math.hypot(by.dx,by.dy)>2)root.still(()=>root.resizePart(by.dx/sheet.unit*300/28,by.dy/sheet.unit*300/28))
                    }
                }
            }
            // Rahmen des Ausschnitts. Ziehen daneben beginnt einen neuen.
            MouseArea {
                objectName: "snipField"
                anchors.fill: parent; visible: !!root.snip; z: 5
                cursorShape: Qt.CrossCursor; preventStealing: true
                property var from: null
                onPressed: function(mouse) { const page=sheet.pageOf(mouse.x,mouse.y);area.forceActiveFocus();from={page:page,x:(mouse.x-sheet.columnLeft(page))/sheet.unit,y:(mouse.y-sheet.pageTop(page))/sheet.unit} }
                onPositionChanged: function(mouse) {
                    if(!from)return
                    const x=(mouse.x-sheet.columnLeft(from.page))/sheet.unit, y=(mouse.y-sheet.pageTop(from.page))/sheet.unit
                    if(Math.hypot(x-from.x,y-from.y)*sheet.unit<6)return
                    root.snip={page:from.page,x:0,y:0,w:1,h:1}
                    root.setSnip(Math.min(x,from.x),Math.min(y,from.y),Math.abs(x-from.x),Math.abs(y-from.y))
                }
                onReleased: from=null
                onCanceled: from=null
            }
            Item {
                id: snipBox
                objectName: "snipBox"
                readonly property var own: root.snip || ({page:0,x:0,y:0,w:0,h:0})
                visible: !!root.snip; z: 6
                x: sheet.columnLeft(own.page)+own.x*sheet.unit; y: sheet.pageTop(own.page)+own.y*sheet.unit
                width: own.w*sheet.unit; height: own.h*sheet.unit
                Rectangle { anchors.fill: parent; anchors.margins: -2; color: Qt.alpha(root.sheetInk,0.04); border.color: root.sheetInk; border.width: 1.5 }
                MouseArea {
                    anchors.fill: parent; cursorShape: Qt.SizeAllCursor; preventStealing: true
                    property var from: null
                    onPressed: function(mouse) { const at=mapToItem(sheet,mouse.x,mouse.y);area.forceActiveFocus();from={x:at.x,y:at.y,own:root.snip} }
                    onPositionChanged: function(mouse) { if(!from)return;const at=mapToItem(sheet,mouse.x,mouse.y);root.setSnip(from.own.x+(at.x-from.x)/sheet.unit,from.own.y+(at.y-from.y)/sheet.unit,from.own.w,from.own.h) }
                    onReleased: from=null
                    onCanceled: from=null
                }
                Repeater {
                    model: [[0,0],[0.5,0],[1,0],[0,0.5],[1,0.5],[0,1],[0.5,1],[1,1]]
                    Rectangle {
                        id: snipGrip
                        required property var modelData
                        objectName: "snipGrip-"+modelData.join("-")
                        width: 10; height: 10; radius: 3; color: root.sheetPaper; border.color: root.sheetInk; border.width: 1.5
                        x: modelData[0]*snipBox.width-5; y: modelData[1]*snipBox.height-5
                        MouseArea {
                            anchors.fill: parent; anchors.margins: -5; preventStealing: true
                            cursorShape: snipGrip.modelData[0]===0.5 ? Qt.SizeVerCursor:snipGrip.modelData[1]===0.5 ? Qt.SizeHorCursor:snipGrip.modelData[0]===snipGrip.modelData[1] ? Qt.SizeFDiagCursor:Qt.SizeBDiagCursor
                            property var from: null
                            onPressed: function(mouse) { const at=mapToItem(sheet,mouse.x,mouse.y);from={x:at.x,y:at.y,own:root.snip} }
                            onPositionChanged: function(mouse) {
                                if(!from)return
                                const at=mapToItem(sheet,mouse.x,mouse.y), o=from.own, dx=(at.x-from.x)/sheet.unit, dy=(at.y-from.y)/sheet.unit, g=snipGrip.modelData
                                const x0=o.x+(g[0]===0 ? dx:0), x1=o.x+o.w+(g[0]===1 ? dx:0), y0=o.y+(g[1]===0 ? dy:0), y1=o.y+o.h+(g[1]===1 ? dy:0)
                                root.setSnip(Math.min(x0,x1),Math.min(y0,y1),Math.abs(x1-x0),Math.abs(y1-y0))
                            }
                            onReleased: from=null
                            onCanceled: from=null
                        }
                    }
                }
            }
            // Rechtsklick wählt, was darunter liegt, und bietet das Übliche an.
            TapHandler {
                objectName: "contextTap"
                acceptedButtons: Qt.RightButton
                onTapped: point => sheet.offer(point.position.x,point.position.y)
            }
            List {
                id: contextMenu
                objectName: "contextMenu"
                Command { sign:"cut"; text:qsTr("Ausschneiden")+"     "+velinBridge.keyLabel("Ctrl+X"); enabled:!root.chosenPart; onTriggered:root.cutNotes() }
                Command { sign:"copy"; text:qsTr("Kopieren")+"     "+velinBridge.keyLabel("Ctrl+C"); onTriggered:root.copyNotes() }
                Command { sign:"paste"; text:qsTr("Einsetzen")+"     "+velinBridge.keyLabel("Ctrl+V"); enabled:!!root.stateData.clip; onTriggered:root.pasteNotes(0) }
                Command { sign:"duplicate"; text:qsTr("Duplizieren")+"     "+velinBridge.keyLabel("Ctrl+D"); enabled:!root.chosenPart; onTriggered:root.doubleUp(false) }
                Command { sign:"duplicateAll"; text:qsTr("Mit allen Zeichen duplizieren")+"     "+velinBridge.keyLabel("Ctrl+Shift+D"); enabled:!root.chosenPart; onTriggered:root.doubleUp(true) }
                Command { sign:"flip"; text:qsTr("Umkehren")+"     X"; enabled:!root.chosenPart || !!root.turnOf(root.chosenPart); onTriggered:root.flipOver() }
                Command { sign:"trash"; text:qsTr("Löschen"); onTriggered:root.chosenPart ? root.discardPart():root.erase() }
                Gap {}
                Command { sign:"properties"; text:qsTr("Eigenschaften"); onTriggered:root.propertiesOpen=true }
                Command { sign:"command"; text:qsTr("Zeichen oder Befehl …     /"); onTriggered:commands.open() }
                Command { sign:"page"; text:qsTr("Layout bearbeiten …     /layout"); onTriggered:root.openLayout() }
            }
            // Rechtsklick auf freien Raum der Seite.
            List {
                id: pageMenu
                objectName: "pageMenu"
                Command { objectName:"layoutItem"; sign:"page"; text:qsTr("Layout bearbeiten …     /layout"); onTriggered:root.openLayout() }
                Command { text:qsTr("Seite einrichten …"); onTriggered:pageDialog.open() }
                Gap {}
                Command { objectName:"lessItem"; text:qsTr("Eine Seite sparen     /seite sparen"); enabled:root.pages>1; onTriggered:root.saveSheets(false) }
                Command { objectName:"evenItem"; text:qsTr("Takte gleichmäßig verteilen"); checkable:true; checked:root.sheetPage.balance===1; onTriggered:root.send({op:"paging",balance:root.sheetPage.balance ? 0:1}) }
                Command { objectName:"allItem"; text:qsTr("Dieses Layout für alle Stimmen"); onTriggered:root.layoutForAll() }
                Gap {}
                Command { sign:"paste"; text:qsTr("Einsetzen")+"     "+velinBridge.keyLabel("Ctrl+V"); enabled:!!root.stateData.clip && !root.nothing; onTriggered:root.pasteNotes(0) }
                Command { text:qsTr("Alle Umbrüche freigeben"); onTriggered:root.send({op:"lock",on:false}) }
                Command { sign:"filter"; text:qsTr("Satzbild bereinigen …     /bereinigen"); onTriggered:cleanPanel.open() }
            }
            List {
                id: wallMenu
                objectName: "wallMenu"
                Repeater {
                    model: root.barlines
                    Command { required property var modelData; text:modelData[0]; onTriggered:root.barline(modelData[1]) }
                }
                Gap {}
                Command { text:qsTr("Wiederholung beginnt hier"); onTriggered:root.form("open") }
                Command { text:qsTr("Wiederholung endet hier"); onTriggered:root.form("close") }
                Command { text:qsTr("Ende und Anfang"); onTriggered:root.form("both") }
                Gap {}
                Command { sign:"reset"; text:qsTr("Zurücksetzen     ⌫"); onTriggered:root.clearWall(root.wallBar(root.chosenPart)) }
            }
            MouseArea {
                id: pointer
                anchors.fill: parent; hoverEnabled: true
                // Ende der gewählten Gabel unter dem Zeiger.
                property string tip: ""
                cursorShape: hopLine.shown ? Qt.PointingHandCursor:root.soloKey || sheet.band ? Qt.CrossCursor:tip || grip && grip.pull ? Qt.SizeHorCursor:sheet.drop || sheet.climb ? Qt.ClosedHandCursor:root.writing ? Qt.CrossCursor : Qt.ArrowCursor
                property var grip: null
                property bool dragged: false
                // Teil, auf den zuletzt gedrückt wurde.
                property string held: ""
                // Neben allem gedrückt: Die nächste Note klingt erst beim Klick.
                property bool beside: false
                // S mitten im Ziehen macht aus der Auswahl ein Solo.
                function redden() {
                    if(!grip || !grip.band)return false
                    if(grip.solo)return true
                    grip.solo=true
                    root.soloKey=true;root.soloUsed=true
                    const own=sheet.band
                    if(own){
                        root.picked=sheet.bandHeld
                        sheet.band=Object.assign({},own,{solo:true,lines:sheet.linesIn(own)})
                    }
                    return true
                }
                // Am Rand des Fensters rollt das Blatt unter dem Rechteck weiter.
                Timer {
                    interval: 16; repeat: true; running: !!sheet.band
                    onTriggered: {
                        const at=pointer.mapToItem(area,pointer.mouseX,pointer.mouseY), edge=28
                        const by=(v,size)=>v<edge ? Math.min(18,(edge-v)/3):v>size-edge ? -Math.min(18,(v-size+edge)/3):0
                        const dx=by(at.x,area.width), dy=by(at.y,area.height)
                        if(!dx && !dy)return
                        area.push(dx,dy)
                        const now=pointer.mapFromItem(area,at.x,at.y)
                        sheet.stretch(now.x,now.y)
                    }
                }
                preventStealing: grip!==null
                onPressed: function(mouse) {
                    dragged=false
                    grip=null
                    held=""
                    beside=false
                    if(root.proof)return
                    root.meddle()
                    if(root.soloKey){root.soloUsed=true;grip={band:true,solo:true,x:mouse.x,y:mouse.y};return}
                    if(root.writing){
                        // Eine vorhandene Note lässt sich auch beim Schreiben greifen.
                        const spot=sheet.hit(mouse.x,mouse.y), own=spot && !spot.string && root.entry!=="replace" ? root.eventAt(spot.staff,spot.voice,spot.slot):null
                        if(own && own.pitches.includes(spot.pitch) && mouse.modifiers===Qt.NoModifier)
                            grip={x:mouse.x,y:mouse.y,staff:spot.staff,voice:spot.voice,slot:spot.slot,first:spot.slot,last:spot.slot,pitch:spot.pitch,head:spot.head,many:false,sounds:true,middle:sheet.yPos(spot.slot,spot.staff)*sheet.unit}
                        return
                    }
                    if(mouse.modifiers===Qt.AltModifier){
                        // Mit ⌥ kommt bei jedem Klick das nächste Element an der Reihe.
                        // Auf einem Ton eines Akkords wählt er dagegen genau diesen dazu.
                        const spot=sheet.hit(mouse.x,mouse.y), chord=spot && root.eventAt(spot.staff,spot.voice,spot.slot)
                        if(chord && chord.pitches.length>1 && chord.pitches.includes(spot.pitch))return
                        const names=sheet.partsAt(mouse.x,mouse.y)
                        if(!names.length)return
                        held=names[(names.indexOf(root.chosenPart)+1)%names.length]
                        root.choosePart(held)
                        root.warning=names.length>1 ? root.fill(qsTr("%1   ·   %2 von %3 an dieser Stelle"),root.partName,(names.indexOf(held)+1),names.length):""
                        return
                    }
                    const wedge=root.partMark && root.spanOps[root.partMark.kind] ? root.partMark:null
                    const side=wedge && mouse.modifiers===Qt.NoModifier ? sheet.tipNear(mouse.x,mouse.y,wedge.id):""
                    if(side){
                        held=root.chosenPart
                        area.forceActiveFocus()
                        grip={pull:true,op:root.spanOps[wedge.kind],id:wedge.id,side:side,line:wedge.all ? -1:wedge.staff,at:side==="start" ? wedge.slot:wedge.end,x:mouse.x,y:mouse.y}
                        return
                    }
                    const small=sheet.smallNear(mouse.x,mouse.y)
                    if(small.grace && (mouse.modifiers===Qt.NoModifier || mouse.modifiers===Qt.ControlModifier)){
                        const g=small.grace, name=["grace",g.staff,g.voice,g.slot,g.side,g.note,g.head].join("/")
                        area.forceActiveFocus()
                        held=name
                        if(mouse.modifiers===Qt.ControlModifier){root.pick(name);return}
                        root.warning=""
                        if(!root.picked.includes(name)){
                            root.chosenPart="";root.rangeEnd=-1
                            root.staff=g.staff;root.voice=g.voice;root.slot=g.slot
                            root.block=null
                            root.picked=[name]
                        }
                        root.hearGrace(g)
                        grip={x:mouse.x,y:mouse.y,grace:g,staff:g.staff,voice:g.voice,slot:g.slot,first:g.slot,last:g.slot,pitch:0,head:-1,many:true,sounds:true,middle:sheet.yPos(g.slot,g.staff)*sheet.unit}
                        return
                    }
                    // Ein Kopf unter dem Zeiger geht vor, was ihn nur umgibt.
                    const part=small.rest || sheet.headNear(mouse.x,mouse.y,0) ? {}:sheet.partAt(mouse.x,mouse.y)
                    if(mouse.modifiers===Qt.ControlModifier && part.name && /^(mark|sign)\//.test(part.name)){
                        held=part.name
                        area.forceActiveFocus()
                        root.pick(held)
                        return
                    }
                    if(mouse.modifiers!==Qt.NoModifier){
                        // Mit ⇧ oder ⌘ kommt zur Auswahl dazu, was das Rechteck trifft.
                        if((mouse.modifiers===Qt.ShiftModifier || mouse.modifiers===Qt.ControlModifier) && !part.name && !small.rest && !small.any)grip={band:true,adds:true,x:mouse.x,y:mouse.y}
                        return
                    }
                    if(part.name){
                        const page=sheet.pageOf(mouse.x,mouse.y)
                        area.forceActiveFocus()
                        held=part.name
                        root.choosePart(part.name)
                        root.hearChord(root.partMark)
                        // Solche Zeichen setzt der Notensatz an ihre Note.
                        if(root.signChosen)return
                        const own=part.boxes.find(b=>b.page===page) || part.boxes[0]
                        const mark=root.partMark, at=mark && root.spanOps[mark.kind] ? sheet.tipNear(mouse.x,mouse.y,mark.id):""
                        if(at){
                            grip={pull:true,op:root.spanOps[mark.kind],id:mark.id,side:at,line:mark.all ? -1:mark.staff,at:at==="start" ? mark.slot:mark.end,x:mouse.x,y:mouse.y}
                            return
                        }
                        grip={part:part,box:own.box,page:own.page,levels:sheet.levels(part.name),x:mouse.x,y:mouse.y}
                        // Eine Dynamik am Rand einer Gabel zieht seitwärts deren Ende mit.
                        if(mark && mark.kind==="dynamic" && root.stateData.marks.some(m=>m.kind==="hairpin" && m.staff===mark.staff && (m.slot===mark.slot || m.end===mark.slot)))
                            grip.edge={op:"dynamic",id:mark.id,side:"",line:mark.staff,at:mark.slot}
                        // Ebenso ein „a tempo“ am Ende eines Verlaufs.
                        const run=mark && mark.kind==="tempo" && mark.value==="a tempo" ? root.stateData.marks.find(m=>m.kind==="gradual" && m.end===mark.slot):null
                        if(run)grip.edge={op:"gradual",id:run.id,side:"end",line:-1,at:run.end}
                        return
                    }
                    if(!small.rest && !small.any && !sheet.headNear(mouse.x,mouse.y,3)){
                        beside=true
                        grip={band:true,x:mouse.x,y:mouse.y}
                        return
                    }
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if(!pos)return
                    if(small.rest){
                        const r=small.rest, inside=root.picked.length>1 && root.picked.includes(root.restName(...r))
                        grip=inside ? null:{x:mouse.x,y:mouse.y,rest:r,staff:r[0],voice:r[1],slot:r[2],first:r[2],last:r[2],pitch:pos.pitch,head:-1,many:false,sounds:false,middle:sheet.yPos(r[2],r[0])*sheet.unit}
                        return
                    }
                    if(!root.eventAt(pos.staff,pos.voice,pos.slot))return
                    root.hearAt(pos)
                    const inside=pos.staff===root.staff && pos.voice===root.voice && root.rangeEnd>root.slot && pos.slot>=root.slot && pos.slot<=root.rangeEnd
                    const own=root.eventAt(pos.staff,pos.voice,pos.slot), spot=["note",pos.staff,pos.voice,pos.slot].join("/")
                    const chosen=root.block ? root.chosenNotes.some(c=>c[0]===pos.staff && c[1]===pos.voice && pos.slot>=c[2] && pos.slot<c[3]):root.picked.some(n=>n.split("/").slice(0,4).join("/")===spot)
                    grip={x:mouse.x,y:mouse.y,staff:pos.staff,voice:pos.voice,slot:pos.slot,first:inside ? root.slot:pos.slot,last:inside ? root.rangeEnd:pos.slot,pitch:pos.pitch,head:pos.head,
                        many:chosen,sounds:own.pitches.length>0,middle:(sheet.yPos(pos.slot,pos.staff)+0)*sheet.unit}
                }
                onPositionChanged: function(mouse) {
                    if(root.writing)sheet.ghost=pressed && dragged ? null:sheet.hit(mouse.x,mouse.y)
                    if(!pressed){
                        tip=root.partMark && root.spanOps[root.partMark.kind] ? sheet.tipNear(mouse.x,mouse.y,root.partMark.id):""
                        if(root.offered)root.leaveOffer(mouse.x,mouse.y)
                    }
                    if(!pressed || !grip)return
                    if(grip.edge && !dragged && Math.abs(mouse.x-grip.x)>=4 && Math.abs(mouse.x-grip.x)>Math.abs(mouse.y-grip.y)){
                        const x=grip.x, y=grip.y
                        grip=Object.assign({pull:true,x:x,y:y},grip.edge)
                    }
                    if(grip.pull){
                        if(!dragged && Math.abs(mouse.x-grip.x)<3)return
                        dragged=true
                        // Erst ein deutlicher Weg nach oben oder unten wechselt das System.
                        root.pull(grip,mouse.x,Math.abs(mouse.y-grip.y)<60*sheet.unit ? grip.y:mouse.y)
                        return
                    }
                    if(grip.part){
                        let dx=mouse.x-grip.x, dy=mouse.y-grip.y
                        if(!dragged && Math.hypot(dx,dy)<4)return
                        dragged=true
                        if(mouse.modifiers & Qt.ShiftModifier){if(Math.abs(dx)>Math.abs(dy))dy=0;else dx=0}
                        // Ein Taktstrich wandert nur zwischen seinen Nachbarn.
                        if(root.wallChosen){
                            const bars=root.stateData.bars, bar=root.wallBar(grip.part.name), own=bars[bar], next=bars[bar+1], free=own && next && next.row===own.row
                            sheet.carry={x:free ? Math.max(own.origin+30-own.right,Math.min(next.right-30-own.right,dx/sheet.unit)):0,y:0}
                        }
                        else sheet.carry=sheet.settle(grip,dx/sheet.unit,dy/sheet.unit,mouse.modifiers & Qt.ControlModifier)
                        velinBridge.lift(grip.part.name,sheet.carry.x,sheet.carry.y,true)
                        return
                    }
                    if(grip.band){
                        if(!dragged){
                            if(Math.hypot(mouse.x-grip.x,mouse.y-grip.y)<5)return
                            dragged=true
                            area.forceActiveFocus()
                            root.warning=""
                            if(!grip.solo){
                                // Was schon einzeln gewählt war, bleibt mit ⇧ dabei.
                                const one=grip.adds && !root.picked.length && !root.block && root.selected && !root.chosenPart ? [root.noteName(root.staff,root.voice,root.slot,root.chosenHead)]:[]
                                sheet.bandHeld=grip.adds ? (root.picked.length ? root.picked:one):[]
                                root.chosenPart="";root.rangeEnd=-1;root.block=null;root.picked=sheet.bandHeld
                            }
                            sheet.band={from:{x:grip.x,y:grip.y},x:grip.x,y:grip.y,width:0,height:0,solo:!!grip.solo,lines:[]}
                        }
                        sheet.stretch(Math.max(0,Math.min(sheet.width,mouse.x)),Math.max(0,Math.min(sheet.height,mouse.y)))
                        return
                    }
                    let dx=mouse.x-grip.x, dy=mouse.y-grip.y
                    if(root.writing)dx=0
                    if(!dragged && Math.hypot(dx,dy)<6)return
                    if(!dragged){
                        dragged=true
                        root.warning=""
                        // Ein Griff neben der Auswahl nimmt den Ton unter dem Zeiger.
                        if(root.writing){
                            root.staff=grip.staff;root.voice=grip.voice;root.step=grip.pitch;root.headAt=grip.head
                            root.placed={staff:grip.staff,voice:grip.voice,slot:grip.slot,next:root.slot,chord:false}
                        } else if(!grip.many){
                            root.chosenPart="";root.release()
                            if(grip.first===grip.last)root.rangeEnd=-1
                            root.staff=grip.staff;root.voice=grip.voice;root.slot=grip.first;root.step=grip.pitch;root.headAt=grip.head;root.idle=false
                            root.rangeEnd=grip.last>grip.first ? grip.last:-1
                        }
                        if(grip.rest){root.seekRest();grip.long=root.eventAt(grip.staff,grip.voice,grip.slot) || root.silence}
                    }
                    if(grip.rest){dragRest(dx,dy);return}
                    if(grip.grace){dragGrace(dx,dy);return}
                    // Mit ⇧ bleibt es bei der stärkeren Richtung.
                    if(mouse.modifiers & Qt.ShiftModifier){if(Math.abs(dx)>Math.abs(dy))dy=0;else dx=0}
                    drag(dx,dy)
                }
                // Eine Pause steigt in Linienabständen und wandert zu einem Einsatz.
                function dragRest(dx,dy) {
                    if(!grip.long || grip.long.full){root.fail(qsTr("Eine Pause für den ganzen Takt bleibt in der Mitte."));return}
                    if(Math.abs(dx)>14*sheet.unit){
                        const pos=sheet.spotAt(grip.x+dx,grip.middle,true)
                        const at=pos ? pos.slot:grip.slot
                        if(grip.rises){root.send({op:"live",change:null});grip.rises=0}
                        sheet.drop=pos && at!==grip.slot ? {staff:grip.staff,first:at,last:at}:null
                        root.warning=sheet.drop ? root.barTitle(root.barOf(at)):""
                        return
                    }
                    sheet.drop=null
                    const by=Math.round(-dy/sheet.unit*3/28)
                    if(by===(grip.rises || 0))return
                    const done=root.send({op:"live",fresh:!grip.rises,change:!by ? null:{op:"rest",staff:grip.staff,voice:grip.voice,slot:grip.slot,length:grip.rest[3],dotted:grip.rest[4],by:by}})
                    if(done)grip.rises=by
                    Qt.callLater(root.seekRest)
                }
                // Ein Vorschlag folgt in Stufen oder springt zu einer anderen Note.
                function dragGrace(dx,dy) {
                    if(Math.abs(dx)>18*sheet.unit){
                        const pos=sheet.spotAt(grip.x+dx,grip.middle,true), own=pos ? root.eventAt(grip.staff,grip.voice,pos.slot):null
                        if(grip.lift)root.liftTo(grip.lift,0)
                        grip.lift=null
                        sheet.climb=0
                        sheet.drop=own && own.pitches.length && pos.slot!==grip.slot && root.picked.length===1 ? {staff:grip.staff,first:pos.slot,last:pos.slot}:null
                        return
                    }
                    sheet.drop=null
                    if(!grip.lift)grip.lift=root.lifting()
                    sheet.climb=Math.round(-dy/sheet.unit*3/14/root.ruleOf(grip.staff,root.barOf(grip.slot)).gap)
                    if(grip.lift && root.liftTo(grip.lift,sheet.climb)===false)sheet.climb=grip.lift.at
                }
                // Hoch und runter ändert die Stufe, seitwärts den Zeitpunkt. Erst
                // zwischen den Linien einer anderen Zeile zieht die Note dorthin um.
                function drag(dx,dy) {
                    if(!grip.lift && grip.sounds)grip.lift=root.lifting()
                    // Zahlen einer Tabulatur wechseln die Saite oder die Zeit.
                    const strings=!!grip.lift && grip.lift.strings
                    if(strings){if(Math.abs(dx)>Math.abs(dy))dy=0;else dx=0}
                    const x=grip.x+dx, y=grip.y+dy, over=sheet.hit(x,y)
                    const other=over && over.staff!==grip.staff && Math.abs(y/sheet.unit-sheet.yPos(over.slot,over.staff))<24
                    const line=other ? over.staff:grip.staff
                    const pos=other ? over:sheet.hit(x,grip.middle)
                    const far=other || Math.abs(dx)>14*sheet.unit
                    const first=pos && far && !grip.many ? pos.slot-grip.slot+grip.first:grip.first
                    const fits=first>=0 && first+grip.last-grip.first<root.stateData.end
                    const moves=fits && (line!==grip.staff || first!==grip.first)
                    sheet.climb=other || !grip.sounds ? 0:Math.round(-dy/sheet.unit*3/(strings ? 28:14)/root.ruleOf(grip.staff,root.barOf(grip.slot)).gap)
                    sheet.drop=moves ? {staff:line,first:first,last:first+grip.last-grip.first}:null
                    const same=moves && root.rowOf(first)===root.rowOf(grip.first)
                    // Die Noten selbst wandern schon mit, samt Hals und Balken.
                    let missed=""
                    if(grip.lift && root.liftTo(grip.lift,sheet.climb)===false){sheet.climb=grip.lift.at;missed=root.warning || grip.lift.why || "";grip.lift.why=missed}
                    root.drag=Qt.point(same ? sheet.xPos(first)-sheet.xPos(grip.first):0,0)
                    const own=root.selected, tone=own && root.chosenPitch!==null && !grip.many && grip.first===grip.last ? root.chosenPitch:null
                    const place=moves ? root.barTitle(root.barOf(first)):""
                    if(strings && !moves){
                        const at=root.chosenPlace
                        root.warning=missed || (sheet.climb && at && grip.lift.list.length===1 && grip.lift.pitch!==null ? root.fill(qsTr("Saite %1, Bund %2, derselbe Ton"),at[0],at[1]):"")
                        return
                    }
                    root.warning=[tone!==null && sheet.climb ? root.letters[(tone%7+7)%7]+(4+Math.floor(tone/7)):sheet.climb ? (sheet.climb>0 ? "+":"−")+Math.abs(sheet.climb)+(Math.abs(sheet.climb)===1 ? qsTr(" Stufe"):qsTr(" Stufen")):"",place].filter(t=>t).join("   ·   ")
                }
                onReleased: mouse=>{if(dragged)root.still(()=>letDown(mouse));else letDown(mouse)}
                function letDown(mouse) {
                    const drop=sheet.drop, from=grip, climb=sheet.climb
                    const carry=sheet.carry
                    sheet.drop=null
                    sheet.climb=0
                    sheet.carry=null
                    root.drag=Qt.point(0,0)
                    grip=null
                    if(from && from.band){
                        const band=sheet.band
                        sheet.band=null
                        if(!band)return
                        if(from.solo){
                            // Das Rechteck bleibt stehen, bis S erneut leuchtet.
                            torchDelay.stop()
                            root.torchReady=false
                            if((band.lines || []).length)root.hearOnly(band.lines)
                            return
                        }
                        const notes=root.picked.filter(n=>/^(note|rest)\//.test(n)).map(n=>n.split("/"))
                        // Ein Rechteck um nichts löst die Auswahl.
                        if(!root.picked.length && !from.adds)root.idle=true
                        if(notes.length){
                            root.idle=false
                            // Die Marke steht bei der ersten Note, die Auswahl bleibt.
                            const names=root.picked, first=notes[0].slice(1).map(Number)
                            root.staff=first[0];root.voice=first[1];root.slot=first[2]
                            if(names.length===1 && notes[0][0]==="rest")root.release()
                            else root.picked=names
                        }
                        const n=root.picked.length
                        root.warning=n>1 ? root.fill(qsTr("%1 gewählt   ·   ⌘C kopieren   ·   ⌘D duplizieren   ·   ⌫ entfernen"),n):""
                        Qt.callLater(root.followValue)
                        return
                    }
                    if(from && from.rest){
                        if(drop)root.moveRest({target:drop.first})
                        Qt.callLater(root.followValue)
                        return
                    }
                    if(from && from.grace){
                        if(drop && root.send(Object.assign({op:"grace",target:drop.first},from.grace))){
                            const e=root.eventAt(from.staff,from.voice,drop.first), n=(e && e.grace || []).filter(g=>g[0]===from.grace.side).length
                            root.slot=drop.first
                            root.picked=[["grace",from.staff,from.voice,drop.first,from.grace.side,n-1,from.grace.head].join("/")]
                        }
                        return
                    }
                    if(from && from.pull){
                        if(from.side)root.showOffer(from.id)
                        return
                    }
                    if(from && from.part){
                        if(!carry)return
                        velinBridge.lift("",0,0,true)
                        root.placePart(from.part.name,from.part.x+carry.x,from.part.y+carry.y)
                        return
                    }
                    if(!dragged || !from)return
                    root.warning=""
                    if(!drop){
                        if(climb && mouse.modifiers & Qt.AltModifier && !root.writing && !(from.lift && from.lift.strings)){root.liftTo(from.lift,0);root.partNote(climb)}
                        return
                    }
                    if(climb)root.liftTo(from.lift,0)
                    if(!climb){root.shiftNotes({to:drop.staff,target:drop.first});return}
                    root.shiftNotes({to:drop.staff,target:drop.first},climb)
                }
                onCanceled: {sheet.band=null;if(grip && grip.lift)root.liftTo(grip.lift,0);if(sheet.carry)velinBridge.lift("",0,0,true);sheet.carry=null;sheet.drop=null;sheet.climb=0;root.drag=Qt.point(0,0);grip=null}
                Connections {
                    target: root
                    function onLengthChanged() { sheet.ghost=null }
                    function onWritingChanged() { sheet.ghost=null }
                }
                onExited: sheet.ghost=null
                /// Wohin ein Klick beim Abspielen springt, sonst nichts.
                function hopsAt(mouse) {
                    return root.afloat && !root.writing && !root.soloKey && mouse.modifiers===Qt.NoModifier ? sheet.freeAt(mouse.x,mouse.y):null
                }
                onDoubleClicked: function(mouse) {
                    // Der erste Klick springt schon.
                    if(hopsAt(mouse))return
                    if(held){root.editPart(held);return}
                    // Schnelle Klicks mit einer Taste wählen weiter einzeln aus.
                    if(!root.proof && mouse.modifiers!==Qt.NoModifier){mouse.accepted=false;return}
                    if(!root.proof){
                        const page=sheet.pageOf(mouse.x,mouse.y)
                        const x=(mouse.x-sheet.pageLeft(page))/sheet.unit, y=(mouse.y-sheet.pageTop(page))/sheet.unit
                        const row=root.rowNear(page,y), place=root.placeOf(row)
                        const bar=row>=0 ? root.stateData.bars[root.systems[row]]:null
                        if(bar && x>=root.frame.left[row>0 && !bar.fresh ? 1:0]+(bar.gap || 0)+34 && y>place.top-28 && y<place.top+place.height+28 && x<bar.left-4){
                            root.slot=bar.start
                            if(bar.changed && Math.abs(x-bar.meter_x)<18)root.editMeter("")
                            else root.editKey("")
                            return
                        }
                        // Ein Pausenblock zeigt seine Takte, bis die Auswahl weiterzieht.
                        const at=sheet.hit(mouse.x,mouse.y)
                        if(at && root.stateData.bars[root.barOf(at.slot)].block!==undefined){
                            root.unfold({bar:root.barOf(at.slot)})
                            return
                        }
                        if(at && root.afloat && !root.writing){root.hopTo(at.slot,at.staff);return}
                        // Ein Klick wählt einen Ton, der zweite den ganzen Akkord.
                        const own=at ? root.eventAt(at.staff,at.voice,at.slot):null
                        if(own && own.pitches.length>1 && !root.writing){root.pickChord();return}
                        mouse.accepted=false;return
                    }
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if(pos){root.staff=pos.staff;root.voice=pos.voice;root.slot=pos.slot;root.step=pos.pitch;root.viewMode=0}
                }
                onClicked: function(mouse) {
                    area.forceActiveFocus()
                    if(root.proof || dragged)return
                    const free=hopsAt(mouse)
                    if(free){root.hopTo(free.slot,free.line);return}
                    // Ein Klick neben die Solo-Zeilen macht alles wieder hörbar.
                    if(root.solo.length){
                        const line=sheet.linesIn({x:mouse.x,y:mouse.y-20*sheet.unit,width:1,height:40*sheet.unit})
                        if(line.length && !line.some(l=>root.solo.includes(l)))root.hearOnly([])
                    }
                    if(held)return
                    root.chosenPart=""
                    if(mouse.y/sheet.unit<145 && mouse.x<sheet.pageWidth && !root.writing){
                        if(!root.stateData.author && mouse.x/sheet.unit>root.sheetPage.right-220)inlineEdit.show("author")
                        else if(mouse.modifiers===Qt.NoModifier)root.letGo()
                        return
                    }
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if(!pos){
                        if(!root.writing && mouse.modifiers===Qt.NoModifier)root.letGo()
                        return
                    }
                    // In der Pause gilt die gewählte Note als neuer Beginn. Beim
                    // Spielen wählt ein Klick nur, ein Doppelklick springt hin.
                    if(root.playing && !root.afloat)root.stopPlayback()
                    if(pos.string){root.stringAt=pos.string;root.fretted=null}
                    if(!root.writing && sheet.bare(mouse.x,mouse.y,pos)){
                        // Neben den Noten gilt der Klick dem ganzen Takt, außerhalb
                        // der Linien löst er die Auswahl.
                        const own=sheet.onStaff(mouse.y,pos), bar=root.stateData.bars[root.barOf(pos.slot)]
                        if(mouse.modifiers & (Qt.ControlModifier | Qt.AltModifier))return
                        if(mouse.modifiers & Qt.ShiftModifier && !root.nothing){
                            const r=root.region()
                            if(own)root.blockTo(pos.staff,Math.min(r.slot,bar.start),Math.max(r.end,bar.start+bar.ticks))
                            return
                        }
                        if(own){root.takeBar(pos);return}
                        root.staff=pos.staff;root.voice=pos.voice;root.slot=pos.slot;root.step=pos.pitch;root.headAt=-1
                        root.letGo()
                        return
                    }
                    if(root.writing && pos.string){root.staff=pos.staff;root.slot=pos.slot}
                    else if(root.writing && !root.rest && mouse.modifiers & Qt.ShiftModifier && (root.eventAt(pos.staff,pos.voice,pos.slot) || {pitches:[]}).pitches.includes(pos.pitch)){
                        root.staff=pos.staff;root.voice=pos.voice;root.step=pos.pitch
                        root.placed={staff:pos.staff,voice:pos.voice,slot:pos.slot,next:root.slot,chord:false}
                        root.unison()
                    }
                    else if (root.writing) root.writeAt(pos.staff,pos.slot,pos.pitch,root.rest,true)
                    else if((mouse.modifiers & (Qt.ControlModifier | Qt.AltModifier)) && root.eventAt(pos.staff,pos.voice,pos.slot)){root.pickHead(pos,false);root.hearAt(pos)}
                    else if((mouse.modifiers & Qt.ShiftModifier) && !root.block && root.rangeEnd<=root.slot && root.chosenHead>=0 && pos.head>=0 && pos.staff===root.staff && pos.voice===root.voice && pos.slot===root.slot && root.selected.pitches.length>1){root.pickHead(pos,true);root.hearAt(pos)}
                    else if((mouse.modifiers & Qt.ShiftModifier) && !root.nothing && (root.block || root.staff!==pos.staff)){
                        // Ganze Takte bleiben ganz, wenn die Auswahl nach vorn wächst.
                        const b=root.block, bars=b && b.slot===root.slot && pos.slot<b.slot && root.barStart(root.barOf(b.slot))===b.slot && root.barStart(root.barOf(b.end-1)+1)===b.end
                        const end=Math.max(pos.slot+root.spanAt(pos.staff,pos.voice,pos.slot),bars ? b.end:root.slot+root.spanAt(root.staff,root.voice,root.slot))
                        root.blockTo(pos.staff,Math.min(root.slot,pos.slot),Math.min(root.stateData.end,end))
                    }
                    else if((mouse.modifiers & Qt.ShiftModifier) && !root.nothing && root.slot<root.stateData.end)root.reachTo(pos)
                    else {root.rangeEnd=-1;root.release();root.staff=pos.staff;root.voice=pos.voice;root.slot=pos.slot;root.step=pos.pitch;root.headAt=pos.head;root.warning="";root.idle=false;Qt.callLater(root.followValue,!!pos.rest);if(beside)root.hearAt(pos)}
                }
            }
        }
    }
    Item {
        id: hopLayer
        objectName: "hopLayer"
        x: area.x; y: area.y; width: area.width; height: area.height; clip: true
        // Mitte einer Zeile an einer Stelle des Blattes.
        function middle(slot,line) { return sheet.mapToItem(hopLayer,(sheet.xPos(slot)+5)*sheet.unit,sheet.yPos(slot,line)*sheet.unit) }
        FrameAnimation {
            // Gerechnet wird nur, solange Musik läuft.
            running: root.afloat || hopLine.visible || hopMark.visible
            onTriggered: {
                hopLine.follow(Math.min(0.05,frameTime))
                const own=root.hopping
                if(own)hopMark.seat(hopLayer.middle(own.to,own.line),Math.min(0.05,frameTime))
            }
        }
        // Ein kleiner Strich in der Zeile unter dem Zeiger, dort springt ein Klick hin.
        Rectangle {
            id: hopLine
            objectName: "hopLine"
            property bool shown: false
            property var spot: null
            property real seenX: -1
            property real seenY: -1
            property var seenState: null
            width: 3; radius: 1.5; antialiasing: true
            height: Math.max(12,46*sheet.unit)
            color: root.sheetInk
            visible: opacity>0
            opacity: shown ? 0.42:0
            Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(170); easing.type: Easing.OutCubic } }
            // Weich hinter dem Zeiger her, in der Höhe auf die Mitte der Zeile.
            function follow(time) {
                const may=root.afloat && !root.writing && !root.soloKey && !sheet.band && !pointer.dragged && pointer.containsMouse
                if(!may)spot=null
                else if(pointer.mouseX!==seenX || pointer.mouseY!==seenY || seenState!==root.stateData || !spot){
                    seenX=pointer.mouseX; seenY=pointer.mouseY; seenState=root.stateData
                    spot=sheet.freeAt(seenX,seenY)
                }
                // Am wartenden Ziel steht schon der Kreis.
                const at=sheet.mapToItem(hopLayer,pointer.mouseX,pointer.mouseY)
                shown=!!spot && !(hopMark.shown && Math.hypot(at.x-hopMark.atX,at.y-hopMark.atY)<32)
                if(!spot)return
                const toX=at.x-width/2, toY=hopLayer.middle(spot.slot,spot.line).y-height/2
                const part=opacity<0.01 || root.reduce ? 1:1-Math.exp(-time*22)
                x+=(toX-x)*part; y+=(toY-y)*part
            }
        }
        // Wartet die Musik mit dem Sprung, wird der Strich zum Kreis, sein Ring
        // füllt sich bis dahin. Danach zieht er sich wieder zum Strich zusammen.
        Item {
            id: hopMark
            objectName: "hopMark"
            readonly property bool shown: !!root.hopping && root.hopping.at>=0
            property real atX: 0
            property real atY: 0
            /// 0 ist der Strich, 1 der Kreis.
            property real round: 0
            x: atX-width/2; y: atY-height/2
            width: 3+29*round; height: hopLine.height+(32-hopLine.height)*round
            visible: opacity>0
            opacity: shown ? 1:0
            Behavior on opacity { enabled: !hopMark.shown; NumberAnimation { duration: root.reduce ? 0:root.swift(240); easing.type: Easing.InCubic } }
            NumberAnimation { id: hopGrow; target: hopMark; property: "round"; to: 1; duration: root.reduce ? 0:root.swift(300); easing.type: Easing.OutBack; easing.overshoot: 1.1 }
            NumberAnimation { id: hopShrink; target: hopMark; property: "round"; to: 0; duration: root.reduce ? 0:root.swift(240); easing.type: Easing.OutCubic }
            onShownChanged: if(!shown){hopGrow.stop();hopShrink.restart()}
            // Vom Klick gleitet er zum genauen Einsatz.
            function seat(at,time) {
                const part=root.reduce ? 1:1-Math.exp(-time*18)
                atX+=(at.x-atX)*part; atY+=(at.y-atY)*part
            }
            Rectangle {
                anchors.fill: parent; radius: Math.min(width,height)/2; antialiasing: true
                color: Qt.tint(root.sheetPaper,Qt.alpha(root.sheetInk,0.42-0.28*Math.min(1,hopMark.round))); opacity: 1-0.22*Math.min(1,hopMark.round)
            }
            Sketch { anchors.centerIn: parent; width: 20; height: 20; plan: Draw.icon("play"); color: root.sheetInk; opacity: 0.6*Math.max(0,Math.min(1,hopMark.round*2-1)) }
            Canvas {
                anchors.centerIn: parent; width: 32; height: 32
                opacity: Math.max(0,Math.min(1,hopMark.round*2-1))
                readonly property real part: root.hopShare
                readonly property color ink: root.sheetInk
                onPartChanged: requestPaint(); onInkChanged: requestPaint()
                onPaint: {
                    const c=getContext("2d")
                    c.clearRect(0,0,width,height)
                    if(part<=0)return
                    c.strokeStyle=Qt.alpha(ink,0.65); c.lineWidth=2; c.lineCap="round"
                    c.beginPath(); c.arc(width/2,height/2,width/2-1.5,-Math.PI/2,-Math.PI/2+2*Math.PI*Math.min(1,part)); c.stroke()
                }
            }
        }
        Connections {
            target: root
            function onHoppingChanged() {
                const own=root.hopping
                if(!own || own.at<0)return
                root.hopShare=0
                const from=hopLine.visible ? Qt.point(hopLine.x+hopLine.width/2,hopLine.y+hopLine.height/2):hopLayer.middle(own.to,own.line)
                hopMark.atX=from.x; hopMark.atY=from.y
                hopShrink.stop(); hopMark.round=0; hopGrow.restart()
                hopLine.shown=false
            }
        }
    }
    // Das alte Bild der Notenfläche, solange es dem neuen Platz macht.
    Item {
        id: formerSheet
        objectName: "turn"
        property string kind: "flow"
        property int way: 1
        property real at: 1
        property var shot: null
        visible: turning.running; clip: true
        NumberAnimation {
            id: turning
            target: formerSheet; property: "at"; from: 0; to: 1; duration: root.swift(520); easing.type: Easing.OutCubic
            onFinished: {turnShot.source="";formerSheet.shot=null}
        }
        Image {
            id: turnShot
            width: parent.width; height: parent.height; cache: false
            opacity: Math.max(0,1-1.25*formerSheet.at)
            transform: Scale {
                origin.x: turnShot.width/2; origin.y: turnShot.height/2
                xScale: 1+(formerSheet.kind==="flow" ? 0.22:0.08)*formerSheet.way*formerSheet.at
                yScale: formerSheet.kind==="print" ? xScale:1
            }
        }
    }
    Brink {
        id: paletteBrink
        objectName: "paletteBrink"
        // Neben offenen Seiten liegt der Griff für deren Breite.
        x: palettePanel.x+(root.pagesShown ? 5:0); y: area.y; height: area.height
        side: -1
        able: !root.palettesOpen && !root.proof && !root.snip
        onTaken: root.palettesOpen=true
    }
    Lip { objectName: "paletteLip"; onward: true; panel: palettePanel; glide: paletteGlide; from: paletteBrink; sign: "palettes"; label: qsTr("Paletten öffnen") }
    Brink {
        id: propertiesBrink
        objectName: "propertiesBrink"
        x: root.width-width; y: area.y; height: area.height
        able: !root.propertiesOpen && !root.layoutOpen && !root.proof && !root.snip
        onTaken: root.propertiesOpen=true
    }
    Lip { objectName: "propertiesLip"; panel: propertiesPanel; glide: propertiesGlide; from: propertiesBrink; sign: "properties"; label: qsTr("Eigenschaften öffnen") }
    // Name der neuen Ansicht oder Stimme, kurz über dem Blatt.
    Rectangle {
        id: viewLabel
        objectName: "viewLabel"
        property string text: ""
        function say(own) { text=own; labelRide.stop(); opacity=1; pushed=0; if(!root.reduce)labelRise.restart(); labelRest.restart() }
        property real pushed: 0
        visible: opacity>0; opacity: 0
        x: Math.round(area.x+(area.width-width)/2); y: area.y+18-pushed
        width: viewWords.width+36; height: 38; radius: 19
        color: root.surface; border.color: root.separator
        Text { id: viewWords; anchors.centerIn: parent; text: viewLabel.text; color: root.ink; font.pixelSize: 14; font.weight: Font.DemiBold }
        NumberAnimation { id: labelRise; target: viewLabel; property: "pushed"; from: 14; to: 0; duration: root.swift(320); easing.type: Easing.OutBack }
        Timer { id: labelRest; interval: 1100; onTriggered: if(root.reduce)viewLabel.opacity=0;else labelRide.restart() }
        NumberAnimation { id: labelRide; target: viewLabel; property: "opacity"; to: 0; duration: root.swift(320) }
    }
    // Speichern: ein Kreis dreht sich, bis die Datei steht, dann leuchtet er
    // als grüner Punkt.
    Rectangle {
        id: saveLabel
        objectName: "saveLabel"
        /// 0 schreibt noch, 1 ist fertig.
        property real full: 0
        readonly property bool ready: full>0
        property real pushed: 0
        function begin() {
            saveRest.stop(); saveRide.stop(); saveFull.stop(); full=0
            if(opacity<1){opacity=1;pushed=0;if(!root.reduce)saveRise.restart()}
        }
        function done() {
            if(root.reduce)full=1
            else {saveFull.restart();saveGlow.restart()}
            saveRest.restart()
            area.tell(qsTr("Gespeichert"))
        }
        function drop() { opacity=0 }
        visible: opacity>0; opacity: 0; z: 2
        x: Math.round(area.x+(area.width-width)/2); y: area.y+18-pushed+(viewLabel.visible ? 46:0)
        width: saveWords.width+54; height: 38; radius: 19
        color: root.surface; border.color: root.separator
        Item {
            x: 16; anchors.verticalCenter: parent.verticalCenter
            width: 16; height: 16
            Canvas {
                objectName: "saveRing"
                anchors.fill: parent; opacity: 1-saveLabel.full
                readonly property color ink: root.ink
                onInkChanged: requestPaint()
                onPaint: {
                    const c=getContext("2d")
                    c.clearRect(0,0,width,height)
                    c.lineWidth=2; c.lineCap="round"
                    c.strokeStyle=Qt.alpha(ink,0.18)
                    c.beginPath(); c.arc(8,8,6.5,0,2*Math.PI); c.stroke()
                    c.strokeStyle=ink
                    c.beginPath(); c.arc(8,8,6.5,-Math.PI/2,Math.PI/6); c.stroke()
                }
                RotationAnimator on rotation { running: root.saving && !root.reduce && saveLabel.visible; from: 0; to: 360; duration: 800; loops: Animation.Infinite }
            }
            Rectangle {
                id: saveHalo
                anchors.centerIn: parent; width: 20; height: width; radius: width/2
                color: "#34c759"; opacity: 0.22*saveLabel.full; scale: 0.6+0.4*saveLabel.full
            }
            Rectangle {
                objectName: "saveDot"
                anchors.centerIn: parent; width: 10; height: 10; radius: 5
                color: "#34c759"; opacity: Math.min(1,saveLabel.full); scale: saveLabel.full
            }
        }
        Text { id: saveWords; x: 40; anchors.verticalCenter: parent.verticalCenter; text: saveLabel.ready ? qsTr("Gespeichert"):qsTr("Speichert …"); color: root.ink; font.pixelSize: 14; font.weight: Font.DemiBold }
        NumberAnimation { id: saveRise; target: saveLabel; property: "pushed"; from: 14; to: 0; duration: root.swift(320); easing.type: Easing.OutBack }
        NumberAnimation { id: saveFull; target: saveLabel; property: "full"; from: 0.01; to: 1; duration: root.swift(480); easing.type: Easing.OutBack }
        // Der Schein atmet einmal aus und bleibt dann ruhig.
        SequentialAnimation {
            id: saveGlow
            PauseAnimation { duration: root.swift(300) }
            NumberAnimation { target: saveHalo; property: "width"; from: 20; to: 32; duration: root.swift(420); easing.type: Easing.OutCubic }
            NumberAnimation { target: saveHalo; property: "width"; to: 20; duration: root.swift(520); easing.type: Easing.InOutQuad }
        }
        Timer { id: saveRest; interval: 1500; onTriggered: if(root.reduce)saveLabel.opacity=0;else saveRide.restart() }
        NumberAnimation { id: saveRide; target: saveLabel; property: "opacity"; to: 0; duration: root.swift(320) }
    }
    // Kleine Meldung unten rechts. Sie geht von selbst oder mit einem Klick.
    Rectangle {
        id: alertCard
        objectName: "notice"
        property string words: ""
        property bool shown: false
        function say(text) {
            if(!text)return
            words=text; shown=true
            away.interval=Math.min(9000,3500+text.length*45)
            away.restart()
            Accessible.announce(text)
        }
        z: 3
        width: Math.min(360,alertText.implicitWidth+62); height: alertText.height+24; radius: 10
        x: area.x+area.width-width-20
        y: area.y+area.height-height-18+(root.reduce ? 0:(1-opacity)*12)
        color: root.paper; border.width: 1; border.color: root.separator
        visible: opacity>0; opacity: shown ? 1:0
        Behavior on opacity { NumberAnimation { duration: root.reduce ? 0:root.swift(180); easing.type: Easing.OutCubic } }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: words
        Rectangle {
            x: 14; anchors.verticalCenter: parent.verticalCenter
            width: 20; height: 20; radius: 10; color: root.ink
            Text { anchors.centerIn: parent; text: "!"; color: root.surface; font.pixelSize: 13; font.weight: Font.Bold }
        }
        Text {
            id: alertText
            x: 44; anchors.verticalCenter: parent.verticalCenter
            width: alertCard.width-60; wrapMode: Text.Wrap
            text: alertCard.words; color: root.ink; font.pixelSize: 13
        }
        // Unter dem Zeiger bleibt sie stehen.
        MouseArea { id: alertArea; anchors.fill: parent; hoverEnabled: true; onClicked: alertCard.shown=false }
        Timer { id: away; onTriggered: if(alertArea.containsMouse)restart();else alertCard.shown=false }
    }
    Rectangle {
        objectName:"backupWarning"
        visible:root.backupError.length>0
        y:parent.height-72;height:40;width:parent.width;z:1;color:root.ink
        Accessible.role:Accessible.AlertMessage
        Accessible.name:backupText.text
        Text {
            id:backupText
            x:16;width:parent.width-230;anchors.verticalCenter:parent.verticalCenter;elide:Text.ElideRight
            color:root.surface;font.pixelSize:13;font.weight:Font.Medium
            text:root.fill(qsTr("Automatische Sicherung pausiert: %1 Deine Noten bleiben geöffnet."),root.backupError)
        }
        Tool {
            anchors.right:parent.right;anchors.rightMargin:10;anchors.verticalCenter:parent.verticalCenter
            primary:true;text:qsTr("Anderen Ort wählen …");hint:qsTr("Partitur an einem anderen Ort speichern");onClicked:saveDialog.open()
        }
    }
    // Der laufende Export schwebt über den Noten und stört sie nicht: Die Karte
    // lässt sich verschieben und klein machen.
    Item {
        id: exportCard
        objectName: "exportCard"
        z: 3
        property bool small: false
        property point shift: Qt.point(0,0)
        readonly property bool busy: exportPanel.phase==="run"
        readonly property bool done: exportPanel.phase==="done"
        readonly property point corner: Qt.point(parent.width-width-24,parent.height-32-height-20)
        function begin() { shown=true;stave.begin() }
        property bool shown: false
        visible: shown
        width: small ? 214:400; height: small ? 52:cardSheet.implicitHeight+26
        x: Math.max(8,Math.min(parent.width-width-8,corner.x+shift.x))
        y: Math.max(8,Math.min(parent.height-height-40,corner.y+shift.y))
        Accessible.role: Accessible.Grouping; Accessible.name: qsTr("Export")
        onVisibleChanged: if(visible && !root.reduce)arrive.restart()
        ParallelAnimation {
            id: arrive
            NumberAnimation { target:exportCard; property:"opacity"; from:0; to:1; duration:180 }
            NumberAnimation { target:exportCard; property:"scale"; from:0.94; to:1; duration:260; easing.type:Easing.OutBack }
        }
        Rectangle { anchors.fill:parent; anchors.margins:-3; anchors.topMargin:0; radius:17; color:"#14000000" }
        Rectangle { anchors.fill:parent; radius:14; color:root.surface; border.color:root.separator }
        // Nichts darunter reagiert auf Klicks und Mausrad.
        MouseArea {
            anchors.fill: parent; acceptedButtons: Qt.AllButtons; hoverEnabled: true
            property point from
            property point at
            onWheel: wheel=>wheel.accepted=true
            onPressed: mouse=>{at=mapToItem(exportCard.parent,mouse.x,mouse.y);from=Qt.point(exportCard.x-exportCard.corner.x,exportCard.y-exportCard.corner.y)}
            onPositionChanged: mouse=>{if(!pressed)return;const now=mapToItem(exportCard.parent,mouse.x,mouse.y);exportCard.shift=Qt.point(from.x+now.x-at.x,from.y+now.y-at.y)}
            onDoubleClicked: exportCard.small=!exportCard.small
        }
        Quaver { visible:exportCard.small; x:26; y:33-8*(exportCard.done ? 0:stave.air); awake:exportCard.busy && exportCard.small }
        Text { visible:exportCard.small; x:52; width:92; height:parent.height; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; color:root.ink; font.pixelSize:13; font.weight:Font.DemiBold
            text: exportCard.done ? (exportPanel.cancelled ? qsTr("Abgebrochen."):exportPanel.problems.length ? qsTr("Nicht alles gelang."):qsTr("Fertig!")):Math.floor(100*exportPanel.progress)+" %" }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 8; y: exportCard.small ? 10:8; z: 1
            Tool { objectName:"exportFold"; text:exportCard.small ? "+":"–"; hint:exportCard.small ? qsTr("Größer zeigen"):qsTr("Klein machen"); width:30; onClicked:exportCard.small=!exportCard.small }
            Tool { objectName:"exportClose"; visible:exportCard.done; text:"×"; hint:qsTr("Schließen"); width:30; onClicked:exportCard.shown=false }
        }
        Column {
            id: cardSheet
            visible: !exportCard.small
            x: 14; y: 14; width: 372; spacing: 6
            Text { width:cardSheet.width-(exportCard.done ? 66:36); height:22; verticalAlignment:Text.AlignVCenter; elide:Text.ElideRight; color:root.ink; font.pixelSize:15; font.weight:Font.DemiBold
                objectName: "exportSaying"
                text: exportCard.done ? exportPanel.result:exportPanel.cancelled ? qsTr("Der letzte Ton klingt noch aus …"):exportPanel.at<exportPanel.jobs.length ? exportPanel.jobs[exportPanel.at].say:qsTr("Schlussakkord …") }
            ExportStave { id:stave; objectName:"exportStave"; progress:exportPanel.progress; running:exportCard.busy; happy:exportCard.done && !exportPanel.cancelled && !exportPanel.problems.length }
            Text { visible:text.length>0; width:372; wrapMode:Text.Wrap; maximumLineCount:6; elide:Text.ElideRight; color:root.muted; font.pixelSize:12
                objectName: "exportReport"
                text: exportCard.done ? exportPanel.problems.concat(exportPanel.notes).join("\n"):qsTr("Du kannst weiterarbeiten. Neue Änderungen kommen nicht mehr mit in diesen Export.") }
            Item {
                width: 372; height: 32
                Text { visible:exportCard.busy; height:32; verticalAlignment:Text.AlignVCenter; color:root.muted; font.pixelSize:12
                    text: root.fill(qsTr("%1 von %2   ·   %3 %"),Math.min(exportPanel.at+1,exportPanel.jobs.length),exportPanel.jobs.length,Math.floor(100*exportPanel.progress)) }
                Row {
                    anchors.right: parent.right; spacing: 4
                    Tool { objectName:"exportCancel"; visible:exportCard.busy; enabled:!exportPanel.cancelled; text:qsTr("Abbrechen"); hint:qsTr("Export abbrechen"); onClicked:exportPanel.cancel() }
                    Tool { objectName:"exportSend"; visible:exportCard.done && exportPanel.files.length>0; sign:"export"; both:true; text:qsTr("Senden …"); hint:qsTr("Ziel wählen, erst dort wird übertragen"); onClicked:if(!velinBridge.offer(exportPanel.files,root))root.fail(qsTr("Hier gibt es keine Ziele.")) }
                    Tool { objectName:"exportReveal"; visible:exportCard.done && exportPanel.files.length>0; sign:"open"; both:true; primary:true; text:qsTr("Im Finder zeigen"); hint:qsTr("Öffnet den Ordner"); onClicked:{velinBridge.reveal(exportPanel.place || exportPanel.files[0]);exportCard.shown=false} }
                }
            }
        }
    }
    Rectangle {
        // Leisten gleiten hinter der Statuszeile hervor.
        z: 2
        y: parent.height-32; height: 32; width: parent.width; color: root.surface
        Text {
            id: statusLine
            objectName: "statusText"
            // Eine Meldung steigt auf. Fortschritt in Prozent zählt ruhig weiter.
            property string known: ""
            Connections {
                target: root
                function onWarningChanged() {
                    const own=root.warning.slice(0,14), fresh=own && own!==statusLine.known
                    statusLine.known=own
                    if(fresh && !root.reduce)news.restart()
                }
            }
            transform: Translate { id: lift }
            ParallelAnimation {
                id: news
                NumberAnimation { target: lift; property: "y"; from: 11; to: 0; duration: root.swift(260); easing.type: Easing.OutBack; easing.overshoot: 2 }
                NumberAnimation { target: statusLine; property: "opacity"; from: 0; to: 1; duration: root.swift(170) }
            }
            x: 16; anchors.verticalCenter: parent.verticalCenter; color: root.muted; font.pixelSize: 12
            width: parent.width-statusTools.width-40; elide: Text.ElideRight
            text: qsTr(root.warning) || root.manyText || (root.nothing ? root.fill(qsTr("Nichts ausgewählt   ·   %1   ·   %2"),root.barTitle(root.barOf(root.slot)),root.lineName(root.staff)):"") || (root.signChosen && root.partInfo.boxes ? root.fill(qsTr("%1   ·   ⌘C kopieren   ·   ⌫ entfernen"),root.partName):root.chosenPart && root.partInfo.boxes ? root.fill(qsTr("%1   ·   ziehen oder Pfeiltasten verschieben   ·   Doppelklick bearbeitet%2"),root.partName,(root.partInfo.x || root.partInfo.y ? qsTr("   ·   versetzt"):"")):"") || (!root.playing && root.stateData.form ? root.barTitle(root.stateData.form.bar)+": "+qsTr(root.stateData.form.text):"") || (root.playing ? (root.paused ? qsTr("Pausiert"):qsTr("Wiedergabe"))+"   ·   "+root.barTitle(root.barOf(root.playingSlot)):root.slot===root.stateData.end ? qsTr("Ende des Stücks") : root.barTitle(root.barOf(root.slot))+"   /   "+root.place+"     ·     "+(root.veiled ? qsTr("Hier ausgeblendet, eine Note zeigt die Zeile wieder   ·   "):"")+(root.writing && root.strung ? qsTr("Ziffern Bund   ·   ↑ ↓ Saite   ·   ⇧↓ zum Griff   ·   + − Dauer   ·   Esc Auswahl"):root.selected && root.strung ? qsTr("Ziffern Bund   ·   ⇧↑ ⇧↓ andere Saite   ·   ↑ ↓ Halbton   ·   N zum Schreiben"):root.writing && !root.kit && root.entry!=="normal" ? root.entryHint:root.writing && root.kit ? qsTr("Buchstaben der Pads   ·   ⇧ dazu   ·   0 Pause   ·   Esc Auswahl"):root.writing?qsTr("C D E F G A H   ·   ⇧ Akkord   ·   0 Pause   ·   Esc Auswahl"):root.fill(qsTr("N zum Schreiben%1"),(root.chosenPitch!==null ? qsTr("   ·   ↑ ↓ Halbton"):root.frame.staves.length<2 ? "":root.line.parts===root.frame.staves.length ? qsTr("   ·   ↑ ↓ Hand wechseln"):qsTr("   ·   ↑ ↓ Zeile wechseln")))))
        }
        Row {
            id: statusTools
            anchors.right: parent.right; anchors.rightMargin: 10
            Tool {
                objectName:"barsButton"; sign:"bars"; both:true; lists:true
                text:String(root.stateData.bars.length-root.lead); hint:qsTr("Takte einfügen, entfernen und gestalten")
                enabled:!root.proof
                onClicked:barsMenu.open()
                List {
                    id:barsMenu
                    y:-height
                    Command { sign:"plus"; text:qsTr("1 Takt danach einfügen");onTriggered:root.insertBars(root.barOf(root.slot),1) }
                    Command { sign:"plus"; text:qsTr("4 Takte danach einfügen");onTriggered:root.insertBars(root.barOf(root.slot),4) }
                    Command { sign:"plus"; text:qsTr("8 Takte am Ende anhängen");onTriggered:root.insertBars(root.stateData.bars.length-1,8) }
                    Command { sign:"swap"; objectName:"switchItem"; text:qsTr("Instrument wechseln …     /instrumentwechsel");enabled:!root.kit;onTriggered:switchPanel.open() }
                    Command { sign:"flow"; objectName:"ruleItem"; text:qsTr("Notenlinien …     /notenlinien");onTriggered:rulePanel.open() }
                    List {
                        id: pickupMenu
                        title:qsTr("Auftakt")
                        Repeater {
                            model: ["1/8","1/4","3/8","1/2","3/4"]
                            Command { required property string modelData; text:modelData; onTriggered:root.send({op:"pickup",text:modelData}) }
                        }
                        Command { text:qsTr("Ohne Auftakt");enabled:root.lead>0;onTriggered:root.send({op:"pickup",text:""}) }
                    }
                    List {
                        title:qsTr("Taktstrich am Ende")
                        Repeater {
                            model: root.barlines
                            Command { required property var modelData; text:modelData[0]; onTriggered:root.barline(modelData[0]) }
                        }
                    }
                    List {
                        title:qsTr("Teilen und Länge")
                        Command { text:qsTr("Am Cursor teilen     /takt teilen");onTriggered:root.send({op:"splitbar",slot:root.slot}) }
                        Command { text:qsTr("Mit dem nächsten verbinden     /takte verbinden");onTriggered:root.send({op:"joinbars",bar:root.barOf(root.slot)}) }
                        Command { text:qsTr("Tatsächliche Länge …     /taktlänge 2/4");onTriggered:root.ask("taktlänge ") }
                        Command { text:qsTr("Länge der Taktart");onTriggered:root.send({op:"lasting",bar:root.barOf(root.slot),text:""}) }
                    }
                    List {
                        title:qsTr("Zählung")
                        readonly property int bar: root.barOf(root.slot)
                        Command { objectName:"countOff"; text:qsTr("Diesen Takt nicht mitzählen");onTriggered:root.send({op:"count",bar:root.barOf(root.slot),counted:false}) }
                        Command { text:qsTr("Diesen Takt mitzählen");onTriggered:root.send({op:"count",bar:root.barOf(root.slot),counted:true}) }
                        Command { objectName:"countAgain"; text:qsTr("Hier mit 1 beginnen");onTriggered:root.send({op:"count",bar:root.barOf(root.slot),counted:true,from:1}) }
                        Command { text:qsTr("Hier weiterzählen");onTriggered:root.send({op:"count",bar:root.barOf(root.slot),from:0}) }
                    }
                    Gap {}
                    Command { sign:"loop"; objectName:"repeatItem"; text:qsTr("Auswahl wiederholen");onTriggered:root.form("repeat") }
                    List {
                        title:qsTr("Wiederholungsstriche")
                        Command { text:qsTr("Anfang     /wiederholung anfang");onTriggered:root.form("open") }
                        Command { text:qsTr("Ende     /wiederholung ende");onTriggered:root.form("close") }
                        Command { text:qsTr("Ende und Anfang");onTriggered:root.form("both") }
                    }
                    List {
                        title:qsTr("Klammern")
                        Command { text:qsTr("1. Klammer");onTriggered:root.form("volta",{numbers:[1]}) }
                        Command { text:qsTr("2. Klammer");onTriggered:root.form("volta",{numbers:[2]}) }
                        Command { text:qsTr("2. Klammer, geschlossen");onTriggered:root.form("volta",{numbers:[2],closed:true}) }
                        Command { text:qsTr("3. Klammer");onTriggered:root.form("volta",{numbers:[3]}) }
                    }
                    List {
                        title:qsTr("Sprünge")
                        Command { text:qsTr("Benanntes Ziel …     /ziel");onTriggered:root.ask("ziel ") }
                        Command { text:qsTr("Sprung zum Ziel …     /weiter bei");onTriggered:root.ask("weiter bei ") }
                        Command { text:qsTr("Segno");onTriggered:root.form("segno") }
                        Command { text:qsTr("Coda");onTriggered:root.form("coda") }
                        Command { text:qsTr("Fine");onTriggered:root.form("fine") }
                        Command { text:qsTr("Zur Coda");onTriggered:root.form("tocoda") }
                        Gap {}
                        Command { text:"D.C.";onTriggered:root.form("dacapo") }
                        Command { text:qsTr("D.C. al Fine");onTriggered:root.form("dacapo",{until:"fine"}) }
                        Command { text:qsTr("D.C. al Coda");onTriggered:root.form("dacapo",{until:"coda"}) }
                        Command { text:"D.S.";onTriggered:root.form("dalsegno") }
                        Command { text:qsTr("D.S. al Fine");onTriggered:root.form("dalsegno",{until:"fine"}) }
                        Command { text:qsTr("D.S. al Coda");onTriggered:root.form("dalsegno",{until:"coda"}) }
                    }
                    List {
                        title:qsTr("Schlüssel ab hier")
                        Repeater {
                            model: root.clefs
                            Command { required property var modelData; text:modelData[0]; onTriggered:root.setClef(modelData[1]) }
                        }
                    }
                    List {
                        title:qsTr("Umbruch")
                        Command { text:root.fill(qsTr("%1Neue Zeile ab hier"),(root.wrapHere==="line" ? "✓  ":""));onTriggered:root.breakAt("line") }
                        Command { text:root.fill(qsTr("%1Neue Seite ab hier"),(root.wrapHere==="page" ? "✓  ":""));onTriggered:root.breakAt("page") }
                        Command { text:qsTr("Takt in die nächste Zeile");onTriggered:root.shiftBar(true) }
                        Command { text:qsTr("Takt in die vorige Zeile");onTriggered:root.shiftBar(false) }
                        Command { text:qsTr("Auswahl in einer Zeile halten");onTriggered:root.keepTogether() }
                        Gap {}
                        Command { text:qsTr("Alle Zeilen festhalten");onTriggered:root.send({op:"lock",on:true}) }
                        Command { text:qsTr("Alle Umbrüche freigeben");onTriggered:root.send({op:"lock",on:false}) }
                    }
                    List {
                        objectName:"frameMenu"
                        title:qsTr("Rahmen, Bild und Satz")
                        Command { text:qsTr("Textblock über dieser Zeile     /textblock");onTriggered:root.addFrame({kind:"text"}) }
                        Command { text:qsTr("Textblock nach dem Ende     /textblock ende");onTriggered:root.addFrame({kind:"text",end:true}) }
                        Command { text:qsTr("Freier Raum über dieser Zeile     /rahmen 10");onTriggered:root.addFrame({kind:"above"}) }
                        Command { text:qsTr("Lücke vor diesem Takt     /lücke 6");onTriggered:root.addFrame({kind:"beside"}) }
                        Command { text:qsTr("Bild …     /bild");onTriggered:picturePicker.show(false) }
                        Gap {}
                        Command { text:qsTr("Neuer Satz ab diesem Takt …     /satz");enabled:root.barOf(root.slot)>0;onTriggered:root.addMovement("") }
                    }
                    Command { sign:"page"; text:qsTr("Layout bearbeiten …     /layout");onTriggered:root.openLayout() }
                    Command { sign:"page"; text:qsTr("Seite einrichten …");onTriggered:pageDialog.open() }
                    Command { sign:"stem"; objectName:"ambitusItem"; text:qsTr("Ambitus     /ambitus");onTriggered:ambitusPanel.open() }
                    Command { sign:"filter"; objectName:"cleanItem"; text:qsTr("Satzbild bereinigen …     /bereinigen");onTriggered:cleanPanel.open() }
                    List {
                        title: qsTr("Takte davor wiederholen")
                        Command { text:qsTr("Ein Takt     /faulenzer");onTriggered:root.repeatBars(1) }
                        Command { text:qsTr("Zwei Takte     /faulenzer 2");onTriggered:root.repeatBars(2) }
                        Command { text:qsTr("Vier Takte     /faulenzer 4");onTriggered:root.repeatBars(4) }
                        Gap {}
                        Command { text:qsTr("Zeichen entfernen     /faulenzer aus");onTriggered:root.repeatBars(0) }
                    }
                    Command { text:qsTr("Pausenblock hier teilen oder verbinden");enabled:root.gathers;onTriggered:root.breakRest() }
                    Command { text:qsTr("Formzeichen entfernen");enabled:root.stateData.marks.some(m=>["volta","segno","coda","jump","place"].includes(m.kind)) || root.stateData.bars.some(b=>b.close);onTriggered:root.form("clear") }
                    Gap {}
                    Command { sign:"trash"; objectName:"removeBars";text:root.rangeEnd>root.slot && root.barOf(root.rangeEnd)>root.barOf(root.slot) ? qsTr("Takte entfernen"):qsTr("Takt entfernen");enabled:root.barOf(root.slot)>0 || root.lead>0;onTriggered:root.removeBars() }
                }
            }
            Tool {
                objectName:"lensButton"; sign:"score"; both:true; lists:true
                visible:root.width>=960
                text:(root.frame.part===null ? qsTr("Partitur"):root.frame.part.parts?.length>2 ? root.fill(qsTr("%1 Instrumente"),root.frame.part.parts.length):root.frame.title)+(root.frame.written && root.frame.part===null ? qsTr(" geschrieben"):"")
                hint:qsTr("Partitur, Auszug oder mehrere Instrumente zeigen (/partitur, /auszug Flöte + Oboe)")
                onClicked:{lensMenu.names=root.partNames();lensMenu.open()}
                List {
                    id:lensMenu
                    objectName:"lensMenu"
                    property var names: []
                    y:-height; width:240
                    Command {text:qsTr("Partitur klingend");checkable:true;checked:root.frame.part===null && !root.frame.written;onTriggered:root.swap("part",-1,()=>root.look(null,false))}
                    Command {text:qsTr("Partitur geschrieben");checkable:true;checked:root.frame.part===null && root.frame.written;onTriggered:root.swap("part",-1,()=>root.look(null,true))}
                    Command {objectName:"partsItem";text:qsTr("Stimmen zeigen oder als PDF …");onTriggered:partsDialog.open()}
                    Command {
                        objectName:"gatherItem"
                        text:qsTr("Leere Takte zusammenfassen");checkable:true;checked:!root.restsSingle;enabled:!!root.frame.gathers
                        onTriggered:{root.restsSingle=!root.restsSingle;root.look(root.frame.part,root.frame.written)}
                    }
                    Gap {}
                    Instantiator {
                        model:lensMenu.names
                        onObjectAdded:(index,item)=>lensMenu.insertItem(5+index,item)
                        onObjectRemoved:(index,item)=>lensMenu.removeItem(item)
                        delegate:Command {
                            required property int index
                            required property string modelData
                            text:root.fill(qsTr("Auszug %1"),modelData);checkable:true
                            checked:root.frame.part===index
                            onTriggered:root.swap("part",index>root.frame.part ? 1:-1,()=>root.look(index,true))
                        }
                    }
                }
            }
            Tool {tag:"ensemble";sign:"ensemble";objectName:"ensembleButton";visible:root.width>=860 && root.shows(tag);text:qsTr("Besetzung"); hint:qsTr("Instrumente hinzufügen und ordnen (/besetzung)"); enabled:!root.proof; onClicked:ensembleDialog.open()}
            Tool {tag:"about";sign:"title";visible:root.shows(tag);objectName:"aboutButton";text:qsTr("Titel"); hint:qsTr("Titel, Namen, Rechte und eigene Felder (/angaben)"); enabled:!root.proof; onClicked:aboutDialog.open()}
            Tool {
                objectName:"viewButton"; sign:["page","focus","print","flow","flow"][root.viewMode]; lists:true
                text:[qsTr("Seite"),qsTr("Fokus"),qsTr("Druckprobe"),qsTr("Fortlaufend"),qsTr("Fließend")][root.viewMode]; hint:root.fill(qsTr("Ansicht: %1"),text)
                onClicked:views.open()
                List {
                    id:views
                    y:-height
                    Command { sign:"page"; text:qsTr("Seite"); onTriggered:root.showView(0) }
                    Command { sign:"flow"; text:qsTr("Fortlaufend     F"); onTriggered:root.showView(3) }
                    Command { sign:"flow"; text:qsTr("Fließend"); onTriggered:root.showView(4) }
                    Command { sign:"focus"; text:qsTr("Fokus"); onTriggered:root.showView(1) }
                    Command { sign:"eye"; text:qsTr("Druckprobe     P"); onTriggered:root.showView(2) }
                    Command { sign:"print"; text:qsTr("Drucken …     ⌘P"); onTriggered:printDialog.open() }
                    List {
                        objectName: "spaceMenu"
                        title: qsTr("Arbeitsbereich")
                        Repeater {
                            model: root.spaces
                            Command { required property var modelData; text:(root.isSpace(modelData) ? "✓  ":"")+qsTr(modelData.name); onTriggered:root.useSpace(modelData.name) }
                        }
                        Gap {}
                        Command { text:qsTr("Jetzigen sichern …"); onTriggered:root.ask("arbeitsbereich sichern ") }
                        Command { text:qsTr("Eigenen löschen …"); enabled:root.ownSpaces.length>0; onTriggered:root.ask("arbeitsbereich löschen "+root.ownSpaces[root.ownSpaces.length-1].name) }
                        Command { text:qsTr("Werkzeugleiste anpassen …"); onTriggered:toolsDialog.open() }
                    }
                    Command { sign:"camera"; objectName:"snipItem"; text:qsTr("Ausschnitt als Bild …     /ausschnitt"); onTriggered:root.startSnip() }
                    Gap {}
                    Command { text:qsTr("Seiten untereinander"); checkable:true; checked:root.pagesAcross===1; enabled:!root.seamless; onTriggered:root.pagesAcross=1 }
                    Command { text:qsTr("Doppelseiten"); checkable:true; checked:root.pagesAcross===2; enabled:!root.seamless; onTriggered:root.pagesAcross=2 }
                    Command { text:qsTr("Seiten nebeneinander"); checkable:true; checked:root.pagesAcross===0; enabled:!root.seamless; onTriggered:root.pagesAcross=0 }
                    Gap {}
                    Command { objectName:"animationItem"; text:qsTr("Animationen"); checkable:true; checked:!root.reduce; onTriggered:root.reduce=!root.reduce }
                    Command { text:qsTr("Vollbild"); checkable:true; checked:root.visibility===Window.FullScreen; onTriggered:root.toggleFull() }
                    Command { objectName:"overviewItem"; text:qsTr("Seitenübersicht     ⇧⌘M"); checkable:true; checked:root.pagesOpen; enabled:!root.seamless; onTriggered:root.pagesOpen=!root.pagesOpen }
                    Command { objectName:"timeItem"; text:qsTr("Zeitachse"); checkable:true; checked:root.timeOpen; enabled:!root.proof; onTriggered:root.timeOpen=!root.timeOpen }
                    Command { objectName:"remindItem"; text:root.fill(qsTr("%1Schlüssel und Namen am Rand"),(root.remind ? "✓  ":"")); onTriggered:root.remind=!root.remind }
                    Command { objectName:"sparingItem"; text:root.fill(qsTr("%1Leere Zeilen ausblenden"),(root.sheetPage.sparing ? "✓  ":"")); enabled:root.frame.part===null; onTriggered:root.toggleSparing() }
                }
            }
            Tool {text:"−";hint:qsTr("Verkleinern");onClicked:root.changeZoom(-0.1)}
            Tool {
                objectName:"zoomButton"
                text:Math.round(root.zoom*100)+" %"; hint:qsTr("Zoomstufe wählen (/zoom breite)")
                onClicked:zoomMenu.open()
                List {
                    id:zoomMenu
                    y:-height
                    Command { text:"100 %"; onTriggered:root.fit("100") }
                    Command { text:qsTr("Seitenbreite"); onTriggered:root.fit("width") }
                    Command { text:qsTr("Ganze Seite"); onTriggered:root.fit("page") }
                    Command { text:qsTr("Doppelseite"); onTriggered:root.fit("spread") }
                    Command { objectName:"zoomAllItem"; text:qsTr("Ganze Partitur"); checkable:true; checked:root.gridFrom>=0; onTriggered:root.fit("all") }
                }
            }
            Tool {text:"+";hint:qsTr("Vergrößern");onClicked:root.changeZoom(0.1)}
        }
    }
}
