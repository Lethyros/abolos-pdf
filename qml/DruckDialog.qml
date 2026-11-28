// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

// Druckdialog: Drucker, Exemplare, Seitenbereich, Markierungen (Acrobat 6:
// „Dokument“ bzw. „Dokument und Markierungen“). Ohne Drucker gibt es
// „Als PDF-Datei …“ — gedruckt wird über Qt PrintSupport (cpp/drucker.cpp).
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import AbolosPdf

Dialog {
    id: dialog
    modal: true
    anchors.centerIn: Overlay.overlay
    width: Math.min(fenster.width - 80, 520)

    property var fenster
    property var drucker: []
    property int druckerIndex: 0
    property int exemplare: 1
    property int umfang: 0          // 0 = alle Seiten, 1 = aktuelle Seite
    property bool markierungen: true

    readonly property bool alsPdf: drucker[druckerIndex] === "Als PDF-Datei …"

    function oeffnen() {
        drucker = Dokument.druckerListe().split("\n").filter(function(x) { return x !== "" })
        if (!drucker.length) drucker = ["Als PDF-Datei …"]
        // erster echter Drucker, sonst die PDF-Datei
        druckerIndex = drucker.length > 1 ? 0 : drucker.length - 1
        exemplare = 1
        umfang = 0
        markierungen = true
        open()
    }

    function druckenStarten() {
        if (alsPdf) {
            pdfZiel.open()
            return
        }
        abschicken("")
    }

    property var ausstehend: null

    // Druckauftrag erst im nächsten Takt: dann sieht man die Meldung, bevor
    // das Rendern und Drucken den Bedien-Thread kurz festhält
    Timer {
        id: druckTimer
        interval: 1
        onTriggered: {
            var d = dialog.ausstehend
            dialog.ausstehend = null
            if (!d) return
            var f = Dokument.drucken(drucker[druckerIndex], d.ziel, d.optionen)
            fenster.meldung(f)
            dialog.close()
        }
    }

    function abschicken(ziel) {
        var von = umfang === 1 ? fenster.aktuelleSeite : 0
        var bis = umfang === 1 ? fenster.aktuelleSeite : Dokument.seitenzahl - 1
        var optionen = JSON.stringify({ titel: Dokument.titel, exemplare: exemplare,
                                        von: von, bis: bis, markierungen: markierungen })
        ausstehend = { ziel: ziel, optionen: optionen }
        fenster.meldung("Wird gedruckt …")
        druckTimer.start()
    }

    FileDialog {
        id: pdfZiel
        title: "Drucken als PDF-Datei"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "pdf"
        nameFilters: ["PDF-Dokumente (*.pdf)"]
        onAccepted: dialog.abschicken(selectedFile.toString())
    }

    contentItem: ColumnLayout {
        spacing: 10

        RowLayout {
            spacing: 8
            Label { text: "Drucker" }
            ComboBox {
                id: druckerWahl
                Layout.fillWidth: true
                model: dialog.drucker
                currentIndex: dialog.druckerIndex
                onActivated: (i) => dialog.druckerIndex = i
            }
        }
        RowLayout {
            spacing: 8
            Label { text: "Exemplare" }
            SpinBox {
                from: 1
                to: 99
                value: dialog.exemplare
                onValueModified: dialog.exemplare = value
            }
            Item { Layout.fillWidth: true }
            Label { text: "Umfang" }
            ComboBox {
                model: ["Alle Seiten", "Aktuelle Seite"]
                currentIndex: dialog.umfang
                onActivated: (i) => dialog.umfang = i
            }
        }
        CheckBox {
            text: "Markierungen drucken (Acrobat: „Dokument und Markierungen“)"
            checked: dialog.markierungen
            onToggled: dialog.markierungen = checked
        }
        Label {
            Layout.fillWidth: true
            visible: dialog.alsPdf
            wrapMode: Text.WordWrap
            text: "Es wird keine Datei gedruckt, sondern eine PDF-Datei erzeugt."
            color: palette.placeholderText
        }
    }

    footer: DialogButtonBox {
        Button { text: "Drucken"; onClicked: dialog.druckenStarten() }
        Button { text: "Abbrechen"; onClicked: dialog.reject() }
    }
}
