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
    readonly property color ink: dark ? "#f6f6f6" : "#191919"
    readonly property color muted: dark ? "#c6c6c6" : "#575757"
    readonly property color surface: dark ? "#222222" : "#f8f8f8"
    readonly property color separator: dark ? "#404040" : "#dadada"
    readonly property color paper: dark ? "#303030" : "#ffffff"
    property var stateData: ({events:[], title:"Ohne Titel"})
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
    property int step: 0
    property real zoom: 1
    property string warning: ""
    property bool closingApproved: false
    property string pending: ""
    readonly property int stride: 8 * Math.pow(2,length)
    function send(cmd) {
        const response = JSON.parse(velinBridge.request(JSON.stringify(cmd)))
        if (response.error) {
            warning = response.error
            return false
        }
        warning = ""
        stateData = response
        sheet.requestPaint()
        return true
    }
    function resetPosition() {
        accidental=null; staff = 0; slot = 0; step = 0; writing = false; rest = false
        area.contentY = 0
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
        if (!pause) {step = pitch; accidental=null}
        slot = advance ? Math.min(128,tick+distance) : tick
        keepVisible()
    }
    function keepVisible() {
        const target = sheet.y + sheet.unit * (205 + Math.floor(Math.min(127,slot)/32)*246 + staff*104)
        const cx=sheet.x+sheet.unit*sheet.xPos(Math.min(127,slot))
        if(cx<area.contentX+16 || cx>area.contentX+area.width-32)
            area.contentX=Math.max(0,Math.min(area.contentWidth-area.width,cx-area.width/2))
        if (target > area.contentY + area.height-56)
            area.contentY = Math.min(area.contentHeight-area.height,target-area.height+90)
        if (target < area.contentY+40) area.contentY = Math.max(0,target-90)
    }
    function changeZoom(delta) {
        zoom = Math.max(0.7,Math.min(1.6,Math.round((zoom+delta)*10)/10))
        Qt.callLater(keepVisible)
    }
    Component.onCompleted: send({op:"state"})
    onDarkChanged: sheet.requestPaint()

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
    MessageDialog {
        id: confirmDialog
        title: "Änderungen verwerfen?"
        text: "Deine Änderungen sind noch nicht gespeichert."
        buttons: MessageDialog.Discard | MessageDialog.Cancel
        onButtonClicked: function(button, role) { if (button === MessageDialog.Discard) root.proceed(root.pending) }
    }
    Shortcut { sequences: [StandardKey.Undo]; onActivated: root.send({op:"undo"}) }
    Shortcut { sequences: [StandardKey.Redo]; onActivated: root.send({op:"redo"}) }
    Shortcut { sequences: [StandardKey.SaveAs]; onActivated: saveDialog.open() }
    Shortcut { sequences: [StandardKey.Save]; onActivated: root.save() }
    Shortcut { sequences: [StandardKey.Open]; onActivated: root.guard("open") }
    Shortcut { sequences: [StandardKey.New]; onActivated: root.guard("new") }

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
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 17; width: Math.min(350,root.width-(root.width<920?500:640)); elide: Text.ElideMiddle
            horizontalAlignment: Text.AlignHCenter
            text: root.name + (root.stateData.dirty ? "  •":"")
            font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ink
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 12; y: 10; spacing: 4
            Tool { text: root.width<920 ? "Fx":"Animation"; hint:"Animationen"; chosen: !root.reduce; onClicked: root.reduce = !root.reduce }
            Tool { text: root.width<920 ? "Info":"Eigenschaften"; chosen: root.propertiesOpen; onClicked: root.propertiesOpen=!root.propertiesOpen }
            Tool { text: root.dark ? "Hell":"Dunkel"; onClicked: root.dark = !root.dark }
        }
        Rectangle { y: 51; width: parent.width; height: 1; color: root.separator }
        Row {
            x: 12; y: 60; spacing: 5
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
            Tool { text: "Löschen"; hint: "Notenkopf oder Pause entfernen"; onClicked: root.erase() }
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 12; y: 60
            Tool { text: "Rückgängig"; enabled: !!root.stateData.undo; onClicked: root.send({op:"undo"}) }
            Tool { text: "Wiederholen"; enabled: !!root.stateData.redo; onClicked: root.send({op:"redo"}) }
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
        contentHeight: Math.max(height,sheet.height+48)
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        focus: true
        ScrollBar.vertical: ScrollBar {}
        ScrollBar.horizontal: ScrollBar {}
        Keys.onPressed: function(event) {
            if (event.modifiers & (Qt.ControlModifier | Qt.MetaModifier | Qt.AltModifier)) return
            const key = event.key
            if (key===Qt.Key_N && !event.isAutoRepeat) root.writing=!root.writing
            else if (key===Qt.Key_Escape) {root.writing=false;root.warning="";root.rest=false;root.accidental=null}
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
        Canvas {
            id: sheet
            width: Math.round(Math.max(680,Math.min(area.width-64,1120))*root.zoom)
            height: Math.round(width*297/210)
            x: Math.round((area.contentWidth-width)/2); y: 24
            readonly property real unit: width/1120
            property var ghost: null
            function xPos(t) { return 190 + Math.floor(t%32/8)*218 + t%8*25 }
            function yPos(t,l) { return 205+Math.floor(t/32)*246+l*104 }
            Rectangle {
                visible: root.slot<128
                x: (sheet.xPos(root.slot)-6)*sheet.unit
                y: (sheet.yPos(root.slot,root.staff)-32)*sheet.unit
                height: 64*sheet.unit
                width: (root.writing ? 2:24)*sheet.unit
                color: root.ink; opacity: root.writing ? 1:0.13
            }
            Text {
                readonly property var pos: sheet.ghost
                visible: root.writing && !!pos
                text: root.rest ? ["\ue4e3","\ue4e4","\ue4e5","\ue4e6"][-root.length]
                     : root.length===0 ? "\ue0a2":root.length===-1 ? "\ue0a3":"\ue0a4"
                font.family: "Bravura"; font.pixelSize: Math.round(36*sheet.unit)
                color: root.ink; opacity: 0.4
                x: pos ? sheet.xPos(pos.slot)*sheet.unit : 0
                y: pos ? (sheet.yPos(pos.slot,pos.staff)+(root.rest ? (root.length===0?-9:0):((pos.staff===0?6:-6)-pos.pitch)*4.5))*sheet.unit-baselineOffset:0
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
                if(hit)return {staff:line,slot:hit.slot,pitch:(line===0?6:-6)+Math.round(-dy/4.5)}
                const t=Math.max(0,Math.min(8-snap,Math.round(raw/snap)*snap))
                return {staff:line,slot:row*32+col*8+t,pitch:(line===0?6:-6)-Math.round(dy/4.5)}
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
                onClicked: function(mouse) {
                    area.forceActiveFocus()
                    const pos=sheet.hit(mouse.x,mouse.y)
                    if (!pos) return
                    if (root.writing) root.writeAt(pos.staff,pos.slot,pos.pitch,root.rest,true)
                    else {root.staff=pos.staff;root.slot=pos.slot;root.step=pos.pitch;root.warning=""}
                }
            }
            onPaint: {
                const ctx=getContext("2d")
                ctx.reset()
                ctx.scale(unit,unit)
                ctx.fillStyle=root.paper
                ctx.fillRect(0,0,1120,1584)
                ctx.fillStyle=root.dark?"#f5f5f5":"#171717"; ctx.strokeStyle=ctx.fillStyle
                function line(a,b,c,d,w) {
                    ctx.beginPath();ctx.lineWidth=w
                    ctx.moveTo(a,b);ctx.lineTo(c,d);ctx.stroke()
                }
                function glyph(s,x,y,size) {
                    ctx.font=size+"px Bravura"
                    ctx.fillText(s,x,y)
                }
                function drawEvent(e,signs) {
                    const x=sheet.xPos(e.slot), center=sheet.yPos(e.slot,e.staff), n=e.length
                    if (!e.pitches.length) {
                        glyph(["\ue4e3","\ue4e4","\ue4e5","\ue4e6"][-n],x,center+(n===0?-9:0),36)
                        return
                    }
                    let column=0
                    for(let i=0;i<e.pitches.length;i++) {
                        const pitch=e.pitches[i], sign=e.alterations[i]
                        if((signs.get(pitch)||0)!==sign) {
                            glyph(["\ue260","\ue261","\ue262"][sign+1],x-11-10*column,center+((e.staff===0?6:-6)-pitch)*4.5,36)
                            column++
                        }
                        signs.set(pitch,sign)
                    }
                    const offsets=e.pitches.map(p=>(e.staff===0?6:-6)-p).sort((a,b)=>a-b)
                    const top=offsets[0], bottom=offsets[offsets.length-1], up=bottom+top>0
                    for (let j=6;j<=Math.max(-top,bottom);j+=2) {
                        if (j<=bottom) line(x-3,center+j*4.5,x+14,center+j*4.5,1.35)
                        if (j<=-top) line(x-3,center-j*4.5,x+14,center-j*4.5,1.35)
                    }
                    if(up) offsets.reverse()
                    let previous=100, displaced=false
                    for(const diff of offsets) {
                        displaced=Math.abs(diff-previous)===1 && !displaced
                        const dx=displaced ? (up?1:-1)*(n===0?14:9.7):0
                        glyph(n===0?"\ue0a2":n===-1?"\ue0a3":"\ue0a4",x+dx,center+diff*4.5,36)
                        previous=diff
                    }
                    if(n===0)return
                    const xx=x+(up ? 10.3:0.6)
                    const end=center+(up ? Math.min(0,top*4.5-32):Math.max(0,bottom*4.5+32))
                    line(xx,center+(up?bottom:top)*4.5,xx,end,1.2)
                    if(n===-3)glyph(up?"\ue240":"\ue241",xx-0.5,end,36)
                }
                const events=new Map()
                for(const e of root.stateData.events) {
                    const key=e.staff*16+Math.floor(e.slot/8)
                    if(!events.has(key))events.set(key,[])
                    events.get(key).push(e)
                }
                ctx.font="46px 'Source Serif 4'"
                ctx.fillText(root.name,560-ctx.measureText(root.name).width/2,104)
                ctx.font="17px Inter"
                ctx.fillText("Klavier",531,137)
                for(let r=0;r<4;r++) {
                    const center=205+r*246
                    for(let l=0;l<2;l++) {
                        const cy=center+l*104
                        for(let i=-2;i<=2;i++)line(80,cy+i*9,1040,cy+i*9,0.9)
                        glyph(l===0?"\ue050":"\ue062",89,cy+(l===0?9:-9),36)
                        if (r===0) {
                            glyph("\ue084",132,cy-9,36);glyph("\ue084",132,cy+9,36)
                        }
                        for (let b=0;b<4;b++) {
                            const bar=events.get(l*16+r*4+b)
                            if (bar) {
                                const signs=new Map()
                                for(const event of bar.sort((a,b)=>a.slot-b.slot))drawEvent(event,signs)
                            }
                            else glyph("\ue4e3",262+218*b,cy-9,36)
                        }
                    }
                    line(80,center-18,80,center+122,1.4)
                    for(let k=1;k<=4;k++)line(k===4 ? 1040:169+k*218,center-18,k===4?1040:169+k*218,center+122,1.25)
                    ctx.font="12px Inter";ctx.fillStyle=root.muted
                    ctx.fillText(String(4*r+1),78,center-37);ctx.fillStyle=root.ink
                }
            }
        }
    }
    Rectangle {
        y: parent.height-32; height: 32; width: parent.width; color: root.surface
        Text {
            x: 16; anchors.verticalCenter: parent.verticalCenter; color: root.muted; font.pixelSize: 12
            width: parent.width-226; elide: Text.ElideRight
            text: root.warning || (root.slot===128 ? "Ende des Stücks" : "Takt "+(Math.floor(root.slot/8)+1)+"   /   "+(root.staff===0?"Rechte Hand":"Linke Hand")+"     ·     "+(root.writing?"C D E F G A H   ·   ⇧ Akkord   ·   0 Pause   ·   Esc Auswahl":"N zum Schreiben   ·   ↑ ↓ Hand wechseln"))
        }
        Row {
            anchors.right: parent.right; anchors.rightMargin: 10
            Tool {text:"−";hint:"Verkleinern";onClicked:root.changeZoom(-0.1)}
            Tool {text:Math.round(root.zoom*100)+" %";hint:"Auf Breite anpassen";onClicked:root.zoom=1}
            Tool {text:"+";hint:"Vergrößern";onClicked:root.changeZoom(0.1)}
        }
    }
}
