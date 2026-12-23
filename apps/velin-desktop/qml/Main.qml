// SPDX-License-Identifier: GPL-3.0-or-later
// qmllint disable unqualified
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs

Window {
    id: root
    width: Math.min(1440, Screen.desktopAvailableWidth)
    height: Math.min(900, Screen.desktopAvailableHeight - 40)
    minimumWidth: 760
    minimumHeight: 520
    visible: true
    title: name + (stateData.dirty ? " •" : "") + " — Vélin"
    color: dark ? "#181818" : "#e9e9e9"
    property bool dark: false
    property bool reduce: false
    property int viewMode: 0
    readonly property bool proof: viewMode===2
    readonly property int activeRow: Math.floor(Math.min(127,playing ? playingSlot:slot)/32)
    function refreshPaper() {velinBridge.appearance(stateData.title,stateData.author,dark && !proof)}
    onViewModeChanged: {
        if(proof) {propertiesOpen=false; writing=false; stopPlayback()}
        refreshPaper()
        area.forceActiveFocus()
        Qt.callLater(keepVisible)
    }
    onActiveRowChanged: if(viewMode===1)Qt.callLater(keepVisible)
    onPropertiesOpenChanged: Qt.callLater(keepVisible)
    readonly property color ink: dark ? "#f6f6f6" : "#191919"
    readonly property color muted: dark ? "#c6c6c6" : "#575757"
    readonly property color surface: dark ? "#222222" : "#f8f8f8"
    readonly property color separator: dark ? "#404040" : "#dadada"
    readonly property color paper: dark ? "#303030" : "#ffffff"
    property var stateData: ({events:[],marks:[],author:"", title:"Ohne Titel"})
    readonly property string name: stateData.path ? stateData.path.split("/").pop().replace(/\.velin$/i,"") : stateData.title
    property bool writing: false
    property bool propertiesOpen: false
    readonly property var selected: stateData.events.find(e=>e.staff===staff && e.slot===slot)
    readonly property var chosenPitch: selected && selected.pitches.length
        ? selected.pitches.reduce((a,b)=>Math.abs(a-step)<=Math.abs(b-step)?a:b) : null
    function moveNote(delta) {
        const pitch=chosenPitch
        if(pitch===null){warning="Wähle zuerst eine Note."; return}
        if(send({op:"move",staff:staff,slot:slot,pitch:pitch,delta:delta})) step=pitch+delta
    }
    property var accidental: null
    function alter(value) {
        if(writing || chosenPitch===null) { writing=true; accidental=accidental===value ? null:value }
        else send({op:"move",staff:staff,slot:slot,pitch:chosenPitch,delta:0,alter:value})
    }
    function erase() {
        send({op:"erase",staff:staff,slot:slot,pitch:chosenPitch===null ? 0:chosenPitch})
    }
    function navigate(dir) {
        const slots=stateData.events.filter(e=>e.staff===staff && (e.slot-slot)*dir>0).map(e=>e.slot)
        slot=slots.length ? (dir>0 ? Math.min(...slots):Math.max(...slots)):Math.max(0,Math.min(127,slot+dir))
    }
    function pitchName(p,i) {
        const sign=selected.alterations[i]
        if(sign===-1 && (p%7+7)%7===6)return "B"+(4+Math.floor(p/7))
        return "CDEFGAH"[(p%7+7)%7]+["♭","","♯"][sign+1]+(4+Math.floor(p/7))
    }
    property bool rest: false
    property int length: -2
    property int staff: 0
    property int slot: 0
    property int rangeEnd: -1
    onSlotChanged: rangeEnd=-1
    onStaffChanged: rangeEnd=-1
    onWritingChanged: rangeEnd=-1
    property int step: 0
    property real zoom: 1
    property string warning: ""
    property bool preview: velinBridge.hasOutput()
    property bool playing: false
    property bool paused: false
    property int playingSlot: -1
    property real speed: 1
    function stopPlayback() {
        velinBridge.stop()
        playing=false
        paused=false
        playingSlot=-1
    }
    function play(fromBeginning) {
        if(playing && !fromBeginning) {
            if(velinBridge.pause(!paused))paused=!paused
            else {stopPlayback();warning="Das Audiogerät ist nicht verfügbar."}
            return
        }
        stopPlayback()
        const start=fromBeginning || !stateData.events.some(e=>e.pitches.length && e.slot+8*Math.pow(2,e.length)>slot) ? 0:slot
        warning=velinBridge.play(start,speed,-1)
        if(!warning){playingSlot=start;playing=true;keepVisible()}
    }
    Timer {
        interval: 25; running: root.playing && !root.paused; repeat: true
        onTriggered: {
            const pos=velinBridge.position()
            if(pos<0)root.stopPlayback()
            else if(root.playingSlot!==pos){root.playingSlot=pos;root.keepVisible()}
        }
    }
    Connections {
        target: velinBridge
        function onAudioExported(message) { root.warning=message }
    }
    property bool closingApproved: false
    property string pending: ""
    readonly property int stride: 8 * Math.pow(2,length)
    function send(cmd) {
        const response = JSON.parse(velinBridge.request(JSON.stringify(cmd)))
        if (response.error) {
            warning = response.error
            return false
        }
        if(playing && cmd.op!=="save" && cmd.op!=="state")stopPlayback()
        warning = ""
        stateData = response
        if(cmd.op!=="expression" && cmd.op!=="save")rangeEnd=-1
        refreshPaper()
        return true
    }
    function resetPosition() {
        accidental=null; staff = 0; slot = 0; step = 0; writing = false; rest = false
        area.contentX = 0; area.contentY = 0; viewMode=0
    }
    function proceed(action) {
        if (action === "open") openDialog.open()
        if (action === "new" && send({op:"new"})) resetPosition()
        if (action === "close") { closingApproved=true; root.close() }
    }
    function guard(action) {
        if (!stateData.dirty) { proceed(action); return }
        pending = action
        confirmDialog.open()
    }
    onClosing: function(event) {
        if (!closingApproved && stateData.dirty) { event.accepted = false; guard("close") }
    }
    function save() {
        if (stateData.path) send({op:"save",path:stateData.path})
        else saveDialog.open()
    }
    function selectDuration(n) {
        if (!writing && selected) {send({op:"resize",staff:staff,slot:slot,length:n});return}
        length = n; writing = true
    }
    function writeAt(line, tick, pitch, pause, advance, explicitSign=null) {
        if (tick >= 128) { warning = "Ende des Stücks"; return }
        const existing=stateData.events.find(e=>e.slot===tick && e.staff===line)
        const distance=existing ? 8*Math.pow(2,existing.length) : stride
        if (!send({op:"insert",staff:line,slot:tick,pitch:pause ? null : pitch,length:length,alter:explicitSign===null ? accidental:explicitSign})) return
        staff = line
        if (!pause) {
            step=pitch; accidental=null
            if(preview)warning=velinBridge.play(tick,1,line)
        }
        slot = advance ? Math.min(128,tick+distance) : tick
        keepVisible()
    }
    function keepVisible() {
        const active=playing ? playingSlot:Math.min(127,slot)
        if(viewMode===1){
            area.contentY=Math.max(0,Math.min(area.contentHeight-area.height,sheet.y+sheet.unit*(257+activeRow*246)-area.height/2))
        }
        const target = sheet.y + sheet.unit * (205 + Math.floor(active/32)*246 + (playing ? 52:staff*104))
        const cx=sheet.x+sheet.unit*sheet.xPos(active)
        if(cx<area.contentX+16 || cx>area.contentX+area.width-32)
            area.contentX=Math.max(0,Math.min(area.contentWidth-area.width,cx-area.width/2))
        if(viewMode===1)return
        if (target > area.contentY + area.height-56)
            area.contentY = Math.min(area.contentHeight-area.height,target-area.height+90)
        if (target < area.contentY+40) area.contentY = Math.max(0,target-90)
    }
    function changeZoom(delta) {
        zoom = Math.max(0.7,Math.min(1.6,Math.round((zoom+delta)*10)/10))
        Qt.callLater(keepVisible)
    }
    Component.onCompleted: {
        velinBridge.attachPage(sheet)
        send({op:"state"})
    }
    onDarkChanged: refreshPaper()

    FileDialog {
        id: openDialog
        nameFilters: ["Vélin (*.velin)"]
        onAccepted: if (root.send({op:"open",path:velinBridge.localPath(selectedFile)})) root.resetPosition()
    }
    FileDialog {
        id: saveDialog
        fileMode: FileDialog.SaveFile
        defaultSuffix: "velin"
        nameFilters: ["Vélin (*.velin)"]
        onAccepted: root.send({op:"save",path:velinBridge.localPath(selectedFile)})
    }
    FileDialog {
        id: exportDialog
        fileMode: FileDialog.SaveFile
        defaultSuffix: ["pdf","svg","wav"][selectedNameFilter.index] || "pdf"
        nameFilters: ["PDF (*.pdf)","SVG (*.svg)","Audio (*.wav)"]
        onAccepted: root.warning=velinBridge.exportPage(selectedFile)
    }
    MessageDialog {
        id: confirmDialog
        title: "Änderungen verwerfen?"
        text: "Deine Änderungen sind noch nicht gespeichert."
        buttons: MessageDialog.Discard | MessageDialog.Cancel
        onButtonClicked: function(button, role) { if (button === MessageDialog.Discard) root.proceed(root.pending) }
    }
    Shortcut { enabled: !root.proof && !credits.visible && !commands.visible; sequences: [StandardKey.Undo]; onActivated: root.send({op:"undo"}) }
    Shortcut { enabled: !root.proof && !credits.visible && !commands.visible; sequences: [StandardKey.Redo]; onActivated: root.send({op:"redo"}) }
    Shortcut { sequences: [StandardKey.SaveAs]; onActivated: saveDialog.open() }
    Shortcut { sequences: [StandardKey.Save]; onActivated: root.save() }
    Shortcut { sequences: [StandardKey.Open]; onActivated: root.guard("open") }
    Shortcut { sequences: [StandardKey.New]; onActivated: root.guard("new") }

    function editCredits() {
        titleField.text=stateData.title
        authorField.text=stateData.author
        credits.open()
    }
    Popup {
        id: credits
        objectName: "creditsDialog"
        width: 420; height: 236
        x: Math.round((root.width-width)/2); y:112
        focus:true; modal:true; padding:16
        closePolicy: Popup.CloseOnEscape
        background: Rectangle { radius:14; color:root.surface; border.color:root.separator }
        onOpened: {titleField.forceActiveFocus();titleField.selectAll()}
        onClosed: area.forceActiveFocus()
        function commit(){
            if(titleField.text.trim() && root.send({op:"credits",title:titleField.text,author:authorField.text}))close()
        }
        contentItem: Column {
            spacing: 10
            Text { text:"Werktitel"; color:root.ink; font.weight:Font.DemiBold }
            TextInput {
                id:titleField; objectName:"titleField"
                maximumLength:128; width:388; height:36; color:root.ink; leftPadding:8; rightPadding:8; clip:true; selectByMouse:true; verticalAlignment:TextInput.AlignVCenter
                Rectangle { z:-1; anchors.fill:parent; radius:6; color:root.paper; border.color:parent.activeFocus?root.ink:root.separator }
                Accessible.name:"Werktitel"
                onAccepted:authorField.forceActiveFocus()
            }
            Text { text:"Komponistin oder Komponist"; color:root.ink }
            TextInput {
                id:authorField; objectName:"authorField"
                maximumLength:128; width:388; height:36; color:root.ink; leftPadding:8; rightPadding:8; clip:true; selectByMouse:true; verticalAlignment:TextInput.AlignVCenter
                Rectangle { z:-1; anchors.fill:parent; radius:6; color:root.paper; border.color:parent.activeFocus?root.ink:root.separator }
                Accessible.name:"Komponistin oder Komponist"
                onAccepted:credits.commit()
            }
            Row {
                anchors.right: parent.right
                Tool { text:"Abbrechen"; onClicked:credits.close() }
                Tool { text:"Übernehmen"; chosen:true; enabled:titleField.text.trim().length>0; onClicked:credits.commit() }
            }
        }
    }

    function command(text) {
        const input=text.trim().toLowerCase()
        if(/^takt +[0-9]+$/.test(input)){
            const number=Number(input.split(/ +/)[1])
            if(number<1 || number>16){warning="Wähle einen Takt von 1 bis 16.";return}
            slot=(number-1)*8
            keepVisible()
        } else if(!send({op:"expression",staff:staff,slot:slot,end:rangeEnd>slot ? rangeEnd:null,text:input}))return
        warning=""
        commands.close()
    }
    Popup {
        id: commands
        width: 480; height: 270
        x: Math.round((root.width-width)/2); y: 112
        focus: true; modal: true; padding: 16
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        onOpened: { root.warning=""; query.clear(); query.forceActiveFocus() }
        onClosed: { area.forceActiveFocus(); root.warning="" }
        background: Rectangle { radius: 14; color: root.surface; border.color: root.separator }
        contentItem: Column {
            spacing: 8
            Text { text: "Ausdruck   ·   Takt "+(Math.floor(root.slot/8)+1)+"   ·   "+(root.staff===0?"Rechte":"Linke")+" Hand"; color: root.ink; font.pixelSize:15; font.weight: Font.DemiBold }
            Rectangle {
                height: 40; width: 448; radius: 8; color: root.paper; border.color: root.muted
                TextInput {
                    id: query
                    objectName: "commandInput"
                    anchors.fill: parent; anchors.margins: 10
                    font.pixelSize: 15; color: root.ink; clip: true; selectByMouse: true
                    Accessible.name: "Musikbefehl oder Takt"
                    onAccepted: root.command(text)
                    onTextEdited: root.warning=""
                    Text { visible: !query.text; text: "mf, rit 90, fermate 150% oder takt 8"; color: root.muted; font.pixelSize: 14 }
                }
            }
            Row {
                spacing: 2
                Repeater {
                    model: ["ppp","pp","p","mp","mf","f","ff","fff","sfz"]
                    delegate: Tool {
                        required property string modelData
                        width: 47; text: modelData
                        chosen: root.stateData.marks.some(m=>m.slot===root.slot && m.kind==="dynamic" && m.value===modelData)
                        onClicked: root.command(text)
                    }
                }
            }
            Row {
                spacing: 2
                Tool {text:"Fermate"; onClicked: root.command("fermate 150%")}
                Tool {text:"Tempo"; onClicked: {query.text="tempo 120";query.select(6,9);query.forceActiveFocus()}}
                Tool {text:"rit."; onClicked: {query.text="rit 90";query.select(4,6);query.forceActiveFocus()}}
                Tool {text:"accel."; onClicked: {query.text="accel 140";query.select(6,9);query.forceActiveFocus()}}
                Tool {text:"a tempo"; onClicked: root.command("a tempo")}
            }
            Row {
                spacing: 2
                Repeater {
                    model: ["Dynamik","Fermate","Tempo","Gabel"]
                    delegate: Tool {
                        required property string modelData
                        text: "− "+modelData
                        onClicked: root.command("ohne "+modelData)
                    }
                }
            }
            Row {
                spacing: 4
                Tool {text:"p < f"; hint:"Crescendo"; onClicked:root.command(text)}
                Tool {text:"f > p"; hint:"Decrescendo"; onClicked:root.command(text)}
                Text {
                    y: 8; color:root.muted; font.pixelSize:12
                    text: root.rangeEnd>root.slot ? "Ziel in Takt "+(Math.floor(root.rangeEnd/8)+1):"Umschalt-Klick wählt das Gabelziel."
                }
            }
            Text {
                width: 440; wrapMode: Text.Wrap
                color: root.muted; font.pixelSize: 13
                text: root.warning || "Eingabe bestätigt den Befehl. Esc schließt das Fenster."
            }
        }
    }
    component Tool: AbstractButton {
        id: control
        property bool chosen: false
        property bool music: false
        property string hint: text
        width: Math.max(32,label.implicitWidth+20)
        height: 32
        hoverEnabled: true
        focusPolicy: Qt.TabFocus
        Accessible.name: hint
        ToolTip.text: hint
        ToolTip.visible: hovered && !pressed
        ToolTip.delay: 520
        opacity: enabled ? 1 : 0.4
        background: Rectangle {
            radius: 8
            color: control.chosen ? (root.dark?"#f1f1f1":"#222222") : control.down ? (root.dark ? "#494949":"#dedede")
                   : control.hovered ? (root.dark ? "#363636":"#ebebeb") : "transparent"
            border.width: control.visualFocus ? 2 : 0
            border.color: root.muted
            Behavior on color { ColorAnimation { duration: root.reduce ? 0 : 90 } }
        }
        contentItem: Text {
            id: label
            text: control.text
            color: control.chosen ? (root.dark?"#171717":"white") : root.ink
            font.family: control.music ? "Bravura" : "Inter"
            font.pixelSize: control.music ? 19 : 13
            font.weight: control.music ? Font.Normal : Font.Medium
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            transform: Translate {
                y: root.reduce ? 0 : control.down ? 0.5 : control.hovered ? -0.5 : 0
                Behavior on y { NumberAnimation { duration: root.reduce ? 0 : control.down ? 55:105 } }
            }
            scale: root.reduce ? 1 : control.down ? 0.93 : control.hovered ? 1.03 : 1
            Behavior on scale {
                NumberAnimation { duration: root.reduce ? 0 : control.down ? 55 : control.hovered ? 160:105; easing.type: control.down ? Easing.OutQuad : Easing.OutBack }
            }
        }
    }
    component Divider: Rectangle { width: 1; height: 20; y: 6; color: root.separator }
    Rectangle {
        width: parent.width; height: 100; color: root.surface
        Row {
            x: 12; y: 10; spacing: 4
            Tool { text: "Neu"; onClicked: root.guard("new") }
            Tool { text: "Öffnen"; onClicked: root.guard("open") }
            Tool { text: "Speichern"; onClicked: root.save() }
            Tool { text: "Export"; hint: "Als PDF, SVG oder WAV exportieren"; onClicked: exportDialog.open() }
        }
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 10; spacing: 4
            Tool { text: "|◀"; hint: "An den Anfang"; onClicked: {root.stopPlayback();root.slot=0;root.keepVisible()} }
            Tool { text: root.playing && !root.paused ? "Ⅱ":"▶"; hint:"Wiedergabe oder Pause (Leertaste)"; enabled:!root.proof; chosen: true; width:36; onClicked: root.play(false) }
            Tool { text:"■"; hint:"Stopp"; enabled:root.playing; onClicked:root.stopPlayback() }
            Tool {
                visible: root.width>=920
                text: Math.round(root.speed*100)+" %"; hint:"Übetempo wählen"; enabled:!root.playing
                onClicked: speedMenu.open()
                Menu {
                    id: speedMenu
                    Repeater {
                        model: [0.5,0.75,1,1.25,1.5]
                        delegate: MenuItem {
                            required property real modelData
                            text: Math.round(modelData*100)+" %"
                            onTriggered: root.speed=modelData
                        }
                    }
                }
            }
            Tool { visible:root.width>=1060; text:"Vorhören"; hint:"Ton bei Eingabe"; chosen:root.preview; onClicked:root.preview=!root.preview }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 12; y: 10; spacing: 4
            Tool { text: root.width<920 ? "Fx":"Animation"; hint:"Animationen"; chosen: !root.reduce; onClicked: root.reduce = !root.reduce }
            Tool { text: root.width<920 ? "Info":"Eigenschaften"; enabled:!root.proof; chosen: root.propertiesOpen; onClicked: root.propertiesOpen=!root.propertiesOpen }
            Tool { text: root.dark ? "Hell":"Dunkel"; onClicked: root.dark = !root.dark }
        }
        Rectangle { y: 51; width: parent.width; height: 1; color: root.separator }
        Row {
            x: 12; y: 60; spacing: 5; visible: !root.proof
            Tool { text: "Auswahl"; chosen: !root.writing; onClicked: root.writing=false }
            Tool { text: "Schreiben"; chosen: root.writing; hint:"Schreiben (N)"; onClicked: root.writing=!root.writing }
            Tool { text: "Pause"; chosen: root.rest && root.writing; onClicked: {root.rest=!root.rest; root.writing=true} }
            Divider {}
            Repeater {
                model: ["\ue1d2","\ue1d3","\ue1d5","\ue1d7"]
                delegate: Tool {
                    required property int index
                    required property string modelData
                    text: modelData; music: true; width: 36
                    hint: ["Ganze (7)","Halbe (6)","Viertel (5)","Achtel (4)"][index]
                    chosen: root.length === -index
                    onClicked: root.selectDuration(-index)
                }
            }
            Divider {}
            Repeater {
                model: ["\ue260","\ue261","\ue262"]
                delegate: Tool {
                    required property int index
                    required property string modelData
                    visible: root.width>=920
                    text: modelData; music: true; width: 32
                    hint: ["Erniedrigen (−)","Auflösen (=)","Erhöhen (+)"][index]
                    chosen: root.writing && root.accidental===index-1
                    onClicked: root.alter(index-1)
                }
            }
            Tool { text: root.width<1024 ? "/":"Ausdruck  /"; hint:"Ausdruck und Navigation (/)"; enabled: root.slot<128; onClicked: commands.open() }
            Tool { text: "Löschen"; hint: "Notenkopf oder Pause entfernen"; onClicked: root.erase() }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 12; y: 60; visible: !root.proof
            Tool { text: root.width<920 ? "↶":"Rückgängig"; hint:"Rückgängig"; enabled: !!root.stateData.undo; onClicked: root.send({op:"undo"}) }
            Tool { text: root.width<920 ? "↷":"Wiederholen"; hint:"Wiederholen"; enabled: !!root.stateData.redo; onClicked: root.send({op:"redo"}) }
        }
        Row {
            visible: root.proof; x:12; y:60; spacing:12
            Tool {text:"Zurück zur Seite"; chosen:true; onClicked:root.viewMode=0}
            Text { y:8; text:"Druckprobe   ·   A4   ·   Doppelklick auf eine Note zum Bearbeiten"; color:root.muted }
        }
        Rectangle { y: 99; width: parent.width; height: 1; color: root.separator }
    }

    Rectangle {
        id: propertiesPanel
        width: 304; height: parent.height-132; y: 100; x: root.width-width
        z: 1
        visible: root.propertiesOpen
        color: root.surface
        Rectangle { width: 1; height: parent.height; color: root.separator }
        MouseArea { anchors.fill: parent }
        Column {
            x: 16; y: 16; spacing: 12
            Row {
                Text { text: "Eigenschaften"; width: 240; height: 32; font.pixelSize: 15; font.weight: Font.DemiBold; verticalAlignment: Text.AlignVCenter; color: root.ink }
                Tool { text: "×"; hint: "Panel schließen"; onClicked: root.propertiesOpen=false }
            }
            Text { text: root.slot<128 ? "Takt "+(Math.floor(root.slot/8)+1)+"   ·   "+(root.staff===0?"Rechte":"Linke")+" Hand":"Ende des Stücks"; color: root.muted }
            Text {
                text: !root.selected ? "Kein Einsatz ausgewählt":root.chosenPitch===null ? "Pause":root.selected.pitches.map(root.pitchName).join("  ")
                color: root.ink; font.pixelSize: 18; width: 270; wrapMode: Text.Wrap
            }
            Row {
                visible: root.chosenPitch!==null
                Tool { text: "− Oktave"; onClicked: root.moveNote(-7) }
                Tool { text: "↓"; hint: "Eine Stufe tiefer"; onClicked: root.moveNote(-1) }
                Tool { text: "↑"; hint: "Eine Stufe höher"; onClicked: root.moveNote(1) }
                Tool { text: "+ Oktave"; onClicked: root.moveNote(7) }
            }
            Text { visible: !!root.selected; text: "Dauer"; color: root.muted }
            Row {
                visible: !!root.selected
                Repeater {
                    model: ["1","1/2","1/4","1/8"]
                    delegate: Tool {
                        required property int index
                        required property string modelData
                        text: modelData; width: 64
                        chosen: !!root.selected && root.selected.length===-index
                        onClicked: root.send({op:"resize",staff:root.staff,slot:root.slot,length:-index})
                    }
                }
            }
            Text {
                width: 265; wrapMode: Text.Wrap; color: root.muted; font.pixelSize: 13
                text: "Klicke im Auswahlmodus auf einen Notenkopf, um ihn zu verändern. Umschalt + ↑ oder ↓ bewegt ihn um eine Tonstufe."
            }
        }
    }
    Flickable {
        id: area
        y: 100; width: parent.width-(root.propertiesOpen ? propertiesPanel.width:0); height: parent.height-132
        contentWidth: Math.max(width,sheet.width+48)
        contentHeight: Math.max(height,sheet.height+sheet.y+24)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        focus: true
        ScrollBar.vertical: ScrollBar {}
        ScrollBar.horizontal: ScrollBar {}
        Keys.onPressed: function(event) {
            if (event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier)) return
            const key = event.key
            if(root.proof) {
                if(key===Qt.Key_Escape){root.viewMode=0;event.accepted=true}
                return
            }
            if (key===Qt.Key_Space && !event.isAutoRepeat)root.play(!!(event.modifiers & Qt.ShiftModifier))
            else if(key===Qt.Key_Escape && root.playing)root.stopPlayback()
            else if (key===Qt.Key_Slash && root.slot<128) commands.open()
            else if (key===Qt.Key_N && !event.isAutoRepeat) root.writing=!root.writing
            else if (key===Qt.Key_Escape) {root.writing=false;root.warning="";root.rest=false;root.accidental=null;root.rangeEnd=-1}
            else if (key===Qt.Key_Left) root.navigate(-1)
            else if (key===Qt.Key_Right) root.navigate(1)
            else if (key===Qt.Key_Up || key===Qt.Key_Down) {
                if(event.modifiers & Qt.ShiftModifier) root.moveNote(key===Qt.Key_Up ? 1:-1)
                else {root.staff=key===Qt.Key_Up ? 0:1;root.step=root.staff===0 ? 0:-7}
            }
            else if (key===Qt.Key_Delete || key===Qt.Key_Backspace) root.erase()
            else if (key>=Qt.Key_4 && key<=Qt.Key_7) root.selectDuration(key-Qt.Key_7)
            else if (key===Qt.Key_Plus || key===Qt.Key_Equal || key===Qt.Key_Minus) root.alter(key===Qt.Key_Plus ? 1:key===Qt.Key_Minus ? -1:0)
            else if (root.writing && key===Qt.Key_0) root.writeAt(root.staff,root.slot,0,true,true)
            else if (root.writing && event.text.length===1 && "CDEFGAHB".includes(event.text.toUpperCase())) {
                const letter=event.text.toUpperCase()
                const k=letter==="B" ? 6:"CDEFGAH".indexOf(letter)
                const sign=letter==="B" ? -1:letter==="H" ? 0:null
                const p=k+7*Math.round((root.step-k)/7)
                if (event.modifiers & Qt.ShiftModifier) {
                    const previous=root.stateData.events.filter(e=>e.staff===root.staff && e.slot+8*Math.pow(2,e.length)===root.slot)[0]
                    if (previous && previous.pitches.length) {
                        const upper=k+7*(1+Math.floor((Math.max(...previous.pitches)-k)/7))
                        root.writeAt(root.staff,previous.slot,upper,false,true,sign)
                    }
                    else root.warning="Vor dem Cursor steht kein Akkord."
                } else root.writeAt(root.staff,root.slot,p,false,true,sign)
            } else return
            event.accepted=true
            root.keepVisible()
        }
        Item {
            id: sheet
            width: Math.round(Math.max(680,Math.min(area.width-64,1120))*root.zoom)
            height: Math.round(width*297/210)
            x: Math.round((area.contentWidth-width)/2)
            y: root.viewMode===1 ? Math.max(24,area.height/2-257*unit):24
            readonly property real unit: width/1120
            property var ghost: null
            function xPos(t) { return 190 + Math.floor(t%32/8)*218 + t%8*25 }
            function yPos(t,l) { return 205+Math.floor(t/32)*246+l*104 }
            Repeater {
                model:root.viewMode===1 ? 4:0
                delegate: Rectangle {
                    required property int index
                    y: (140+index*246)*sheet.unit
                    width: sheet.width; height:246*sheet.unit
                    color:root.paper; opacity:index===root.activeRow ? 0:0.55
                    Behavior on opacity { NumberAnimation { duration:root.reduce?0:105 } }
                }
            }
            Rectangle {
                visible: !root.proof && !root.playing && root.slot<128
                x: (sheet.xPos(root.slot)-6)*sheet.unit
                y: (sheet.yPos(root.slot,root.staff)-32)*sheet.unit
                height: 64*sheet.unit
                width: (root.writing ? 2:24)*sheet.unit
                color: root.ink; opacity: root.writing ? 1:0.13
            }
            Repeater {
                model: !root.proof && root.rangeEnd>root.slot && !root.playing ? 4:0
                delegate: Rectangle {
                    required property int index
                    readonly property int first: Math.max(root.slot,index*32)
                    readonly property int last: Math.min(root.rangeEnd,index*32+31)
                    visible: first<=last
                    x: (sheet.xPos(first)-6)*sheet.unit
                    width: Math.max(0,(sheet.xPos(last)-sheet.xPos(first)+24)*sheet.unit)
                    y: (sheet.yPos(first,root.staff)-32)*sheet.unit
                    height: 64*sheet.unit; color: root.ink; opacity:0.11
                }
            }
            Rectangle {
                visible: root.playing
                x: (sheet.xPos(Math.max(0,root.playingSlot))-5)*sheet.unit
                y: (sheet.yPos(Math.max(0,root.playingSlot),0)-26)*sheet.unit
                height: 156*sheet.unit; width: 2; color:root.ink; opacity:0.65
            }
            Text {
                readonly property var pos: sheet.ghost
                visible: root.writing && !!pos
                text: root.rest ? ["\ue4e3","\ue4e4","\ue4e5","\ue4e6"][-root.length]
                     : root.length===0 ? "\ue0a2":root.length===-1 ? "\ue0a3":"\ue0a4"
                font.family: "Bravura"; font.pixelSize: Math.round(37.333*sheet.unit)
                color: root.ink; opacity: 0.4
                x: pos ? sheet.xPos(pos.slot)*sheet.unit : 0
                y: pos ? (sheet.yPos(pos.slot,pos.staff)+(root.rest ? (root.length===0?-9:0):((pos.staff===0?6:-6)-pos.pitch)*(14/3)))*sheet.unit-baselineOffset:0
            }
            function hit(px,py) {
                const x=px/unit, y=py/unit
                const row=Math.round((y-257)/246)
                const line=y>257+246*row ? 1:0
                const dy=y-(205+row*246+line*104)
                if (row<0 || row>3 || x<169 || x>1040 || Math.abs(dy)>52) return null
                const col=Math.min(3,Math.floor((x-169)/218))
                const raw=(x-190-col*218)/25
                const snap=root.writing ? root.stride:1
                const base=row*32+col*8
                const hit=root.stateData.events.find(e=>e.staff===line && e.slot>=base && e.slot<base+8 && Math.abs(x-xPos(e.slot)-5)<12)
                if(hit)return {staff:line,slot:hit.slot,pitch:(line===0?6:-6)+Math.round(-dy*3/14)}
                const t=Math.max(0,Math.min(8-snap,Math.round(raw/snap)*snap))
                return {staff:line,slot:row*32+col*8+t,pitch:(line===0?6:-6)-Math.round(dy*3/14)}
            }
            MouseArea {
                anchors.fill: parent; hoverEnabled: true
                cursorShape: root.writing ? Qt.CrossCursor : Qt.ArrowCursor
                onPositionChanged: function(mouse) {
                    if(root.writing)sheet.ghost=sheet.hit(mouse.x,mouse.y)
                }
                Connections {
                    target: root
                    function onLengthChanged() { sheet.ghost=null }
                    function onWritingChanged() { sheet.ghost=null }
                }
                onExited: sheet.ghost=null
                onDoubleClicked: function(mouse) {
                    if(!root.proof){mouse.accepted=false;return}
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if(pos){root.staff=pos.staff;root.slot=pos.slot;root.step=pos.pitch;root.viewMode=0}
                }
                onClicked: function(mouse) {
                    area.forceActiveFocus()
                    if(root.proof)return
                    if(mouse.y/sheet.unit<145){root.editCredits();return}
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if (!pos) return
                    if (root.writing) root.writeAt(pos.staff,pos.slot,pos.pitch,root.rest,true)
                    else if((mouse.modifiers & Qt.ShiftModifier) && root.selected && root.staff===pos.staff && root.stateData.events.some(e=>e.staff===pos.staff && e.slot===pos.slot)) {
                        const end=Math.max(root.slot,pos.slot)
                        root.slot=Math.min(root.slot,pos.slot)
                        root.rangeEnd=end
                    } else {root.rangeEnd=-1;root.staff=pos.staff;root.slot=pos.slot;root.step=pos.pitch;root.warning=""}
                }
            }
        }
    }
    Rectangle {
        y: parent.height-32; height: 32; width: parent.width; color: root.surface
        Text {
            x: 16; anchors.verticalCenter: parent.verticalCenter; color: root.muted; font.pixelSize: 12
            width: parent.width-326; elide: Text.ElideRight
            text: root.warning || (root.playing ? (root.paused ? "Pausiert":"Wiedergabe")+"   ·   Takt "+(1+Math.floor(root.playingSlot/8)):root.slot===128 ? "Ende des Stücks" : "Takt "+(Math.floor(root.slot/8)+1)+"   /   "+(root.staff===0?"Rechte Hand":"Linke Hand")+"     ·     "+(root.writing?"C D E F G A H   ·   ⇧ Akkord   ·   0 Pause   ·   Esc Auswahl":"N zum Schreiben   ·   ↑ ↓ Hand wechseln"))
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 10
            Tool {text:"Titel"; hint:"Werktitel und Autor bearbeiten"; enabled:!root.proof; onClicked:root.editCredits()}
            Tool {
                text:["Seite","Fokus","Druckprobe"][root.viewMode]+"  ▴"; hint:"Ansicht wählen"
                onClicked:views.open()
                Menu {
                    id:views
                    y:-height
                    MenuItem { text:"Seite"; onTriggered:root.viewMode=0 }
                    MenuItem { text:"Fokus"; onTriggered:root.viewMode=1 }
                    MenuItem { text:"Druckprobe"; onTriggered:root.viewMode=2 }
                }
            }
            Tool {text:"−";hint:"Verkleinern";onClicked:root.changeZoom(-0.1)}
            Tool {text:Math.round(root.zoom*100)+" %";hint:"Auf Breite anpassen";onClicked:root.zoom=1}
            Tool {text:"+";hint:"Vergrößern";onClicked:root.changeZoom(0.1)}
        }
    }
}
