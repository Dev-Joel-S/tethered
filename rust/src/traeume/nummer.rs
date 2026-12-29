//! Auf dem Amt, wo alles eine Nummer zu groß ist. Er hat die nächste Nummer, und die Anzeige kommt ihr immer näher, aber sie
//! kommt nie an. Zieht er eine neue, ist sie nur höher. Wer in der Warteschleife hört, dass es vorangeht, legt seltener auf
//! (Munichor und Rafaeli 2007), und das hier geht ja die ganze Zeit voran. Dran ist erst, wer sie wegwirft.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft};
use crate::spiel::klang;

const BODEN: f32 = 232.0;
const ZIEHEN: f32 = 41.0;
const KORB: f32 = 232.0;
const SCHALTER: f32 = 324.0;
const TUER: f32 = 419.0;
/// So viele Blättchen hat die Anzeige.
const STELLEN: usize = 11;

pub struct Nummer {
    er: f32,
    links: bool,
    laeuft: bool,
    schritt: f32,
    meine: i32,
    gezogen: i32,
    /// So oft hat sich der Rest schon halbiert.
    halbe: i32,
    seit: f32,
    weg: bool,
    wirft: f32,
    blinkt: f32,
    klopft: f32,
    offen: f32,
    faul: f32,
    zeit: f32,
    ende: f32,
}

impl Nummer {
    pub fn neu() -> Self {
        Nummer {
            er: 96.0,
            links: false,
            laeuft: false,
            schritt: 0.0,
            meine: 48,
            gezogen: 0,
            halbe: 0,
            seit: 0.0,
            weg: false,
            wirft: 0.0,
            blinkt: 0.0,
            klopft: 0.0,
            offen: 0.0,
            faul: 0.0,
            zeit: 0.0,
            ende: 0.0,
        }
    }

    /// 47, 47.5, 47.75, 47.875 und so weiter, so viel eben draufpasst.
    fn anzeige(&self) -> String {
        if self.weg {
            return self.meine.to_string();
        }
        if self.halbe == 0 {
            return (self.meine - 1).to_string();
        }
        let wert = self.meine as f64 - 0.5f64.powi(self.halbe);
        let mut text = format!("{wert:.*}", self.halbe as usize);
        text.truncate(STELLEN);
        text
    }

    fn weiterzaehlen(&mut self) {
        self.seit = 0.0;
        self.halbe += 1;
        klang::spiele("schalter", -21.0, 1.5, 0.05);
        klang::spiele("gloeckchen", -24.0, 1.0, 0.0);
    }

    fn zugreifen(&mut self) {
        let nah = |x: f32| (self.er - x).abs() < 20.0;
        if nah(ZIEHEN) {
            // Er zieht noch eine. Sie ist höher, und vor ihm sind wieder welche.
            self.gezogen += 1;
            self.meine += 5 + 8 * self.gezogen;
            self.halbe = 0;
            self.seit = 0.0;
            self.weg = false;
            klang::spiele("schalter", -16.0, 0.9, 0.0);
            klang::spiele("blaettern", -20.0, 1.4, 0.05);
        } else if nah(KORB) && !self.weg {
            self.wegwerfen();
        } else if nah(SCHALTER) {
            self.klopft = 0.6;
            self.halbe = (self.halbe - 2).max(0);
            klang::spiele("schritt_holz", -12.0, 1.0, 0.05);
        } else if nah(TUER) {
            if self.weg {
                self.ende = 0.01;
            } else {
                self.blinkt = 1.6;
                klang::spiele("klappe", -16.0, 0.8, 0.05);
            }
        }
    }

    fn wegwerfen(&mut self) {
        self.weg = true;
        self.wirft = 0.5;
        klang::spiele("blaettern", -18.0, 0.8, 0.0);
        klang::spiele("gloeckchen", -17.0, 1.25, 0.0);
        klang::spiele("tuer_auf", -20.0, 0.9, 0.0);
    }
}

impl Bild for Nummer {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.seit += delta;
        for x in [&mut self.wirft, &mut self.blinkt, &mut self.klopft] {
            *x = (*x - delta).max(0.0);
        }
        self.offen = hin_zu(self.offen, self.weg as i32 as f32, delta / 1.2);
        self.laeuft = false;
        if self.ende > 0.0 {
            self.ende += delta;
            self.laeuft = (self.er - TUER).abs() > 1.0;
            self.er = hin_zu(self.er, TUER, 40.0 * delta);
            self.schritt += delta * 12.0;
            return self.ende > 3.6;
        }
        if !self.weg && self.seit > 4.2 {
            self.weiterzaehlen();
        }
        let drueckt = e.quer.abs() > 0.3 || e.hoch;
        self.faul = if drueckt { 0.0 } else { self.faul + delta };
        if e.quer.abs() > 0.3 {
            self.links = e.quer < 0.0;
            self.laeuft = true;
            let vorher = self.schritt;
            self.schritt += delta * 12.0;
            self.er = (self.er + e.quer.signum() * 60.0 * delta).clamp(26.0, 452.0);
            if (vorher / 6.0) as i32 != (self.schritt / 6.0) as i32 {
                klang::spiele("schritt_stein", -24.0, 0.9, 0.08);
            }
        }
        if e.hoch_neu {
            self.zugreifen();
        }
        // Schläft er im Stehen ein, fällt sie ihm aus der Hand.
        if self.faul > 48.0 && !self.weg {
            self.wegwerfen();
        }
        if self.faul > 56.0 {
            self.ende = 0.01;
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("nummer_halle", Vector2::ZERO, Color::WHITE);
        // Anzeige
        for (i, z) in self.anzeige().chars().enumerate() {
            let bild = z.to_digit(10).map_or(10, |z| z as i32);
            // Das letzte Blättchen klappt noch.
            let neu = self.seit < 0.2 && i + 1 == self.anzeige().len();
            let y = 48.0 + if neu { 6.0 } else { 0.0 };
            t.stueck(
                "nummer_ziffer",
                11,
                bild,
                Vector2::new(114.0 + i as f32 * 14.0, y + 24.0),
                false,
                weiss(if neu { 0.6 } else { 1.0 }),
            );
        }
        // Die Tür geht nach innen auf, dahinter ist es hell.
        let breit = (40.0 * (1.0 - 0.82 * self.offen)).round();
        if self.offen > 0.0 {
            t.schein(Vector2::new(TUER, 160.0), 120.0, Color::from_rgba(1.0, 0.92, 0.66, 0.55 * self.offen));
        }
        t.schmal("nummer_tuer", Vector2::new(399.0, 109.0), breit);
        if self.blinkt > 0.0 && (self.blinkt * 5.0).fract() > 0.5 {
            t.schein(Vector2::new(419.0, 95.0), 12.0, Color::from_rgba(0.95, 0.82, 0.38, 0.9));
        }
        if self.weg {
            t.schein(Vector2::new(419.0, 95.0), 10.0, Color::from_rgba(0.62, 1.0, 0.7, 0.7));
        }
        t.bild("nummer_bank", Vector2::new(58.0, 190.0), Color::WHITE);
        for (i, x) in [86.0, 134.0, 190.0].into_iter().enumerate() {
            let atmet = (self.zeit * 0.4 + i as f32 * 0.37).fract() < 0.5;
            let bild = [0, 1 + atmet as i32, 3][i];
            t.stueck(
                "nummer_leute",
                4,
                bild,
                Vector2::new(x, 208.0 + (i != 1 && atmet) as i32 as f32),
                false,
                Color::WHITE,
            );
        }
        if self.klopft > 0.0 {
            let y = 100.0 + (self.klopft * 40.0).sin().round();
            t.kasten(292.0, y + 58.0, 64.0, 2.0, Color::from_rgb(0.3, 0.3, 0.26));
        }
        let was = if self.laeuft { "laufen" } else { "stehen" };
        let bild = if self.laeuft { self.schritt } else { self.zeit * 4.0 };
        let hell = 1.0 - sanft(1.4, 3.2, self.ende);
        let fuss = BODEN - 20.0 * sanft(0.6, 2.4, self.ende);
        t.er(was, bild as i32, Vector2::new(self.er, fuss), self.links, weiss(hell));
        // Seine Nummer
        if !self.weg || self.wirft > 0.0 {
            let faellt = if self.weg { (0.5 - self.wirft) * 90.0 } else { 0.0 };
            let text = self.meine.to_string();
            let b = 14.0 + text.len() as f32 * 11.0;
            let ort = Vector2::new(466.0 - b, 236.0 + faellt);
            t.kasten(ort.x + 2.0, ort.y + 2.0, b, 25.0, Color::from_rgba(0.0, 0.0, 0.0, 0.35));
            t.kasten(ort.x, ort.y, b, 25.0, Color::from_rgb(0.9, 0.87, 0.75));
            t.kasten(ort.x, ort.y, b, 1.0, Color::from_rgb(1.0, 0.98, 0.88));
            for (i, z) in text.chars().enumerate() {
                let bild = z.to_digit(10).unwrap_or(0) as i32;
                t.stueck(
                    "nummer_dunkel",
                    10,
                    bild,
                    Vector2::new(ort.x + 13.0 + i as f32 * 11.0, ort.y + 20.0),
                    false,
                    Color::WHITE,
                );
            }
        }
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(1.0, 0.95, 0.76, sanft(1.8, 3.6, self.ende)));
    }

    fn danach(&self) -> &'static str {
        "welche Nummer … hatte ich nochmal"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.er, self.meine as f32, self.halbe as f32, self.weg as i32 as f32, self.ende, self.klopft, self.blinkt]
    }
}
