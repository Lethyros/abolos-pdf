// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

// Eigenschaften einer Anmerkung: Kommentar, Darstellung (Farben, Rahmen, Füllung),
// Autor, Betreff und „Gesperrt“. Geänderte Felder werden über Dokument.eigenschaftenSetzen
// ins PDF geschrieben (Acrobat-Kommentare: Abschnitt 3 „Bearbeiten jeder Markierung“).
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
    standardButtons: Dialog.Ok | Dialog.Cancel

    property var fenster
    property var anm: null
    // sichtbare Felder je Anmerkungsart
    readonly property bool textfeld: anm ? anm.typ === "Textfeld" : false
    readonly property bool form: anm ? ["Rechteck", "Ellipse"].indexOf(anm.typ) >= 0 : false
    readonly property bool linie: anm ? ["Linie", "Pfeil"].indexOf(anm.typ) >= 0 : false
    readonly property bool farbeNur: anm ? ["Hervorhebung", "Unterstreichung", "Durchstreichung",
                                            "Wellenlinie", "Notiz"].indexOf(anm.typ) >= 0 : false
    readonly property bool darstellung: anm ? !farbeNur && anm.typ !== "Bild" : false
    readonly property bool hatFlaeche: textfeld || form
    readonly property bool anhang: anm ? anm.typ === "Dateianhang" : false

    // Arbeitswerte der Darstellung
    property color farbe: "#c00000"
    property color rahmenfarbe: "#c00000"
    property color fuellung: "#fffff0"
    property int rahmenStufe: 1      // 0 = keiner, 1 = dünn, 2 = mittel, 3 = kräftig
    property int fuellungStufe: 2    // 0 = durchsichtig, 1 = halb, 2 = deckend
    property int farbziel: 0         // 0 = Farbe, 1 = Rahmenfarbe, 2 = Füllfarbe
    property int anfangIndex: 0
    property int endeIndex: 0
    property int statusIndex: 0
    property bool haken: false
    property int strichstilIndex: 0

    readonly property var rahmenWerte: [0, 0.5, 1.5, 3]
    readonly property var rahmenNamen: ["keiner", "dünn (0,5)", "mittel (1,5)", "kräftig (3)"]
    readonly property var deckNamen: ["durchsichtig", "halb", "deckend"]

    function oeffnen(a) {
        anm = a
        kommentar.text = a.inhalt || ""
        autor.text = a.autor || ""
        betreff.text = a.betreff !== undefined && a.betreff !== null ? a.betreff : (a.typ || "")
        gesperrt.checked = !!a.gesperrt
        farbe = a.farbe || "#c00000"
        rahmenfarbe = a.rahmenfarbe || farbe
        fuellung = a.fuellung || "#fff0f0"
        // Stufen aus den gespeicherten Werten zurückrechnen
        var r = a.rahmen !== undefined && a.rahmen !== null ? a.rahmen : 0.5
        rahmenStufe = r <= 0.05 ? 0 : r < 1 ? 1 : (r < 2.5 ? 2 : 3)
        var al = alphaVon(fuellung)
        fuellungStufe = al <= 0.02 ? 0 : (al < 0.75 ? 1 : 2)
        anfangIndex = Math.max(0, fenster.linienenden.indexOf(a.anfang || "kein Ende"))
        endeIndex = Math.max(0, fenster.linienenden.indexOf(a.ende || "kein Ende"))
        statusIndex = Math.max(0, fenster.pruefstatus.indexOf(a.status || "keiner"))
        haken = !!a.haken
        strichstilIndex = a.strichstil || 0
        open()
    }

    // Farben als Zeichenkette zerlegen (kein Zurückschreiben in Eigenschaften: das erzeugt
    // eine Bindungsschleife)
    function teile(c) {
        var s = String(c).replace("#", "")
        if (s.length === 6) s = "ff" + s
        return { a: parseInt(s.slice(0, 2), 16) / 255, r: parseInt(s.slice(2, 4), 16) / 255,
                 g: parseInt(s.slice(4, 6), 16) / 255, b: parseInt(s.slice(6, 8), 16) / 255 }
    }

    function mitAlpha(c, al) {
        var t = teile(c)
        return Qt.rgba(t.r, t.g, t.b, al)
    }

    function alphaVon(c) { return teile(c).a }

    function farbeHex(c) {
        var t = teile(c)
        function z(n) { return ("0" + Math.round(n * 255).toString(16)).slice(-2) }
        return "#" + z(t.a) + z(t.r) + z(t.g) + z(t.b)
    }

    onAccepted: {
        if (!anm) return
        var e = {}
        if (darstellung || farbeNur) {
            e.farbe = farbeHex(farbe)
            if (darstellung) {
                e.rahmenfarbe = farbeHex(rahmenfarbe)
                e.rahmen = rahmenWerte[rahmenStufe]
                e.fuellung = farbeHex(mitAlpha(fuellung, fuellungStufe === 0 ? 0 : (fuellungStufe === 1 ? 0.5 : 1)))
                if (form) e.strichstil = strichstilIndex
            }
            if (linie) {
                e.anfang = fenster.linienenden[anfangIndex]
                e.ende = fenster.linienenden[endeIndex]
            }
        }
        e.inhalt = kommentar.text
        e.autor = autor.text
        e.betreff = betreff.text
        e.gesperrt = gesperrt.checked
        e.status = statusIndex > 0 ? fenster.pruefstatus[statusIndex] : ""
        e.haken = haken
        fenster.meldung(Dokument.eigenschaftenSetzen(anm.seite, anm.index, JSON.stringify(e)))
    }

    ColorDialog {
        id: wahl
        onAccepted: {
            if (dialog.farbziel === 0) dialog.farbe = selectedColor
            else if (dialog.farbziel === 1) dialog.rahmenfarbe = selectedColor
            else dialog.fuellung = dialog.mitAlpha(selectedColor, dialog.alphaVon(dialog.fuellung))
        }
    }

    FileDialog {
        id: anhangZiel
        title: "Anhang speichern"
        fileMode: FileDialog.SaveFile
        onAccepted: {
            if (dialog.anm)
                fenster.meldung(Dokument.anhangSpeichern(dialog.anm.seite, dialog.anm.index, selectedFile.toString()))
        }
    }

    function farbeWaehlen(ziel, aktuell) {
        farbziel = ziel
        wahl.selectedColor = aktuell
        wahl.open()
    }

    function antwortSenden() {
        if (!anm || antwortFeld.text.trim() === "") return
        var f = Dokument.antwortHinzufuegen(anm.seite, anm.index, antwortFeld.text.trim())
        if (f) { fenster.meldung(f); return }
        antwortFeld.text = ""
        // Eintrag neu holen, damit der Thread wächst
        var l = JSON.parse(Dokument.anmerkungenJson())
        for (var i = 0; i < l.length; i++)
            if (l[i].seite === anm.seite && l[i].index === anm.index) { anm = l[i]; break }
    }

    contentItem: ColumnLayout {
        spacing: 10

        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: dialog.anm ? dialog.anm.typ + " auf Seite " + (dialog.anm.seite + 1)
                             + (dialog.anm.datum ? "  ·  " + dialog.anm.datum : "") : ""
            font.bold: true
        }

        // ---------------------------------------------------------- Darstellung
        GridLayout {
            columns: 4
            columnSpacing: 8
            rowSpacing: 6
            visible: dialog.darstellung || dialog.farbeNur

            Label { text: "Farbe"; visible: dialog.darstellung || dialog.farbeNur }
            Rectangle {
                visible: dialog.darstellung || dialog.farbeNur
                width: 28; height: 20; radius: 3
                color: dialog.farbe
                border.color: "#60000000"
                MouseArea { anchors.fill: parent; onClicked: dialog.farbeWaehlen(0, dialog.farbe) }
            }
            Item { visible: dialog.farbeNur; Layout.columnSpan: 2 }

            Label { text: dialog.textfeld ? "Rahmen" : "Stärke"; visible: dialog.darstellung }
            ComboBox {
                visible: dialog.darstellung
                model: dialog.rahmenNamen
                currentIndex: dialog.rahmenStufe
                onActivated: (i) => dialog.rahmenStufe = i
            }
            Label { text: "Rahmenfarbe"; visible: dialog.hatFlaeche }
            Rectangle {
                visible: dialog.hatFlaeche
                width: 28; height: 20; radius: 3
                color: dialog.rahmenStufe === 0 ? Qt.rgba(0, 0, 0, 0.1) : dialog.rahmenfarbe
                border.color: "#60000000"
                MouseArea { anchors.fill: parent; onClicked: dialog.farbeWaehlen(1, dialog.rahmenfarbe) }
            }

            Label { text: "Hintergrund"; visible: dialog.hatFlaeche }
            ComboBox {
                visible: dialog.hatFlaeche
                model: dialog.deckNamen
                currentIndex: dialog.fuellungStufe
                onActivated: (i) => dialog.fuellungStufe = i
            }
            Label { text: "Füllfarbe"; visible: dialog.hatFlaeche }
            Rectangle {
                visible: dialog.hatFlaeche
                width: 28; height: 20; radius: 3
                color: dialog.fuellungStufe === 0 ? Qt.rgba(0, 0, 0, 0.1) : dialog.mitAlpha(dialog.fuellung, 1)
                border.color: "#60000000"
                MouseArea { anchors.fill: parent; onClicked: dialog.farbeWaehlen(2, dialog.fuellung) }
            }

            Label { text: "Strich"; visible: dialog.form }
            ComboBox {
                visible: dialog.form
                model: ["durchgezogen", "gestrichelt", "gepunktet"]
                currentIndex: dialog.strichstilIndex
                onActivated: (i) => dialog.strichstilIndex = i
            }
            Item { visible: dialog.form; Layout.columnSpan: 2 }

            Label { text: "Anfang"; visible: dialog.linie }
            ComboBox {
                visible: dialog.linie
                model: fenster.linienenden
                currentIndex: dialog.anfangIndex
                onActivated: (i) => dialog.anfangIndex = i
            }
            Label { text: "Ende"; visible: dialog.linie }
            ComboBox {
                visible: dialog.linie
                model: fenster.linienenden
                currentIndex: dialog.endeIndex
                onActivated: (i) => dialog.endeIndex = i
            }
        }

        // ---------------------------------------------------------- Kommentar
        Label { text: dialog.linie ? "Beschriftung (über der Linie)" : "Kommentar"; visible: !!dialog.anm }
        ScrollView {
            Layout.fillWidth: true
            Layout.preferredHeight: 110
            TextArea {
                id: kommentar
                wrapMode: TextArea.Wrap
                placeholderText: "Kommentar eingeben …"
            }
        }

        // ---------------------------------------------------------- Antworten
        Label {
            visible: dialog.anm && dialog.anm.antworten && dialog.anm.antworten.length > 0
            text: "Antworten (" + (dialog.anm && dialog.anm.antworten ? dialog.anm.antworten.length : 0) + ")"
            font.bold: true
        }
        Repeater {
            model: dialog.anm && dialog.anm.antworten ? dialog.anm.antworten : []
            delegate: Rectangle {
                required property var modelData
                Layout.fillWidth: true
                Layout.leftMargin: 12
                implicitHeight: antwortText.implicitHeight + 16
                color: palette.alternateBase
                radius: 4
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 6
                    spacing: 0
                    Label {
                        Layout.fillWidth: true
                        text: modelData.autor + "  ·  " + modelData.zeit
                        font.pointSize: 8
                        color: palette.placeholderText
                    }
                    Label {
                        id: antwortText
                        Layout.fillWidth: true
                        text: modelData.text
                        wrapMode: Text.WordWrap
                    }
                }
            }
        }
        RowLayout {
            visible: !!dialog.anm
            spacing: 8
            TextField {
                id: antwortFeld
                Layout.fillWidth: true
                placeholderText: "Antwort hinzufügen …"
                onAccepted: dialog.antwortSenden()
            }
            Button { text: "Senden"; onClicked: dialog.antwortSenden() }
        }

        // ---------------------------------------------------------- Anhang
        Button {
            visible: dialog.anhang
            text: "Anhang speichern …"
            onClicked: anhangZiel.open()
        }

        // ---------------------------------------------------------- Allgemein
        RowLayout {
            spacing: 8
            Label { text: "Autor" }
            TextField { id: autor; Layout.fillWidth: true }
        }
        RowLayout {
            spacing: 8
            Label { text: "Betreff" }
            TextField { id: betreff; Layout.fillWidth: true }
        }
        RowLayout {
            spacing: 8
            Label { text: "Status" }
            ComboBox {
                Layout.preferredWidth: 160
                model: fenster.pruefstatus
                currentIndex: dialog.statusIndex
                onActivated: (i) => dialog.statusIndex = i
            }
            CheckBox {
                text: "Mit Häkchen markieren"
                checked: dialog.haken
                onToggled: dialog.haken = checked
            }
        }
        CheckBox { id: gesperrt; text: "Gesperrt (nicht verschiebbar oder löschbar)" }
    }

    footer: DialogButtonBox {
        Button {
            text: "Löschen"
            DialogButtonBox.buttonRole: DialogButtonBox.DestructiveRole
        }
        Button { text: "OK"; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        Button { text: "Abbrechen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
        onDiscarded: {
            if (dialog.anm) fenster.meldung(Dokument.loeschen(dialog.anm.seite, dialog.anm.index))
            dialog.close()
        }
    }
}
