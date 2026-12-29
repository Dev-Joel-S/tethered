//! Das Buch im Menü oben rechts. Jede Doppelseite gehört zu einer Stelle im Spiel: links, was dort passiert, rechts, was es
//! soll und wer sich das vorher schon gedacht oder untersucht hat. Es ist als Nachspann gedacht. Was hinter der Geschichte steckt, steht hier so wenig wie im
//! Spiel. Die Texte liegen in daten/quellen.json.

use godot::classes::{FileAccess, INode2D, Json, Node2D};
use godot::prelude::*;

use super::{SCHRIFTGROESSE, Zeilen, schrift, textbreite, umbrechen};
use crate::hilfe::hin_zu;
use crate::spiel::klang;
use crate::traeume::tafel::{Tafel, Vorrat, weiss};

/// So breit ist eine Seite, und hier fangen links und rechts an.
const BREIT: f32 = 148.0;
const LINKS: f32 = 80.0;
const RECHTS: f32 = 253.0;
const ZEILE: f32 = 11.0;
const OBEN: f32 = 49.0;
/// Weiter unten darf nichts mehr stehen.
const UNTEN: f32 = 222.0;

const TINTE: Color = Color::from_rgb(0.2, 0.17, 0.16);
const NAME: Color = Color::from_rgb(0.13, 0.35, 0.4);
const LEISE: Color = Color::from_rgb(0.47, 0.42, 0.34);

#[derive(Clone, Copy, PartialEq)]
enum Art {
    Titel,
    Name,
    Text,
    ImSpiel,
    Sinn,
}

/// Ein Stück Text auf einer Seite, fertig umbrochen.
struct Stueck {
    art: Art,
    zeilen: Zeilen,
}

impl Stueck {
    fn neu(art: Art, text: &str) -> Self {
        Stueck { art, zeilen: umbrechen(text, BREIT) }
    }

    fn hoch(&self) -> f32 {
        self.zeilen.iter().map(|z| if z.is_empty() { ZEILE * 0.6 } else { ZEILE }).sum()
    }
}

#[derive(Default)]
struct Doppelseite {
    /// Wo im Spiel das ist, steht klein unten links.
    teil: String,
    bild: String,
    links: Vec<Stueck>,
    rechts: Vec<Stueck>,
}

fn lade() -> Vec<Doppelseite> {
    let roh = FileAccess::get_file_as_string("res://daten/quellen.json");
    let alles: VarDictionary = Json::parse_string(&roh).to();
    let text = |d: &VarDictionary, was: &str| d.at(was).to_string();
    let aussen = |name: &str| {
        let d: VarDictionary = alles.at(name).to();
        Doppelseite {
            teil: String::new(),
            bild: String::new(),
            links: vec![Stueck::neu(Art::Titel, &text(&d, "titel")), Stueck::neu(Art::Text, &text(&d, "links"))],
            rechts: vec![Stueck::neu(Art::Text, &text(&d, "rechts"))],
        }
    };
    let mut seiten = vec![aussen("vorn")];
    let innen: VarArray = alles.at("seiten").to();
    for s in innen.iter_shared() {
        let s: VarDictionary = s.to();
        let links = vec![Stueck::neu(Art::Titel, &text(&s, "ort")), Stueck::neu(Art::ImSpiel, &text(&s, "spiel"))];
        let mut rechts = vec![Stueck::neu(Art::Sinn, &text(&s, "sinn"))];
        let von: VarArray = s.at("von").to();
        for v in von.iter_shared() {
            let v: VarDictionary = v.to();
            rechts.push(Stueck::neu(Art::Name, &text(&v, "wer")));
            rechts.push(Stueck::neu(Art::Text, &text(&v, "was")));
        }
        seiten.push(Doppelseite { teil: text(&s, "teil"), bild: text(&s, "bild"), links, rechts });
    }
    seiten.push(aussen("hinten"));
    seiten
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Quellen {
    seiten: Vec<Doppelseite>,
    #[var]
    pub seite: i32,
    /// Die umgeblättert wird: von welcher Seite, in welche Richtung und wie weit.
    blatt: Option<(i32, f32, f32)>,
    vorrat: Vorrat,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Quellen {
    fn process(&mut self, delta: f64) {
        let Some((_, _, wie)) = &mut self.blatt else {
            return;
        };
        *wie = hin_zu(*wie, 1.0, delta as f32 / 0.3);
        if *wie == 1.0 {
            self.blatt = None;
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let mut vorrat = std::mem::take(&mut self.vorrat);
        let mut t = Tafel { auf: self.to_gd().upcast(), vorrat: &mut vorrat };
        t.bild("buch", Vector2::ZERO, Color::WHITE);
        t.kasten(0.0, 0.0, 480.0, 24.0, Color::from_rgba(0.02, 0.025, 0.035, 0.6));
        t.kasten(0.0, 246.0, 480.0, 24.0, Color::from_rgba(0.02, 0.025, 0.035, 0.6));
        match self.blatt {
            Some((alt, hin, wie)) => {
                let (welche, a) = if wie < 0.5 { (alt, 1.0 - 2.0 * wie) } else { (self.seite, 2.0 * wie - 1.0) };
                self.malen(&mut t, welche, a);
                t.umschlagen(hin, wie);
            }
            None => self.malen(&mut t, self.seite, 1.0),
        }
        self.vorrat = vorrat;
    }
}

#[godot_api]
impl Quellen {
    /// Eine Seite vor oder zurück.
    #[func]
    pub fn blaettern(&mut self, hin: i32) {
        if self.seiten.is_empty() || self.blatt.is_some() {
            return;
        }
        let neu = (self.seite + hin).clamp(0, self.seiten.len() as i32 - 1);
        if neu != self.seite {
            self.blatt = Some((self.seite, hin as f32, 0.0));
            self.seite = neu;
            klang::spiele("blaettern", -15.0, 1.0, 0.08);
            self.base_mut().queue_redraw();
        }
    }

    pub fn aufschlagen(&mut self) {
        if self.seiten.is_empty() {
            self.seiten = lade();
        }
        klang::spiele("blaettern", -14.0, 0.85, 0.0);
        self.base_mut().queue_redraw();
    }

    #[func]
    fn anzahl(&self) -> i32 {
        self.seiten.len() as i32
    }

    /// Für die Prüfungen: wie weit die Seite nach unten reicht, links und rechts, und wie weit es höchstens geht.
    #[func]
    fn reicht(&self) -> Vector3 {
        let s = &self.seiten[self.seite as usize];
        Vector3::new(self.spalte(None, &s.links, &s.bild, 0.0, 1.0), self.spalte(None, &s.rechts, "", 0.0, 1.0), UNTEN)
    }

    /// Schreibt eine Seite voll und sagt, wo sie aufhört. Ohne Tafel misst es nur.
    fn spalte(&self, mut t: Option<&mut Tafel>, stuecke: &[Stueck], bild: &str, x: f32, a: f32) -> f32 {
        let farbe = |f: Color| Color::from_rgba(f.r, f.g, f.b, a);
        let mut y = OBEN;
        for s in stuecke {
            let kopf = match s.art {
                Art::ImSpiel => "Im Spiel",
                Art::Sinn => "Was das soll",
                _ => "",
            };
            if !kopf.is_empty() {
                if let Some(t) = &mut t {
                    t.text(Vector2::new(x, y), kopf, farbe(LEISE));
                }
                y += ZEILE + 1.0;
            }
            let ton = match s.art {
                Art::Name => NAME,
                _ => TINTE,
            };
            let mut hier = y;
            for zeile in &s.zeilen {
                if let Some(t) = &mut t {
                    for (dx, wort) in zeile {
                        t.text(Vector2::new(x + dx, hier), wort, farbe(ton));
                    }
                }
                hier += if zeile.is_empty() { ZEILE * 0.6 } else { ZEILE };
            }
            y += s.hoch() - ZEILE * 0.6;
            match s.art {
                Art::Titel if !bild.is_empty() => {
                    if let Some(t) = &mut t {
                        t.kasten(x + 3.0, y - 3.0, 140.0, 68.0, Color::from_rgba(0.0, 0.0, 0.0, 0.16 * a));
                        t.kasten(x + 1.0, y - 5.0, 140.0, 68.0, Color::from_rgba(0.96, 0.94, 0.87, a));
                        t.bild(&format!("grafik/quellen/{bild}"), Vector2::new(x + 3.0, y - 3.0), weiss(a));
                    }
                    y += 76.0;
                }
                Art::Titel => y += 8.0,
                Art::Name => y += 1.0,
                Art::Sinn => {
                    // Darunter kommt, von wem die Idee ist.
                    if let Some(t) = &mut t {
                        t.kasten(x, y + 1.0, 34.0, 1.0, farbe(LEISE));
                    }
                    y += 15.0;
                }
                _ => y += 7.0,
            }
        }
        y - 7.0 - ZEILE
    }

    fn malen(&self, t: &mut Tafel, welche: i32, a: f32) {
        let Some(s) = self.seiten.get(welche as usize) else {
            return;
        };
        self.spalte(Some(t), &s.links, &s.bild, LINKS, a);
        self.spalte(Some(t), &s.rechts, "", RECHTS, a);
        let leise = Color::from_rgba(LEISE.r, LEISE.g, LEISE.b, a);
        let letzte = self.seiten.len() as i32 - 1;
        let zahl = format!("{welche}/{letzte}");
        t.text(Vector2::new(88.0, 233.0), &s.teil, leise);
        let breit = textbreite(&schrift(), &zahl, SCHRIFTGROESSE);
        t.text(Vector2::new((396.0 - breit).floor(), 233.0), &zahl, leise);
        for (geht, x, hin) in [(welche > 0, 78.0, -1.0), (welche < letzte, 401.0, 1.0)] {
            if geht {
                for i in 0..4 {
                    let b = i as f32;
                    t.kasten(x + if hin > 0.0 { b } else { 3.0 - b }, 227.0 + b, 1.0, 7.0 - 2.0 * b, leise);
                }
            }
        }
    }
}
