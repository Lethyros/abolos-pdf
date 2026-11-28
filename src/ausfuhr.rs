// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

//! Export der Kommentare: Zusammenfassung als eigenes PDF (Acrobat: „Nur Kommentare“)
//! und XFDF für den Austausch mit anderen Programmen (Acrobat 6).

use std::path::Path;

use pdfium_render::prelude::*;

use crate::bearbeiten::{self, Anmerkung};
use crate::engine::Stand;

fn fehler(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Zeilenumbruch bei maximal `breite` Zeichen (wie beim Textfeld)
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

/// Zusammenfassung aller Anmerkungen als eigenes PDF speichern
pub fn zusammenfassung(stand: &Stand, ziel: &Path, titel: &str, liste: &[Anmerkung]) -> Result<(), String> {
    let mut d = stand.pdfium.create_new_pdf().map_err(fehler)?;
    let schrift = d.fonts_mut().helvetica();
    let (breite, rand, zeilen_abstand) = (95.0f32, 50.0f32, 15.0f32);
    let mut zeilen: Vec<(String, f32)> = Vec::new();
    zeilen.push((format!("Kommentarzusammenfassung – {titel}"), 15.0));
    zeilen.push((format!("Erstellt am {}", chrono::Local::now().format("%d.%m.%Y %H:%M")), 10.0));
    zeilen.push((String::new(), 10.0));
    for (nr, a) in liste.iter().enumerate() {
        let kopf = format!(
            "{}. Seite {} · {} · {} {}{}",
            nr + 1,
            a.seite + 1,
            a.typ,
            a.autor,
            a.datum,
            match (a.status.as_deref(), a.haken) {
                (Some(s), true) => format!("   · {s} · ✓"),
                (Some(s), false) => format!("   · {s}"),
                (None, true) => "   · ✓".to_string(),
                (None, false) => String::new(),
            }
        );
        zeilen.push((kopf, 10.0));
        if !a.inhalt.trim().is_empty() {
            for z in umbrechen(&a.inhalt, breite as usize - 4) {
                zeilen.push((format!("    {z}"), 10.0));
            }
        }
        zeilen.push((String::new(), 6.0));
    }
    // auf Seiten verteilen
    let pro_seite = 42usize;
    for seite in zeilen.chunks(pro_seite) {
        let mut page = d.pages_mut().create_page_at_end(PdfPagePaperSize::a4()).map_err(fehler)?;
        let mut y = 790.0f32;
        for (text, groesse) in seite {
            if !text.is_empty() {
                let mut obj =
                    PdfPageTextObject::new(&d, text.as_str(), schrift, PdfPoints::new(*groesse)).map_err(fehler)?;
                obj.set_fill_color(PdfColor::new(0, 0, 0, 255)).map_err(fehler)?;
                obj.translate(PdfPoints::new(rand), PdfPoints::new(y)).map_err(fehler)?;
                page.objects_mut().add_text_object(obj).map_err(fehler)?;
            }
            y -= (*groesse).max(zeilen_abstand);
        }
    }
    // erst eine Kopie daneben, dann umbenennen (bricht nie halb ab)
    let mut tmp = ziel.as_os_str().to_owned();
    tmp.push(".abolos-tmp");
    let tmp = Path::new(&tmp);
    d.save_to_file(tmp).map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?;
    std::fs::rename(tmp, ziel).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        format!("{}: {e}", ziel.display())
    })?;
    Ok(())
}

/// XFST-XML für eine Farbe (#rrggbb)
fn xml_farbe(f: Option<bearbeiten::Farbe>) -> String {
    f.map(|f| format!("#{:02x}{:02x}{:02x}", f[0], f[1], f[2])).unwrap_or_default()
}

fn xml_text(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Kommentare als XFDF (Acrobat-Format für den Kommentaraustausch) speichern
pub fn xfdf(ziel: &Path, dokument: &str, liste: &[Anmerkung]) -> Result<(), String> {
    let mut s = String::new();
    s += "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    s += "<xfdf xmlns=\"http://ns.adobe.com/xfdf/\" version=\"2.0\">\n";
    s += &format!("  <f href=\"{}\"/>\n", xml_text(dokument));
    s += "  <annots>\n";
    for a in liste {
        // XFDF-Element je Art; Stempel tragen ihre Art als Typ („Geprüft“ usw.)
        let element = match a.typ.as_str() {
            "Hervorhebung" => "highlight",
            "Unterstreichung" => "underline",
            "Durchstreichung" | "Text ersetzen" => "strikeout",
            "Wellenlinie" => "squiggly",
            "Textfeld" => "freetext",
            "Rechteck" => "square",
            "Ellipse" => "circle",
            "Notiz" | "Text einfügen" | "Dateianhang" => "text",
            "Freihand" | "Linie" | "Pfeil" | "Abstandsmessung" | "Flächenmessung" => "ink",
            _ => "stamp",
        };
        let r = a.rect;
        let rect = format!("{:.3},{:.3},{:.3},{:.3}", r.x, r.y, r.x + r.b, r.y + r.h);
        s += &format!(
            "    <{element} page=\"{}\" rect=\"{rect}\" title=\"{}\" subject=\"{}\" color=\"{}\"{status}{haken}>\n",
            a.seite,
            xml_text(&a.autor),
            xml_text(&a.typ),
            xml_farbe(a.farbe),
            status = a.status.as_deref().map(|s| format!(" status=\"{}\"", xml_text(s))).unwrap_or_default(),
            haken = if a.haken { " checked=\"yes\"" } else { "" },
        );
        if !a.inhalt.is_empty() {
            s += &format!("      <contents>{}</contents>\n", xml_text(&a.inhalt));
        }
        // eigener Stil für den genauen Rundlauf; andere Programme ignorieren das Element
        if let Some(stil) = &a.stil {
            s += &format!("      <abolos>{}</abolos>\n", xml_text(&stil.to_string()));
        }
        s += &format!("    </{element}>\n");
    }
    s += "  </annots>\n";
    s += "</xfdf>\n";
    let mut tmp = ziel.as_os_str().to_owned();
    tmp.push(".abolos-tmp");
    let tmp = Path::new(&tmp);
    std::fs::write(tmp, s).map_err(|e| format!("{}: {e}", ziel.display()))?;
    std::fs::rename(tmp, ziel).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        format!("{}: {e}", ziel.display())
    })?;
    Ok(())
}

/// XFDF importieren: jede Anmerkung anlegen. Mit dem eigenen `<abolos>`-Element gelingt der
/// genaue Rundlauf; fremde Dateien werden über die Standardfelder genähert übernommen
/// (Markierungen rasten an den nächsten Text, Fremdkoordinaten in Punkten werden umgerechnet).
/// Rückgabe: Zahl der übernommenen Anmerkungen.
pub fn xfdf_importieren(stand: &mut Stand, pfad: &Path) -> Result<usize, String> {
    use quick_xml::Reader;
    use quick_xml::XmlVersion;
    use quick_xml::events::Event;

    let daten = std::fs::read_to_string(pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
    const ARTEN: [&str; 10] =
        ["highlight", "underline", "strikeout", "squiggly", "freetext", "square", "circle", "ink", "text", "stamp"];

    let mut leser = Reader::from_str(&daten);
    leser.config_mut().trim_text(true);
    let mut puffer = Vec::new();
    /// gelesenes Anmerkungs-Element: (Tag, Attribute, Inhalt, Stil)
    type Teil = (String, Vec<(String, String)>, String, String);
    let mut teil: Option<Teil> = None;
    let mut inhalt = String::new();
    let mut stil_text = String::new();
    let mut in_teil = "";
    let mut gesamt = 0usize;

    loop {
        match leser.read_event_into(&mut puffer) {
            Ok(Event::Start(e)) => {
                let name = e.name().as_ref().to_string();
                if ARTEN.contains(&name.as_str()) {
                    let attrs = e
                        .attributes()
                        .flatten()
                        .map(|a| {
                            (
                                a.key.as_ref().to_string(),
                                a.normalized_value(XmlVersion::Implicit1_0).map(|v| v.into_owned()).unwrap_or_default(),
                            )
                        })
                        .collect();
                    teil = Some((name, attrs, String::new(), String::new()));
                } else if name == "contents" {
                    in_teil = "c";
                } else if name == "abolos" {
                    in_teil = "s";
                }
            }
            Ok(Event::Text(t)) => {
                let text = t.xml_content(XmlVersion::Implicit1_0).into_owned();
                match in_teil {
                    "c" => inhalt.push_str(&text),
                    "s" => stil_text.push_str(&text),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name().as_ref().to_string();
                if name == "contents" || name == "abolos" {
                    if let Some((_, _, i, s)) = teil.as_mut() {
                        if name == "contents" {
                            *i = std::mem::take(&mut inhalt);
                        } else {
                            *s = std::mem::take(&mut stil_text);
                        }
                    }
                    in_teil = "";
                } else if ARTEN.contains(&name.as_str()) {
                    let Some((tag, attrs, inhalt, stil_text)) = teil.take() else { continue };
                    xfdf_anmerkung(stand, &tag, &attrs, &inhalt, &stil_text)?;
                    gesamt += 1;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XFDF nicht lesbar: {e}")),
            _ => {}
        }
        puffer.clear();
    }
    Ok(gesamt)
}

/// Eine XFDF-Anmerkung anlegen (genau über <abolos>, sonst genähert)
fn xfdf_anmerkung(
    stand: &mut Stand,
    tag: &str,
    attrs: &[(String, String)],
    inhalt: &str,
    stil_text: &str,
) -> Result<(), String> {
    use crate::bearbeiten::{self, Bearbeitung, Markierung};
    let wert = |name: &str| attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
    let seite = wert("page").and_then(|p| p.parse::<i32>().ok()).unwrap_or(0);

    // genauer Rundlauf: eigener Stil
    if let Ok(stil) = serde_json::from_str::<serde_json::Value>(stil_text)
        && stil["art"].is_string()
    {
        let _ = crate::bearbeiten::einfuegen(stand, seite, &stil, inhalt, 0.0, 0.0)?;
        nachtrag(stand, seite, &wert("title"), &wert("status"), wert("checked").as_deref())?;
        // Antworten wandern nicht durch den Neuaufbau — nachtragen
        if stil["antworten"].is_array() {
            let idx = stand.rueckgaengig.last().map(|(_, i, _)| *i).unwrap_or(0);
            let d = stand.dok.as_ref().ok_or("kein Dokument offen")?;
            let page = d.pages().get(seite).map_err(fehler)?;
            crate::bearbeiten::stil_ergaenzen(&page, idx, &serde_json::json!({ "antworten": stil["antworten"] }));
        }
        return Ok(());
    }

    // genähert: Standardfelder
    let rect: Vec<f32> = wert("rect")
        .map(|r| r.split(',').map(|z| z.trim().parse::<f32>().unwrap_or(0.0)).collect())
        .unwrap_or_default();
    if rect.len() < 4 {
        return Err("Anmerkung ohne Rechteck".into());
    }
    let (x1, y1, x2, y2) = (rect[0], rect[1], rect[2], rect[3]);
    // Fremde Dateien kommen in Punkten (PDF-Ursprung unten links); unsere in Anteilen (oben links)
    let (a, b) = if x1.abs().max(y1.abs()).max(x2.abs()).max(y2.abs()) > 1.5 {
        let page = stand.dok.as_ref().ok_or("kein Dokument offen")?.pages().get(seite).map_err(fehler)?;
        let (w, h) = (page.width().value.max(1.0), page.height().value.max(1.0));
        ((x1 / w, 1.0 - y2 / h), (x2 / w, 1.0 - y1 / h))
    } else {
        ((x1, y1), (x2, y2))
    };
    let farbe = wert("color").and_then(|c| bearbeiten::farbe_aus_text(&c)).unwrap_or([255, 212, 0, 255]);
    let auftrag = match tag {
        "highlight" | "underline" | "strikeout" | "squiggly" => Bearbeitung::Markieren {
            seite,
            art: match tag {
                "underline" => Markierung::Unterstreichen,
                "strikeout" => Markierung::Durchstreichen,
                "squiggly" => Markierung::Wellenlinie,
                _ => Markierung::Hervorheben,
            },
            von: a,
            bis: b,
            farbe,
        },
        "square" | "circle" => Bearbeitung::Form {
            seite,
            ellipse: tag == "circle",
            a,
            b,
            farbe,
            breite: 1.0,
            fuellung: [0, 0, 0, 0],
            strichstil: 0,
        },
        "text" | "ink" | "stamp" => Bearbeitung::Notiz { seite, punkt: a, text: inhalt.to_string(), farbe },
        "freetext" => Bearbeitung::Textfeld {
            seite,
            a,
            b,
            text: inhalt.to_string(),
            farbe,
            groesse: 11.0,
            drehung: 0,
            rahmenfarbe: farbe,
            rahmen: 0.5,
            fuellung: [255, 255, 240, 230],
        },
        andere => return Err(format!("unbekanntes XFDF-Element: {andere}")),
    };
    bearbeiten::anlegen(stand, auftrag)?;
    nachtrag(stand, seite, &wert("title"), &wert("status"), wert("checked").as_deref())?;
    Ok(())
}

/// Autor, Status und Häkchen einer importierten Anmerkung nachtragen
fn nachtrag(
    stand: &mut Stand,
    seite: i32,
    autor: &Option<String>,
    status: &Option<String>,
    haken: Option<&str>,
) -> Result<(), String> {
    use crate::bearbeiten::{self, Eigenschaften};
    let idx = stand.rueckgaengig.last().map(|(_, i, _)| *i).unwrap_or(0);
    let e = Eigenschaften {
        autor: autor.clone().filter(|s| !s.is_empty()),
        status: status.clone().filter(|s| !s.is_empty()),
        haken: matches!(haken, Some("yes") | Some("true") | Some("1")).then_some(true),
        ..Default::default()
    };
    if e.autor.is_some() || e.status.is_some() || e.haken.is_some() {
        bearbeiten::eigenschaften(stand, seite, idx, e)?;
    }
    Ok(())
}
