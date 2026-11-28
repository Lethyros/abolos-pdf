// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

// Schmale Leiste am rechten Rand (Acrobat: senkrechte Symbolleiste).
// Oben die Bereiche (E–H: Anmerkungen, Inhalt, Lesezeichen, Suche), in der Mitte
// die Seitensteuerung, unten Drehen, Drucken und Zoom (J–L).
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import AbolosPdf

Rectangle {
    id: leiste
    property var fenster
    SystemPalette { id: sysPal }
    color: sysPal.window
    implicitWidth: 48
    Layout.preferredWidth: 48
    Layout.fillHeight: true

    // Eingabe des Seitenfelds anfordern (Aktion "gehe_zu_seite")
    function seiteFokus() { seitenFeld.forceActiveFocus(); seitenFeld.selectAll() }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 4
        spacing: 2

        // Bereiche der Seitenleiste
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "🗨"
            font.pixelSize: 17
            onClicked: fenster.bereichOeffnen(2)
            ToolTip.visible: hovered
            ToolTip.text: "Anmerkungen"
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "☰"
            font.pixelSize: 17
            onClicked: fenster.bereichOeffnen(0)
            ToolTip.visible: hovered
            ToolTip.text: "Inhalt"
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "🔖"
            font.pixelSize: 15
            onClicked: fenster.bereichOeffnen(1)
            ToolTip.visible: hovered
            ToolTip.text: "Lesezeichen"
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "🔍"
            font.pixelSize: 15
            onClicked: fenster.bereichOeffnen(3)
            ToolTip.visible: hovered
            ToolTip.text: "Suche"
        }

        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: sysPal.dark }

        // Seitensteuerung
        TextField {
            id: seitenFeld
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            enabled: Dokument.seitenzahl > 0
            text: activeFocus ? text : (Dokument.seitenzahl > 0 ? String(fenster.aktuelleSeite + 1) : "")
            validator: IntValidator { bottom: 1; top: Math.max(1, Dokument.seitenzahl) }
            onAccepted: { fenster.springeZu(parseInt(text) - 1, null, false); forceActiveFocus() }
            ToolTip.visible: hovered
            ToolTip.text: "Seitennummer eingeben"
        }
        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: "/ " + Dokument.seitenzahl
            font.pointSize: 8
            color: sysPal.dark
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            text: "▲"
            enabled: Dokument.seitenzahl > 0
            onClicked: fenster.aktion("vorige_seite")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Vorige Seite", "vorige_seite")
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            text: "▼"
            enabled: Dokument.seitenzahl > 0
            onClicked: fenster.aktion("naechste_seite")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Nächste Seite", "naechste_seite")
        }

        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: sysPal.dark }

        // Drehen, Drucken
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "⟳"
            font.pixelSize: 17
            enabled: Dokument.seitenzahl > 0
            onClicked: fenster.aktion("drehen_rechts")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Im Uhrzeigersinn drehen", "drehen_rechts")
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            text: "🖨"
            font.pixelSize: 15
            enabled: Dokument.seitenzahl > 0
            onClicked: fenster.aktion("drucken")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Drucken", "drucken")
        }

        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: sysPal.dark }

        // Zoom
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            text: "+"
            onClicked: fenster.aktion("zoom_rein")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Vergrößern", "zoom_rein")
        }
        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: Math.round(fenster.zoom * 100) + "%"
            font.pointSize: 7
            color: sysPal.dark
        }
        ToolButton {
            Layout.fillWidth: true
            Layout.preferredHeight: 36
            text: "−"
            onClicked: fenster.aktion("zoom_raus")
            ToolTip.visible: hovered
            ToolTip.text: fenster.tipp("Verkleinern", "zoom_raus")
        }

        Item { Layout.fillHeight: true }
    }
}
