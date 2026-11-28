// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

//! Bearbeiten im PDF-Thread: Anmerkungen anlegen, auflisten, ändern, löschen; Gliederung; Speichern.
//! Alles sind echte PDF-Anmerkungen, andere Programme (Acrobat, Okular, ...) zeigen sie ebenso an.
//! Koordinaten kommen relativ zur gerenderten Seite (0..1, oben links, ohne Ansichtsdrehung).

use std::path::{Path, PathBuf};

use chrono::Utc;
use pdfium_render::prelude::*;

use crate::engine::{LinkZiel, Rahmen, RelRect, Stand, ziel_aus_destination};

pub type Farbe = [u8; 4];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Markierung {
    Hervorheben,
    Unterstreichen,
    Durchstreichen,
    Wellenlinie,
}

/// Linienenden wie in Acrobat (/LE): zehn Formen für Anfang und Ende einer Linie
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LinienEnde {
    #[default]
    Keins,
    OffenerPfeil,
    GeschlossenerPfeil,
    UmgekehrtOffen,
    UmgekehrtGeschlossen,
    Querstrich,
    Kreis,
    Quadrat,
    Raute,
    Schrägstrich,
}

impl LinienEnde {
    /// deutsche Bezeichnung (Oberfläche und /Abolos-Schlüssel)
    pub const NAMEN: [&'static str; 10] = [
        "kein Ende",
        "offener Pfeil",
        "geschlossener Pfeil",
        "umgekehrt offen",
        "umgekehrt geschlossen",
        "Querstrich",
        "Kreis",
        "Quadrat",
        "Raute",
        "Schrägstrich",
    ];

    pub fn name(self) -> &'static str {
        Self::NAMEN[self as usize]
    }

    pub fn aus_name(s: &str) -> LinienEnde {
        Self::NAMEN
            .iter()
            .position(|n| *n == s)
            .map(|i| match i {
                1 => LinienEnde::OffenerPfeil,
                2 => LinienEnde::GeschlossenerPfeil,
                3 => LinienEnde::UmgekehrtOffen,
                4 => LinienEnde::UmgekehrtGeschlossen,
                5 => LinienEnde::Querstrich,
                6 => LinienEnde::Kreis,
                7 => LinienEnde::Quadrat,
                8 => LinienEnde::Raute,
                9 => LinienEnde::Schrägstrich,
                _ => LinienEnde::Keins,
            })
            .unwrap_or_default()
    }
}

/// Was soll angelegt werden; die Koordinaten sind relativ zur gerenderten Seite (ohne
/// Ansichtsdrehung), `drehung` trägt die Ansichtsdrehung für Text, Bilder und Beschriftungen
#[derive(Clone)]
pub enum Bearbeitung {
    /// Text zwischen zwei Punkten markieren
    Markieren {
        seite: i32,
        art: Markierung,
        von: (f32, f32),
        bis: (f32, f32),
        farbe: Farbe,
    },
    /// Freihand-Striche; breite in Punkten
    Freihand {
        seite: i32,
        striche: Vec<Vec<(f32, f32)>>,
        farbe: Farbe,
        breite: f32,
    },
    Form {
        seite: i32,
        ellipse: bool,
        a: (f32, f32),
        b: (f32, f32),
        farbe: Farbe,
        breite: f32,
        /// Füllfarbe inklusive Deckkraft im Alpha-Wert; Alpha 0 = durchsichtig
        fuellung: Farbe,
        /// 0 = durchgezogen, 1 = gestrichelt, 2 = gepunktet
        strichstil: u8,
    },
    /// gerade Linie von a nach b, mit wählbaren Linienenden und Beschriftung
    Linie {
        seite: i32,
        a: (f32, f32),
        b: (f32, f32),
        /// Werkzeug Pfeil: nur für den Betreff (/Subj) und die Voreinstellung der Enden
        pfeil: bool,
        farbe: Farbe,
        breite: f32,
        /// Schriftgröße der Beschriftung
        groesse: f32,
        anfang: LinienEnde,
        ende: LinienEnde,
        beschriftung: String,
        /// Ansichtsdrehung beim Zeichnen: die Beschriftung folgt der Anzeige
        drehung: i32,
    },
    Notiz {
        seite: i32,
        punkt: (f32, f32),
        text: String,
        farbe: Farbe,
    },
    Textfeld {
        seite: i32,
        a: (f32, f32),
        b: (f32, f32),
        text: String,
        /// Textfarbe
        farbe: Farbe,
        groesse: f32,
        /// Ansichtsdrehung beim Zeichnen: Text und Flächen folgen dem gezeichneten Rahmen
        drehung: i32,
        /// Rahmenfarbe; Rahmenstärke 0 = kein Rahmen
        rahmenfarbe: Farbe,
        rahmen: f32,
        /// Hintergrundfarbe inklusive Deckkraft im Alpha-Wert; Alpha 0 = durchsichtig
        fuellung: Farbe,
    },
    Bild {
        seite: i32,
        a: (f32, f32),
        b: (f32, f32),
        pfad: PathBuf,
        /// Ansichtsdrehung beim Zeichnen: das Bild folgt dem gezeichneten Rahmen
        drehung: i32,
    },
    /// Text ersetzen: alter Text durchgestrichen, der Ersatz als Kommentar (Acrobat 2.3)
    Ersetzen {
        seite: i32,
        von: (f32, f32),
        bis: (f32, f32),
        text: String,
        farbe: Farbe,
    },
    /// Text an einer Stelle einfügen: Einfügemarke (Caret) mit dem Text als Kommentar (Acrobat 2.3)
    Einfuegen {
        seite: i32,
        punkt: (f32, f32),
        text: String,
        farbe: Farbe,
    },
    /// Stempel mit Namen, Datum und Uhrzeit (Acrobat 2.7)
    Stempel {
        seite: i32,
        a: (f32, f32),
        b: (f32, f32),
        /// Stempelart, z. B. „Geprüft“
        art: String,
        farbe: Farbe,
        /// Ansichtsdrehung beim Zeichnen
        drehung: i32,
    },
    /// Datei als Anhang ins PDF einbetten (Acrobat 2.8)
    Anhang {
        seite: i32,
        punkt: (f32, f32),
        pfad: PathBuf,
    },
    /// Messung (Acrobat 2.9): Abstand oder Fläche zwischen zwei Punkten, mit berechneter
    /// Beschriftung. Als Zeichnung umgesetzt, weil /Measure und /LE nicht schreibbar sind.
    Messen {
        seite: i32,
        a: (f32, f32),
        b: (f32, f32),
        /// false = Abstand (Linie), true = Fläche (Rechteck)
        flaeche: bool,
        /// reale Einheiten je Zentimeter auf der Seite (Maßstab)
        mass: f32,
        /// Einheit des Maßstabs, z. B. „m“
        einheit: String,
        farbe: Farbe,
        breite: f32,
        groesse: f32,
        /// Ansichtsdrehung beim Zeichnen: die Beschriftung folgt der Anzeige
        drehung: i32,
    },
}

#[derive(Clone)]
pub struct Anmerkung {
    pub seite: i32,
    pub index: usize,
    pub typ: String,
    pub rect: RelRect,
    /// Hauptfarbe: Textfarbe bei Textfeldern, sonst Strichfarbe
    pub farbe: Option<Farbe>,
    /// Rahmenfarbe (Rahmen von Textfeldern, Kontur von Formen)
    pub rahmenfarbe: Option<Farbe>,
    /// Rahmenstärke in Punkten; 0 = kein Rahmen
    pub rahmen: f32,
    /// Füllfarbe inklusive Deckkraft im Alpha-Wert
    pub fuellung: Option<Farbe>,
    /// 0 = durchgezogen, 1 = gestrichelt, 2 = gepunktet
    pub strichstil: u8,
    /// Linienenden (nur Linien)
    pub anfang: Option<LinienEnde>,
    pub ende: Option<LinienEnde>,
    /// gespeicherte Geometrie (Ecken bzw. Endpunkte, relativ zur gerenderten Seite)
    pub geo: Option<((f32, f32), (f32, f32))>,
    /// Prüfstatus (Acrobat: Angenommen, Abgelehnt, Abgebrochen, Abgeschlossen)
    pub status: Option<String>,
    /// persönliches Häkchen (Acrobat: „Mit Häkchen markieren“)
    pub haken: bool,
    /// Antworten auf die Anmerkung (Acrobat-Thread)
    pub antworten: Vec<Antwort>,
    /// roher Stil-Schlüssel /Abolos (für Export und Kopieren)
    pub stil: Option<serde_json::Value>,
    pub inhalt: String,
    pub autor: String,
    pub datum: String,
    pub gesperrt: bool,
}

/// Änderbare Eigenschaften einer bestehenden Anmerkung; `None` bleibt unverändert
#[derive(Default)]
pub struct Eigenschaften {
    /// Textfarbe (Textfeld) bzw. Strichfarbe
    pub farbe: Option<Farbe>,
    pub rahmenfarbe: Option<Farbe>,
    /// Rahmenstärke in Punkten; 0 = kein Rahmen
    pub rahmen: Option<f32>,
    pub fuellung: Option<Farbe>,
    /// 0 = durchgezogen, 1 = gestrichelt, 2 = gepunktet
    pub strichstil: Option<u8>,
    pub inhalt: Option<String>,
    pub autor: Option<String>,
    pub betreff: Option<String>,
    pub gesperrt: Option<bool>,
    /// Linienenden (nur Linien)
    pub anfang: Option<LinienEnde>,
    pub ende: Option<LinienEnde>,
    /// Prüfstatus; leerer String hebt den Status auf
    pub status: Option<String>,
    pub haken: Option<bool>,
}

/// Antwort auf eine Anmerkung (Acrobat-Thread; /IRT ist mit PDFium nicht schreibbar,
/// deshalb im Stil-Schlüssel der Anmerkung gespeichert)
#[derive(Clone, Default)]
pub struct Antwort {
    pub autor: String,
    pub zeit: String,
    pub text: String,
}

fn zahl_feld(v: &serde_json::Value, feld: &str, ersatz: f32) -> f32 {
    v[feld].as_f64().map(|n| n as f32).unwrap_or(ersatz)
}

fn punkt_feld(v: &serde_json::Value, feld: &str) -> (f32, f32) {
    (zahl_feld(&v[feld], "x", 0.0), zahl_feld(&v[feld], "y", 0.0))
}

/// Farbe aus "#aarrggbb" oder "#rrggbb"
pub(crate) fn farbe_aus_text(t: &str) -> Option<Farbe> {
    let s = t.trim().trim_start_matches('#');
    if s.len() != 6 && s.len() != 8 {
        return None;
    }
    let h = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    if s.len() == 8 { Some([h(2)?, h(4)?, h(6)?, h(0)?]) } else { Some([h(0)?, h(2)?, h(4)?, 255]) }
}

fn farbe_feld(v: &serde_json::Value, feld: &str) -> Option<Farbe> {
    v[feld].as_str().and_then(farbe_aus_text)
}

/// Geometrie-Änderung beim Neuaufbau einer Anmerkung
pub enum Geometrie {
    /// unverändert (nur Eigenschaften ändern)
    Behalten,
    /// um (dx, dy) verschieben; Anteile der gerenderten Seite (ohne Ansichtsdrehung)
    Verschieben(f32, f32),
    /// neue Ecken bzw. Endpunkte (relativ zur gerenderten Seite)
    Rahmen((f32, f32), (f32, f32)),
}

/// Gerenderte Druckseiten: Breiten, Höhen (Pixel) und RGBA-Puffer aller Seiten hintereinander
pub type Druckdaten = (Vec<i32>, Vec<i32>, Vec<u8>);

/// Seiten für den Druck rendern (300 dpi, Markierungen auf Wunsch eingebrannt)
pub fn druckdaten(stand: &Stand, von: i32, bis: i32, markierungen: bool) -> Result<Druckdaten, String> {
    let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
    let (mut breiten, mut hoehen, mut daten) = (Vec::new(), Vec::new(), Vec::new());
    for s in von..=bis {
        let page = d.pages().get(s).map_err(fehler)?;
        let breite_px = (page.width().value * 300.0 / 72.0).round().max(16.0) as i32;
        let config =
            PdfRenderConfig::new().set_target_width(breite_px).render_form_data(true).render_annotations(markierungen);
        let bitmap = page.render_with_config(&config).map_err(fehler)?;
        breiten.push(bitmap.width());
        hoehen.push(bitmap.height());
        daten.extend_from_slice(&bitmap.as_rgba_bytes());
    }
    Ok((breiten, hoehen, daten))
}

/// /Abolos-Stil einer Anmerkung auslesen (Kopieren)
pub fn stil_auslesen(d: &PdfDocument, seite: i32, index: usize) -> Option<serde_json::Value> {
    let page = d.pages().get(seite).ok()?;
    stil_lesen(&page, index)
}

/// Kopierte Anmerkung einfügen: aus dem Stil neu aufbauen, um (dx, dy) versetzt
/// (Anteile der gerenderten Seite); Kopien tragen keinen Status und kein Häkchen.
pub fn einfuegen(
    stand: &mut Stand,
    seite: i32,
    stil: &serde_json::Value,
    kommentar: &str,
    dx: f32,
    dy: f32,
) -> Result<i32, String> {
    let auftrag = auftrag_aus_stil(stil, seite, kommentar, &Eigenschaften::default(), Geometrie::Verschieben(dx, dy))?;
    anlegen(stand, auftrag)
}

/// Anmerkung aus ihrem /Abolos-Stil neu aufbauen und dabei die Änderungen übernehmen. Ersetzen
/// ist der saubere Weg: `FPDFAnnot_SetColor` verweigert die Arbeit, sobald ein /AP existiert,
/// Linienenden sind nur beim Zeichnen bestimmbar, und Verschieben wie Größenänderung arbeiten
/// auf derselben gespeicherten Geometrie.
/// Auftrag aus dem /Abolos-Stil bauen; `geo` ersetzt oder verschiebt die Geometrie.
/// Gemeinsamer Weg für Neuaufbau (Ändern, Verschieben) und Einfügen (Kopieren).
fn auftrag_aus_stil(
    stil: &serde_json::Value,
    seite: i32,
    kommentar: &str,
    e: &Eigenschaften,
    geo: Geometrie,
) -> Result<Bearbeitung, String> {
    let art = stil["art"].as_str().unwrap_or("");
    // Geometrie: gespeichert, verschoben oder ersetzt
    // Geometrie: Ecken (a/b), Endpunkte (a/b) oder Textgrenzen (von/bis)
    let (g1, g2) = if stil["a"].is_object() { ("a", "b") } else { ("von", "bis") };
    let (pa, pb) = match geo {
        Geometrie::Behalten => (punkt_feld(stil, g1), punkt_feld(stil, g2)),
        Geometrie::Verschieben(dx, dy) => {
            let a = punkt_feld(stil, g1);
            let b = punkt_feld(stil, g2);
            ((a.0 + dx, a.1 + dy), (b.0 + dx, b.1 + dy))
        }
        Geometrie::Rahmen(a, b) => (a, b),
    };
    let farbe = e.farbe.or(e.rahmenfarbe).or(farbe_feld(stil, "farbe")).unwrap_or([0, 0, 0, 255]);
    let breite = e.rahmen.unwrap_or_else(|| zahl_feld(stil, "breite", 1.0));
    let auftrag = match art {
        "rechteck" | "ellipse" => Bearbeitung::Form {
            seite,
            ellipse: art == "ellipse",
            a: pa,
            b: pb,
            farbe: e.rahmenfarbe.or(e.farbe).or(farbe_feld(stil, "farbe")).unwrap_or([0, 0, 0, 255]),
            breite,
            fuellung: e.fuellung.or(farbe_feld(stil, "fuellung")).unwrap_or([0, 0, 0, 0]),
            strichstil: e.strichstil.unwrap_or_else(|| zahl_feld(stil, "strichstil", 0.0) as u8),
        },
        "linie" | "pfeil" => Bearbeitung::Linie {
            seite,
            a: pa,
            b: pb,
            pfeil: art == "pfeil",
            farbe,
            breite,
            groesse: zahl_feld(stil, "groesse", 11.0),
            anfang: e.anfang.unwrap_or_else(|| stil["anfang"].as_str().map(LinienEnde::aus_name).unwrap_or_default()),
            ende: e.ende.unwrap_or_else(|| stil["ende"].as_str().map(LinienEnde::aus_name).unwrap_or_default()),
            // bei Linien ist der Kommentar die Beschriftung
            beschriftung: e.inhalt.clone().unwrap_or_else(|| kommentar.to_string()),
            drehung: crate::zustand::drehung_von(seite),
        },
        "abstand" | "flaeche" => Bearbeitung::Messen {
            seite,
            a: pa,
            b: pb,
            flaeche: art == "flaeche",
            mass: zahl_feld(stil, "mass", 1.0),
            einheit: stil["einheit"].as_str().unwrap_or("m").to_string(),
            farbe,
            breite,
            groesse: zahl_feld(stil, "groesse", 11.0),
            drehung: crate::zustand::drehung_von(seite),
        },
        "textfeld" => Bearbeitung::Textfeld {
            seite,
            a: pa,
            b: pb,
            text: e.inhalt.clone().unwrap_or_else(|| kommentar.to_string()),
            farbe,
            groesse: zahl_feld(stil, "groesse", 11.0),
            drehung: zahl_feld(stil, "drehung", 0.0) as i32,
            rahmenfarbe: e.rahmenfarbe.or(farbe_feld(stil, "rahmenfarbe")).unwrap_or(farbe),
            rahmen: e.rahmen.unwrap_or_else(|| zahl_feld(stil, "rahmen", 0.5)),
            fuellung: e.fuellung.or(farbe_feld(stil, "fuellung")).unwrap_or([255, 255, 240, 230]),
        },
        "bild" => Bearbeitung::Bild {
            seite,
            a: pa,
            b: pb,
            pfad: PathBuf::from(stil["pfad"].as_str().unwrap_or("")),
            drehung: zahl_feld(stil, "drehung", 0.0) as i32,
        },
        "stempel" => Bearbeitung::Stempel {
            seite,
            a: pa,
            b: pb,
            art: stil["name"].as_str().unwrap_or("Geprüft").to_string(),
            farbe,
            drehung: zahl_feld(stil, "drehung", 0.0) as i32,
        },
        "einfuegen" => Bearbeitung::Einfuegen {
            seite,
            punkt: pa,
            text: e.inhalt.clone().unwrap_or_else(|| kommentar.to_string()),
            farbe,
        },
        "notiz" => Bearbeitung::Notiz {
            seite,
            punkt: pa,
            text: e.inhalt.clone().unwrap_or_else(|| kommentar.to_string()),
            farbe,
        },
        "freihand" => {
            // Striche verschieben; skalieren ist nicht vorgesehen
            let (dx, dy) = match geo {
                Geometrie::Verschieben(dx, dy) => (dx, dy),
                Geometrie::Behalten => (0.0, 0.0),
                Geometrie::Rahmen(..) => return Err("Freihand lässt sich nicht skalieren".into()),
            };
            let striche: Vec<Vec<(f32, f32)>> = stil["striche"]
                .as_array()
                .map(|s| {
                    s.iter()
                        .map(|strich| {
                            strich
                                .as_array()
                                .map(|pts| {
                                    pts.iter()
                                        .map(|pt| {
                                            let x = pt.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 + dx;
                                            let y = pt.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 + dy;
                                            (x, y)
                                        })
                                        .collect()
                                })
                                .unwrap_or_default()
                        })
                        .collect()
                })
                .unwrap_or_default();
            Bearbeitung::Freihand { seite, striche, farbe, breite }
        }
        "markieren" => Bearbeitung::Markieren {
            seite,
            art: match stil["mark"].as_str().unwrap_or("hervorheben") {
                "unterstreichen" => Markierung::Unterstreichen,
                "durchstreichen" => Markierung::Durchstreichen,
                "wellenlinie" => Markierung::Wellenlinie,
                _ => Markierung::Hervorheben,
            },
            von: pa,
            bis: pb,
            farbe,
        },
        "ersetzen" => Bearbeitung::Ersetzen {
            seite,
            von: pa,
            bis: pb,
            text: e.inhalt.clone().unwrap_or_else(|| kommentar.to_string()),
            farbe,
        },
        andere => return Err(format!("unbekannte Art: {andere}")),
    };
    Ok(auftrag)
}

fn neu_bauen(stand: &mut Stand, seite: i32, index: usize, e: &Eigenschaften, geo: Geometrie) -> Result<(), String> {
    // Alt-Stil und Kommentar holen (alles Werte, kein Anschluss an das Dokument)
    let (stil, kommentar) = {
        let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
        let page = d.pages().get(seite).map_err(fehler)?;
        let stil = stil_lesen(&page, index).ok_or("diese Anmerkung hat keinen gespeicherten Stil")?;
        let kommentar = {
            use pdfium_render::prelude::PdfPageAnnotationCommon;
            let a = page.annotations().get(index).map_err(fehler)?;
            a.contents().unwrap_or_default()
        };
        (stil, kommentar)
    };
    let auftrag = auftrag_aus_stil(&stil, seite, &kommentar, e, geo)?;
    loeschen(stand, seite, index)?;
    let neu = anlegen(stand, auftrag)?;
    let idx = stand.rueckgaengig.last().map(|(_, i, _)| *i).unwrap_or(0);
    // Kommentar bleibt erhalten (der Neuaufbau setzt ihn je Art neu)
    inhalt_setzen(stand, neu, idx, e.inhalt.as_deref().unwrap_or(&kommentar))?;
    // Autor, Schloss, Status und Häkchen an der neuen Anmerkung
    {
        let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
        let page = d.pages().get(neu).map_err(fehler)?;
        let mut a = page.annotations().get(idx).map_err(fehler)?;
        if let Some(autor) = &e.autor {
            a.set_creator(autor).map_err(fehler)?;
        }
        if let Some(gesperrt) = e.gesperrt {
            a.set_is_locked(gesperrt).map_err(fehler)?;
        }
        a.set_modification_date(Utc::now()).map_err(fehler)?;
        // Status und Häkchen über den Neuaufbau hinwegretten
        let status = e
            .status
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| stil["status"].as_str().filter(|s| !s.is_empty()).map(str::to_string));
        let haken = e.haken.or_else(|| stil["haken"].as_bool());
        if status.is_some() || haken.is_some() {
            stil_ergaenzen(&page, idx, &serde_json::json!({ "status": status, "haken": haken }));
        }
    }
    Ok(())
}

/// Verschiebung aus Anteilen der gerenderten Seite in PDF-Punkte
fn delta_punkte(rahmen: &Rahmen, dx: f32, dy: f32) -> (f32, f32) {
    let (w, h) = rahmen.masse();
    let (dx, dy) = crate::zustand::ungedreht_delta(dx as f64, dy as f64, rahmen.drehung());
    // die gerenderte Seite zählt nach unten, das PDF nach oben
    ((dx as f32) * w, -(dy as f32) * h)
}

/// Markierungen und Anhänge direkt verschieben: QuadPoints bzw. /Rect um die Punkte versetzen.
/// `dx`, `dy` in PDF-Punkten.
fn verschieben_roh(page: &PdfPage, index: usize, dx: f32, dy: f32) -> Result<(), String> {
    let mut fehler_text = None;
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                fehler_text = Some("Anmerkung nicht gefunden".to_string());
                return;
            }
            let n = b.FPDFAnnot_CountAttachmentPoints(a);
            for i in 0..n {
                let mut q = std::mem::zeroed::<FS_QUADPOINTSF>();
                if b.FPDFAnnot_GetAttachmentPoints(a, i, &mut q) != 0 {
                    q.x1 += dx;
                    q.y1 += dy;
                    q.x2 += dx;
                    q.y2 += dy;
                    q.x3 += dx;
                    q.y3 += dy;
                    q.x4 += dx;
                    q.y4 += dy;
                    b.FPDFAnnot_SetAttachmentPoints(a, i, &q);
                }
            }
            // /Rect immer mitversetzen: SetAttachmentPoints aktualisiert nur die BBox
            // des Erscheinungsbilds, und die Liste liest /Rect
            let mut r = std::mem::zeroed::<FS_RECTF>();
            if b.FPDFAnnot_GetRect(a, &mut r) != 0 {
                r.left += dx;
                r.right += dx;
                r.top += dy;
                r.bottom += dy;
                b.FPDFAnnot_SetRect(a, &r);
            }
            b.FPDFPage_CloseAnnot(a);
        }
    });
    fehler_text.map(Err).unwrap_or(Ok(()))
}

/// Anmerkung verschieben; `dx`, `dy` als Anteil der gerenderten Seite (ohne Ansichtsdrehung).
/// Anmerkungen mit Stil werden neu aufgebaut, Markierungen und Anhänge direkt versetzt.
pub fn verschieben(stand: &mut Stand, seite: i32, index: usize, dx: f32, dy: f32) -> Result<(), String> {
    let direkt = {
        let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
        let page = d.pages().get(seite).map_err(fehler)?;
        let stil = stil_lesen(&page, index);
        let art = stil.as_ref().and_then(|s| s["art"].as_str()).unwrap_or("");
        if art.is_empty() || matches!(art, "anhang" | "markieren" | "ersetzen") {
            // Markierungen, Ersetzen und Anhänge: direkt verschieben
            let rahmen = Rahmen::von(&page);
            let (dxp, dyp) = delta_punkte(&rahmen, dx, dy);
            verschieben_roh(&page, index, dxp, dyp)?;
            if art == "anhang"
                && let Some(s) = &stil
            {
                let a = punkt_feld(s, "a");
                stil_ergaenzen(&page, index, &serde_json::json!({ "a": {"x": a.0 + dx, "y": a.1 + dy} }));
            }
            true
        } else {
            false
        }
    };
    if direkt {
        stand.geaendert = true;
        return Ok(());
    }
    neu_bauen(stand, seite, index, &Eigenschaften::default(), Geometrie::Verschieben(dx, dy))
}

/// Ecken bzw. Endpunkte einer Anmerkung auf neue Stellen setzen (relativ zur gerenderten Seite)
pub fn geometrie(stand: &mut Stand, seite: i32, index: usize, a: (f32, f32), b: (f32, f32)) -> Result<(), String> {
    neu_bauen(stand, seite, index, &Eigenschaften::default(), Geometrie::Rahmen(a, b))
}

/// Antwort auf eine Anmerkung hinzufügen (Acrobat-Thread); gespeichert im Stil-Schlüssel,
/// weil /IRT mit PDFium nicht schreibbar ist
pub fn antwort_hinzufuegen(stand: &mut Stand, seite: i32, index: usize, text: &str) -> Result<(), String> {
    let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
    let page = d.pages().get(seite).map_err(fehler)?;
    let mut antworten: Vec<serde_json::Value> =
        stil_lesen(&page, index).and_then(|s| s["antworten"].as_array().cloned()).unwrap_or_default();
    antworten.push(serde_json::json!({
        "autor": autor(),
        "zeit": chrono::Local::now().format("%d.%m.%Y %H:%M").to_string(),
        "text": text,
    }));
    stil_ergaenzen(&page, index, &serde_json::json!({ "antworten": antworten }));
    let mut a = page.annotations().get(index).map_err(fehler)?;
    a.set_modification_date(Utc::now()).map_err(fehler)?;
    stand.geaendert = true;
    Ok(())
}

/// Zeichnung aus dem /Abolos-Stil neu aufbauen, nur mit geänderten Eigenschaften
fn zeichnung_neu(stand: &mut Stand, seite: i32, index: usize, e: &Eigenschaften) -> Result<(), String> {
    neu_bauen(stand, seite, index, e, Geometrie::Behalten)
}

pub struct Gliederungspunkt {
    pub titel: String,
    pub tiefe: u32,
    pub seite: i32,
    pub y: Option<f32>,
}

fn pdf_farbe(f: Farbe) -> PdfColor {
    PdfColor::new(f[0], f[1], f[2], f[3])
}

fn fehler(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Benutzername als Autor neuer Anmerkungen (Linux: USER, Windows: USERNAME)
pub(crate) fn autor() -> String {
    std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "Abolos PDF".into())
}

/// Rechteck aus zwei Punkten (PDF-Koordinaten), richtig sortiert
fn rechteck(a: (f32, f32), b: (f32, f32)) -> PdfRect {
    PdfRect::new_from_values(a.1.min(b.1), a.0.min(b.0), a.1.max(b.1), a.0.max(b.0))
}

/// Ausrichtung von Text und Bildern in gedrehter Ansicht: Der gezogene Rahmen liegt in der
/// Anzeige waagerecht; Inhalt und Flächen werden entlang der Anzeigeachsen gesetzt und um die
/// Gesamtdrehung (im PDF gespeichertes /Rotate plus Ansichtsdrehung) in den Seitenraum gedreht.
struct Ausrichtung {
    /// Layout (u nach rechts, v nach oben, Ursprung unten links) in PDF-Punkte
    matrix: PdfMatrix,
    /// Rahmengröße in Punkten, wie in der Anzeige gezogen
    breite: f32,
    hoehe: f32,
    /// umschließendes Rechteck in PDF-Punkten (für /Rect)
    rand: PdfRect,
}

impl Ausrichtung {
    /// `a`, `b`: gezogene Ecken relativ zur gerenderten Seite (ohne Ansichtsdrehung);
    /// `ansicht`: Ansichtsdrehung beim Zeichnen
    fn neu(rahmen: &Rahmen, ansicht: i32, a: (f32, f32), b: (f32, f32)) -> Ausrichtung {
        // zurück in die Anzeige: dort sind die Ecken oben links / unten rechts
        let (ax, ay) = crate::zustand::gedreht_punkt(a.0 as f64, a.1 as f64, ansicht);
        let (bx, by) = crate::zustand::gedreht_punkt(b.0 as f64, b.1 as f64, ansicht);
        let (u0, u1) = (ax.min(bx) as f32, ax.max(bx) as f32);
        let (v0, v1) = (ay.min(by) as f32, ay.max(by) as f32);
        // Seitengrößen: roh -> gerendert (/Rotate) -> Anzeige
        let (wr, hr) = rahmen.masse();
        let (wr, hr) = if rahmen.drehung() % 180 == 0 { (wr, hr) } else { (hr, wr) };
        let (wd, hd) = if ansicht.rem_euclid(360) % 180 == 0 { (wr, hr) } else { (hr, wr) };
        let (breite, hoehe) = ((u1 - u0) * wd, (v1 - v0) * hd);
        // Anker: Oberkante links des Rahmens in PDF-Punkten
        let (rx, ry) = crate::zustand::ungedreht(u0 as f64, v0 as f64, ansicht);
        let (ox, oy) = rahmen.punkt(rx as f32, ry as f32);
        let bogen = (rahmen.drehung() + ansicht).rem_euclid(360) as f32 * std::f32::consts::PI / 180.0;
        let (c, s) = (bogen.cos(), bogen.sin());
        // Layout: u nach rechts, v nach oben, Ursprung unten links des Rahmens
        let (x0, y0) = (ox + s * hoehe, oy - c * hoehe);
        let matrix = PdfMatrix::new(c, s, -s, c, x0, y0);
        let ecke = |u: f32, v: f32| (x0 + c * u - s * v, y0 + s * u + c * v);
        let ecken = [ecke(0.0, 0.0), ecke(breite, 0.0), ecke(0.0, hoehe), ecke(breite, hoehe)];
        let rand = rechteck(ecken[0], ecken[3]);
        Ausrichtung { matrix, breite, hoehe, rand }
    }

    /// Matrix für ein Objekt bei Layout-Position (u links, v unten)
    fn matrix_bei(&self, u: f32, v: f32) -> PdfMatrix {
        let (c, s) = (self.matrix.a(), self.matrix.b());
        let (x, y) = (self.matrix.e() + c * u - s * v, self.matrix.f() + s * u + c * v);
        PdfMatrix::new(c, s, -s, c, x, y)
    }
}

/// Zahl mit deutschem Dezimaltrennzeichen, ohne unnötige Nullen
fn zahl_dez(wert: f32) -> String {
    format!("{wert:.2}").trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Zeichenbereich zwischen zwei Punkten: Rechtecke (PDF-Koordinaten) und Text
fn zeichenbereich(page: &PdfPage, rahmen: &Rahmen, von: (f32, f32), bis: (f32, f32)) -> Option<(Vec<PdfRect>, String)> {
    let text = page.text().ok()?;
    let chars = text.chars();
    let naechstes = |p: (f32, f32)| {
        let (x, y) = rahmen.punkt(p.0, p.1);
        // erst eng, dann großzügiger suchen (Zwischenräume, Zeilenenden)
        [4.0, 12.0, 30.0].iter().find_map(|t| {
            chars
                .get_char_near_point(PdfPoints::new(x), PdfPoints::new(*t), PdfPoints::new(y), PdfPoints::new(*t))
                .map(|c| c.index())
        })
    };
    let (a, b) = (naechstes(von)?, naechstes(bis)?);
    let (a, b) = (a.min(b), a.max(b));
    let segmente = text.segments_subset(a, b - a + 1);
    let rects: Vec<PdfRect> = segmente.iter().map(|s| s.bounds()).collect();
    let inhalt = segmente.iter().map(|s| s.text().trim().to_string()).collect::<Vec<_>>().join(" ");
    (!rects.is_empty()).then_some((rects, inhalt))
}

/// Vorschau für das Markieren: Rechtecke relativ zur Seite und der markierte Text
pub fn text_auswahl(d: &PdfDocument, seite: i32, von: (f32, f32), bis: (f32, f32)) -> (Vec<RelRect>, String) {
    let Ok(page) = d.pages().get(seite) else { return (vec![], String::new()) };
    let rahmen = Rahmen::von(&page);
    match zeichenbereich(&page, &rahmen, von, bis) {
        Some((rects, text)) => (rects.iter().map(|r| rahmen.relativ(*r)).collect(), text),
        None => (vec![], String::new()),
    }
}

/// QuadPoints in der Reihenfolge, die PDFium und Acrobat erwarten: oben links, oben rechts,
/// unten links, unten rechts. (PdfQuadPoints::from_rect liefert unten links zuerst; PDFium
/// erzeugt daraus eine Hervorhebung der Breite null.)
fn quad(r: &PdfRect) -> PdfQuadPoints {
    PdfQuadPoints::new(r.left(), r.top(), r.right(), r.top(), r.left(), r.bottom(), r.right(), r.bottom())
}

/// gemeinsame Angaben jeder neuen Anmerkung
fn stempeln<T: PdfPageAnnotationCommon>(a: &mut T) -> Result<(), String> {
    let jetzt = Utc::now();
    a.set_creator(&autor()).map_err(fehler)?;
    a.set_creation_date(jetzt).map_err(fehler)?;
    a.set_modification_date(jetzt).map_err(fehler)?;
    Ok(())
}

macro_rules! markup {
    ($annots:expr, $erzeugen:ident, $rects:expr, $farbe:expr, $text:expr, $huelle:expr) => {{
        let mut a = $annots.$erzeugen().map_err(fehler)?;
        for r in $rects {
            a.attachment_points_mut().create_attachment_point_at_end(quad(r)).map_err(fehler)?;
        }
        a.set_bounds($huelle).map_err(fehler)?;
        a.set_stroke_color($farbe).map_err(fehler)?;
        a.set_contents($text).map_err(fehler)?;
        stempeln(&mut a)?;
    }};
}

/// Neue Anmerkung anlegen; Rückgabe: geänderte Seite
pub fn anlegen(stand: &mut Stand, b: Bearbeitung) -> Result<i32, String> {
    let wiederholbar = b.clone();
    let Some(d) = stand.dok.as_mut() else { return Err("kein Dokument offen".into()) };
    let seite = match &b {
        Bearbeitung::Markieren { seite, .. }
        | Bearbeitung::Ersetzen { seite, .. }
        | Bearbeitung::Einfuegen { seite, .. }
        | Bearbeitung::Freihand { seite, .. }
        | Bearbeitung::Form { seite, .. }
        | Bearbeitung::Linie { seite, .. }
        | Bearbeitung::Messen { seite, .. }
        | Bearbeitung::Notiz { seite, .. }
        | Bearbeitung::Textfeld { seite, .. }
        | Bearbeitung::Stempel { seite, .. }
        | Bearbeitung::Anhang { seite, .. }
        | Bearbeitung::Bild { seite, .. } => *seite,
    };
    // Schrift für Textfelder vorab holen (braucht das Dokument veränderlich)
    let schrift = d.fonts_mut().helvetica();
    let d: &PdfDocument = d;
    let mut page = d.pages().get(seite).map_err(fehler)?;
    let rahmen_seite = Rahmen::von(&page);
    let punkt = |p: (f32, f32)| rahmen_seite.punkt(p.0, p.1);
    // Betreff (/Subj): Zeichnungen und Stempel unterscheiden sich sonst nicht (Liste, andere Reader)
    let betreff: Option<String> = match &b {
        Bearbeitung::Freihand { .. } => Some("Freihand".into()),
        Bearbeitung::Form { ellipse: true, .. } => Some("Ellipse".into()),
        Bearbeitung::Form { ellipse: false, .. } => Some("Rechteck".into()),
        Bearbeitung::Linie { pfeil: true, .. } => Some("Pfeil".into()),
        Bearbeitung::Linie { pfeil: false, .. } => Some("Linie".into()),
        Bearbeitung::Messen { flaeche: true, .. } => Some("Flächenmessung".into()),
        Bearbeitung::Messen { flaeche: false, .. } => Some("Abstandsmessung".into()),
        Bearbeitung::Textfeld { .. } => Some("Textfeld".into()),
        Bearbeitung::Bild { .. } => Some("Bild".into()),
        Bearbeitung::Ersetzen { .. } => Some("Text ersetzen".into()),
        Bearbeitung::Einfuegen { .. } => Some("Text einfügen".into()),
        Bearbeitung::Stempel { art, .. } => Some(art.clone()),
        Bearbeitung::Anhang { .. } => Some("Dateianhang".into()),
        _ => None,
    };

    // eigener Stil-Schlüssel /Abolos für den Neuaufbau (Verschieben, Eigenschaften)
    let mut stil_speichern: Option<serde_json::Value> = None;
    match b {
        Bearbeitung::Markieren { art, von, bis, farbe, .. } => {
            let (rects, text) =
                zeichenbereich(&page, &rahmen_seite, von, bis).ok_or("an dieser Stelle ist kein Text")?;
            let huelle = rects.iter().skip(1).fold(rects[0], |h, r| {
                PdfRect::new_from_values(
                    h.bottom().value.min(r.bottom().value),
                    h.left().value.min(r.left().value),
                    h.top().value.max(r.top().value),
                    h.right().value.max(r.right().value),
                )
            });
            let farbe = pdf_farbe(farbe);
            let annots = page.annotations_mut();
            match art {
                Markierung::Hervorheben => markup!(annots, create_highlight_annotation, &rects, farbe, &text, huelle),
                Markierung::Unterstreichen => {
                    markup!(annots, create_underline_annotation, &rects, farbe, &text, huelle)
                }
                Markierung::Durchstreichen => {
                    markup!(annots, create_strikeout_annotation, &rects, farbe, &text, huelle)
                }
                Markierung::Wellenlinie => markup!(annots, create_squiggly_annotation, &rects, farbe, &text, huelle),
            }
            stil_speichern = Some(serde_json::json!({
                "art": "markieren",
                "mark": match art {
                    Markierung::Hervorheben => "hervorheben",
                    Markierung::Unterstreichen => "unterstreichen",
                    Markierung::Durchstreichen => "durchstreichen",
                    Markierung::Wellenlinie => "wellenlinie",
                },
                "von": {"x": von.0, "y": von.1}, "bis": {"x": bis.0, "y": bis.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe.alpha(), farbe.red(), farbe.green(), farbe.blue()),
                "text": text,
            }));
        }
        Bearbeitung::Freihand { striche, farbe, breite, .. } => {
            stil_speichern = Some(serde_json::json!({
                "art": "freihand",
                "striche": striche
                    .iter()
                    .map(|s| serde_json::Value::Array(s.iter().map(|p| serde_json::json!([p.0, p.1])).collect()))
                    .collect::<Vec<_>>(),
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "breite": breite,
            }));
            let striche: Vec<Vec<(f32, f32)>> =
                striche.into_iter().filter(|s| s.len() >= 2).map(|s| s.into_iter().map(punkt).collect()).collect();
            if striche.is_empty() {
                return Err("Strich zu kurz".into());
            }
            let alle = striche.iter().flatten();
            let rand = breite;
            let huelle = PdfRect::new_from_values(
                alle.clone().map(|p| p.1).fold(f32::MAX, f32::min) - rand,
                alle.clone().map(|p| p.0).fold(f32::MAX, f32::min) - rand,
                alle.clone().map(|p| p.1).fold(f32::MIN, f32::max) + rand,
                alle.map(|p| p.0).fold(f32::MIN, f32::max) + rand,
            );
            let mut ink = page.annotations_mut().create_ink_annotation().map_err(fehler)?;
            ink.set_bounds(huelle).map_err(fehler)?;
            // Farbe der Anmerkung (/C) vor den Objekten setzen: danach würde pdfium-render die Objekte
            // umfärben, und das stürzt in PDFium ab. /CA bleibt 1, die Deckkraft steckt im Objekt.
            ink.set_stroke_color(pdf_farbe([farbe[0], farbe[1], farbe[2], 255])).map_err(fehler)?;
            for strich in &striche {
                let mut pfad = PdfPagePathObject::new(
                    d,
                    PdfPoints::new(strich[0].0),
                    PdfPoints::new(strich[0].1),
                    Some(pdf_farbe(farbe)),
                    Some(PdfPoints::new(breite)),
                    None,
                )
                .map_err(fehler)?;
                for p in &strich[1..] {
                    pfad.line_to(PdfPoints::new(p.0), PdfPoints::new(p.1)).map_err(fehler)?;
                }
                ink.objects_mut().add_path_object(pfad).map_err(fehler)?;
            }
            stempeln(&mut ink)?;
        }
        Bearbeitung::Form { ellipse, a, b, farbe, breite, fuellung, strichstil, .. } => {
            let r = rechteck(punkt(a), punkt(b));
            if r.width().value < 2.0 || r.height().value < 2.0 {
                return Err("Form zu klein".into());
            }
            let betreff = if ellipse { "Ellipse" } else { "Rechteck" };
            // Füllfarbe mit Alpha 0 heißt: keine Füllung (/IC bleibt weg)
            let fuellung = (fuellung[3] > 0).then_some(fuellung);
            let rahmenfarbe = (breite > 0.05).then_some(farbe);
            let stil = serde_json::json!({
                "art": if ellipse { "ellipse" } else { "rechteck" },
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "breite": breite,
                "fuellung": fuellung.map(|f| format!("#{:02x}{:02x}{:02x}{:02x}", f[3], f[0], f[1], f[2])),
                "strichstil": strichstil,
            });
            form_anlegen(
                &page,
                ellipse,
                r,
                FormStil { rahmenfarbe, rahmen: breite, fuellung, strichstil },
                betreff,
                "",
                &stil,
            )?;
        }
        Bearbeitung::Linie { a, b, pfeil, farbe, breite, groesse, anfang, ende, beschriftung, drehung, .. } => {
            let (p0, p1) = (punkt(a), punkt(b));
            let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
            let laenge = dx.hypot(dy);
            if laenge < 2.0 {
                return Err("Linie zu kurz".into());
            }
            let (ux, uy) = (dx / laenge, dy / laenge);
            // Marken wachsen mit der Strichstärke, höchstens 35 % der Linie
            let g = (3.5 * breite).max(7.0).min(laenge * 0.35);
            // die Linie endet vor den Marken, damit nichts übersteht
            let v0 = (p0.0 + ux * ende_platz(anfang, g), p0.1 + uy * ende_platz(anfang, g));
            let v1 = (p1.0 - ux * ende_platz(ende, g), p1.1 - uy * ende_platz(ende, g));
            let mut marken = endmarken(anfang, p0, (-ux, -uy), g);
            marken.extend(endmarken(ende, p1, (ux, uy), g));
            // Beschriftung: waagerecht über der Mitte, ausgerichtet wie in der Anzeige
            // (Acrobat: „Beschriftung über der Linie“)
            let mut text_matrix = None;
            let mut ecken: Vec<(f32, f32)> = Vec::new();
            if !beschriftung.trim().is_empty() {
                let aus = Ausrichtung::neu(&rahmen_seite, drehung, a, b);
                let versatz = breite + groesse * 0.9;
                let breite_text = beschriftung.trim().chars().count() as f32 * groesse * 0.55;
                let (u0, v0) = ((aus.breite - breite_text) / 2.0, aus.hoehe / 2.0 + versatz);
                for (u, v) in [(u0, v0), (u0 + breite_text, v0 + groesse)] {
                    let m = aus.matrix_bei(u, v);
                    ecken.push((m.e(), m.f()));
                }
                text_matrix = Some(aus.matrix_bei(u0, v0));
            }
            // Hülle aus Linie, Marken und Beschriftung
            let mut punkte: Vec<(f32, f32)> = vec![p0, p1];
            punkte.extend(marken.iter().flat_map(|(p, _, _)| p.iter().copied()));
            punkte.extend(ecken);
            let rand = breite + 1.0;
            let huelle = PdfRect::new_from_values(
                punkte.iter().map(|p| p.1).fold(f32::MAX, f32::min) - rand,
                punkte.iter().map(|p| p.0).fold(f32::MAX, f32::min) - rand,
                punkte.iter().map(|p| p.1).fold(f32::MIN, f32::max) + rand,
                punkte.iter().map(|p| p.0).fold(f32::MIN, f32::max) + rand,
            );
            let farbe = pdf_farbe(farbe);
            let mut ink = page.annotations_mut().create_ink_annotation().map_err(fehler)?;
            ink.set_bounds(huelle).map_err(fehler)?;
            ink.set_stroke_color(PdfColor::new(farbe.red(), farbe.green(), farbe.blue(), 255)).map_err(fehler)?; // /CA bleibt 1, vor den Objekten
            if !beschriftung.trim().is_empty() {
                ink.set_contents(beschriftung.trim()).map_err(fehler)?;
            }
            let mut linie = PdfPagePathObject::new(
                d,
                PdfPoints::new(v0.0),
                PdfPoints::new(v0.1),
                Some(farbe),
                Some(PdfPoints::new(breite)),
                None,
            )
            .map_err(fehler)?;
            linie.line_to(PdfPoints::new(v1.0), PdfPoints::new(v1.1)).map_err(fehler)?;
            ink.objects_mut().add_path_object(linie).map_err(fehler)?;
            // Endmarken: gefüllte Formen ohne Strich, offene als Linien
            for (pfad, geschlossen, gefuellt) in marken {
                let mut obj = PdfPagePathObject::new(
                    d,
                    PdfPoints::new(pfad[0].0),
                    PdfPoints::new(pfad[0].1),
                    if gefuellt { None } else { Some(farbe) },
                    if gefuellt { None } else { Some(PdfPoints::new(breite)) },
                    if gefuellt { Some(farbe) } else { None },
                )
                .map_err(fehler)?;
                for p in &pfad[1..] {
                    obj.line_to(PdfPoints::new(p.0), PdfPoints::new(p.1)).map_err(fehler)?;
                }
                if geschlossen {
                    obj.close_path().map_err(fehler)?;
                }
                ink.objects_mut().add_path_object(obj).map_err(fehler)?;
            }
            if let Some(m) = text_matrix {
                let mut obj =
                    PdfPageTextObject::new(d, beschriftung.trim(), schrift, PdfPoints::new(groesse)).map_err(fehler)?;
                obj.set_fill_color(farbe).map_err(fehler)?;
                obj.apply_matrix(m).map_err(fehler)?;
                ink.objects_mut().add_text_object(obj).map_err(fehler)?;
            }
            stempeln(&mut ink)?;
            let stil = serde_json::json!({
                "art": if pfeil { "pfeil" } else { "linie" },
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe.alpha(), farbe.red(), farbe.green(), farbe.blue()),
                "breite": breite,
                "groesse": groesse,
                "anfang": anfang.name(),
                "ende": ende.name(),
                "beschriftung": beschriftung.trim(),
            });
            stil_speichern = Some(stil);
        }
        Bearbeitung::Notiz { punkt: p, text, farbe, .. } => {
            let (x, y) = punkt(p);
            let mut notiz = page.annotations_mut().create_text_annotation(&text).map_err(fehler)?;
            notiz.set_bounds(PdfRect::new_from_values(y - 20.0, x, y, x + 20.0)).map_err(fehler)?;
            notiz.set_stroke_color(pdf_farbe(farbe)).map_err(fehler)?;
            stempeln(&mut notiz)?;
            stil_speichern = Some(serde_json::json!({
                "art": "notiz",
                "a": {"x": p.0, "y": p.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "text": text,
            }));
        }
        Bearbeitung::Textfeld { a, b, text, farbe, groesse, drehung, rahmenfarbe, rahmen, fuellung, .. } => {
            // Text und Flächen folgen dem Rahmen, wie er in der (gedrehten) Anzeige gezogen wurde
            let aus = Ausrichtung::neu(&rahmen_seite, drehung, a, b);
            if aus.breite < 4.0 || aus.hoehe < 4.0 {
                return Err("Textfeld zu klein".into());
            }
            let mut feld = page.annotations_mut().create_stamp_annotation().map_err(fehler)?;
            feld.set_bounds(aus.rand).map_err(fehler)?;
            feld.set_contents(&text).map_err(fehler)?;
            // /C und /IC für andere Programme; Deckkraft steckt in den Objekten, /CA bleibt 1
            feld.set_stroke_color(PdfColor::new(rahmenfarbe[0], rahmenfarbe[1], rahmenfarbe[2], 255))
                .map_err(fehler)?;
            feld.set_fill_color(PdfColor::new(fuellung[0], fuellung[1], fuellung[2], 255)).map_err(fehler)?;
            // Rahmen und Hintergrund als Fläche in Layout-Koordinaten; vor dem Anhängen
            // ausrichten, denn beim Anhängen entsteht die Darstellung der Anmerkung (/AP)
            let hat_fuellung = fuellung[3] > 0;
            let hat_rahmen = rahmen > 0.05;
            if hat_fuellung || hat_rahmen {
                let streich = hat_rahmen.then(|| pdf_farbe(rahmenfarbe));
                let staerke = hat_rahmen.then_some(PdfPoints::new(rahmen));
                let fuell = hat_fuellung.then(|| pdf_farbe(fuellung));
                let mut flaeche =
                    PdfPagePathObject::new(d, PdfPoints::new(0.0), PdfPoints::new(0.0), streich, staerke, fuell)
                        .map_err(fehler)?;
                flaeche.line_to(PdfPoints::new(aus.breite), PdfPoints::new(0.0)).map_err(fehler)?;
                flaeche.line_to(PdfPoints::new(aus.breite), PdfPoints::new(aus.hoehe)).map_err(fehler)?;
                flaeche.line_to(PdfPoints::new(0.0), PdfPoints::new(aus.hoehe)).map_err(fehler)?;
                flaeche.close_path().map_err(fehler)?;
                flaeche.apply_matrix(aus.matrix).map_err(fehler)?;
                feld.objects_mut().add_path_object(flaeche).map_err(fehler)?;
            }
            // Sichtbarkeit in jedem Reader: Text als Objekte in die Darstellung der Anmerkung.
            // Die Zeilen laufen entlang der Anzeigeachse (Matrix), nicht der Seitenachse.
            let zeichen_je_zeile = ((aus.breite / (groesse * 0.5)).floor() as usize).max(1);
            let mut y = aus.hoehe - groesse;
            for zeile in umbrechen(&text, zeichen_je_zeile) {
                if y < 0.0 {
                    break;
                }
                // Farbe vor dem Einfügen setzen: danach wirkt sie nicht mehr auf die Darstellung
                let mut obj = PdfPageTextObject::new(d, zeile, schrift, PdfPoints::new(groesse)).map_err(fehler)?;
                obj.set_fill_color(pdf_farbe(farbe)).map_err(fehler)?;
                obj.apply_matrix(aus.matrix_bei(2.0, y)).map_err(fehler)?;
                feld.objects_mut().add_text_object(obj).map_err(fehler)?;
                y -= groesse * 1.25;
            }
            stempeln(&mut feld)?;
            stil_speichern = Some(serde_json::json!({
                "art": "textfeld",
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "groesse": groesse,
                "drehung": drehung,
                "rahmenfarbe": format!("#{:02x}{:02x}{:02x}{:02x}", rahmenfarbe[3], rahmenfarbe[0], rahmenfarbe[1], rahmenfarbe[2]),
                "rahmen": rahmen,
                "fuellung": format!("#{:02x}{:02x}{:02x}{:02x}", fuellung[3], fuellung[0], fuellung[1], fuellung[2]),
                "text": text,
            }));
        }
        Bearbeitung::Bild { a, b, pfad, drehung, .. } => {
            let bild = image::open(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
            // das Bild folgt dem Rahmen, wie er in der (gedrehten) Anzeige gezogen wurde
            let aus = Ausrichtung::neu(&rahmen_seite, drehung, a, b);
            if aus.breite < 2.0 || aus.hoehe < 2.0 {
                return Err("Bildrahmen zu klein".into());
            }
            // Seitenverhältnis halten, im gezogenen Rahmen zentrieren (Layout-Koordinaten)
            let (bw, bh) = (bild.width() as f32, bild.height() as f32);
            let massstab = (aus.breite / bw).min(aus.hoehe / bh);
            let (w, h) = (bw * massstab, bh * massstab);
            let (u, v) = ((aus.breite - w) / 2.0, (aus.hoehe - h) / 2.0);
            let mut stempel = page.annotations_mut().create_stamp_annotation().map_err(fehler)?;
            stempel.set_bounds(aus.rand).map_err(fehler)?;
            // Bild frei aufbauen, ausrichten und erst dann anhängen: beim Anhängen entsteht
            // die Darstellung der Anmerkung (/AP), spätere Änderungen daran gingen verloren
            let mut bildobj = PdfPageImageObject::new(d, &bild).map_err(fehler)?;
            // Einheitsbild auf die Zielgröße skalieren und an die Position setzen
            let m = aus.matrix_bei(u, v);
            let (c, s) = (m.a(), m.b());
            bildobj.apply_matrix(PdfMatrix::new(c * w, s * w, -s * h, c * h, m.e(), m.f())).map_err(fehler)?;
            stempel.objects_mut().add_image_object(bildobj).map_err(fehler)?;
            stempel
                .set_contents(&pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
                .map_err(fehler)?;
            stempeln(&mut stempel)?;
            stil_speichern = Some(serde_json::json!({
                "art": "bild",
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "drehung": drehung,
                "pfad": pfad.to_string_lossy(),
            }));
        }
        Bearbeitung::Ersetzen { von, bis, text, farbe, .. } => {
            // alter Text durchgestrichen, der Ersatz als Kommentar (Acrobat: „Text ersetzen“)
            let (rects, markiert) =
                zeichenbereich(&page, &rahmen_seite, von, bis).ok_or("an dieser Stelle ist kein Text")?;
            let huelle = rects.iter().skip(1).fold(rects[0], |h, r| {
                PdfRect::new_from_values(
                    h.bottom().value.min(r.bottom().value),
                    h.left().value.min(r.left().value),
                    h.top().value.max(r.top().value),
                    h.right().value.max(r.right().value),
                )
            });
            let kommentar = if text.trim().is_empty() { markiert } else { text };
            let annots = page.annotations_mut();
            markup!(annots, create_strikeout_annotation, &rects, pdf_farbe(farbe), &kommentar, huelle);
            stil_speichern = Some(serde_json::json!({
                "art": "ersetzen",
                "von": {"x": von.0, "y": von.1}, "bis": {"x": bis.0, "y": bis.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "text": kommentar,
            }));
        }
        Bearbeitung::Einfuegen { punkt: p, text, farbe, .. } => {
            // Einfügemarke (Caret) an der Klickstelle mit dem Text als Kommentar. Als Zeichnung
            // umgesetzt: FPDFPage_CreateAnnot kennt den Subtyp Caret nicht.
            let (x, y) = punkt(p);
            let g = 6.0f32;
            let farbe = pdf_farbe(farbe);
            let huelle = PdfRect::new_from_values(y - g - 2.0, x - g - 2.0, y + g + 2.0, x + g + 2.0);
            let mut ink = page.annotations_mut().create_ink_annotation().map_err(fehler)?;
            ink.set_bounds(huelle).map_err(fehler)?;
            ink.set_stroke_color(PdfColor::new(farbe.red(), farbe.green(), farbe.blue(), 255)).map_err(fehler)?;
            ink.set_contents(&text).map_err(fehler)?;
            let mut marke = PdfPagePathObject::new(
                d,
                PdfPoints::new(x - g),
                PdfPoints::new(y + g * 0.4),
                Some(farbe),
                Some(PdfPoints::new(2.0)),
                None,
            )
            .map_err(fehler)?;
            marke.line_to(PdfPoints::new(x), PdfPoints::new(y - g * 0.8)).map_err(fehler)?;
            marke.line_to(PdfPoints::new(x + g), PdfPoints::new(y + g * 0.4)).map_err(fehler)?;
            ink.objects_mut().add_path_object(marke).map_err(fehler)?;
            stempeln(&mut ink)?;
            let stil = serde_json::json!({
                "art": "einfuegen",
                "a": {"x": p.0, "y": p.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe.alpha(), farbe.red(), farbe.green(), farbe.blue()),
                "text": text,
            });
            stil_speichern = Some(stil);
        }
        Bearbeitung::Stempel { a, b, art, farbe, drehung, .. } => {
            // Stempel mit Namen, Datum und Uhrzeit (Acrobat 2.7)
            let aus = Ausrichtung::neu(&rahmen_seite, drehung, a, b);
            if aus.breite < 16.0 || aus.hoehe < 10.0 {
                return Err("Stempel zu klein".into());
            }
            let mut stempel = page.annotations_mut().create_stamp_annotation().map_err(fehler)?;
            stempel.set_bounds(aus.rand).map_err(fehler)?;
            // /CA bleibt 1, die Deckkraft steckt in den Objekten; vor den Objekten setzen
            stempel.set_stroke_color(pdf_farbe([farbe[0], farbe[1], farbe[2], 255])).map_err(fehler)?;
            let fuss = format!("{} · {}", autor(), chrono::Local::now().format("%d.%m.%Y %H:%M"));
            stempel.set_contents(&format!("{art}\n{fuss}")).map_err(fehler)?;
            // Doppelrahmen wie ein Gummistempel
            let rand = (aus.breite.min(aus.hoehe) * 0.07).clamp(1.5, 8.0);
            for (l, u, w, h) in
                [(0.0f32, 0.0f32, aus.breite, aus.hoehe), (rand, rand, aus.breite - 2.0 * rand, aus.hoehe - 2.0 * rand)]
            {
                let mut pfad = PdfPagePathObject::new(
                    d,
                    PdfPoints::new(l),
                    PdfPoints::new(u),
                    Some(pdf_farbe(farbe)),
                    Some(PdfPoints::new(rand * 0.4)),
                    None,
                )
                .map_err(fehler)?;
                pfad.line_to(PdfPoints::new(l + w), PdfPoints::new(u)).map_err(fehler)?;
                pfad.line_to(PdfPoints::new(l + w), PdfPoints::new(u + h)).map_err(fehler)?;
                pfad.line_to(PdfPoints::new(l), PdfPoints::new(u + h)).map_err(fehler)?;
                pfad.close_path().map_err(fehler)?;
                pfad.apply_matrix(aus.matrix).map_err(fehler)?;
                stempel.objects_mut().add_path_object(pfad).map_err(fehler)?;
            }
            // Art groß und zentriert, darunter Name und Zeit
            let groesse = (aus.hoehe * 0.30).clamp(6.0, 60.0);
            let art_text = art.to_uppercase();
            let mut obj = PdfPageTextObject::new(d, &art_text, schrift, PdfPoints::new(groesse)).map_err(fehler)?;
            obj.set_fill_color(pdf_farbe(farbe)).map_err(fehler)?;
            let breite_text = art_text.chars().count() as f32 * groesse * 0.62;
            obj.apply_matrix(aus.matrix_bei(((aus.breite - breite_text) / 2.0).max(1.0), aus.hoehe * 0.52))
                .map_err(fehler)?;
            stempel.objects_mut().add_text_object(obj).map_err(fehler)?;
            let kleine = groesse * 0.42;
            let mut obj = PdfPageTextObject::new(d, &fuss, schrift, PdfPoints::new(kleine)).map_err(fehler)?;
            obj.set_fill_color(pdf_farbe(farbe)).map_err(fehler)?;
            let breite_fuss = fuss.chars().count() as f32 * kleine * 0.55;
            obj.apply_matrix(aus.matrix_bei(((aus.breite - breite_fuss) / 2.0).max(1.0), aus.hoehe * 0.18))
                .map_err(fehler)?;
            stempel.objects_mut().add_text_object(obj).map_err(fehler)?;
            stempeln(&mut stempel)?;
            stil_speichern = Some(serde_json::json!({
                "art": "stempel",
                "name": art,
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe[3], farbe[0], farbe[1], farbe[2]),
                "drehung": drehung,
            }));
        }
        Bearbeitung::Anhang { punkt: p, pfad, .. } => {
            // Datei als Anhang ins PDF einbetten (Acrobat 2.8)
            let (x, y) = punkt(p);
            let daten = std::fs::read(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
            if daten.len() > 50 * 1024 * 1024 {
                return Err("Datei ist mit mehr als 50 MB zu groß für einen Anhang".into());
            }
            let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let (gross, datum) = (22.0f32, format!("D:{}+00'00'", Utc::now().format("%Y%m%d%H%M%S")));
            let stil = serde_json::json!({
                "art": "anhang",
                "a": {"x": p.0, "y": p.1},
                "name": name,
            });
            let mut fertig = false;
            let fehler_text = crate::engine::mit_roh(|b| {
                let seite = b.get_handle_from_page(&page);
                // SAFETY: gültiger Seiten-Handle; Anmerkungs- und Anhangs-Handle bleiben beim Dokument
                unsafe {
                    let a = b.FPDFPage_CreateAnnot(seite, 17); // FILEATTACHMENT (fpdf_annot.h)
                    if a.is_null() {
                        return Some("Anhang konnte nicht angelegt werden".to_string());
                    }
                    let fs = b.get_fs_rect_from_rect(&PdfRect::new_from_values(y, x, y + gross, x + gross));
                    b.FPDFAnnot_SetRect(a, &fs);
                    let anhang = b.FPDFAnnot_AddFileAttachment_str(a, &name);
                    if anhang.is_null() {
                        b.FPDFPage_CloseAnnot(a);
                        return Some("Anhang konnte nicht angelegt werden".to_string());
                    }
                    let doc = b.get_handle_from_document(d);
                    b.FPDFAttachment_SetFile(anhang, doc, daten.as_ptr().cast(), daten.len() as _);
                    b.FPDFAnnot_SetStringValue_str(a, "Contents", &name);
                    b.FPDFAnnot_SetStringValue_str(a, "T", &autor());
                    b.FPDFAnnot_SetStringValue_str(a, "M", &datum);
                    b.FPDFAnnot_SetStringValue_str(a, "CreationDate", &datum);
                    b.FPDFAnnot_SetFlags(a, 4); // mitdrucken
                    b.FPDFAnnot_SetStringValue_str(a, "Abolos", &stil.to_string());
                    // Büroklammer als Erscheinungsbild (Inhalt in Seitenkoordinaten)
                    let ap = format!(
                        "q\n0.93 0.93 0.93 rg\n{:.2} {:.2} {:.2} {:.2} re f\nQ\n\
                         q\n0.2 0.2 0.2 RG\n1.6 w\n\
                         {:.2} {:.2} m {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
                         {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\nS\nQ",
                        x + 1.0,
                        y + 1.0,
                        gross - 2.0,
                        gross - 2.0,
                        // Büroklammer: großer Bogen und kleiner Haken
                        x + 7.0,
                        y + 16.0,
                        x + 7.0,
                        y + 6.5,
                        x + 15.5,
                        y + 6.5,
                        x + 15.5,
                        y + 16.5,
                        x + 15.5,
                        y + 19.5,
                        x + 8.0,
                        y + 19.5,
                        x + 8.0,
                        y + 11.5,
                    );
                    b.FPDFAnnot_SetAP_str(a, 0, &ap);
                    b.FPDFPage_CloseAnnot(a);
                    fertig = true;
                    None
                }
            })
            .flatten();
            if !fertig {
                return Err(fehler_text.unwrap_or_else(|| "Anhang konnte nicht angelegt werden".into()));
            }
        }
        Bearbeitung::Messen { a, b, flaeche, mass, einheit, farbe, breite, groesse, drehung, .. } => {
            // Messung (Acrobat 2.9): als Zeichnung mit beschriftetem Wert; /Measure ist nicht schreibbar
            let aus = Ausrichtung::neu(&rahmen_seite, drehung, a, b);
            let zu_klein =
                if flaeche { aus.breite < 3.0 || aus.hoehe < 3.0 } else { aus.breite.hypot(aus.hoehe) < 3.0 };
            if zu_klein {
                return Err("Messung zu klein".into());
            }
            const CM_IN_PT: f32 = 28.3465;
            let label = if flaeche {
                let wert = aus.breite * aus.hoehe / (CM_IN_PT * CM_IN_PT) * mass * mass;
                format!("{} {}²", zahl_dez(wert), einheit)
            } else {
                let wert = aus.breite.hypot(aus.hoehe) / CM_IN_PT * mass;
                format!("{} {}", zahl_dez(wert), einheit)
            };
            let (p0, p1) = (punkt(a), punkt(b));
            let mut marken = Vec::new();
            if !flaeche {
                // Linie mit Querstrichen an beiden Enden wie eine Bemaßung
                let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
                let laenge = dx.hypot(dy).max(1.0);
                let (ux, uy) = (dx / laenge, dy / laenge);
                let g = (3.5 * breite).max(7.0).min(laenge * 0.2);
                marken = endmarken(LinienEnde::Querstrich, p0, (-ux, -uy), g);
                marken.extend(endmarken(LinienEnde::Querstrich, p1, (ux, uy), g));
            }
            // Beschriftung mittig, ausgerichtet wie in der Anzeige
            let breite_text = label.chars().count() as f32 * groesse * 0.55;
            let (u0, v0) = if flaeche {
                ((aus.breite - breite_text) / 2.0, aus.hoehe / 2.0 - groesse * 0.5)
            } else {
                ((aus.breite - breite_text) / 2.0, aus.hoehe / 2.0 + breite + groesse * 0.9)
            };
            let mut ecken: Vec<(f32, f32)> = Vec::new();
            for (u, v) in [(u0, v0), (u0 + breite_text, v0 + groesse)] {
                let m = aus.matrix_bei(u, v);
                ecken.push((m.e(), m.f()));
            }
            let mut punkte: Vec<(f32, f32)> = vec![p0, p1];
            punkte.extend(marken.iter().flat_map(|(p, _, _)| p.iter().copied()));
            punkte.extend(ecken);
            let rand = breite + 1.0;
            let huelle = PdfRect::new_from_values(
                punkte.iter().map(|p| p.1).fold(f32::MAX, f32::min) - rand,
                punkte.iter().map(|p| p.0).fold(f32::MAX, f32::min) - rand,
                punkte.iter().map(|p| p.1).fold(f32::MIN, f32::max) + rand,
                punkte.iter().map(|p| p.0).fold(f32::MIN, f32::max) + rand,
            );
            let farbe = pdf_farbe(farbe);
            let mut ink = page.annotations_mut().create_ink_annotation().map_err(fehler)?;
            ink.set_bounds(huelle).map_err(fehler)?;
            ink.set_stroke_color(PdfColor::new(farbe.red(), farbe.green(), farbe.blue(), 255)).map_err(fehler)?;
            ink.set_contents(&label).map_err(fehler)?;
            if flaeche {
                // Fläche als Rechteck mit schwach gefülltem Grund
                let mut pfad = PdfPagePathObject::new(
                    d,
                    PdfPoints::new(0.0),
                    PdfPoints::new(0.0),
                    Some(farbe),
                    Some(PdfPoints::new(breite)),
                    Some(PdfColor::new(farbe.red(), farbe.green(), farbe.blue(), 40)),
                )
                .map_err(fehler)?;
                pfad.line_to(PdfPoints::new(aus.breite), PdfPoints::new(0.0)).map_err(fehler)?;
                pfad.line_to(PdfPoints::new(aus.breite), PdfPoints::new(aus.hoehe)).map_err(fehler)?;
                pfad.line_to(PdfPoints::new(0.0), PdfPoints::new(aus.hoehe)).map_err(fehler)?;
                pfad.close_path().map_err(fehler)?;
                pfad.apply_matrix(aus.matrix).map_err(fehler)?;
                ink.objects_mut().add_path_object(pfad).map_err(fehler)?;
            } else {
                let mut linie = PdfPagePathObject::new(
                    d,
                    PdfPoints::new(p0.0),
                    PdfPoints::new(p0.1),
                    Some(farbe),
                    Some(PdfPoints::new(breite)),
                    None,
                )
                .map_err(fehler)?;
                linie.line_to(PdfPoints::new(p1.0), PdfPoints::new(p1.1)).map_err(fehler)?;
                ink.objects_mut().add_path_object(linie).map_err(fehler)?;
                for (pfad, geschlossen, gefuellt) in marken {
                    let mut obj = PdfPagePathObject::new(
                        d,
                        PdfPoints::new(pfad[0].0),
                        PdfPoints::new(pfad[0].1),
                        if gefuellt { None } else { Some(farbe) },
                        if gefuellt { None } else { Some(PdfPoints::new(breite)) },
                        if gefuellt { Some(farbe) } else { None },
                    )
                    .map_err(fehler)?;
                    for p in &pfad[1..] {
                        obj.line_to(PdfPoints::new(p.0), PdfPoints::new(p.1)).map_err(fehler)?;
                    }
                    if geschlossen {
                        obj.close_path().map_err(fehler)?;
                    }
                    ink.objects_mut().add_path_object(obj).map_err(fehler)?;
                }
            }
            let mut obj = PdfPageTextObject::new(d, label.trim(), schrift, PdfPoints::new(groesse)).map_err(fehler)?;
            obj.set_fill_color(farbe).map_err(fehler)?;
            obj.apply_matrix(aus.matrix_bei(u0, v0)).map_err(fehler)?;
            ink.objects_mut().add_text_object(obj).map_err(fehler)?;
            stempeln(&mut ink)?;
            let stil = serde_json::json!({
                "art": if flaeche { "flaeche" } else { "abstand" },
                "a": {"x": a.0, "y": a.1}, "b": {"x": b.0, "y": b.1},
                "farbe": format!("#{:02x}{:02x}{:02x}{:02x}", farbe.alpha(), farbe.red(), farbe.green(), farbe.blue()),
                "breite": breite,
                "groesse": groesse,
                "mass": mass,
                "einheit": einheit,
                "beschriftung": label,
            });
            stil_speichern = Some(stil);
        }
    }
    let index = page.annotations().len().saturating_sub(1);
    if let Some(betreff) = betreff {
        betreff_setzen(&page, index, &betreff);
    }
    if let Some(stil) = stil_speichern {
        stil_schreiben(&page, index, &stil);
    }
    stand.rueckgaengig.push((seite, index, wiederholbar));
    stand.geaendert = true;
    Ok(seite)
}

/// Anmerkungs-Farbe (/C) bei Änderungen setzen. `set_stroke_color` von pdfium-render ruft
/// `FPDFPageObj_SetStrokeColor` auf den Anmerkungs-Handle auf — pdfium-render behandelt die
/// Anmerkung dabei als Seitenobjekt, und PDFium stürzt ab (NOTIZEN Runde 3/13). Die rohe
/// Schnittstelle `FPDFAnnot_SetColor` verweigert die Arbeit, sobald ein Erscheinungsbild
/// existiert; deshalb dieses vorher entfernen — PDFium erzeugt es bei Bedarf neu.
fn farbe_setzen(page: &PdfPage, index: usize, f: Farbe) -> Result<(), String> {
    let mut fehler_text = None;
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                fehler_text = Some("Anmerkung nicht gefunden".to_string());
                return;
            }
            b.FPDFAnnot_SetAP(a, 0, std::ptr::null());
            b.FPDFAnnot_SetColor(a, 0, f[0] as _, f[1] as _, f[2] as _, f[3] as _);
            b.FPDFPage_CloseAnnot(a);
        }
    });
    fehler_text.map(Err).unwrap_or(Ok(()))
}

/// Farben, Stärken und Füllung der Objekte einer Zeichnung bzw. eines Stempels ändern.
/// Setzen und Festmachen laufen zwingend im selben Anmerkungs-Kontext: jede Anmerkung hält
/// ihre eigene Form-Kopie, und nur `FPDFAnnot_UpdateObject` schreibt sie in den /AP-Stream.
/// (`FPDFAnnot_UpdateObject` frischt eine anderswo geholte Kopie auf, nicht die geänderte.)
fn objekte_aendern(page: &PdfPage, index: usize, e: &Eigenschaften) -> Result<(), String> {
    // Objekttypen aus fpdf_annot.h: 1 = Text, 2 = Pfad, 3 = Bild
    const TEXT: i32 = 1;
    const PFAD: i32 = 2;
    let mut fehler: Option<String> = None;
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird am Ende geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                fehler = Some("Anmerkung nicht gefunden".into());
                return;
            }
            let n = b.FPDFAnnot_GetObjectCount(a);
            let mut hat_text = false;
            for i in 0..n {
                let o = b.FPDFAnnot_GetObject(a, i);
                if !o.is_null() && b.FPDFPageObj_GetType(o) == TEXT {
                    hat_text = true;
                }
            }
            for i in 0..n {
                let o = b.FPDFAnnot_GetObject(a, i);
                if o.is_null() {
                    continue;
                }
                match b.FPDFPageObj_GetType(o) {
                    t if t == TEXT => {
                        // Textfarbe; bei Textfeldern ist `farbe` die Textfarbe
                        if let Some(f) = e.farbe {
                            b.FPDFPageObj_SetFillColor(o, f[0] as _, f[1] as _, f[2] as _, f[3] as _);
                        }
                    }
                    t if t == PFAD => {
                        // Rahmen-/Strichfarbe: bei Textfeldern nur die eigene Rahmenfarbe,
                        // bei Zeichnungen gilt die Hauptfarbe als Strichfarbe
                        let strich = if hat_text { e.rahmenfarbe } else { e.rahmenfarbe.or(e.farbe) };
                        // ein Rahmen ohne Stärke wird unsichtbar: Strichstärke 0 erscheint in PDF
                        // als Haarlinie, deshalb transparente Strichfarbe statt Breite 0
                        let unsichtbar = e.rahmen.is_some_and(|br| br <= 0.05);
                        if let Some(mut f) = strich {
                            if unsichtbar {
                                f[3] = 0;
                            }
                            b.FPDFPageObj_SetStrokeColor(o, f[0] as _, f[1] as _, f[2] as _, f[3] as _);
                        } else if unsichtbar {
                            b.FPDFPageObj_SetStrokeColor(o, 0, 0, 0, 0);
                        }
                        if let Some(br) = e.rahmen.filter(|br| *br > 0.05) {
                            b.FPDFPageObj_SetStrokeWidth(o, br);
                        }
                        if let Some(f) = e.fuellung {
                            b.FPDFPageObj_SetFillColor(o, f[0] as _, f[1] as _, f[2] as _, f[3] as _);
                        }
                    }
                    _ => {}
                }
                b.FPDFAnnot_UpdateObject(a, o);
            }
            b.FPDFPage_CloseAnnot(a);
        }
    });
    fehler.map(Err).unwrap_or(Ok(()))
}

/// Eigener Schlüssel /Abolos mit dem Stil als JSON. `FPDFAnnot_GetColor` verweigert den Zugriff,
/// sobald ein Erscheinungsbild (/AP) existiert — und PDFium erzeugt eines beim ersten Rendern.
/// Der Schlüssel bleibt immer lesbar und trägt auch Linienenden und Beschriftung.
fn stil_schreiben(page: &PdfPage, index: usize, stil: &serde_json::Value) {
    let text = stil.to_string();
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if !a.is_null() {
                b.FPDFAnnot_SetStringValue_str(a, "Abolos", &text);
                b.FPDFPage_CloseAnnot(a);
            }
        }
    });
}

fn stil_lesen(page: &PdfPage, index: usize) -> Option<serde_json::Value> {
    let text = crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: wie oben
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                return None;
            }
            let laenge = b.FPDFAnnot_GetStringValue(a, "Abolos", std::ptr::null_mut(), 0) as usize;
            let mut text = None;
            if laenge > 2 {
                let mut puffer = vec![0u8; laenge];
                b.FPDFAnnot_GetStringValue(a, "Abolos", puffer.as_mut_ptr() as *mut _, laenge as _);
                text = b.get_string_from_pdfium_utf16le_bytes(puffer);
            }
            b.FPDFPage_CloseAnnot(a);
            text
        }
    })
    .flatten()?;
    serde_json::from_str(&text).ok()
}

fn als_zahl(f: u8) -> f32 {
    f as f32 / 255.0
}

/// Einzelne Schlüssel in den Stil-Schlüssel /Abolos eintragen (z. B. Status, Häkchen), ohne die
/// übrigen Werte zu verlieren; `null` entfernt einen Schlüssel
pub(crate) fn stil_ergaenzen(page: &PdfPage, index: usize, zusatz: &serde_json::Value) {
    let mut alt = stil_lesen(page, index).unwrap_or_else(|| serde_json::json!({}));
    if let (Some(objekt), Some(neu)) = (alt.as_object_mut(), zusatz.as_object()) {
        for (k, w) in neu {
            if w.is_null() {
                objekt.remove(k);
            } else {
                objekt.insert(k.clone(), w.clone());
            }
        }
    }
    stil_schreiben(page, index, &alt);
}

/// Farbangabe für einen Inhaltsstrom (PDF-Operatoren rg/RG)
fn cs_farbe(f: Farbe) -> String {
    format!("{:.3} {:.3} {:.3}", als_zahl(f[0]), als_zahl(f[1]), als_zahl(f[2]))
}

/// Erscheinungsbild (/AP) für Rechteck oder Ellipse. Der Inhalt liegt in Seitenkoordinaten:
/// `FPDFAnnot_SetAP` setzt /BBox auf /Rect, die Abbildung ist damit die Identität.
/// Die Füll-Deckkraft läuft über die ExtGState /GS, die `FPDFAnnot_SetAP` bei /CA < 1 selbst anlegt.
fn ap_form(
    ellipse: bool,
    r: PdfRect,
    rahmen: Option<Farbe>,
    breite: f32,
    fuellung: Option<(Farbe, u8)>,
    strichstil: u8,
) -> String {
    let (l, u, rr, o) = (r.left().value, r.bottom().value, r.right().value, r.top().value);
    let (w, h) = (rr - l, o - u);
    let pfad = if ellipse {
        let (cx, cy, rx, ry) = (l + w / 2.0, u + h / 2.0, w / 2.0, h / 2.0);
        let k = 0.5523;
        format!(
            "{:.2} {:.2} m\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n\
             h",
            cx + rx,
            cy,
            cx + rx,
            cy + k * ry,
            cx + k * rx,
            cy + ry,
            cx,
            cy + ry,
            cx - k * rx,
            cy + ry,
            cx - rx,
            cy + k * ry,
            cx - rx,
            cy,
            cx - rx,
            cy - k * ry,
            cx - k * rx,
            cy - ry,
            cx,
            cy - ry,
            cx + k * rx,
            cy - ry,
            cx + rx,
            cy - k * ry,
            cx + rx,
            cy,
        )
    } else {
        format!("{l:.2} {u:.2} {w:.2} {h:.2} re")
    };
    let mut s = String::new();
    if let Some((f, al)) = fuellung {
        s += "q\n";
        if al < 255 {
            s += "/GS gs\n"; // halbtransparente Füllung (Deckkraft des Hintergrunds)
        }
        s += &format!("{} rg\n{pfad} f\nQ\n", cs_farbe(f));
    }
    if let Some(f) = rahmen {
        // Strichmuster (Acrobat 2.6): durchgezogen, gestrichelt, gepunktet
        let strich = match strichstil {
            1 => "[3 2] 0 d\n",
            2 => "[0.1 2] 0 d\n",
            _ => "",
        };
        s += &format!("q\n{} RG\n{:.2} w\n{strich}{pfad} S\nQ", cs_farbe(f), breite);
    }
    s
}

/// Platzbedarf einer Endmarke entlang der Linie
fn ende_platz(stil: LinienEnde, g: f32) -> f32 {
    match stil {
        LinienEnde::Keins => 0.0,
        LinienEnde::Kreis | LinienEnde::Quadrat | LinienEnde::Raute => g * 0.5,
        LinienEnde::Querstrich | LinienEnde::Schrägstrich => g * 0.25,
        _ => g,
    }
}

/// Pfadstück einer Endmarke: (Punkte, geschlossen, gefüllt)
type Marke = (Vec<(f32, f32)>, bool, bool);

/// Marke für ein Linienende als Pfadstücke. `u` zeigt vom Linienende weg; bei „umgekehrt“
/// zeigt die Spitze zurück in die Linie.
fn endmarken(stil: LinienEnde, p: (f32, f32), u: (f32, f32), g: f32) -> Vec<Marke> {
    let (ux, uy) = u;
    let (nx, ny) = (-uy, ux);
    let halb = g * 0.5;
    let um = |f: f32| (p.0 - ux * f, p.1 - uy * f);
    match stil {
        LinienEnde::Keins => vec![],
        LinienEnde::GeschlossenerPfeil => {
            let b = um(g);
            vec![(vec![p, (b.0 - nx * halb, b.1 - ny * halb), (b.0 + nx * halb, b.1 + ny * halb)], true, true)]
        }
        LinienEnde::OffenerPfeil => {
            let b = um(g);
            vec![
                (vec![p, (b.0 - nx * halb, b.1 - ny * halb)], false, false),
                (vec![p, (b.0 + nx * halb, b.1 + ny * halb)], false, false),
            ]
        }
        LinienEnde::UmgekehrtGeschlossen => {
            let s = um(g);
            vec![(vec![s, (p.0 - nx * halb, p.1 - ny * halb), (p.0 + nx * halb, p.1 + ny * halb)], true, true)]
        }
        LinienEnde::UmgekehrtOffen => {
            let s = um(g);
            vec![
                (vec![s, (p.0 - nx * halb, p.1 - ny * halb)], false, false),
                (vec![s, (p.0 + nx * halb, p.1 + ny * halb)], false, false),
            ]
        }
        LinienEnde::Querstrich => {
            let h = g * 0.45;
            vec![(vec![(p.0 - nx * h, p.1 - ny * h), (p.0 + nx * h, p.1 + ny * h)], false, false)]
        }
        LinienEnde::Schrägstrich => {
            // schräg zur Linie
            let (sx, sy) = ((ux + nx) * std::f32::consts::FRAC_1_SQRT_2, (uy + ny) * std::f32::consts::FRAC_1_SQRT_2);
            let h = g * 0.55;
            vec![(vec![(p.0 - sx * h, p.1 - sy * h), (p.0 + sx * h, p.1 + sy * h)], false, false)]
        }
        LinienEnde::Kreis => {
            let punkte = (0..16)
                .map(|i| {
                    let w = i as f32 * std::f32::consts::PI / 8.0;
                    (p.0 + halb * w.cos(), p.1 + halb * w.sin())
                })
                .collect();
            vec![(punkte, true, true)]
        }
        LinienEnde::Quadrat => {
            vec![(
                vec![
                    (p.0 - nx * halb - ux * halb, p.1 - ny * halb - uy * halb),
                    (p.0 + nx * halb - ux * halb, p.1 + ny * halb - uy * halb),
                    (p.0 + nx * halb + ux * halb, p.1 + ny * halb + uy * halb),
                    (p.0 - nx * halb + ux * halb, p.1 - ny * halb + uy * halb),
                ],
                true,
                true,
            )]
        }
        LinienEnde::Raute => {
            vec![(
                vec![
                    (p.0 - ux * halb * 1.2, p.1 - uy * halb * 1.2),
                    (p.0 + nx * halb * 1.2, p.1 + ny * halb * 1.2),
                    (p.0 + ux * halb * 1.2, p.1 + uy * halb * 1.2),
                    (p.0 - nx * halb * 1.2, p.1 - ny * halb * 1.2),
                ],
                true,
                true,
            )]
        }
    }
}

/// Zeichenstil einer Form für das Anlegen: Rahmen und Füllung
struct FormStil {
    rahmenfarbe: Option<Farbe>,
    rahmen: f32,
    fuellung: Option<Farbe>,
    strichstil: u8,
}

/// Rechteck oder Ellipse als echte /Square- bzw. /Circle-Anmerkung anlegen.
/// Farben und Grenzen gehen als /C, /IC, /BS, /CA ins PDF; dazu kommt das eigene
/// Erscheinungsbild und der Stil-Schlüssel. Rückgabe: Index der Anmerkung.
fn form_anlegen(
    page: &PdfPage,
    ellipse: bool,
    r: PdfRect,
    s: FormStil,
    betreff: &str,
    inhalt: &str,
    schlussel: &serde_json::Value,
) -> Result<usize, String> {
    let jetzt = Utc::now();
    let datum = format!("D:{}+00'00'", jetzt.format("%Y%m%d%H%M%S"));
    let alpha = s.fuellung.map(|f| f[3]).unwrap_or(255);
    let mut fertig = false;
    let fehler_text = crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let subtype = if ellipse { 6 } else { 5 }; // CIRCLE, SQUARE (fpdf_annot.h)
            let a = b.FPDFPage_CreateAnnot(seite, subtype);
            if a.is_null() {
                return Some("Anmerkung konnte nicht angelegt werden".to_string());
            }
            let fs = b.get_fs_rect_from_rect(&r);
            b.FPDFAnnot_SetRect(a, &fs);
            // Rahmen zuerst, dann Füllung: die letzte SetColor-Farbe setzt /CA, und /CA ist die
            // Deckkraft des Hintergrunds (FPDFAnnot_SetAP legt dafür die ExtGState /GS an)
            if let Some(f) = s.rahmenfarbe {
                b.FPDFAnnot_SetColor(a, 0, f[0] as _, f[1] as _, f[2] as _, 255);
            }
            if let Some(f) = s.fuellung {
                b.FPDFAnnot_SetColor(a, 1, f[0] as _, f[1] as _, f[2] as _, f[3] as _);
            }
            b.FPDFAnnot_SetBorder(a, 0.0, 0.0, s.rahmen.max(0.0));
            b.FPDFAnnot_SetStringValue_str(a, "Subj", betreff);
            b.FPDFAnnot_SetStringValue_str(a, "Contents", inhalt);
            b.FPDFAnnot_SetStringValue_str(a, "T", &autor());
            b.FPDFAnnot_SetStringValue_str(a, "M", &datum);
            b.FPDFAnnot_SetStringValue_str(a, "CreationDate", &datum);
            b.FPDFAnnot_SetFlags(a, 4); // mitdrucken
            b.FPDFAnnot_SetStringValue_str(a, "Abolos", &schlussel.to_string());
            // Erscheinungsbild zuletzt: FPDFAnnot_SetBorder entfernt vorhandene /AP
            b.FPDFAnnot_SetAP_str(
                a,
                0,
                &ap_form(ellipse, r, s.rahmenfarbe, s.rahmen, s.fuellung.map(|f| (f, alpha)), s.strichstil),
            );
            b.FPDFPage_CloseAnnot(a);
            fertig = true;
            None
        }
    })
    .flatten();
    if !fertig {
        return Err(fehler_text.unwrap_or_else(|| "Form konnte nicht angelegt werden".into()));
    }
    Ok(page.annotations().len().saturating_sub(1))
}

/// /Subj einer Anmerkung setzen (pdfium-render kann das nicht)
fn betreff_setzen(page: &PdfPage, index: usize, text: &str) {
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if !a.is_null() {
                b.FPDFAnnot_SetStringValue_str(a, "Subj", text);
                b.FPDFPage_CloseAnnot(a);
            }
        }
    });
}

/// /Subj einer Anmerkung, falls vorhanden
fn betreff(page: &PdfPage, index: usize) -> Option<String> {
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: wie oben; der Puffer hat die von PDFium genannte Länge in Bytes
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                return None;
            }
            let laenge = b.FPDFAnnot_GetStringValue(a, "Subj", std::ptr::null_mut(), 0) as usize;
            let mut text = None;
            if laenge > 2 {
                let mut puffer = vec![0u8; laenge];
                b.FPDFAnnot_GetStringValue(a, "Subj", puffer.as_mut_ptr() as *mut _, laenge as _);
                text = b.get_string_from_pdfium_utf16le_bytes(puffer).filter(|t| !t.trim().is_empty());
            }
            b.FPDFPage_CloseAnnot(a);
            text
        }
    })
    .flatten()
}

/// „Gesperrt“-Flag (/F, Bit 7) einer Anmerkung
fn gesperrt(page: &PdfPage, index: usize) -> bool {
    crate::engine::mit_roh(|b| {
        let seite = b.get_handle_from_page(page);
        // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich wieder geschlossen
        unsafe {
            let a = b.FPDFPage_GetAnnot(seite, index as std::os::raw::c_int);
            if a.is_null() {
                return false;
            }
            let flags = b.FPDFAnnot_GetFlags(a);
            b.FPDFPage_CloseAnnot(a);
            flags & (1 << 7) != 0
        }
    })
    .unwrap_or(false)
}

fn umbrechen(text: &str, breite: usize) -> Vec<String> {
    let mut zeilen = Vec::new();
    for absatz in text.lines() {
        let mut zeile = String::new();
        for wort in absatz.split_whitespace() {
            if !zeile.is_empty() && zeile.chars().count() + 1 + wort.chars().count() > breite {
                zeilen.push(std::mem::take(&mut zeile));
            }
            if !zeile.is_empty() {
                zeile.push(' ');
            }
            zeile.push_str(wort);
        }
        zeilen.push(zeile);
    }
    zeilen
}

pub fn loeschen(stand: &mut Stand, seite: i32, index: usize) -> Result<(), String> {
    let Some(d) = stand.dok.as_ref() else { return Err("kein Dokument offen".into()) };
    let mut page = d.pages().get(seite).map_err(fehler)?;
    let annots = page.annotations_mut();
    let a = annots.get(index).map_err(fehler)?;
    annots.delete_annotation(a).map_err(fehler)?;
    // Rückgängig-Liste anpassen: dahinterliegende Indizes rücken nach
    stand.rueckgaengig.retain(|e| !(e.0 == seite && e.1 == index));
    for e in stand.rueckgaengig.iter_mut() {
        if e.0 == seite && e.1 > index {
            e.1 -= 1;
        }
    }
    stand.geaendert = true;
    Ok(())
}

/// Letzte selbst angelegte Anmerkung entfernen; Rückgabe: geänderte Seite.
/// Die Anmerkung landet auf dem Wiederholen-Stapel.
pub fn rueckgaengig(stand: &mut Stand) -> Result<Option<i32>, String> {
    let Some((seite, index, b)) = stand.rueckgaengig.pop() else { return Ok(None) };
    loeschen(stand, seite, index)?;
    stand.wiederholen.push(b);
    Ok(Some(seite))
}

/// Zuletzt rückgängig gemachte Anmerkung wieder anlegen; Rückgabe: geänderte Seite
pub fn wiederholen(stand: &mut Stand) -> Result<Option<i32>, String> {
    let Some(b) = stand.wiederholen.pop() else { return Ok(None) };
    anlegen(stand, b).map(Some)
}

pub fn inhalt_setzen(stand: &mut Stand, seite: i32, index: usize, text: &str) -> Result<(), String> {
    let Some(d) = stand.dok.as_ref() else { return Err("kein Dokument offen".into()) };
    let page = d.pages().get(seite).map_err(fehler)?;
    let mut a = page.annotations().get(index).map_err(fehler)?;
    a.set_contents(text).map_err(fehler)?;
    a.set_modification_date(Utc::now()).map_err(fehler)?;
    stand.geaendert = true;
    Ok(())
}

/// Eigenschaften einer bestehenden Anmerkung ändern (Darstellung, Kommentar, Autor, Schloss).
/// Zeichnungen (Rechteck, Ellipse, Linie, Pfeil) werden dafür neu aufgebaut; Farben und Stärken
/// der übrigen laufen über die Objekte der Darstellung: Getter und Setter am Anmerkungs-Handle
/// stürzen bei Anmerkungen mit /AP ab, Objekte sind sicher.
pub fn eigenschaften(stand: &mut Stand, seite: i32, index: usize, e: Eigenschaften) -> Result<(), String> {
    let zeichnung = {
        let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
        let page = d.pages().get(seite).map_err(fehler)?;
        let art = page.annotations().get(index).map_err(fehler)?.annotation_type();
        let betreff = betreff(&page, index).unwrap_or_default();
        matches!(art, PdfPageAnnotationType::Square | PdfPageAnnotationType::Circle)
            || matches!(betreff.as_str(), "Linie" | "Pfeil")
    };
    if zeichnung {
        return zeichnung_neu(stand, seite, index, &e);
    }
    let Some(d) = stand.dok.as_ref() else { return Err("kein Dokument offen".into()) };
    let page = d.pages().get(seite).map_err(fehler)?;
    let mut a = page.annotations().get(index).map_err(fehler)?;
    if let Some(text) = &e.inhalt {
        a.set_contents(text).map_err(fehler)?;
    }
    if let Some(autor) = &e.autor {
        a.set_creator(autor).map_err(fehler)?;
    }
    if let Some(gesperrt) = e.gesperrt {
        a.set_is_locked(gesperrt).map_err(fehler)?;
    }
    a.set_modification_date(Utc::now()).map_err(fehler)?;
    let hat_objekte = matches!(a.annotation_type(), PdfPageAnnotationType::Ink | PdfPageAnnotationType::Stamp);
    if hat_objekte {
        drop(a);
        objekte_aendern(&page, index, &e)?;
    } else if let Some(f) = e.farbe {
        // Markierungen und Notizen: Farbe über die rohe Schnittstelle, set_stroke_color stürzt ab
        drop(a);
        farbe_setzen(&page, index, f)?;
    }
    if let Some(betreff) = &e.betreff {
        betreff_setzen(&page, index, betreff);
    }
    // Farben im Stil-Schlüssel mitziehen: er ist die einzige lesbare Quelle bei /AP
    if e.farbe.is_some() || e.rahmenfarbe.is_some() {
        let hex = |f: Farbe| format!("#{:02x}{:02x}{:02x}{:02x}", f[3], f[0], f[1], f[2]);
        let mut zusatz = serde_json::Map::new();
        if let Some(f) = e.farbe {
            zusatz.insert("farbe".into(), hex(f).into());
        }
        if let Some(f) = e.rahmenfarbe {
            zusatz.insert("rahmenfarbe".into(), hex(f).into());
        }
        stil_ergaenzen(&page, index, &serde_json::Value::Object(zusatz));
    }
    // Status und Häkchen gelten für jede Art und stehen im Stil-Schlüssel
    if e.status.is_some() || e.haken.is_some() {
        let zusatz = serde_json::json!({
            "status": e.status.as_deref().filter(|s| !s.is_empty()),
            "haken": e.haken,
        });
        stil_ergaenzen(&page, index, &zusatz);
    }
    stand.geaendert = true;
    Ok(())
}

fn typ_name(t: PdfPageAnnotationType) -> Option<&'static str> {
    Some(match t {
        PdfPageAnnotationType::Text => "Notiz",
        PdfPageAnnotationType::FreeText => "Textfeld",
        PdfPageAnnotationType::Line => "Linie",
        PdfPageAnnotationType::Square => "Rechteck",
        PdfPageAnnotationType::Circle => "Ellipse",
        PdfPageAnnotationType::Polygon => "Vieleck",
        PdfPageAnnotationType::Polyline => "Linienzug",
        PdfPageAnnotationType::Highlight => "Hervorhebung",
        PdfPageAnnotationType::Underline => "Unterstreichung",
        PdfPageAnnotationType::Squiggly => "Wellenlinie",
        PdfPageAnnotationType::Strikeout => "Durchstreichung",
        PdfPageAnnotationType::Stamp => "Bild/Stempel",
        PdfPageAnnotationType::Caret => "Einfügemarke",
        PdfPageAnnotationType::Ink => "Zeichnung",
        PdfPageAnnotationType::FileAttachment => "Dateianhang",
        PdfPageAnnotationType::Redacted => "Schwärzung",
        // Links, Formularfelder, Popups usw. sind keine Anmerkungen im Sinne der Liste
        _ => return None,
    })
}

/// PDF-Datum ("D:20261022143000+00'00'", Zeitzone optional) in Ortszeit: "22.10.2026 16:30"
fn datum_lesbar(d: &str) -> String {
    use chrono::{FixedOffset, Local, NaiveDateTime, TimeZone};
    let z = d.trim().trim_start_matches("D:");
    let ziffern: String = z.chars().take_while(|c| c.is_ascii_digit()).collect();
    if ziffern.len() < 12 {
        return d.to_string();
    }
    let voll = format!("{:0<14}", &ziffern[..ziffern.len().min(14)]); // Sekunden dürfen fehlen
    let Ok(naiv) = NaiveDateTime::parse_from_str(&voll, "%Y%m%d%H%M%S") else { return d.to_string() };
    // Zeitzone: Z, +hh'mm' oder -hh'mm'; ohne Angabe gilt Ortszeit
    let rest = &z[ziffern.len()..];
    let versatz = match rest.chars().next() {
        Some('Z') => Some(0),
        Some(v @ ('+' | '-')) => {
            let zahlen: Vec<i32> = rest[1..]
                .split(|c: char| !c.is_ascii_digit())
                .filter(|t| !t.is_empty())
                .map(|t| t.parse().unwrap_or(0))
                .collect();
            let sekunden = zahlen.first().copied().unwrap_or(0) * 3600 + zahlen.get(1).copied().unwrap_or(0) * 60;
            Some(if v == '-' { -sekunden } else { sekunden })
        }
        _ => None,
    };
    let ortszeit = match versatz.and_then(FixedOffset::east_opt) {
        Some(o) => o.from_local_datetime(&naiv).single().map(|t| t.with_timezone(&Local)),
        None => Local.from_local_datetime(&naiv).single(),
    };
    ortszeit.map(|t| t.format("%d.%m.%Y %H:%M").to_string()).unwrap_or_else(|| d.to_string())
}

/// Darstellung einer Anmerkung über ihre Objekte (Text-/Strichfarbe, Rahmen, Füllung), ohne
/// pdfium-renders stroke_color()/fill_color() auf Anmerkungen: die behandeln bei Anmerkungen mit
/// eigener Darstellung den Anmerkungs-Handle als Seitenobjekt, und PDFium stürzt ab.
/// Sicher lesbar sind nur die Objekte von Zeichnungen und Stempeln; bei /Square und /Circle
/// steht der Stil im eigenen Schlüssel (/Abolos), weil GetColor nach /AP die Arbeit verweigert.
fn sichere_stil(
    a: &PdfPageAnnotation,
    stil: &Option<serde_json::Value>,
) -> (Option<Farbe>, Option<Farbe>, f32, Option<Farbe>) {
    if matches!(a.annotation_type(), PdfPageAnnotationType::Ink | PdfPageAnnotationType::Stamp) {
        let mut text = None;
        let mut strich = None;
        let mut rahmen = 0.0;
        let mut fuellung = None;
        for o in a.objects().iter() {
            match o.object_type() {
                PdfPageObjectType::Path => {
                    if let Ok(c) = o.stroke_color() {
                        let f = [c.red(), c.green(), c.blue(), c.alpha()];
                        if strich.is_none() {
                            strich = Some(f);
                            rahmen = o.stroke_width().map(|w| w.value).unwrap_or(0.0);
                        }
                    }
                    if let Ok(c) = o.fill_color() {
                        fuellung.get_or_insert([c.red(), c.green(), c.blue(), c.alpha()]);
                    }
                }
                PdfPageObjectType::Text => {
                    if let Ok(c) = o.fill_color() {
                        text.get_or_insert([c.red(), c.green(), c.blue(), c.alpha()]);
                    }
                }
                _ => {}
            }
        }
        return (text.or(strich), strich, rahmen, fuellung);
    }
    if let Some(s) = stil {
        let farbe = farbe_feld(s, "farbe");
        return (farbe, farbe, zahl_feld(s, "breite", 0.0), farbe_feld(s, "fuellung"));
    }
    (None, None, 0.0, None)
}

pub fn anmerkungen(d: &PdfDocument) -> Vec<Anmerkung> {
    let mut liste = Vec::new();
    for (seite, page) in d.pages().iter().enumerate() {
        let rahmen = Rahmen::von(&page);
        for (index, a) in page.annotations().iter().enumerate() {
            let Some(mut typ) = typ_name(a.annotation_type()) else { continue };
            if a.annotation_type() == PdfPageAnnotationType::Stamp {
                // eigene Textfelder sind Stempel mit Textobjekten
                let objekte = a.objects();
                let hat_bild = objekte.iter().any(|o| o.object_type() == PdfPageObjectType::Image);
                let hat_text = objekte.iter().any(|o| o.object_type() == PdfPageObjectType::Text);
                typ = if hat_bild {
                    "Bild"
                } else if hat_text {
                    "Textfeld"
                } else {
                    "Stempel"
                };
            }
            // Der Betreff (/Subj) sagt, was es ist (Linie, Pfeil, Geprüft, Text ersetzen, ...)
            let typ = betreff(&page, index).unwrap_or_else(|| typ.to_string());
            let Ok(bounds) = a.bounds() else { continue };
            let stil = stil_lesen(&page, index);
            let (farbe, strichfarbe, staerke, fuellung) = sichere_stil(&a, &stil);
            let ende_aus = |feld: &str| stil.as_ref().and_then(|s| s[feld].as_str().map(LinienEnde::aus_name));
            liste.push(Anmerkung {
                seite: seite as i32,
                index,
                typ,
                rect: rahmen.relativ(bounds),
                farbe,
                rahmenfarbe: strichfarbe,
                rahmen: staerke,
                fuellung,
                strichstil: stil.as_ref().map(|s| zahl_feld(s, "strichstil", 0.0) as u8).unwrap_or(0),
                anfang: ende_aus("anfang"),
                ende: ende_aus("ende"),
                geo: stil.as_ref().filter(|s| s["a"].is_object()).map(|s| (punkt_feld(s, "a"), punkt_feld(s, "b"))),
                status: stil.as_ref().and_then(|s| s["status"].as_str()).filter(|s| !s.is_empty()).map(str::to_string),
                haken: stil.as_ref().and_then(|s| s["haken"].as_bool()).unwrap_or(false),
                antworten: stil
                    .as_ref()
                    .and_then(|s| s["antworten"].as_array())
                    .map(|a| {
                        a.iter()
                            .map(|e| Antwort {
                                autor: e["autor"].as_str().unwrap_or_default().to_string(),
                                zeit: e["zeit"].as_str().unwrap_or_default().to_string(),
                                text: e["text"].as_str().unwrap_or_default().to_string(),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                inhalt: a.contents().unwrap_or_default(),
                autor: a.creator().unwrap_or_default(),
                datum: a
                    .modification_date()
                    .or_else(|| a.creation_date())
                    .map(|s| datum_lesbar(&s))
                    .unwrap_or_default(),
                gesperrt: gesperrt(&page, index),
                stil,
            });
        }
    }
    liste
}

pub fn gliederung(d: &PdfDocument) -> Vec<Gliederungspunkt> {
    fn sammeln(d: &PdfDocument, erstes: Option<PdfBookmark>, tiefe: u32, aus: &mut Vec<Gliederungspunkt>) {
        let mut aktuell = erstes;
        while let Some(b) = aktuell {
            let ziel = b.destination().and_then(|dest| ziel_aus_destination(d, &dest)).or_else(|| {
                b.action().and_then(|a| match a {
                    PdfAction::LocalDestination(l) => {
                        l.destination().ok().and_then(|dest| ziel_aus_destination(d, &dest))
                    }
                    _ => None,
                })
            });
            let (seite, y) = match ziel {
                Some(LinkZiel::Intern { seite, y }) => (seite, y),
                _ => (-1, None),
            };
            aus.push(Gliederungspunkt { titel: b.title().unwrap_or_default(), tiefe, seite, y });
            if aus.len() > 20000 {
                return; // Schutz gegen kaputte, zyklische Gliederungen
            }
            sammeln(d, b.first_child(), tiefe + 1, aus);
            aktuell = b.next_sibling();
        }
    }
    let mut aus = Vec::new();
    sammeln(d, d.bookmarks().root(), 0, &mut aus);
    aus
}

/// Eingebettete Datei eines Anhangs auslesen: Name und Inhalt
pub fn anhang_lesen(d: &PdfDocument, seite: i32, index: usize) -> Option<(String, Vec<u8>)> {
    let page = d.pages().get(seite).ok()?;
    crate::engine::mit_roh(|b| {
        let s = b.get_handle_from_page(&page);
        // SAFETY: gültiger Seiten-Handle; Anmerkungs- und Anhangs-Handle bleiben beim Dokument
        unsafe {
            let a = b.FPDFPage_GetAnnot(s, index as std::os::raw::c_int);
            if a.is_null() {
                return None;
            }
            let mut ergebnis = None;
            let att = b.FPDFAnnot_GetFileAttachment(a);
            if !att.is_null() {
                let mut name = String::new();
                let laenge = b.FPDFAttachment_GetName(att, std::ptr::null_mut(), 0) as usize;
                if laenge > 2 {
                    let mut puffer = vec![0u8; laenge];
                    b.FPDFAttachment_GetName(att, puffer.as_mut_ptr() as *mut _, laenge as _);
                    name = b.get_string_from_pdfium_utf16le_bytes(puffer).unwrap_or_default();
                }
                // c_ulong ist plattformabhängig (Linux 64 Bit, Windows 32 Bit) — der Bindgen-Typ
                // von FPDFAttachment_GetFile verlangt genau den
                let mut groesse: std::os::raw::c_ulong = 0;
                if b.FPDFAttachment_GetFile(att, std::ptr::null_mut(), 0, &mut groesse) != 0 && groesse > 0 {
                    let mut daten = vec![0u8; groesse as usize];
                    if b.FPDFAttachment_GetFile(att, daten.as_mut_ptr().cast(), groesse, &mut groesse) != 0 {
                        daten.truncate(groesse as usize);
                        ergebnis = Some((name, daten));
                    }
                }
            }
            b.FPDFPage_CloseAnnot(a);
            ergebnis
        }
    })
    .flatten()
}

/// In eine Datei speichern: erst eine Kopie daneben, dann umbenennen (bricht nie halb ab)
pub fn speichern(stand: &mut Stand, ziel: &Path) -> Result<(), String> {
    let Some(d) = stand.dok.as_ref() else { return Err("kein Dokument offen".into()) };
    let mut tmp = ziel.as_os_str().to_owned();
    tmp.push(".abolos-tmp");
    let tmp = PathBuf::from(tmp);
    d.save_to_file(&tmp).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    std::fs::rename(&tmp, ziel).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", ziel.display())
    })?;
    stand.geaendert = false;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::datum_lesbar;

    #[test]
    fn datum_in_ortszeit() {
        // ohne Zeitzone: so wie angegeben
        assert_eq!(datum_lesbar("D:20261022093000"), "22.10.2026 09:30");
        // mit Zeitzone: dieselbe Zeit, egal wie geschrieben
        assert_eq!(datum_lesbar("D:20261022143000Z"), datum_lesbar("D:20261022163000+02'00'"));
        assert_eq!(datum_lesbar("D:20261022143000Z"), datum_lesbar("D:20261022093000-05'00'"));
        assert_eq!(datum_lesbar("kein Datum"), "kein Datum");
    }
}
