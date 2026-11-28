# Kommentarfunktionen in Adobe Acrobat Reader

Referenz zum Funktionsumfang aktueller Reader-Versionen mit der „neuen
Acrobat-Oberfläche“, Stand bis 2026. Die Menünamen schwanken etwas zwischen
Versionen und Sprachpaketen. Deshalb steht oft auch der englische Begriff
dabei.

> **Quelle:** aus Fachwissen zusammengestellt, nicht live in einem Reader
> nachgeprüft. Wo eine Angabe unsicher ist, steht es im Text.

---

## Inhalt

0. [Grundprinzip](#0-grundprinzip)
1. [Wo die Werkzeuge sitzen](#1-wo-die-werkzeuge-sitzen)
2. [Die Werkzeuge im Detail](#2-die-werkzeuge-im-detail)
3. [Bearbeiten jeder Markierung](#3-bearbeiten-jeder-markierung)
4. [Kommentarbereich und Threads](#4-kommentarbereich-und-threads)
5. [Voreinstellungen → Kommentieren](#5-voreinstellungen--kommentieren)
6. [Drucken, Zusammenfassung, Austausch](#6-drucken-zusammenfassung-austausch)
7. [Tastenkürzel](#7-tastenkürzel)
8. [Was nur Acrobat Pro kann](#8-was-nur-acrobat-pro-kann)
9. [Wie die Werkzeuge im PDF gespeichert werden](#9-wie-die-werkzeuge-im-pdf-gespeichert-werden)

---

## 0. Grundprinzip

- **Ein Kommentar ist eine PDF-Annotation.** Er liegt als eigenes Objekt über
  der Seite (im Array `/Annots` der Seite). Der eigentliche Seiteninhalt bleibt
  unverändert. Deshalb kann man Kommentare jederzeit ausblenden, verschieben,
  löschen, exportieren oder beantworten.
- **Reader darf seit Version XI jedes PDF kommentieren und speichern.** Die
  einzige Ausnahme: Die Dokumentrechte verbieten „Kommentieren“, etwa bei einem
  Passwortschutz mit Einschränkungen. Dann sind alle Werkzeuge ausgegraut.
- **Jeder Kommentar trägt Metadaten:**
  - Autor
  - Erstellungs- und Änderungsdatum
  - Typ (in Acrobat „Betreff“ genannt, z. B. „Hervorheben“ oder „Rechteck“)
  - Farbe und Deckkraft
  - optional einen Notiztext
  - Antworten (Thread)
  - Status und ein privates Häkchen
- Gespeichert wird mit **Strg+S** direkt ins PDF.

---

## 1. Wo die Werkzeuge sitzen

**Neue Oberfläche** (Standard seit etwa 2023):

- **Schnellwerkzeugleiste links.** Typischerweise enthält sie:
  - Auswählen
  - *Kommentar hinzufügen* (Notiz)
  - *Text hervorheben*, mit Dropdown für Unterstreichen und Durchstreichen
  - *Freihand zeichnen*, mit Dropdown für den Radierer
  - *Text hinzufügen*
  - „Weitere Werkzeuge“
- **Alle Werkzeuge → Kommentieren** öffnet die vollständige Kommentarleiste mit
  allen Werkzeugen aus Abschnitt 2.
- **Rechts der Kommentarbereich** (Sprechblasen-Symbol). Hier stehen alle
  Kommentare als Karten mit ihren Threads.
- **Kontextleiste:** Wählt man eine Markierung aus, schwebt darüber eine kleine
  Leiste mit Farbe, Deckkraft bzw. Linienstärke, Kommentar, Löschen und „…“ für
  weitere Optionen.
- **Text-Mini-Leiste:** Markiert man Text mit dem Auswahlwerkzeug, erscheint
  eine Leiste mit Hervorheben, Unterstreichen, Durchstreichen, Kopieren usw.
  Dieselben Befehle gibt es auch per Rechtsklick.

**Klassische Oberfläche:** Werkzeuge → Kommentieren öffnet eine zweite
Symbolleiste unter der Hauptleiste. Die Kommentarliste steht rechts.

---

## 2. Die Werkzeuge im Detail

### 2.1 Notiz („Kommentar hinzufügen“ / Sticky Note)

**Bedienung**

- Werkzeug wählen und auf eine Stelle der Seite klicken. Dort erscheint ein
  **Notizsymbol** (Standard: Sprechblase).
- Gleichzeitig öffnet sich das Eingabefeld:
  - neue Oberfläche: als Karte im Kommentarbereich rechts
  - klassische Oberfläche: als gelbes **Popup-Fenster** neben dem Symbol
- Text tippen, dann „Posten“ oder außerhalb klicken.
- Doppelklick auf das Symbol öffnet die Notiz erneut. Das Symbol lässt sich per
  Ziehen verschieben.

**Darstellung**

- Das Symbol hat eine **feste Bildschirmgröße**: Es skaliert nicht mit dem Zoom
  und dreht sich nicht mit der Seite.
- Es gibt 15 Symbole: Kommentar, Hilfe, Einfügen, Schlüssel, Neuer Absatz,
  Notiz, Absatz, Häkchen, Kreis, Kreuz, Pfeil rechts, Zeiger rechts, Stern,
  Pfeil hoch, Pfeil hoch-links.

**Popup-Fenster (klassisch)**

- Die Titelzeile zeigt Autor und Datum/Uhrzeit.
- Das Fenster ist frei verschiebbar und in der Größe änderbar (Ecke ziehen).
- Schließen minimiert nur die Ansicht, der Kommentar bleibt.
- Beim Bearbeiten ist der Text formatierbar über die Texteigenschaften-Leiste
  (**Strg+E**):
  - fett, kursiv, unterstrichen, durchgestrichen
  - hochgestellt und tiefgestellt
  - Schriftgröße, Schriftfarbe, Ausrichtung
- Gespeichert wird das als Rich Text.

**Einstellbare Eigenschaften:** Farbe (gilt für Symbol und Popup-Hintergrund),
Deckkraft, Symbol, Autor, Betreff, „gesperrt“.

### 2.2 Text hervorheben, unterstreichen, durchstreichen

**Voraussetzung:** Das PDF braucht eine echte Textebene. Über Text wird der
Cursor zum I-Balken.

**Bedienung**

- Ziehen vom Start- bis zum Endzeichen. Die Markierung rastet an Zeichengrenzen
  ein.
- Über mehrere Zeilen oder Spalten folgt sie dem **Lesefluss**. Intern entsteht
  pro Zeile ein eigenes Rechteck.
- Alternativer Weg: zuerst Text mit dem Auswahlwerkzeug markieren, dann das
  Werkzeug wählen oder Rechtsklick → „Text hervorheben“.
- **Strg+Ziehen** (Mac vermutlich Cmd) markiert einen **rechteckigen Bereich**
  statt dem Textfluss. Das ist nützlich für Tabellenspalten oder Scans ohne
  OCR.

**Darstellung**

- Hervorhebungen werden multiplikativ über den Text gemischt. Der Text bleibt
  dadurch auch bei kräftigen Farben lesbar.
- Typische Standardfarben: Hervorheben gelb, Durchstreichen rot.
- Einstellbar sind Farbe und Deckkraft.

**Kommentar dazu:** Klick auf die Markierung öffnet das Kommentarfeld. Mit einer
Voreinstellung (Abschnitt 5) wird **der markierte Text automatisch in den
Kommentar kopiert**.

**Einschränkungen**

- Eine fertige Markierung hat **keine Griffe**. Man kann sie nicht nachträglich
  verlängern, sondern muss sie löschen und neu setzen.
- Für **Wellenlinien** (Squiggly) gibt es kein Werkzeug. Wellenlinien aus
  anderen Programmen zeigt Acrobat aber an.

### 2.3 Textkorrekturen (Korrekturzeichen)

Diese Werkzeuge sind für Lektorat und Korrekturlesen gedacht.

| Werkzeug | Bedienung | Ergebnis |
|---|---|---|
| **Notiz zum Ersetzen von Text** (Replace Text) | Text markieren, Werkzeug wählen, neuen Text ins Popup tippen | Alter Text durchgestrichen, blaues Einfügezeichen ‸ am Ende, Popup mit dem Ersatztext. Beides ist zu **einem** Kommentar gruppiert. |
| **Text an Cursorposition einfügen** (Insert Text) | In den Text klicken (Cursor zwischen zwei Zeichen), dann tippen | Einfügezeichen ‸ plus Popup mit dem einzufügenden Text. **Enter** setzt eine Absatzmarke, **Leertaste** eine Leerzeichen-Markierung. |
| **Notiz zu Text hinzufügen** | Text markieren, Werkzeug wählen | Hervorhebung, deren Kommentarfeld sofort offen ist |
| Löschung | Text markieren, Entf oder Rücktaste (bei aktivem Kommentieren-Werkzeug) | Durchstreichung als Lösch-Markierung |

Ebenfalls bei aktivem Kommentieren-Werkzeug kann man markierten Text oft einfach
überschreiben. Dann entsteht direkt ein Ersetzen-Kommentar. Das hängt etwas von
der Version ab.

### 2.4 Text direkt auf der Seite

**Textkommentar hinzufügen** (T-Symbol, „Text hinzufügen“)

- Klicken, und es erscheint ein Cursor. Der getippte Text steht **ohne Rahmen**
  direkt auf der Seite, wie mit einer Schreibmaschine.
- Formatierung über die Leiste: Schriftart, Schriftgröße, Farbe, fett, kursiv,
  unterstrichen, Ausrichtung.
- Doppelklick bearbeitet den Text erneut. Ein einfacher Klick wählt das Objekt
  zum Verschieben aus.

**Textfeld hinzufügen** (unter den Zeichenwerkzeugen)

- Klick erzeugt ein Feld in Standardbreite. Durch Ziehen legt man die Breite
  selbst fest.
- Der Text **bricht automatisch um**, das Feld wächst nach unten.
- Rahmen: Farbe, Stärke, Stil (durchgezogen, gestrichelt, wolkig).
- Außerdem Füllfarbe (Standard: keine) und Deckkraft.
- Die Formatierung ist **zeichenweise**: Einzelne Wörter können fett oder farbig
  sein.
- Griffe an Ecken und Kanten. Eine geänderte Breite verschiebt den
  Zeilenumbruch.

**Textlegende hinzufügen** (Callout)

- 1. Klick setzt die **Pfeilspitze** (den Zielpunkt).
- 2. Klick setzt die Position des **Textfelds**.
- Danach hat die Legende drei unabhängige Griffe: Spitze, Knickpunkt und
  Textfeld.
- Der Stil des Linienendes ist wählbar. Der Text verhält sich wie beim
  Textfeld.

Keines dieser Werkzeuge ändert den echten PDF-Text. Das kann nur Acrobat Pro mit
„PDF bearbeiten“.

### 2.5 Freihand zeichnen und Radierer

**Freihand zeichnen** (Pencil / Ink)

- Zeichnen mit Maus, Stift oder Touch. Die Striche werden geglättet.
- Einstellbar: Farbe, Stärke (etwa 1–12 pt), Deckkraft.
- Mehrere Striche kurz hintereinander landen in der Regel im **selben
  Kommentarobjekt**. Danach wählt und verschiebt man sie gemeinsam.
- Ausgewählt zeigt die Zeichnung eine Umrandung mit Griffen. Beim Skalieren
  werden die Striche mitskaliert.

**Freihand löschen** (Radierer)

- Radiert **nur Freihand-Striche**. Andere Kommentare und den PDF-Inhalt fasst
  er nicht an.
- Teilt man einen Strich in der Mitte, entstehen zwei Teilstriche.

### 2.6 Zeichenwerkzeuge (Formen)

| Form | Bedienung | Modifikator | Besondere Eigenschaften |
|---|---|---|---|
| **Rechteck** | Ziehen | Shift = Quadrat | Rahmenfarbe, Füllfarbe, Stärke, Stil (durchgezogen, mehrere Strichmuster, **wolkig**), Deckkraft |
| **Ellipse/Oval** | Ziehen | Shift = Kreis | wie Rechteck |
| **Linie** | Ziehen | Shift = Winkel in 45°-Schritten | Linienanfang und -ende (s. u.), Füllfarbe für geschlossene Enden, Führungslinien, Beschriftung in bzw. über der Linie |
| **Pfeil** | wie Linie | wie Linie | Linie mit vorbelegter Pfeilspitze |
| **Polygon** | Eckpunkte klicken; Klick auf Startpunkt oder Doppelklick schließt | – | geschlossen, mit Füllfarbe; jeder Eckpunkt einzeln verschiebbar |
| **Verbundene Linien** (Polyline) | Eckpunkte klicken, Doppelklick beendet | – | offen, mit Linienenden |
| **Wolke** | wie Polygon | – | Rand aus Wolkenbögen mit Intensität; typisch in Bau und Technik, um geänderte Bereiche zu umranden |

**Linienenden** (getrennt für Anfang und Ende wählbar):

- Kein Ende
- Offener Pfeil
- Geschlossener Pfeil
- Umgekehrter offener Pfeil
- Umgekehrter geschlossener Pfeil
- Querstrich
- Kreis
- Quadrat
- Raute
- Schrägstrich

**Gemeinsamkeiten aller Formen**

- Jede Form hat ihre eigene Kommentarnotiz.
- Mit einer Voreinstellung wird der **umrandete Text** automatisch in diese
  Notiz kopiert.
- Normalerweise springt Acrobat nach dem Zeichnen zurück zum Auswahlwerkzeug.
  Wer das nicht will, schaltet per Rechtsklick auf das Werkzeug **„Werkzeug
  ausgewählt lassen“** ein.

### 2.7 Stempel

**Palette mit Kategorien** (Namen je nach Sprachversion leicht anders):

- **Dynamisch:** Genehmigt, Vertraulich, Erhalten, Geprüft, Überarbeitet. Beim
  Setzen werden **Name, Datum und Uhrzeit** eingetragen. Der Name kommt aus
  Voreinstellungen → Identität.
- **Hier unterschreiben:** Akzeptiert, Hier abzeichnen, Abgelehnt, Hier
  unterschreiben, Zeuge.
- **Standard-Geschäftsstempel:** Genehmigt, Nicht genehmigt, Entwurf,
  Endgültig, Abgeschlossen, Vertraulich, Zur/Nicht zur Veröffentlichung, Zur
  Kommentierung, Ungültig, Vorläufige Ergebnisse, Nur zur Information.

**Platzieren:** Ein Klick setzt den Stempel in Standardgröße, Ziehen bestimmt
die Größe. Das Seitenverhältnis bleibt dabei erhalten. Neuere Versionen haben
zusätzlich einen **Drehgriff**.

**Eigene Stempel**

- „Benutzerdefinierte Stempel → Erstellen“ aus einer PDF- oder Bilddatei (JPG,
  PNG, BMP, GIF, TIFF …).
- Man vergibt eine Kategorie und einen Namen. Die Stempel liegen in einer
  Bibliothek im Benutzerprofil.
- In vielen Versionen gibt es außerdem „Bild aus Zwischenablage als Stempel
  einfügen“.

### 2.8 Datei anhängen

- Klicken, Datei wählen. Die Datei wird **ins PDF eingebettet** und erscheint
  als Symbol: Büroklammer, Grafik, Pinnwandnadel oder Etikett.
- Doppelklick öffnet oder speichert die Datei.
- Zusätzlich sind die Anhänge im Anhänge-Bereich links aufgelistet.
- Ältere Versionen hatten noch „Audio aufnehmen“. Das ist veraltet bzw.
  entfernt.

### 2.9 Messen

- Gehört streng genommen nicht zu den Kommentarwerkzeugen. Das Ergebnis ist aber
  ein Kommentar.
- Drei Modi: **Abstand**, **Umfang**, **Fläche**.
- Maßstab einstellbar (z. B. 1 cm = 5 m), außerdem Einheit und Genauigkeit.
- **Fangen** (Snapping) an Pfaden, Endpunkten, Mittelpunkten und Schnittpunkten
  von Vektorgrafik.
- Das Ergebnis ist eine bemaßte Linie, Polylinie oder ein Polygon mit
  Beschriftung.

### 2.10 Abgrenzung: Ausfüllen & Unterschreiben

Das ist ein eigenes Werkzeug für Formulare. Es bietet Text, Kreuz, Häkchen,
Punkt, Kreis, Linie sowie Unterschrift und Initialen. Technisch entstehen
ebenfalls Annotationen. Die Bedienung zielt aber auf Formulare und nicht auf
Prüfkommentare.

---

## 3. Bearbeiten jeder Markierung

- **Auswählen:** mit dem Auswahl- oder Handwerkzeug klicken.
  **Mehrfachauswahl** mit Strg+Klick.
- **Verschieben:** ziehen. Feinjustieren mit den Pfeiltasten.
- **Größe ändern:** an den Griffen ziehen. Shift hält dabei die Proportionen.
- **Rechtsklick-Menü bzw. „…“ in der Kontextleiste:**
  - Popup öffnen
  - Antworten
  - Löschen
  - Status festlegen
  - Mit Häkchen markieren
  - Eigenschaften
  - **Aktuelle Eigenschaften als Standard verwenden**
  - Gruppieren bzw. Gruppierung aufheben (bei Mehrfachauswahl)
- **Eigenschaften-Dialog** mit drei Reitern:
  - *Darstellung:* Farbe, Füllung, Stil, Stärke, Deckkraft, Symbol,
    Linienenden
  - *Allgemein:* Autor und Betreff (beide editierbar), Änderungsdatum (nur
    lesbar)
  - *Prüfverlauf:* alle Statusänderungen mit Person und Zeit
  - Dazu die Checkboxen **„Gesperrt“** (verhindert Verschieben, Ändern und
    Löschen) und **„Eigenschaften als Standard verwenden“**
- **Jedes Werkzeug merkt sich** die zuletzt gewählte Farbe und Stärke für den
  nächsten Einsatz.
- **Kopieren und Einfügen** (Strg+C/V) funktioniert auch zwischen Seiten und
  Dokumenten.
- **Rückgängig/Wiederholen:** Strg+Z / Strg+Y.
- **Alle Kommentare ausblenden** über das Optionsmenü des Kommentarbereichs.

---

## 4. Kommentarbereich und Threads

**Aufbau**

- Alle Kommentare stehen als Karten, nach Seiten gruppiert.
- Eine Karte zeigt: Typ-Symbol, Autor, Zeitstempel, Text und die Antworten
  eingerückt darunter.
- **Verknüpfung in beide Richtungen:** Klick auf eine Karte springt zur
  Markierung, Klick auf eine Markierung hebt die Karte hervor.

**Antworten**

- Unter jeder Karte gibt es ein Feld „Antwort hinzufügen“. So entstehen
  beliebig lange Threads.
- Eigene Antworten lassen sich bearbeiten und löschen.

**Status:** Keine, Angenommen, Abgelehnt, Abgebrochen, Abgeschlossen. Die Karte
zeigt dann z. B. „Name hat den Status auf Angenommen gesetzt“. Die Historie
steht im Prüfverlauf.

**Häkchen:** Ein Kontrollkästchen pro Karte zum persönlichen Abhaken.

**Suchen:** Lupe, sucht im Kommentartext.

**Filtern** (Trichter): nach Typ, Prüfer/Autor, Status, Farbe und Häkchen.
Herausgefilterte Kommentare verschwinden auch auf der Seite.

**Sortieren:** u. a. nach Seite, Autor, Datum, Typ, Häkchenstatus und Farbe.

**Optionsmenü (…):**

- Alle erweitern / reduzieren
- In Datendatei exportieren
- Datendatei importieren
- Drucken mit Kommentarzusammenfassung
- Kommentar-Voreinstellungen

---

## 5. Voreinstellungen → Kommentieren

**Anzeige**

- Schriftart und Schriftgrad für den Popup-Text
- **Popup-Deckkraft** (0–100 %)
- Verbindungslinien zwischen Markierung und Popup beim Überfahren mit der Maus
- Popups beim Scrollen sichtbar halten
- Popups beim Überfahren mit der Maus öffnen
- Popups ausblenden, wenn die Kommentarliste offen ist

**Erstellen**

- Popups für andere Kommentare als Notizen automatisch öffnen
- **Immer Anmeldenamen als Autor verwenden.** Ist das aus, gilt der Name aus der
  *Identität*. Bei Anmeldung mit Adobe-ID ist es meist der Kontoname.
- Neue Popups am Seitenrand ausrichten
- **Markierten Text in Kommentare zu Hervorheben, Durchstreichen und
  Unterstreichen kopieren**
- **Umrandeten Text in Kommentare zu Zeichnungen kopieren**

**Drucken:** Notizen und Popups drucken.

---

## 6. Drucken, Zusammenfassung, Austausch

**Druckdialog**, Bereich „Kommentare und Formulare“:

- Dokument
- Dokument und Markierungen
- Dokument und Stempel
- Nur Formularfelder
- Dazu die Schaltfläche **„Kommentare zusammenfassen“**

**Kommentarzusammenfassung**, vier Layouts:

- Dokument und Kommentare mit Verbindungslinien auf getrennten Seiten
- Dasselbe auf einer Seite
- Nur Kommentare
- Dokument und Kommentare mit Folgenummern
- Dazu Optionen: Papierformat, Sortierung, Schriftgröße, Seitenbereich, nur
  Seiten mit Kommentaren

**Export/Import als FDF oder XFDF:** nur die Kommentare, ohne das Dokument.
Damit führt man Kommentare mehrerer Prüfer in einem PDF zusammen.

**Teilen zum Kommentieren** über die Adobe-Cloud (nur online): @-Erwähnungen,
Fristen, Erinnerungen. Reader kann als Prüfer teilnehmen.

---

## 7. Tastenkürzel

Die Einzeltasten funktionieren nur, wenn unter Voreinstellungen → Allgemein
**„Einzeltastenkürzel für Werkzeugzugriff verwenden“** aktiv ist. Kleine
Abweichungen zwischen Versionen sind möglich.

| Taste | Funktion |
|---|---|
| S | Notiz |
| U / Shift+U | Hervorheben / zwischen Hervorheben, Unterstreichen, Durchstreichen wechseln |
| D / Shift+D | aktuelles Zeichenwerkzeug / durch Wolke, Pfeil, Linie, Rechteck, Oval, Polylinie, Polygon, Stift, Radierer wechseln |
| X | Textfeld |
| K | Stempel |
| J / Shift+J | Datei anhängen / zwischen Stempel und Anhang wechseln |
| Strg+6 | Notiz hinzufügen (in vielen Versionen) |
| Strg+E | Eigenschaften-Leiste |
| Tab / Shift+Tab | nächster / vorheriger Kommentar |
| Enter / Esc | Popup des fokussierten Kommentars öffnen / schließen |

---

## 8. Was nur Acrobat Pro kann

- Kommentare nach Word exportieren (Korrekturen werden übernommen) bzw. nach
  AutoCAD
- Kommentare zwischen Dokumentversionen migrieren
- Dokumente vergleichen
- Kommentare dauerhaft in den Seiteninhalt einbrennen (Flatten), z. B. über
  Preflight
- Echten PDF-Text bearbeiten

---

## 9. Wie die Werkzeuge im PDF gespeichert werden

| Acrobat-Werkzeug | `/Subtype` | Wichtige Schlüssel und Besonderheiten |
|---|---|---|
| Notiz | `Text` | `/Name` = Symbol, Flags NoZoom und NoRotate, `/Open` |
| Hervorheben / Unterstreichen / Durchstreichen | `Highlight` / `Underline` / `StrikeOut` | `/QuadPoints` (4 Punkte pro Zeile); Erscheinungsbild mit Multiply-Mischung |
| Text ersetzen | `StrikeOut` + `Caret` | über `/IRT` und `/RT /Group` gruppiert; Acrobat setzt meist `/IT /StrikeOutTextEdit` bzw. `/IT /Replace` |
| Text einfügen | `Caret` | `/Sy /P` für Absatzmarke, sonst `/None` |
| Textkommentar / Textfeld | `FreeText` | `/DA`, `/DS`, `/RC` (XHTML-Rich-Text), `/Q` (Ausrichtung); Schreibmaschinen-Stil `/IT /FreeTextTypeWriter` |
| Textlegende | `FreeText` | `/IT /FreeTextCallout`, `/CL` (2–3 Punkte), `/LE`, `/RD` |
| Freihand | `Ink` | `/InkList` (ein Punkt-Array pro Strich) |
| Rechteck / Ellipse | `Square` / `Circle` | `/IC` (Füllung), `/BS` (`/W`, `/S`, `/D`), `/BE /S /C /I 1\|2` für wolkig |
| Linie / Pfeil | `Line` | `/L`, `/LE`, `/LL`, `/LLE`, `/Cap`, `/CP`; Pfeil mit `/IT /LineArrow` |
| Polygon / Wolke | `Polygon` | `/Vertices`; Wolke mit `/BE` und `/IT /PolygonCloud` |
| Verbundene Linien | `PolyLine` | `/Vertices`, `/LE` |
| Stempel | `Stamp` | `/Name` (z. B. `Approved`, `Draft`), eigenes Bild im Erscheinungsbild `/AP` |
| Datei anhängen | `FileAttachment` | `/FS` mit eingebetteter Datei, `/Name` (Graph, Paperclip, PushPin, Tag) |
| Messen | `Line` / `PolyLine` / `Polygon` | `/Measure`, `/IT` z. B. `LineDimension` |

**Felder, die alle Kommentare gemeinsam haben:**

- `/T` Autor, `/Contents` Klartext, `/RC` Rich Text
- `/M` und `/CreationDate` Zeitstempel, `/NM` eindeutige ID, `/Subj` Betreff
- `/C` Farbe, `/CA` Deckkraft, `/F` Flags
- `/Popup` verweist auf eine eigene `Popup`-Annotation mit `/Parent` und
  `/Open`

**Antworten und Status:**

- Eine **Antwort** ist eine eigene `Text`-Annotation mit `/IRT` auf das
  Original. Acrobat zeigt sie nur im Thread, nicht als Symbol auf der Seite.
- Ein **Status** ist ebenfalls eine versteckte `Text`-Annotation mit `/IRT`,
  `/State` und `/StateModel`. Das Modell `Review` steht für den Status,
  `Marked` für das Häkchen.

**Erscheinungsbild (`/AP`):** Acrobat erzeugt `/AP` bei jeder Bearbeitung neu
aus den Eigenschaften. Andere Viewer verlassen sich auf `/AP`. Wer selbst
Annotationen schreibt, sollte deshalb immer ein Erscheinungsbild mitschreiben.
