// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

// Schmale Werkzeugpalette am linken Rand (Acrobat: schwebende Werkzeugleiste).
// Sie füllt die Höhe nach unten aus: so viele Werkzeuge wie Platz haben, der
// Rest steckt hinter „…“. Farbe und Stärke stehen in der Optionenleiste darüber.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import AbolosPdf

Rectangle {
    id: pal
    property var fenster
    SystemPalette { id: sysPal }
    color: sysPal.window
    implicitWidth: 48
    Layout.preferredWidth: 48
    Layout.fillHeight: true

    readonly property int knopfHoehe: 40
    // so viele Werkzeuge, wie in die Palette passen; „…“ braucht nur dann einen
    // Platz, wenn wirklich etwas überbleibt — sonst bleibt die Höhe frei nutzbar
    readonly property int passend: Math.floor((height - 12) / (knopfHoehe + 2))
    readonly property int sichtbar: fenster.werkzeugListe.length > passend
                                    ? Math.max(2, passend - 1) : fenster.werkzeugListe.length
    readonly property var direkt: fenster.werkzeugListe.slice(0, sichtbar)
    readonly property var ueberlauf: fenster.werkzeugListe.slice(sichtbar)

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 4
        spacing: 2

        Repeater {
            model: pal.direkt
            delegate: ToolButton {
                required property var modelData
                Layout.fillWidth: true
                Layout.preferredHeight: pal.knopfHoehe
                text: modelData.text
                font.pixelSize: 18
                checkable: true
                checked: fenster.werkzeug === modelData.id
                onClicked: fenster.werkzeugSetzen(modelData.id)
                ToolTip.visible: hovered
                ToolTip.text: fenster.tipp(modelData.name, "werkzeug_" + modelData.id)
                // Werkzeugfarbe als Strich unter dem Knopf
                Rectangle {
                    visible: fenster.farben[modelData.id] !== undefined
                    anchors.bottom: parent.bottom
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: parent.width * 0.55
                    height: 3
                    color: fenster.farben[modelData.id] || "transparent"
                }
            }
        }

        // „…“ nur, wenn Werkzeuge nicht in die Höhe passen
        ToolButton {
            id: mehr
            visible: pal.ueberlauf.length > 0
            Layout.fillWidth: true
            Layout.preferredHeight: pal.knopfHoehe
            text: "…"
            font.pixelSize: 18
            onClicked: mehrMenue.popup()
            ToolTip.visible: hovered
            ToolTip.text: "Weitere Werkzeuge"
        }

        Menu {
            id: mehrMenue
            Repeater {
                model: pal.ueberlauf
                delegate: MenuItem {
                    required property var modelData
                    text: modelData.text + "  " + modelData.name
                    onTriggered: fenster.werkzeugSetzen(modelData.id)
                }
            }
        }

        Item { Layout.fillHeight: true }
    }
}
