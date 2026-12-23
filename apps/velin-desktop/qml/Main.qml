// SPDX-License-Identifier: GPL-3.0-or-later

// Der native Anwendungsteil injiziert im Durchstich der Etappe 1 die
// unveränderliche Rust-Brücke als Kontextobjekt. qmllint kann diese
// Laufzeitbindung nicht aus dem QML-Modul ableiten.
// qmllint disable unqualified

import QtQuick

Window {
    id: root

    width: 760
    height: 520
    minimumWidth: 760
    minimumHeight: 520
    visible: true
    title: "Vélin · Technische Basis"
    color: "#E9E9E9"

    Rectangle {
        anchors.fill: parent
        anchors.margins: 32
        color: "#F8F8F8"
        border.color: "#DADADA"
        border.width: 1
        radius: 8

        Column {
            id: content
            anchors.fill: parent
            anchors.margins: 32
            spacing: 16

            Text {
                text: "VÉLIN"
                color: "#575757"
                font.pixelSize: 12
                font.weight: Font.Medium
                font.letterSpacing: 2
            }

            Text {
                text: "Technische Basis · Etappe 1"
                color: "#191919"
                font.pixelSize: 32
                font.weight: Font.DemiBold
            }

            Text {
                width: content.width
                text: "Die Oberfläche liest ihre Laufzeitdaten über die versionierte C-ABI aus dem Rust-Kern."
                color: "#575757"
                font.pixelSize: 13
                wrapMode: Text.WordWrap
                lineHeight: 1.35
            }

            Rectangle {
                width: content.width
                height: statusColumn.height + 40
                color: "#FFFFFF"
                border.color: "#DADADA"
                border.width: 1
                radius: 8

                Column {
                    id: statusColumn
                    anchors.fill: parent
                    anchors.margins: 20
                    spacing: 10

                    Text {
                        text: "Rust ↔ Qt"
                        color: "#191919"
                        font.pixelSize: 15
                        font.weight: Font.DemiBold
                    }

                    Text {
                        text: "Anwendung: " + velinBridge.applicationName
                        color: "#575757"
                        font.pixelSize: 13
                    }

                    Text {
                        text: "Rust-Kern: " + velinBridge.coreVersion
                        color: "#575757"
                        font.pixelSize: 13
                    }

                    Text {
                        text: "C-ABI: Version " + velinBridge.abiVersion
                        color: "#575757"
                        font.pixelSize: 13
                    }

                    Text {
                        text: "Build: " + (velinBridge.debugBuild ? "Debug" : "Release")
                        color: "#575757"
                        font.pixelSize: 13
                    }
                }
            }

            Text {
                width: content.width
                text: "Kein musikalischer Funktionsumfang. Die fachliche Implementierung folgt in Etappe 2."
                color: "#575757"
                font.pixelSize: 12
                wrapMode: Text.WordWrap
            }
        }
    }
}
