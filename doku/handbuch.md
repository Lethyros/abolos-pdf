# Benutzerhandbuch

Abolos PDF ist ein PDF-Reader für Linux und Windows. Mit ihm lesen, durchsuchen, markieren und kommentieren Sie PDFs, auch sehr große. Abolos PDF kostet nichts und braucht kein Abo. Das Programm arbeitet **vollständig offline**: Es baut keine Netzwerkverbindungen auf, öffnet keine Webseiten und startet keine anderen Programme (siehe [Sicherheit und Datenschutz](hilfe:sicherheit)).

Fast alles geht wahlweise mit der Maus oder über Tasten, und jede Taste lässt sich ändern. Die vollständige, aktuelle Liste steht im Kapitel [Tastenbelegung](hilfe:tasten). Dort zeigt Abolos PDF die Belegung so, wie Sie sie eingestellt haben. Die Tasten in diesem Handbuch sind die Standardbelegung.

## Installieren

| System | Paket | So geht es |
|---|---|---|
| Windows 10/11 | `Abolos-PDF-…-Setup-x64.exe` | doppelklicken; braucht keine Adminrechte |
| Windows ohne Installation | `…-Windows-x64-ohne-Installation.zip` | entpacken, `abolos-pdf.exe` starten |
| Linux, fast jede Distribution | `Abolos-PDF-…-x86_64.AppImage` | ausführbar machen (Eigenschaften oder `chmod +x`), starten |
| Debian, Ubuntu, Mint | `abolos-pdf_…_amd64.deb` | `sudo apt install ./abolos-pdf_…_amd64.deb` |

**Windows:**

- Der Installer legt Abolos PDF für den angemeldeten Benutzer an. Er braucht keine Adminrechte, Windows fragt nicht nach.
- Als Administrator können Sie „für alle Benutzer“ wählen. Dann bietet der Installer zusätzlich die **Netzsperre** an: eine Windows-Firewall-Regel „Abolos PDF - kein Netzwerk“.
- Auf Wunsch erscheint Abolos PDF unter „Öffnen mit“ bei PDF-Dateien. Als Standardprogramm legen Sie es in den Windows-Einstellungen unter „Standard-Apps“ fest; das darf ein Installer unter Windows 10/11 nicht selbst tun.
- Solange die Installer nicht code-signiert sind, zeigt Windows beim ersten Start die Meldung „Der Computer wurde durch Windows geschützt“. Unter „Weitere Informationen“ → „Trotzdem ausführen“ geht es weiter.
- Deinstallieren: Einstellungen → Apps → Abolos PDF.

**Linux:** Beide Pakete bringen alles mit, was sie brauchen, auch Qt. Weil das mitgelieferte Qt die Bedienelemente des Desktops nicht übernehmen kann, sehen Knöpfe und Felder etwas neutraler aus als in anderen Programmen.

## Öffnen

- **Strg+O** oder der Knopf **Öffnen** zeigt den gewohnten Dateidialog des Desktops (unter KDE mit Vorschau). Er beginnt im Ordner der gerade geöffneten Datei.
- Aus dem Terminal: `abolos-pdf datei.pdf`
- Enthält das offene Dokument ungespeicherte Änderungen, fragt Abolos PDF vor dem Öffnen einer anderen Datei nach.

## Blättern und Ansicht

| Was | Tasten |
|---|---|
| Bildschirmweise weiter / zurück | Bild↓ / Bild↑, Leertaste / Shift+Leertaste |
| Nächste / vorige Seite | Strg+Bild↓ / Strg+Bild↑, N / P |
| Erste / letzte Seite | Pos1 / Ende |
| Ein Stück scrollen | Pfeiltasten oder H J K L |
| Gehe zu Seite | Strg+G (oder Seitenzahl oben eintippen) |
| Vergrößern / verkleinern | Strg++ / Strg+-, oder Strg+Mausrad |
| 100 % / ganze Seite / Seitenbreite | Strg+0 / Strg+1 / Strg+2 |
| Vollbild | F11 |
| Einzelseiten / Doppelseiten / Buchansicht | Strg+3 / Strg+4 (oder D) / Strg+5 |

Die **Buchansicht** zeigt Doppelseiten und das Deckblatt allein, wie in einem gedruckten Buch. Der gewählte Zoom („Seitenbreite“ oder „Ganze Seite“) bleibt erhalten, auch wenn Sie die Fenstergröße ändern oder die Ansicht drehen.

### Drehen

- **Strg+R** dreht alle Seiten im Uhrzeigersinn, **Strg+Shift+R** gegen den Uhrzeigersinn.
- **Strg+Alt+R** dreht nur die aktuelle Seite, ebenso der Rechtsklick auf eine Seite → „Diese Seite drehen“.
- Das Drehen ändert nur die Ansicht, nicht die Datei. Suchtreffer, Links und Anmerkungen drehen mit.

## Links

Fährt die Maus über einen Link, wird er rot umrandet und der Zeiger zur Hand.

- **Interne Links** (z.B. im Inhaltsverzeichnis) springen zum Ziel. Das Ziel blinkt rot und bleibt rot markiert, bis Sie wieder springen oder **Esc** drücken.
- **Zurück:** Alt+← oder Rücktaste, **Vorwärts:** Alt+→.
- **Externe Links** (Web- und Mailadressen) öffnet Abolos PDF bewusst nicht. Es zeigt die Adresse an, und Sie können sie kopieren.

## Suchen

### Im Dokument

- **Strg+F** oder **/** setzt den Cursor ins Suchfeld. Die Suche beginnt schon beim Tippen.
- Alle Treffer werden **gelb**, der ausgewählte **orange** markiert.
- **F3** / **Shift+F3** (oder Enter / Shift+Enter im Suchfeld) springt zum nächsten bzw. vorigen Treffer.
- In der Seitenleiste öffnet sich der Reiter **Suche**. Er listet jeden Treffer mit **Seite und umgebendem Text** auf, ein Klick springt hin.
- **Aa** (Alt+C): Groß-/Kleinschreibung beachten.
- **Wort** (Alt+W): nur ganze Wörter. Dann findet „Schutz“ zwar „Schutz“ und „Schutz-Leiter“, aber nicht „Schutzleiter“ oder „Fehlerschutz“.
- **Esc** beendet die Suche.

Die Suche fasst Leerzeichen und Zeilenumbrüche zu einem Leerzeichen zusammen und löst Ligaturen auf („ﬁ“ wird zu „fi“). Am Zeilenende **getrennte Wörter** findet sie ebenfalls: „Niederspannungsanlagen“ findet auch „Nieder-⏎spannungsanlagen“. Ergänzungsstriche wie in „Erdungs-⏎oder“ bleiben dabei erhalten.

### In einem ganzen Ordner

- **Strg+Shift+F**, oder in der Seitenleiste **Suche → In einem Ordner**. Das geht auch ohne geöffnetes PDF.
- Ordner wählen, Suchbegriff eingeben, Enter. Unterordner werden mit durchsucht (abschaltbar), versteckte Ordner nicht.
- Die Ergebnisse sind nach Dateien gruppiert. Ein Klick öffnet die Datei an der Fundstelle, rahmt sie rot ein und markiert alle weiteren Vorkommen gelb.
- Eine zweite Suche im selben Ordner ist sehr schnell, weil der Text der Dateien im Speicher bleibt, solange das Programm läuft.
- Beschädigte oder mit Passwort geschützte PDFs werden übersprungen und gezählt. Nach 20 000 Treffern endet die Suche.

## Markieren, zeichnen, kommentieren

Die untere Werkzeugleiste enthält die Werkzeuge:

| Werkzeug | Taste | Bedienung |
|---|---|---|
| Hand / Auswahl | Alt+1 (oder Esc) | normal arbeiten; Doppelklick auf eine Anmerkung öffnet ihre Eigenschaften |
| Hervorheben | Alt+2 | mit der Maus über Text ziehen |
| Unterstreichen | Alt+3 | über Text ziehen |
| Durchstreichen | Alt+4 | über Text ziehen |
| Stift (freihand) | Alt+5 | zeichnen |
| Rechteck | Alt+6 | aufziehen, mit Shift quadratisch; Füllfarbe und Rahmen siehe unten |
| Ellipse | Alt+7 | aufziehen, mit Shift kreisrund; Füllfarbe und Rahmen siehe unten |
| Linie | Alt+L | ziehen, mit Shift waagrecht, senkrecht oder 45°; Linienenden und Beschriftung siehe unten |
| Pfeil | Alt+P | ziehen, mit Shift wie Linie; Enden wie Linie |
| Notiz | Alt+8 | klicken, Text eingeben |
| Textfeld | Alt+9 | Rahmen ziehen, Text eingeben; Rahmen und Hintergrund siehe unten |
| Bild einfügen | Alt+0 | Rahmen ziehen, Bild wählen (PNG, JPEG, GIF, BMP, WebP, TIFF); das Seitenverhältnis bleibt erhalten |
| Stempel | Alt+K | Rahmen ziehen (oder klicken); Art wählt die Werkzeugleiste, Name und Datum/Uhrzeit werden eingetragen |
| Text ersetzen | Alt+R | Text markieren, Ersatztippen — der alte Text wird durchgestrichen, der Ersatz wird der Kommentar |
| Text einfügen | Alt+I | Stelle anklicken, Text tippen — es entsteht eine Einfügemarke mit dem Text als Kommentar |
| Datei anhängen | Alt+A | Stelle anklicken, Datei wählen; die Datei wird ins PDF eingebettet und als Büroklammer gezeigt |
| Messen | Alt+M | Rahmen ziehen: Abstand als Linie oder Fläche als Rechteck, mit berechneter Beschriftung (Maßstab siehe unten) |
| Anmerkung löschen | Alt+E | Anmerkung anklicken; sie wird vorher rot umrandet |

- **Farbe:** eine der sieben Farben oder „…“ für eine eigene. Jedes Werkzeug merkt sich seine Farbe.
- **Stärke** (Strichbreite in Punkt) bzw. **Schrift** (Schriftgröße beim Textfeld).
- **Rückgängig:** Strg+Z entfernt die zuletzt angelegte Anmerkung, **Wiederholen** (Strg+Y) holt sie zurück.

**Eigenschaften des Werkzeugs** (dritte Leiste, bei Textfeld, Rechteck, Ellipse, Linie und Pfeil):

- **Rahmen:** keiner, dünn (0,5), mittel (1,5) oder kräftig (3 Punkt) — beim Textfeld.
- **Rahmenfarbe:** Farbe des Rahmens (eigener Knopf mit Farbwahl).
- **Hintergrund:** durchsichtig, halb oder deckend.
- **Füllfarbe:** Farbe des Hintergrunds.
- **Anfang / Ende:** die zehn Linienenden (kein Ende, offener und geschlossener Pfeil, beide auch umgekehrt, Querstrich, Kreis, Quadrat, Raute, Schrägstrich).
- **Beschriftung:** Text, der über der Linie steht.
- **Strich:** Rahmen von Rechteck und Ellipse durchgezogen, gestrichelt oder gepunktet.
- **Stempel:** die zehn Stempelarten; der Stempel trägt Name und Datum/Uhrzeit.
- **Messen:** Modus (Abstand oder Fläche), Maßstab „1 cm = x“ und Einheit (mm, cm, m, km).

Die Werte gelten für **neue** Anmerkungen. Vorhandene Anmerkungen ändern Sie im Eigenschaften-Dialog.

**Eigenschaften-Dialog** (Doppelklick auf eine Anmerkung):

- **Kommentar:** freier Notiztext zur Anmerkung; bei Linien und Pfeilen zugleich die Beschriftung.
- **Antworten:** vorhandene Antworten als Thread; unten „Antwort hinzufügen“ (Acrobat: Antworten, gespeichert bei der Anmerkung).
- **Darstellung:** Farbe, Rahmenstärke und -farbe, Hintergrundfarbe und -deckkraft, bei Linien die Enden, bei Rechteck/Ellipse den Strichstil (je nach Art der Anmerkung).
- **Status** und **Häkchen:** Prüfstatus (Angenommen, Abgelehnt, Abgebrochen, Abgeschlossen) und persönliche Erledigt-Marke.
- **Autor** und **Betreff** (frei änderbar).
- **Gesperrt:** verhindert versehentliches Verschieben oder Löschen.
- **Anhang speichern …** (nur bei Dateianhängen): schreibt die eingebettete Datei zurück auf die Festplatte.
- **Löschen** entfernt die Anmerkung.

**Anmerkungen verschieben, größenändern, kopieren** (Werkzeug Hand):

- Ein Klick auf eine Anmerkung wählt sie aus: blauer Rahmen, dazu Eckgriffe (Kästen und Stempel) bzw. Endgriffe (Linien und Bemaßungen).
- **Ziehen** verschiebt die Anmerkung; mit den **Griffen** ändern Sie die Größe bzw. versetzen Linienenden.
- **Strg+Klick** nimmt weitere Anmerkungen in die Auswahl; gemeinsames Ziehen verschiebt sie alle.
- **Strg+C** kopiert die Auswahl, **Strg+E** fügt sie an der aktuellen Seite versetzt ein, **Entf** löscht sie.
- Ein Klick auf leeren Seitenraum hebt die Auswahl auf.

Alle Markierungen und Zeichnungen sind **echte PDF-Anmerkungen**. Andere Programme (z.B. Okular, Acrobat) zeigen sie ebenso an. Jede Anmerkung erhält als Autor Ihren Benutzernamen sowie Datum und Uhrzeit.

## Seitenleiste

**F4** blendet die Seitenleiste ein und aus. Ihre Breite können Sie mit der Maus ziehen.

- **Inhalt:** das Inhaltsverzeichnis des PDFs. Ein Klick springt hin.
- **Lesezeichen:** eigene Lesezeichen. **Strg+B** setzt eines an der aktuellen Stelle. Rechtsklick → umbenennen oder entfernen.
- **Anmerkungen:** alle Anmerkungen des Dokuments mit Art, Seite, Kommentar, Autor, Datum, Status und Häkchen.
  - **Filtern:** Suchfeld, dazu Menüs für Art, Status und Häkchen. **Sortieren:** nach Seite, Autor, Datum, Typ oder Häkchen.
  - Ein Klick springt hin und rahmt die Stelle rot ein.
  - Doppelklick öffnet die Eigenschaften (Kommentar, Darstellung, Status, Häkchen, Autor, Betreff, Gesperrt).
  - Rechtsklick → bearbeiten, Häkchen setzen/entfernen oder löschen.
  - **PDF** speichert die Kommentarzusammenfassung als eigenes Dokument, **XFDF** exportiert die Kommentare für andere Programme, **Import** übernimmt Kommentare aus einer XFDF-Datei (der eigene Export rundläuft vollständig).
- **Suche:** Trefferliste im Dokument und Ordnersuche (siehe oben).

Eigene Lesezeichen werden **nicht ins PDF** geschrieben, sondern je Datei in `~/.local/share/abolos-pdf/lesezeichen.json` gespeichert. Sie hängen am Dateipfad. Verschieben oder benennen Sie die Datei um, sind sie dort nicht mehr zu sehen.

## Speichern

- **Strg+S** speichert in die geöffnete Datei, **Strg+Shift+S** unter neuem Namen.
- Ein „●“ im Fenstertitel und ein Hinweis in der Statuszeile zeigen ungespeicherte Änderungen an. Beim Schließen fragt Abolos PDF nach.
- Abolos PDF speichert zuerst eine Kopie und ersetzt die Datei erst, wenn die Kopie vollständig geschrieben ist. Bricht das Speichern ab (z.B. bei vollem Datenträger), bleibt die alte Datei unverändert.

## Benutzeroberfläche

Die Oberfläche ist an Adobe Acrobat angelehnt:

- **Oben:** „Menü“ (Datei- und Programmfunktionen: Öffnen, Speichern, Drucken, Exporte, Ansicht, Beenden), Dokumenttitel, Rückgängig/Wiederholen und die Suche.
- **Links:** die Werkzeugpalette — sie füllt die Höhe nach unten aus und zeigt alle Werkzeuge; nur wenn das Fenster zu klein ist, sammelt „…“ den Rest. Farbe und Stärke stehen in der Leiste darüber (die Farbfelder sind eine geschlossene Gruppe), die Eigenschaften des aktiven Werkzeugs (Rahmen, Füllung, Linienenden) darunter.
- **Rechts:** eine senkrechte Leiste mit den Bereichen der Seitenleiste (Inhalt, Lesezeichen, Anmerkungen, Suche), der Seitensteuerung (Seitennummer, ▲▼), Seiten drehen, Drucken und Zoom (+/−).
- **Mitte links:** die Seitenleiste (Gliederung, Lesezeichen, Anmerkungen, Suche) — über die Knöpfe der rechten Leiste ein- und ausblendbar, ihre Breite lässt sich mit der Maus ziehen.
- **Unten:** die Statuszeile mit Seitenangabe und Hinweisen; ganz rechts steht die Versionsnummer.

## Drucken

**Strg+P** oder der Knopf „🖨 Drucken“ öffnet den Druckdialog:

- **Drucker:** alle am System eingerichteten Drucker; am Ende steht „Als PDF-Datei …“ (erzeugt eine PDF-Datei statt zu drucken).
- **Exemplare** und **Umfang** (alle Seiten oder die aktuelle Seite).
- **Markierungen drucken:** ein (Acrobat: „Dokument und Markierungen“) oder aus (nur das Dokument).
- Gedruckt wird in hoher Auflösung; das Seitenverhältnis bleibt erhalten. Die Kommentarzusammenfassung gibt die Anmerkungsliste (Knopf „PDF“) zusätzlich als eigenes Dokument aus.

## Tastenbelegung ändern

**Strg+,** öffnet den Dialog mit allen Aktionen. Jede Aktion kann mehrere Tasten haben. Ist eine Taste schon vergeben, wird sie dort entfernt, und der Dialog sagt wo. Die Belegung steht in `~/.config/abolos-pdf/tasten.toml` und lässt sich auch dort bearbeiten.

## Bekannte Grenzen

- Rückgängig entfernt nur selbst angelegte Anmerkungen. Gelöschte Anmerkungen holt es nicht zurück.
- Linien und Pfeile sind technisch Zeichnungen mit eigener Darstellung; ihre Enden und die Beschriftung werden gezeichnet, aber nicht im PDF-Schlüssel `/LE` abgelegt (den kann PDFium nicht schreiben). Andere Programme zeigen Linie, Enden und Text korrekt an, kennen die Enden aber nicht als eigene Einstellung.
- Einfügemarke und Messungen sind ebenfalls Zeichnungen mit Kommentar; die Messwerte sind in den Kommentartext geschrieben, die Maßangabe `/Measure` kann PDFium nicht schreiben.
- Text ersetzen erzeugt eine Durchstreichung mit Ersatztext als Kommentar; die Verknüpfung beider zu einem Kommentarpaar (`/IRT`) kann PDFium nicht schreiben. Antworten auf Anmerkungen hängen aus demselben Grund im Stil-Schlüssel der Anmerkung und sind für andere Programme nicht als Acrobat-Thread erkennbar.
- Der XFDF-Export enthält zusätzlich einen eigenen Stil-Block für den genauen Rundlauf; fremde XFDF-Dateien werden genähert übernommen (Markierungen rasten an den nächsten Text, Koordinaten in Punkten werden umgerechnet).
- Formulare ausfüllen und Seiten bearbeiten (einfügen, löschen, umsortieren) gibt es noch nicht.
- JavaScript und XFA-Formulare in PDFs werden aus Sicherheitsgründen grundsätzlich nicht ausgeführt.
- Gescannte PDFs ohne Texterkennung (OCR) enthalten keinen Text. Suchen und Markieren finden dort nichts.

## Wo Abolos PDF Daten ablegt

| Datei (Linux) | Datei (Windows) | Inhalt |
|---|---|---|
| `~/.config/abolos-pdf/tasten.toml` | `%APPDATA%\abolos-pdf\tasten.toml` | Ihre Tastenbelegung |
| `~/.local/share/abolos-pdf/lesezeichen.json` | `%APPDATA%\abolos-pdf\lesezeichen.json` | eigene Lesezeichen je Datei |
| die PDF-Datei selbst | die PDF-Datei selbst | Anmerkungen, aber nur beim Speichern |

Weitere Daten speichert Abolos PDF nicht, auch keine Liste zuletzt geöffneter Dateien. Einstellungen aus der Zeit vor der Umbenennung (Ordner `seitenblick`) werden beim ersten Start übernommen. Der alte Ordner bleibt dabei als Sicherung erhalten.

## Kommandozeile

```
abolos-pdf [DATEI.pdf]    Programm starten, optional mit einer Datei
abolos-pdf --version      Version anzeigen
abolos-pdf --help         kurze Hilfe
```

Für Fachleute gibt es diese Umgebungsvariablen:

- `ABOLOS_QT_DIALOGE=1`: Qts eigene Dateidialoge statt der des Desktops.
- `ABOLOS_PDFIUM=/pfad/libpdfium.so`: eine andere PDFium-Bibliothek verwenden.
- `ABOLOS_NETZTEST=1`: Beim Start werden Netz- und Ausführsperre geprüft, das Ergebnis erscheint im Terminal. Unter Windows funktioniert das in der Eingabeaufforderung oder PowerShell.
