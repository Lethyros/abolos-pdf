# Änderungen

Alle Änderungen, die Anwender bemerken, je Version. Versionsnummern: Haupt.Neben.Fehlerbehebung.

## 1.0.0 – 2026-11-28

### Neu

- **Oberfläche nach Acrobat-Vorbild:** Die Werkzeuge stehen jetzt in einer schmalen Palette am linken Rand, die die Höhe ausnutzt (alle Werkzeuge sichtbar; nur bei kleinem Fenster sammelt „…“ den Rest). Rechts befindet sich eine senkrechte Leiste mit den Bereichen (Inhalt, Lesezeichen, Anmerkungen, Suche), Seitensteuerung, Seiten drehen, Drucken und Zoom. Seltene Funktionen (Öffnen, Speichern, Drucken, Exporte, Ansicht, Beenden) liegen im Menü „Menü“ oben links. Die Farbfelder der Werkzeugleiste sind jetzt eine geschlossene Gruppe, und die Statusleiste zeigt unten rechts die Versionsnummer.
- **Drucken (Strg+P):** Druckdialog mit Druckerwahl, Exemplaren, Seitenbereich (alle bzw. aktuelle Seite) und „Markierungen drucken“ (Acrobat: „Dokument“ bzw. „Dokument und Markierungen“). Ohne Drucker gibt es „Als PDF-Datei …“; gedruckt wird über den Systemdienst (CUPS bzw. Windows-Spooledienst) in hoher Auflösung, Seitenverhältnis bleibt erhalten.
- **Eigenschaften von Anmerkungen:** Doppelklick auf eine Anmerkung öffnet jetzt einen Dialog mit Kommentar, Darstellung, Autor, Betreff und „Gesperrt“. In der Darstellung lassen sich Farbe, Rahmenstärke und -farbe sowie Hintergrundfarbe und -deckkraft ändern (je nach Art der Anmerkung).
- **Textfeld:** Rahmen ist wählbar (keiner, dünn, mittel, kräftig) und hat eine eigene Rahmenfarbe. Der Hintergrund ist durchsichtig, halb durchsichtig oder deckend, mit eigener Füllfarbe.
- **Rechteck und Ellipse:** Füllfarbe und Füll-Deckkraft (durchsichtig, halb, deckend). Beide sind jetzt echte PDF-Anmerkungen vom Typ Rechteck (`/Square`) und Ellipse (`/Circle`) mit Rahmen (`/BS`) und Füllung (`/IC`), in anderen Programmen als Formen erkennbar und dort weiterbearbeitbar.
- **Linienenden:** Linie und Pfeil können an Anfang und Ende je eines von zehn Enden tragen: keins, offener oder geschlossener Pfeil (auch umgekehrt), Querstrich, Kreis, Quadrat, Raute, Schrägstrich.
- **Beschriftung:** Linien und Pfeile tragen einen Text über der Linie (Acrobat: „Beschriftung“).
- **Text ersetzen (Alt+R):** Text markieren und den Ersatztippen — der alte Text wird durchgestrichen, der Ersatz wird der Kommentar (Acrobat: „Notiz zum Ersetzen von Text“).
- **Text einfügen (Alt+I):** eine Stelle anklicken und tippen — es entsteht eine Einfügemarke mit dem Text als Kommentar (Acrobat: „Text an Cursorposition einfügen“).
- **Stempel (Alt+K):** zehn Stempelarten (Genehmigt, Vertraulich, Erhalten, Geprüft, Überarbeitet, Entwurf, Endgültig, Abgelehnt, Ungültig, Nur zur Information) mit Name, Datum und Uhrzeit. Die Art wählt die Werkzeugleiste; die Größe entsteht beim Ziehen.
- **Datei anhängen (Alt+A):** eine Datei wird ins PDF eingebettet und als Symbol (Büroklammer) platziert. Über den Eigenschaften-Dialog lässt sie sich wieder speichern (Acrobat: „Datei anhängen“).
- **Messen (Alt+M):** Abstand und Fläche mit Maßstab („1 cm = x Einheit“, Einheit mm bis km). Das Ergebnis wird als bemaßte Linie bzw. Fläche mit berechneter Beschriftung gezeichnet (Acrobat 2.9).
- **Prüfstatus und Häkchen:** jede Anmerkung kann einen Status tragen (Angenommen, Abgelehnt, Abgebrochen, Abgeschlossen) und persönlich abgehakt werden — im Eigenschaften-Dialog oder per Rechtsklick in der Liste (Acrobat 4).
- **Kommentarbereich:** die Anmerkungsliste lässt sich nach Art, Status und Häkchen filtern und nach Seite, Autor, Datum, Typ oder Häkchen sortieren; die Einträge zeigen Status und Häkchen.
- **Kommentar-Export:** „PDF“ speichert die Kommentarzusammenfassung als eigenes Dokument (Acrobat: „Nur Kommentare“), „XFDF“ exportiert die Kommentare im Acrobat-Austauschformat.
- **Wiederholen (Strg+Y):** die zuletzt rückgängig gemachte Anmerkung lässt sich zurückholen.
- **Verschieben:** mit dem Werkzeug Hand lässt sich eine Anmerkung anfassen und ziehen; sie wandert beim Loslassen an die neue Stelle (Acrobat 3).
- **Größe ändern:** die Auswahl zeigt Eckgriffe an Kasten-Anmerkungen (Textfeld, Rechteck, Ellipse, Bild, Stempel, Flächenmessung) und Endgriffe an Linien, Pfeilen und Bemaßungen — Ziehen versetzt Ecke bzw. Ende.
- **Mehrfachauswahl und Kopieren:** Strg+Klick nimmt weitere Anmerkungen in die Auswahl, Ziehen verschiebt sie gemeinsam. Strg+C kopiert, Strg+E fügt versetzt ein, Entf löscht die Auswahl (Acrobat 3).
- **Strichmuster:** Rechteck und Ellipse kennen durchgezogene, gestrichelte und gepunktete Rahmen.
- **Antworten:** Jede Anmerkung kann Antworten tragen (wie ein Acrobat-Thread) — im Eigenschaften-Dialog eingeben; die Anmerkungsliste zeigt die Zahl der Antworten.
- **XFDF-Import:** „Import“ in der Anmerkungsliste übernimmt Kommentare aus XFDF-Dateien. Der eigene Export enthält einen Stil-Block, damit der Rundlauf (auch mit Status, Häkchen und Antworten) exakt gelingt; fremde XFDF-Dateien werden genähert übernommen.
- **Werkzeug-Eigenschaften:** eine eigene Leiste zeigt für Textfeld, Rechteck, Ellipse, Linie, Pfeil, Stempel und Messen die Werte für neue Anmerkungen.

### Behoben

- **Absturz bei Farbänderung:** Der Eigenschaften-Dialog ließ das Programm abstürzen, wenn die Farbe einer Hervorhebung, Durchstreichung, Wellenlinie oder Notiz geändert wurde. Die Änderung läuft jetzt über die sichere PDF-Schnittstelle; das Erscheinungsbild wird dabei neu erzeugt.
- **Textfelder und Bilder in gedrehter Ansicht:** Text und Bild folgen jetzt dem Rahmen, wie er in der (gedrehten) Ansicht gezogen wurde, statt stets in der Seitenachse zu stehen.

## 0.9.0 – 2026-10-22

Erste Version unter dem Namen **Abolos PDF** (vorher Arbeitstitel „Seitenblick“). Vor dem Einsatz steht noch der Abnahmetest der Mausbedienung aus (siehe „Für Entwickler“).

### Neu

- **Name, Lizenz, Rechtliches:** Abolos PDF, GNU GPL Version 3 oder später, Autor und Maintainer Oliver Weber. Fenster „Über“ mit Copyright, Gewährleistungsausschluss und Versionen. Kommandozeile `--version` und `--help`.
- **Hilfe (F1)** mit eingebetteter Dokumentation:
  - Benutzerhandbuch und Tastenbelegung
  - Sicherheit und Datenschutz
  - Qualität und Firmenstandards
  - verwendete Software und Lizenzen
  - Entwickler-Dokumentation und Änderungen
  - Lizenztexte
- **Ausführsperre:** Nach dem Start kann das Programm keine anderen Programme mehr starten (Landlock). Ergänzt die bestehende Netzsperre.
- **Suche:** nur ganze Wörter („Wort“, Alt+W), Groß-/Kleinschreibung jetzt auch per Taste (Alt+C).
- **Suche:** Trefferliste mit Seite und umgebendem Text in der Seitenleiste.
- **Suche** über alle PDFs eines Ordners (Strg+Shift+F) mit Zwischenspeicher für wiederholte Suchen.
- Am Zeilenende getrennte Wörter werden gefunden („Nieder-⏎spannung“).
- **Werkzeuge Linie (Alt+L) und Pfeil (Alt+P).** Mit Shift waagrecht, senkrecht oder 45°; Rechteck und Ellipse mit Shift quadratisch bzw. rund.
- Anmerkungen tragen einen Betreff (Linie, Pfeil, Rechteck, Ellipse, Freihand, Textfeld, Bild), auch in anderen Programmen sichtbar.
- Dateidialoge des Desktops (KDE/GNOME) statt Qts Ersatzdialog; Ordner und PDFs sind jetzt klar zu unterscheiden.
- Seitenleiste in der Breite verstellbar.
- **Windows-Version** mit Installer (ohne Adminrechte; für alle Benutzer optional mit Firewall-Regel als Netzsperre) und als ZIP ohne Installation. Ausführsperre unter Windows über die Prozessrichtlinie „keine Kindprozesse“.
- **Linux-Pakete:** AppImage und .deb, beide mit mitgeliefertem Qt.
- **Programmsymbol** (erzeugt mit Z-Image Turbo), Desktop-Datei für Startmenü und „Öffnen mit“.
- **Veröffentlichung auf GitHub:** automatische Prüfung unter Linux und Windows, Releases mit Prüfsummen und Software-Stücklisten; Code-Signatur über SignPath vorbereitet.

### Geändert

- Einstellungen und Lesezeichen liegen jetzt in `~/.config/abolos-pdf` und `~/.local/share/abolos-pdf`. Vorhandene Dateien aus `seitenblick` werden beim ersten Start übernommen.
- „Doppelseiten + Deckblatt“ heißt jetzt „Buchansicht“.
- Die Werkzeugleiste passt auch in schmale Fenster; der Knopf „Tastenbelegung“ sitzt in der unteren Leiste.

### Behoben

- Datum und Uhrzeit von Anmerkungen wurden in UTC statt in Ortszeit angezeigt.

### Qualität und Sicherheit

- Prüfablauf `werkzeuge/pruefen.sh`: Formatierung, Clippy ohne Warnungen, Tests, cargo-deny (RustSec, Lizenzen, Herkunft), Lizenztexte, Software-Stückliste (CycloneDX), REUSE.
- Zusammenspieltests über die echte PDF-Engine: Suche, Ordnersuche, alle Anmerkungsarten, Rückgängig, Speichern und Wiederladen.
- Jede `unsafe`-Stelle begründet (Clippy-Regel `undocumented_unsafe_blocks`).
- SPDX-Kennzeichnung aller Dateien (REUSE 3.3).

## Vorversionen (Arbeitstitel „Seitenblick“)

- **Bearbeiten:** Hervorheben, Unterstreichen, Durchstreichen, Stift, Rechteck, Ellipse, Notiz, Textfeld, Bild, Löschen, Rückgängig, Speichern; Seitenleiste mit Inhalt, Lesezeichen und Anmerkungen.
- **Ansicht:** Doppelseiten, Drehen (alle oder einzelne Seiten); Link-Ziele bleiben rot markiert.
- **Behoben:** Suchtreffer lagen bei beschnittenen PDFs (CropBox) daneben.
- **Grundfunktionen:** PDF-Reader mit Zoom, Suche, Links mit Rücksprung, frei belegbaren Tasten und Netzsperre.
