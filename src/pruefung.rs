// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

//! Zusammenspiel-Tests über den echten PDF-Thread (PDFium) mit der Testdatei tests/daten/test.pdf.
//! Jeder Test arbeitet auf einer eigenen Kopie in einem Temp-Ordner; die Testdatei bleibt unverändert.
//! Die Engine gibt es nur einmal im Prozess, deshalb laufen diese Tests nacheinander (`SPERRE`).

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::bearbeiten::{self, Bearbeitung, Markierung};
use crate::engine::{self, OrdnerAuftrag, OrdnerTreffer};
use crate::suche::{self, Suchoptionen};

static SPERRE: Mutex<()> = Mutex::new(());

fn nacheinander() -> MutexGuard<'static, ()> {
    SPERRE.lock().unwrap_or_else(|e| e.into_inner())
}

/// eigener, leerer Temp-Ordner je Test
fn temp_ordner(name: &str) -> PathBuf {
    let ordner = std::env::temp_dir().join(format!("abolos-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ordner);
    std::fs::create_dir_all(&ordner).unwrap();
    ordner
}

fn testkopie(ordner: &Path, name: &str) -> PathBuf {
    let ziel = ordner.join(name);
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/daten/test.pdf"), &ziel).unwrap();
    ziel
}

fn oeffnen(pfad: &Path) {
    let (_, masse) = engine::engine().unwrap().oeffnen(pfad).unwrap();
    assert_eq!(masse.len(), 2, "Testdatei hat zwei Seiten");
    assert!((masse[0].breite - 595.0).abs() < 1.0 && (masse[0].hoehe - 842.0).abs() < 1.0, "A4");
}

fn treffer(seite: i32, text: &str, optionen: Suchoptionen) -> Vec<engine::Treffer> {
    let nadel = suche::nadel(text);
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| engine::seite_durchsuchen(stand.dok.as_ref().unwrap(), seite, &nadel, optionen))
        .unwrap()
}

fn anmerkungen() -> Vec<bearbeiten::Anmerkung> {
    engine::engine().unwrap().ausfuehren(|stand| bearbeiten::anmerkungen(stand.dok.as_ref().unwrap())).unwrap()
}

fn anlegen(b: Bearbeitung) -> Result<i32, String> {
    engine::engine().unwrap().ausfuehren(move |stand| bearbeiten::anlegen(stand, b)).unwrap()
}

#[test]
fn suche_findet_woerter_mit_lage_und_zusammenhang() {
    let _s = nacheinander();
    let ordner = temp_ordner("suche");
    oeffnen(&testkopie(&ordner, "a.pdf"));

    // "Schutz", "Schutzleiter", "Fehlerschutz"
    let alle = treffer(0, "schutz", Suchoptionen::default());
    assert_eq!(alle.len(), 3);
    for t in &alle {
        let r = t.rects[0];
        assert!(r.x > 0.1 && r.x < 0.9 && r.y > 0.05 && r.y < 0.2 && r.b > 0.0 && r.h > 0.0, "Lage {r:?}");
    }
    assert_eq!(alle[0].wort, "Schutz");
    assert!(alle[0].nach.starts_with(" und Schutzleiter"), "Zusammenhang: {:?}", alle[0].nach);

    let woerter = treffer(0, "schutz", Suchoptionen { gross_klein: false, ganze_woerter: true });
    assert_eq!(woerter.len(), 1);
    assert_eq!(treffer(0, "Schutz", Suchoptionen { gross_klein: true, ganze_woerter: false }).len(), 2);

    // Umlaute (WinAnsi-Schrift) und Wortgruppen über Leerzeichen
    assert_eq!(treffer(0, "gefährlich", Suchoptionen::default()).len(), 1);
    assert_eq!(treffer(0, "erdungs- und", Suchoptionen::default()).len(), 1);
    assert_eq!(treffer(1, "niederspannungsanlagen", Suchoptionen::default()).len(), 1);
    std::fs::remove_dir_all(&ordner).unwrap();
}

/// Ordnersuche über den PDF-Thread; Rückgabe: Treffer und Zahl unlesbarer Dateien
fn ordnersuche(dateien: Vec<PathBuf>, text: &str) -> (Vec<OrdnerTreffer>, usize) {
    let gefunden: Arc<Mutex<Vec<OrdnerTreffer>>> = Arc::default();
    let unlesbar = Arc::new(Mutex::new(0));
    let (fertig_tx, fertig_rx) = mpsc::channel();
    let (g, u) = (gefunden.clone(), unlesbar.clone());
    engine::engine().unwrap().ordner_suchen(OrdnerAuftrag {
        dateien,
        text: text.into(),
        optionen: Suchoptionen::default(),
        grenze: 1000,
        bei_treffern: Box::new(move |neu| g.lock().unwrap().extend(neu)),
        fortschritt: Box::new(move |f| *u.lock().unwrap() = f.unlesbar),
        fertig: Box::new(move |voll| {
            let _ = fertig_tx.send(voll);
        }),
    });
    let voll = fertig_rx.recv_timeout(Duration::from_secs(30)).expect("Ordnersuche endet");
    assert!(!voll, "Trefferlimit nicht erreicht");
    let treffer = gefunden.lock().unwrap().clone();
    let unlesbar = *unlesbar.lock().unwrap();
    (treffer, unlesbar)
}

#[test]
fn ordnersuche_ueber_mehrere_dateien_und_zwischenspeicher() {
    let _s = nacheinander();
    let ordner = temp_ordner("ordner");
    let a = testkopie(&ordner, "a.pdf");
    let b = testkopie(&ordner, "b.pdf");
    let kaputt = ordner.join("kaputt.pdf");
    std::fs::write(&kaputt, "kein PDF").unwrap();

    let dateien = vec![a.clone(), b.clone(), kaputt];
    let (erste, unlesbar) = ordnersuche(dateien.clone(), "schutz");
    // je Datei: drei auf Seite 1, einer auf Seite 2
    assert_eq!(erste.len(), 8);
    assert_eq!(unlesbar, 1);
    assert_eq!(erste.iter().filter(|t| *t.datei == a).count(), 4);
    assert_eq!(erste.iter().filter(|t| t.seite == 1).count(), 2);
    assert_eq!(erste[1].nr, 1, "Treffer werden je Seite durchgezählt");

    // zweiter Lauf kommt aus dem Textspeicher und muss dasselbe liefern
    let (zweite, _) = ordnersuche(dateien, "schutz");
    let kurz =
        |v: &[OrdnerTreffer]| v.iter().map(|t| (t.datei.clone(), t.seite, t.nr, t.wort.clone())).collect::<Vec<_>>();
    assert_eq!(kurz(&erste), kurz(&zweite));
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn alle_anmerkungsarten_anlegen_rueckgaengig_speichern_und_wieder_laden() {
    let _s = nacheinander();
    let ordner = temp_ordner("anmerkungen");
    let pdf = testkopie(&ordner, "a.pdf");
    let bild = ordner.join("bild.png");
    image::RgbaImage::from_pixel(8, 4, image::Rgba([200, 30, 30, 255])).save(&bild).unwrap();
    oeffnen(&pdf);

    let gelb = [255, 212, 0, 255];
    // erste Textzeile: Grundlinie 770 pt von unten, ab 72 pt vom linken Rand
    let zeile = |art| Bearbeitung::Markieren { seite: 0, art, von: (0.125, 0.08), bis: (0.45, 0.08), farbe: gelb };
    let auftraege = vec![
        ("Hervorhebung", zeile(Markierung::Hervorheben)),
        ("Unterstreichung", zeile(Markierung::Unterstreichen)),
        ("Durchstreichung", zeile(Markierung::Durchstreichen)),
        ("Wellenlinie", zeile(Markierung::Wellenlinie)),
        (
            "Freihand",
            Bearbeitung::Freihand {
                seite: 0,
                striche: vec![vec![(0.1, 0.7), (0.2, 0.72), (0.3, 0.7)]],
                farbe: gelb,
                breite: 2.0,
            },
        ),
        (
            "Rechteck",
            Bearbeitung::Form {
                seite: 0,
                ellipse: false,
                a: (0.1, 0.8),
                b: (0.3, 0.9),
                farbe: gelb,
                breite: 2.0,
                fuellung: [0, 0, 0, 0],
                strichstil: 0,
            },
        ),
        (
            "Ellipse",
            Bearbeitung::Form {
                seite: 0,
                ellipse: true,
                a: (0.35, 0.8),
                b: (0.5, 0.9),
                farbe: gelb,
                breite: 2.0,
                fuellung: [0, 0, 0, 0],
                strichstil: 0,
            },
        ),
        (
            "Linie",
            Bearbeitung::Linie {
                seite: 0,
                a: (0.55, 0.8),
                b: (0.8, 0.8),
                pfeil: false,
                farbe: gelb,
                breite: 2.0,
                groesse: 11.0,
                anfang: bearbeiten::LinienEnde::Keins,
                ende: bearbeiten::LinienEnde::Kreis,
                beschriftung: "Maß".into(),
                drehung: 0,
            },
        ),
        (
            "Pfeil",
            Bearbeitung::Linie {
                seite: 0,
                a: (0.55, 0.85),
                b: (0.8, 0.9),
                pfeil: true,
                farbe: gelb,
                breite: 3.0,
                groesse: 11.0,
                anfang: bearbeiten::LinienEnde::Keins,
                ende: bearbeiten::LinienEnde::GeschlossenerPfeil,
                beschriftung: String::new(),
                drehung: 0,
            },
        ),
        ("Notiz", Bearbeitung::Notiz { seite: 1, punkt: (0.8, 0.3), text: "Bitte prüfen".into(), farbe: gelb }),
        (
            "Textfeld",
            Bearbeitung::Textfeld {
                seite: 1,
                a: (0.1, 0.5),
                b: (0.5, 0.6),
                text: "Hinweis".into(),
                farbe: gelb,
                groesse: 11.0,
                drehung: 0,
                rahmenfarbe: gelb,
                rahmen: 0.6,
                fuellung: [255, 255, 240, 230],
            },
        ),
        ("Bild", Bearbeitung::Bild { seite: 1, a: (0.6, 0.5), b: (0.8, 0.6), pfad: bild, drehung: 0 }),
    ];
    let erwartet: Vec<&str> = auftraege.iter().map(|(typ, _)| *typ).collect();
    for (typ, b) in auftraege {
        anlegen(b).unwrap_or_else(|e| panic!("{typ}: {e}"));
    }
    let liste = anmerkungen();
    assert_eq!(liste.iter().map(|a| a.typ.as_str()).collect::<Vec<_>>(), erwartet);
    assert!(liste[0].inhalt.contains("Schutz"), "markierter Text wird Kommentar: {:?}", liste[0].inhalt);
    assert_eq!(liste[0].autor, bearbeiten::autor());

    // Fehlbedienung meldet sich, statt etwas Kaputtes anzulegen
    assert!(
        anlegen(Bearbeitung::Linie {
            seite: 0,
            a: (0.5, 0.5),
            b: (0.5, 0.5),
            pfeil: true,
            farbe: gelb,
            breite: 1.0,
            groesse: 11.0,
            anfang: bearbeiten::LinienEnde::Keins,
            ende: bearbeiten::LinienEnde::GeschlossenerPfeil,
            beschriftung: String::new(),
            drehung: 0,
        })
        .is_err()
    );

    // Rückgängig entfernt die zuletzt angelegte (Bild), Kommentar ändern
    let geaendert =
        engine::engine().unwrap().ausfuehren(|stand| bearbeiten::rueckgaengig(stand).map(|_| stand.geaendert)).unwrap();
    assert_eq!(geaendert, Ok(true));
    let notiz = anmerkungen().into_iter().find(|a| a.typ == "Notiz").unwrap();
    let (s, i) = (notiz.seite, notiz.index);
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| bearbeiten::inhalt_setzen(stand, s, i, "Erledigt"))
        .unwrap()
        .unwrap();

    // speichern unter neuem Namen und neu laden: alles noch da
    let ziel = ordner.join("gespeichert.pdf");
    let z = ziel.clone();
    let nach_speichern = engine::engine()
        .unwrap()
        .ausfuehren(move |stand| bearbeiten::speichern(stand, &z).map(|_| stand.geaendert))
        .unwrap();
    assert_eq!(nach_speichern, Ok(false));
    assert!(!ordner.join("gespeichert.pdf.abolos-tmp").exists(), "Zwischendatei aufgeräumt");
    oeffnen(&ziel);
    let geladen = anmerkungen();
    assert_eq!(geladen.iter().map(|a| a.typ.as_str()).collect::<Vec<_>>(), erwartet[..erwartet.len() - 1]);
    assert_eq!(geladen.iter().find(|a| a.typ == "Notiz").unwrap().inhalt, "Erledigt");
    // die Testdatei selbst ist unverändert
    oeffnen(&pdf);
    assert!(anmerkungen().is_empty());
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn textauswahl_liefert_text_und_rechtecke() {
    let _s = nacheinander();
    let ordner = temp_ordner("auswahl");
    oeffnen(&testkopie(&ordner, "a.pdf"));
    let (rects, text) = engine::engine()
        .unwrap()
        .ausfuehren(|stand| bearbeiten::text_auswahl(stand.dok.as_ref().unwrap(), 0, (0.125, 0.08), (0.45, 0.08)))
        .unwrap();
    assert!(!rects.is_empty());
    assert!(text.starts_with("Schutz und Schutzleiter"), "{text:?}");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn textfeld_folgt_dem_gezeichneten_rahmen_in_gedrehter_ansicht() {
    let _s = nacheinander();
    let ordner = temp_ordner("gedreht");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // Ansicht um 90° gedreht; der Nutzer zieht ein waagerechtes Feld (Anzeige-Koordinaten).
    // Im Auftrag anliegen sind die Ecken bereits ohne Ansichtsdrehung: (x,y) -> (y, 1-x)
    let rot = [200, 0, 0, 255];
    anlegen(Bearbeitung::Textfeld {
        seite: 0,
        a: (0.15, 0.85),
        b: (0.35, 0.15),
        text: "HALLO".into(),
        farbe: rot,
        groesse: 12.0,
        drehung: 90,
        rahmenfarbe: rot,
        rahmen: 1.0,
        fuellung: [255, 255, 240, 230],
    })
    .unwrap();

    // Die Textzeile muss um 90° gegen den Seitenraum gedreht sein: sie läuft sonst
    // waagerecht im PDF statt wie gezogen waagerecht in der Anzeige
    use pdfium_render::prelude::*;
    let zeilen = engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            let d = stand.dok.as_ref().unwrap();
            let page = d.pages().get(0).unwrap();
            let a = page.annotations().get(0).unwrap();
            a.objects()
                .iter()
                .filter(|o| o.object_type() == PdfPageObjectType::Text)
                .map(|o| o.matrix().unwrap())
                .collect::<Vec<_>>()
        })
        .unwrap();
    assert!(!zeilen.is_empty(), "Textobjekt vorhanden");
    let m = zeilen[0];
    assert!(m.a().abs() < 0.01 && (m.b() - 1.0).abs() < 0.01, "90°-Drehung im Objekt: {:?}", (m.a(), m.b()));
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn eigenschaften_aendern_rahmen_fuellung_und_farben() {
    let _s = nacheinander();
    let ordner = temp_ordner("eigenschaften");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    let rot = [200, 0, 0, 255];
    anlegen(Bearbeitung::Textfeld {
        seite: 0,
        a: (0.1, 0.1),
        b: (0.5, 0.2),
        text: "Kasten".into(),
        farbe: rot,
        groesse: 11.0,
        drehung: 0,
        rahmenfarbe: rot,
        rahmen: 1.0,
        fuellung: [255, 255, 240, 230],
    })
    .unwrap();

    // Rahmen unsichtbar (stärke 0), Hintergrund halb transparent blau, Text grün
    let blau = [0, 0, 200, 128];
    let gruen = [0, 160, 0, 255];
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                0,
                0,
                bearbeiten::Eigenschaften {
                    farbe: Some(gruen),
                    rahmenfarbe: Some(rot),
                    rahmen: Some(0.0),
                    fuellung: Some(blau),
                    ..Default::default()
                },
            )
        })
        .unwrap()
        .unwrap();

    let liste = anmerkungen();
    assert_eq!(liste[0].farbe, Some(gruen), "Textfarbe geändert");
    assert_eq!(liste[0].fuellung, Some(blau), "Füllung mit Deckkraft");
    let (s, i) = (liste[0].seite, liste[0].index);
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                s,
                i,
                bearbeiten::Eigenschaften {
                    betreff: Some("Textfeld".into()),
                    gesperrt: Some(true),
                    ..Default::default()
                },
            )
        })
        .unwrap()
        .unwrap();
    let liste = anmerkungen();
    assert_eq!(liste[0].typ, "Textfeld");
    assert!(liste[0].gesperrt, "Flag gesetzt");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
#[ignore]
fn probe_subtypen() {
    use pdfium_render::prelude::*;
    let _s = nacheinander();
    let ordner = temp_ordner("probe");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // Square roh anlegen (Konstanten fpdf_annot.h: LINE=4, SQUARE=5, CIRCLE=6)
    let ok = engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            let d = stand.dok.as_ref().unwrap();
            let page = d.pages().get(0).unwrap();
            crate::engine::mit_roh(|b| {
                // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich geschlossen
                unsafe {
                    let s = b.get_handle_from_page(&page);
                    let a = b.FPDFPage_CreateAnnot(s, 5);
                    if a.is_null() {
                        return false;
                    }
                    let r = b.get_fs_rect_from_rect(&PdfRect::new_from_values(600.0, 100.0, 750.0, 300.0));
                    b.FPDFAnnot_SetRect(a, &r);
                    b.FPDFAnnot_SetColor(a, 0, 255, 0, 0, 255);
                    b.FPDFAnnot_SetColor(a, 1, 0, 0, 255, 128);
                    b.FPDFAnnot_SetBorder(a, 0.0, 0.0, 3.0);
                    b.FPDFAnnot_SetStringValue_str(a, "Subj", "Rechteck");
                    b.FPDFPage_CloseAnnot(a);
                    true
                }
            })
            .unwrap_or(false)
        })
        .unwrap();
    println!("angelegt: {ok}");

    // rendern und Pixel prüfen
    let probe = engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            let d = stand.dok.as_ref().unwrap();
            let page = d.pages().get(0).unwrap();
            let config = PdfRenderConfig::new().set_target_width(595).render_form_data(true).render_annotations(true);
            let bitmap = page.render_with_config(&config).ok()?;
            let (w, h) = (bitmap.width(), bitmap.height());
            let rgba = bitmap.as_rgba_bytes();
            let px = |x: i32, y: i32| {
                let z = (y as usize * w as usize + x as usize) * 4;
                (rgba[z], rgba[z + 1], rgba[z + 2], rgba[z + 3])
            };
            // Innenbereich des Quadrats (200, 675 von unten), daneben, auf dem Rand
            let mut s = format!("Bitmap {w}x{h}\n");
            s += &format!("Mitte (200,{}): {:?}\n", h - 675, px(200, h - 675));
            s += &format!("Außerhalb (400,{}): {:?}\n", h - 675, px(400, h - 675));
            s += &format!("Rand (101,{}): {:?}\n", h - 700, px(101, h - 700));
            // zurücklesen
            let c = crate::engine::mit_roh(|b| {
                // SAFETY: gültiger Seiten-Handle; der Anmerkungs-Handle wird gleich geschlossen
                unsafe {
                    let s = b.get_handle_from_page(&page);
                    let a = b.FPDFPage_GetAnnot(s, 0);
                    let (mut r, mut g, mut bl, mut al) = (0u32, 0u32, 0u32, 0u32);
                    let ok1 = b.FPDFAnnot_GetColor(a, 0, &mut r, &mut g, &mut bl, &mut al);
                    let c = (ok1 != 0, r, g, bl, al);
                    let ok2 = b.FPDFAnnot_GetColor(a, 1, &mut r, &mut g, &mut bl, &mut al);
                    let ic = (ok2 != 0, r, g, bl, al);
                    let (mut hr, mut vr, mut bw) = (0.0f32, 0.0f32, 0.0f32);
                    let ok3 = b.FPDFAnnot_GetBorder(a, &mut hr, &mut vr, &mut bw);
                    b.FPDFPage_CloseAnnot(a);
                    (c, ic, ok3 != 0, bw)
                }
            });
            s += &format!("GetColor /C, /IC, GetBorder: {c:?}\n");
            Some(s)
        })
        .unwrap()
        .unwrap_or("kein Bild".into());
    println!("{probe}");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn formen_als_square_circle_und_linienenden() {
    let _s = nacheinander();
    let ordner = temp_ordner("formen");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    let rot = [200, 0, 0, 255];
    let blau = [0, 0, 200, 128];
    // Rechteck mit Füllung, Ellipse ohne, Linie mit Enden und Beschriftung
    anlegen(Bearbeitung::Form {
        seite: 0,
        ellipse: false,
        a: (0.1, 0.1),
        b: (0.3, 0.2),
        farbe: rot,
        breite: 2.0,
        fuellung: blau,
        strichstil: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Form {
        seite: 0,
        ellipse: true,
        a: (0.4, 0.1),
        b: (0.6, 0.2),
        farbe: rot,
        breite: 1.0,
        fuellung: [0, 0, 0, 0],
        strichstil: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Linie {
        seite: 0,
        a: (0.1, 0.4),
        b: (0.5, 0.5),
        pfeil: false,
        farbe: rot,
        breite: 2.0,
        groesse: 11.0,
        anfang: bearbeiten::LinienEnde::Raute,
        ende: bearbeiten::LinienEnde::Kreis,
        beschriftung: "Maß".into(),
        drehung: 0,
    })
    .unwrap();

    let liste = anmerkungen();
    assert_eq!(liste[0].typ, "Rechteck", "echter /Square-Subtyp");
    assert_eq!(liste[1].typ, "Ellipse", "echter /Circle-Subtyp");
    assert_eq!(liste[0].rahmen, 2.0, "Rahmenstärke /BS");
    assert_eq!(liste[0].fuellung, Some(blau), "Füllfarbe /IC mit Deckkraft");
    assert_eq!(liste[1].fuellung, None, "keine Füllung");
    assert_eq!(liste[2].anfang, Some(bearbeiten::LinienEnde::Raute));
    assert_eq!(liste[2].ende, Some(bearbeiten::LinienEnde::Kreis));
    assert_eq!(liste[2].inhalt, "Maß", "Beschriftung ist der Kommentar");

    // Ändern: Rechteck ohne Füllung, Linie mit anderen Enden (Neuaufbau).
    // Achtung: Der Neuaufbau hängt die Anmerkung hinten an – Indizes danach neu holen!
    let kasten = anmerkungen().into_iter().find(|a| a.typ == "Rechteck").unwrap();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                kasten.seite,
                kasten.index,
                bearbeiten::Eigenschaften {
                    fuellung: Some([0, 0, 0, 0]),
                    rahmen: Some(4.0),
                    inhalt: Some("geprüft".into()),
                    ..Default::default()
                },
            )
        })
        .unwrap()
        .unwrap();
    let linie_alt = anmerkungen().into_iter().find(|a| a.typ == "Linie").unwrap();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                linie_alt.seite,
                linie_alt.index,
                bearbeiten::Eigenschaften {
                    anfang: Some(bearbeiten::LinienEnde::GeschlossenerPfeil),
                    ende: Some(bearbeiten::LinienEnde::Keins),
                    ..Default::default()
                },
            )
        })
        .unwrap()
        .unwrap();

    let liste = anmerkungen();
    let kasten = liste.iter().find(|a| a.typ == "Rechteck").unwrap();
    assert_eq!(kasten.fuellung, None, "Füllung entfernt");
    assert_eq!(kasten.rahmen, 4.0, "neue Rahmenstärke");
    assert_eq!(kasten.inhalt, "geprüft", "Kommentar bleibt erhalten");
    let linie = liste.iter().find(|a| a.typ == "Linie").unwrap();
    assert_eq!(linie.anfang, Some(bearbeiten::LinienEnde::GeschlossenerPfeil), "Enden geändert");
    assert_eq!(linie.ende, Some(bearbeiten::LinienEnde::Keins));
    assert_eq!(linie.inhalt, "Maß", "Beschriftung bleibt");

    // speichern und neu laden
    let ziel = ordner.join("fest.pdf");
    let z = ziel.clone();
    engine::engine().unwrap().ausfuehren(move |stand| bearbeiten::speichern(stand, &z)).unwrap().unwrap();
    oeffnen(&ziel);
    let geladen = anmerkungen();
    assert_eq!(geladen.len(), 3);
    assert_eq!(geladen.iter().find(|a| a.typ == "Rechteck").unwrap().rahmen, 4.0);
    let linie = geladen.iter().find(|a| a.typ == "Linie").unwrap();
    assert_eq!(linie.anfang, Some(bearbeiten::LinienEnde::GeschlossenerPfeil));
    assert_eq!(linie.inhalt, "Maß");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn stempel_anhang_messen_und_textkorrekturen() {
    let _s = nacheinander();
    let ordner = temp_ordner("werkzeuge");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // Text ersetzen: alter Text durchgestrichen, Ersatz als Kommentar
    anlegen(Bearbeitung::Ersetzen {
        seite: 0,
        von: (0.125, 0.08),
        bis: (0.45, 0.08),
        text: "neuer Text".into(),
        farbe: [200, 0, 0, 255],
    })
    .unwrap();
    // Text an einer Stelle einfügen
    anlegen(Bearbeitung::Einfuegen { seite: 0, punkt: (0.5, 0.2), text: "Ergänzung".into(), farbe: [0, 0, 200, 255] })
        .unwrap();
    // Stempel mit Name und Datum
    anlegen(Bearbeitung::Stempel {
        seite: 1,
        a: (0.15, 0.15),
        b: (0.55, 0.25),
        art: "Geprüft".into(),
        farbe: [0, 128, 0, 255],
        drehung: 0,
    })
    .unwrap();
    // Datei einbetten
    let datei = ordner.join("notiz.txt");
    std::fs::write(&datei, "Prüfnotiz").unwrap();
    anlegen(Bearbeitung::Anhang { seite: 1, punkt: (0.7, 0.3), pfad: datei }).unwrap();
    // Messen: 283,465 pt = 10 cm; Maßstab 1 cm = 2 Einheiten → 20 m bzw. 400 m²
    let zehn_cm = 283.465 / 595.0;
    anlegen(Bearbeitung::Messen {
        seite: 0,
        a: (0.05, 0.5),
        b: (0.05 + zehn_cm, 0.5),
        flaeche: false,
        mass: 2.0,
        einheit: "m".into(),
        farbe: [0, 0, 0, 255],
        breite: 1.0,
        groesse: 11.0,
        drehung: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Messen {
        seite: 0,
        a: (0.05, 0.65),
        b: (0.05 + zehn_cm, 0.65 + 283.465 / 842.0),
        flaeche: true,
        mass: 2.0,
        einheit: "m".into(),
        farbe: [0, 0, 0, 255],
        breite: 1.0,
        groesse: 11.0,
        drehung: 0,
    })
    .unwrap();

    let liste = anmerkungen();
    // die Liste ist nach Seiten geordnet: Seite 0 zuerst
    assert_eq!(
        liste.iter().map(|a| a.typ.as_str()).collect::<Vec<_>>(),
        ["Text ersetzen", "Text einfügen", "Abstandsmessung", "Flächenmessung", "Geprüft", "Dateianhang",]
    );
    assert_eq!(liste[0].inhalt, "neuer Text", "Ersatztext als Kommentar");
    assert_eq!(liste[1].inhalt, "Ergänzung");
    assert_eq!(liste[2].inhalt, "20 m", "Abstand mit Maßstab");
    assert_eq!(liste[3].inhalt, "400 m²", "Fläche mit Maßstab");
    assert!(liste[4].inhalt.starts_with("Geprüft\n"), "Stempel trägt Name und Zeit: {:?}", liste[4].inhalt);
    assert_eq!(liste[5].inhalt, "notiz.txt");

    // Anhang auslesen: der Inhalt muss unverändert durchkommen (Seite 1, Index 1)
    let daten = engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            bearbeiten::anhang_lesen(stand.dok.as_ref().unwrap(), 1, 1).map(|(n, d)| (n, String::from_utf8(d).unwrap()))
        })
        .unwrap();
    assert_eq!(daten, Some(("notiz.txt".into(), "Prüfnotiz".into())));

    // speichern und neu laden
    let ziel = ordner.join("fest.pdf");
    let z = ziel.clone();
    engine::engine().unwrap().ausfuehren(move |stand| bearbeiten::speichern(stand, &z)).unwrap().unwrap();
    oeffnen(&ziel);
    let geladen = anmerkungen();
    assert_eq!(geladen.len(), 6);
    assert_eq!(geladen[2].inhalt, "20 m");
    let daten = engine::engine()
        .unwrap()
        .ausfuehren(|stand| bearbeiten::anhang_lesen(stand.dok.as_ref().unwrap(), 1, 1).map(|(n, _)| n))
        .unwrap();
    assert_eq!(daten, Some("notiz.txt".into()), "Anhang übersteht das Speichern");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn status_haken_wiederholen_und_export() {
    let _s = nacheinander();
    let ordner = temp_ordner("phase4");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // zwei Anmerkungen
    anlegen(Bearbeitung::Notiz { seite: 0, punkt: (0.5, 0.5), text: "prüfen".into(), farbe: [255, 212, 0, 255] })
        .unwrap();
    anlegen(Bearbeitung::Notiz { seite: 1, punkt: (0.5, 0.5), text: "nachmessen".into(), farbe: [255, 212, 0, 255] })
        .unwrap();

    // Status und Häkchen setzen
    let erste = anmerkungen()[0].clone();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                erste.seite,
                erste.index,
                bearbeiten::Eigenschaften {
                    status: Some("Angenommen".into()),
                    haken: Some(true),
                    ..Default::default()
                },
            )
        })
        .unwrap()
        .unwrap();
    let liste = anmerkungen();
    assert_eq!(liste[0].status.as_deref(), Some("Angenommen"));
    assert!(liste[0].haken);
    assert_eq!(liste[1].status, None);

    // Antwort hinzufügen (Thread-Näherung)
    let erste = anmerkungen()[0].clone();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| bearbeiten::antwort_hinzufuegen(stand, erste.seite, erste.index, "sieht gut aus"))
        .unwrap()
        .unwrap();
    let liste = anmerkungen();
    assert_eq!(liste[0].antworten.len(), 1);
    assert_eq!(liste[0].antworten[0].text, "sieht gut aus");
    assert!(!liste[0].antworten[0].autor.is_empty());
    assert!(!liste[0].antworten[0].zeit.is_empty());

    // Wiederholen: rückgängig und zurückholen
    let entfernt = engine::engine().unwrap().ausfuehren(bearbeiten::rueckgaengig).unwrap().unwrap();
    assert_eq!(entfernt, Some(1), "die zuletzt angelegte geht zuerst");
    assert_eq!(anmerkungen().len(), 1);
    let wieder = engine::engine().unwrap().ausfuehren(bearbeiten::wiederholen).unwrap().unwrap();
    assert_eq!(wieder, Some(1));
    let liste = anmerkungen();
    assert_eq!(liste.len(), 2);
    assert_eq!(liste[0].status.as_deref(), Some("Angenommen"), "Status überlebt Rückgängig/Wiederholen");
    assert!(liste[0].haken);

    // Exporte
    let (z1, z2) = (ordner.join("zusammen.pdf"), ordner.join("kommentare.xfdf"));
    let (t1, t2) = (z1.clone(), z2.clone());
    let titel = "Testdokument".to_string();
    let l1 = anmerkungen();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| crate::ausfuhr::zusammenfassung(stand, &t1, &titel, &l1))
        .unwrap()
        .unwrap();
    let l2 = anmerkungen();
    crate::ausfuhr::xfdf(&t2, "a.pdf", &l2).unwrap();
    assert!(z1.exists() && z1.metadata().unwrap().len() > 500, "Zusammenfassung als PDF");
    let xml = std::fs::read_to_string(&z2).unwrap();
    assert!(xml.contains("<xfdf"), "XFDF-Gerüst");
    assert!(xml.contains("Angenommen"), "Status im XFDF");
    assert!(xml.contains("checked=\"yes\""), "Häkchen im XFDF");
    assert!(xml.contains("prüfen"), "Kommentar im XFDF");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn verschieben_und_groesse_aendern() {
    let _s = nacheinander();
    let ordner = temp_ordner("schieben");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // Textfeld, Linie, Rechteck, Notiz und Markierung anlegen
    anlegen(Bearbeitung::Textfeld {
        seite: 0,
        a: (0.1, 0.1),
        b: (0.4, 0.2),
        text: "Kasten".into(),
        farbe: [200, 0, 0, 255],
        groesse: 11.0,
        drehung: 0,
        rahmenfarbe: [200, 0, 0, 255],
        rahmen: 1.0,
        fuellung: [255, 255, 240, 230],
    })
    .unwrap();
    anlegen(Bearbeitung::Linie {
        seite: 0,
        a: (0.1, 0.5),
        b: (0.5, 0.6),
        pfeil: false,
        farbe: [0, 0, 200, 255],
        breite: 2.0,
        groesse: 11.0,
        anfang: bearbeiten::LinienEnde::Keins,
        ende: bearbeiten::LinienEnde::Kreis,
        beschriftung: "Weg".into(),
        drehung: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Form {
        seite: 0,
        ellipse: false,
        a: (0.6, 0.1),
        b: (0.8, 0.2),
        farbe: [0, 0, 200, 255],
        breite: 2.0,
        fuellung: [0, 0, 0, 0],
        strichstil: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Notiz { seite: 0, punkt: (0.7, 0.3), text: "Hier".into(), farbe: [255, 212, 0, 255] })
        .unwrap();
    anlegen(Bearbeitung::Markieren {
        seite: 0,
        art: bearbeiten::Markierung::Hervorheben,
        von: (0.125, 0.08),
        bis: (0.45, 0.08),
        farbe: [255, 212, 0, 255],
    })
    .unwrap();

    // alle um (0.02, 0.03) verschieben; von hinten nach vorn, denn der Neuaufbau
    // hängt die Anmerkung ans Ende und lässt die niedrigeren Indizes unberührt
    let vorher: Vec<(String, engine::RelRect)> = anmerkungen().into_iter().map(|a| (a.typ.clone(), a.rect)).collect();
    assert_eq!(vorher.len(), 5);
    for i in (0..5).rev() {
        let liste = anmerkungen();
        let (s, ix) = (liste[i].seite, liste[i].index);
        engine::engine()
            .unwrap()
            .ausfuehren(move |stand| bearbeiten::verschieben(stand, s, ix, 0.02, 0.03))
            .unwrap()
            .unwrap();
    }
    let nachher = anmerkungen();
    for (typ, alt) in &vorher {
        let neu = nachher.iter().find(|a| &a.typ == typ).unwrap().rect;
        assert!((neu.x - alt.x - 0.02).abs() < 2e-3, "{typ}: x {} -> {}", alt.x, neu.x);
        assert!((neu.y - alt.y - 0.03).abs() < 2e-3, "{typ}: y {} -> {}", alt.y, neu.y);
    }

    // Textfeld vergrößern (Ecken), Linien-Endpunkt versetzen
    let kasten = anmerkungen().into_iter().find(|a| a.typ == "Textfeld").unwrap();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| bearbeiten::geometrie(stand, 0, kasten.index, (0.2, 0.15), (0.6, 0.3)))
        .unwrap()
        .unwrap();
    let kasten = anmerkungen().into_iter().find(|a| a.typ == "Textfeld").unwrap();
    assert!((kasten.rect.x - 0.2).abs() < 2e-3 && (kasten.rect.b - 0.4).abs() < 2e-3, "neue Ecken: {:?}", kasten.rect);
    assert_eq!(kasten.inhalt, "Kasten", "Text bleibt");

    let linie = anmerkungen().into_iter().find(|a| a.typ == "Linie").unwrap();
    let geo = linie.geo.unwrap();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| bearbeiten::geometrie(stand, 0, linie.index, (0.12, 0.53), (0.75, 0.45)))
        .unwrap()
        .unwrap();
    let linie = anmerkungen().into_iter().find(|a| a.typ == "Linie").unwrap();
    let neu = linie.geo.unwrap();
    assert!(
        (neu.1.0 - 0.75).abs() < 2e-3 && (neu.1.1 - 0.45).abs() < 2e-3,
        "Endpunkt versetzt: {:?} -> {:?}",
        geo,
        neu
    );
    assert_eq!(linie.inhalt, "Weg", "Beschriftung bleibt");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn farbe_von_markierung_und_notiz_aendern() {
    use pdfium_render::prelude::*;
    // Absturz-Regression (27.11.2026): set_stroke_color auf Anmerkungen mit /AP ruft
    // FPDFPageObj_SetStrokeColor auf den Anmerkungs-Handle auf und stürzt PDFium ab.
    let _s = nacheinander();
    let ordner = temp_ordner("farbe");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);
    anlegen(Bearbeitung::Markieren {
        seite: 0,
        art: Markierung::Hervorheben,
        von: (0.125, 0.08),
        bis: (0.45, 0.08),
        farbe: [255, 212, 0, 255],
    })
    .unwrap();
    anlegen(Bearbeitung::Notiz { seite: 0, punkt: (0.7, 0.3), text: "Notiz".into(), farbe: [255, 212, 0, 255] })
        .unwrap();

    // rendern: damit existiert ein /AP — genau die Bedingung des Absturzes
    engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            let d = stand.dok.as_ref().unwrap();
            let page = d.pages().get(0).unwrap();
            let config = PdfRenderConfig::new().set_target_width(300).render_annotations(true);
            page.render_with_config(&config).map(|_| ()).map_err(|e| e.to_string())
        })
        .unwrap()
        .unwrap();

    // Farben ändern (stürzte vorher in PDFium ab)
    for a in anmerkungen() {
        engine::engine()
            .unwrap()
            .ausfuehren(move |stand| {
                bearbeiten::eigenschaften(
                    stand,
                    a.seite,
                    a.index,
                    bearbeiten::Eigenschaften { farbe: Some([0, 0, 200, 255]), ..Default::default() },
                )
            })
            .unwrap()
            .unwrap();
    }
    let liste = anmerkungen();
    assert_eq!(liste[0].farbe, Some([0, 0, 200, 255]), "Markierung umgefärbt");
    assert_eq!(liste[1].farbe, Some([0, 0, 200, 255]), "Notiz umgefärbt");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn kopieren_und_einfuegen() {
    let _s = nacheinander();
    let ordner = temp_ordner("kopie");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    anlegen(Bearbeitung::Textfeld {
        seite: 0,
        a: (0.1, 0.1),
        b: (0.4, 0.2),
        text: "Vorlage".into(),
        farbe: [200, 0, 0, 255],
        groesse: 11.0,
        drehung: 0,
        rahmenfarbe: [200, 0, 0, 255],
        rahmen: 1.0,
        fuellung: [255, 255, 240, 230],
    })
    .unwrap();
    anlegen(Bearbeitung::Markieren {
        seite: 0,
        art: bearbeiten::Markierung::Hervorheben,
        von: (0.125, 0.08),
        bis: (0.45, 0.08),
        farbe: [255, 212, 0, 255],
    })
    .unwrap();

    // kopieren: Stil + Kommentar holen und mit Versatz einfügen
    let stil = engine::engine()
        .unwrap()
        .ausfuehren(|stand| bearbeiten::stil_auslesen(stand.dok.as_ref().unwrap(), 0, 0).unwrap().to_string())
        .unwrap();
    let kommentar = anmerkungen()[0].inhalt.clone();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            let v: serde_json::Value = serde_json::from_str(&stil).unwrap();
            bearbeiten::einfuegen(stand, 0, &v, &kommentar, 0.1, 0.1)
        })
        .unwrap()
        .unwrap();
    // Markierung kopieren (Geometrie heißt hier von/bis)
    let stil = engine::engine()
        .unwrap()
        .ausfuehren(|stand| bearbeiten::stil_auslesen(stand.dok.as_ref().unwrap(), 0, 1).unwrap().to_string())
        .unwrap();
    let kommentar = anmerkungen()[1].inhalt.clone();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            let v: serde_json::Value = serde_json::from_str(&stil).unwrap();
            bearbeiten::einfuegen(stand, 0, &v, &kommentar, 0.05, 0.05)
        })
        .unwrap()
        .unwrap();

    let liste = anmerkungen();
    let kasten: Vec<_> = liste.iter().filter(|a| a.typ == "Textfeld").collect();
    assert_eq!(kasten.len(), 2, "Kasten kopiert");
    assert!((kasten[1].rect.x - kasten[0].rect.x - 0.1).abs() < 2e-3, "Kopie versetzt: {:?}", kasten[1].rect);
    assert_eq!(kasten[1].inhalt, "Vorlage", "Kommentar mitkopiert");
    let marken: Vec<_> = liste.iter().filter(|a| a.typ == "Hervorhebung").collect();
    assert_eq!(marken.len(), 2, "Markierung kopiert");
    // Markierungen rasten beim Einfügen an den nächsten Text der Zielstelle ein —
    // die Kopie markiert also den Text am Versatz, nicht exakt dieselbe Stelle
    assert!(!marken[1].inhalt.is_empty(), "Kopie markiert Text");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn xfdf_rundlauf() {
    let _s = nacheinander();
    let ordner = temp_ordner("xfdf");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);

    // verschiedene Anmerkungen mit Status, Häkchen und Antwort
    anlegen(Bearbeitung::Textfeld {
        seite: 0,
        a: (0.1, 0.1),
        b: (0.4, 0.2),
        text: "Kasten".into(),
        farbe: [200, 0, 0, 255],
        groesse: 11.0,
        drehung: 0,
        rahmenfarbe: [200, 0, 0, 255],
        rahmen: 1.5,
        fuellung: [255, 255, 240, 230],
    })
    .unwrap();
    anlegen(Bearbeitung::Linie {
        seite: 0,
        a: (0.1, 0.5),
        b: (0.5, 0.6),
        pfeil: false,
        farbe: [0, 0, 200, 255],
        breite: 2.0,
        groesse: 11.0,
        anfang: bearbeiten::LinienEnde::Raute,
        ende: bearbeiten::LinienEnde::Kreis,
        beschriftung: "Weg".into(),
        drehung: 0,
    })
    .unwrap();
    anlegen(Bearbeitung::Markieren {
        seite: 0,
        art: bearbeiten::Markierung::Hervorheben,
        von: (0.125, 0.08),
        bis: (0.45, 0.08),
        farbe: [255, 212, 0, 255],
    })
    .unwrap();
    let erste = anmerkungen()[0].clone();
    engine::engine()
        .unwrap()
        .ausfuehren(move |stand| {
            bearbeiten::eigenschaften(
                stand,
                erste.seite,
                erste.index,
                bearbeiten::Eigenschaften {
                    status: Some("Angenommen".into()),
                    haken: Some(true),
                    ..Default::default()
                },
            )?;
            bearbeiten::antwort_hinzufuegen(stand, erste.seite, erste.index, "passt")
        })
        .unwrap()
        .unwrap();

    // exportieren und in ein frisches Dokument importieren
    let ziel = ordner.join("austausch.xfdf");
    crate::ausfuhr::xfdf(&ziel, "a.pdf", &anmerkungen()).unwrap();
    let frisch = testkopie(&ordner, "b.pdf");
    oeffnen(&frisch);
    let n = engine::engine()
        .unwrap()
        .ausfuehren(move |stand| crate::ausfuhr::xfdf_importieren(stand, &ziel))
        .unwrap()
        .unwrap();
    assert_eq!(n, 3, "alle Anmerkungen importiert");

    let liste = anmerkungen();
    let kasten = liste.iter().find(|a| a.typ == "Textfeld").unwrap();
    assert_eq!(kasten.inhalt, "Kasten");
    assert_eq!(kasten.rahmen, 1.5);
    let linie = liste.iter().find(|a| a.typ == "Linie").unwrap();
    assert_eq!(linie.anfang, Some(bearbeiten::LinienEnde::Raute), "Enden im Rundlauf erhalten");
    assert_eq!(linie.inhalt, "Weg");
    let markierung = liste.iter().find(|a| a.typ == "Hervorhebung").unwrap();
    assert!(!markierung.inhalt.is_empty(), "Markierung markiert Text");
    // Status, Häkchen und Antwort kommen über <abolos> bzw. die Attribute zurück
    let mit_status = liste.iter().find(|a| a.status.is_some()).unwrap();
    assert_eq!(mit_status.status.as_deref(), Some("Angenommen"));
    assert!(mit_status.haken);
    assert_eq!(mit_status.antworten.len(), 1);
    assert_eq!(mit_status.antworten[0].text, "passt");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn druckdaten_mit_und_ohne_markierungen() {
    let _s = nacheinander();
    let ordner = temp_ordner("druck");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);
    anlegen(Bearbeitung::Notiz { seite: 0, punkt: (0.5, 0.5), text: "Notiz".into(), farbe: [255, 212, 0, 255] })
        .unwrap();

    // beide Seiten rendern, mit und ohne Markierungen
    let (mit, ohne) = engine::engine()
        .unwrap()
        .ausfuehren(|stand| {
            let mit = bearbeiten::druckdaten(stand, 0, 1, true).unwrap();
            let ohne = bearbeiten::druckdaten(stand, 0, 1, false).unwrap();
            (mit, ohne)
        })
        .unwrap();
    assert_eq!(mit.0.len(), 2, "zwei Seiten");
    assert_eq!(mit.0, ohne.0, "gleiche Breiten");
    // 300 dpi: A4-breit (595 pt) ergibt 2480 Pixel
    assert!((mit.0[0] - 2480).abs() <= 2, "300 dpi: {}", mit.0[0]);
    assert_eq!(mit.2.len(), mit.0.iter().zip(&mit.1).map(|(b, h)| (*b as usize) * (*h as usize) * 4).sum::<usize>());
    // die Markierung muss im Bild sein: mit und ohne unterscheiden sich
    assert!(mit.2 != ohne.2, "Markierungen nur bei „mit“ eingebrannt");
    std::fs::remove_dir_all(&ordner).unwrap();
}

#[test]
fn speichern_ueber_die_geoeffnete_datei() {
    // Strg+S: Ziel ist die Datei, die gerade offen ist (unter Windows heikel: Datei ist noch geöffnet)
    let _s = nacheinander();
    let ordner = temp_ordner("ueberschreiben");
    let pdf = testkopie(&ordner, "a.pdf");
    oeffnen(&pdf);
    anlegen(Bearbeitung::Notiz { seite: 0, punkt: (0.5, 0.5), text: "gespeichert".into(), farbe: [255, 212, 0, 255] })
        .unwrap();
    let ziel = pdf.clone();
    let ergebnis = engine::engine().unwrap().ausfuehren(move |stand| bearbeiten::speichern(stand, &ziel)).unwrap();
    assert_eq!(ergebnis, Ok(()));
    // weiterarbeiten nach dem Speichern: Seiten lassen sich noch lesen
    assert_eq!(treffer(1, "niederspannungsanlagen", Suchoptionen::default()).len(), 1);
    oeffnen(&pdf);
    let liste = anmerkungen();
    assert_eq!(liste.len(), 1);
    assert_eq!(liste[0].inhalt, "gespeichert");
    std::fs::remove_dir_all(&ordner).unwrap();
}
