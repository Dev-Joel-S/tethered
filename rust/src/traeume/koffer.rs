//! Ein Koffer auf dem Bett, und die Tür steht schon offen. Im Regal stehen lauter Dinge, grau und staubig. Nimmt er eins in
//! die Hand, bekommt es Farbe, und dann will er es nicht mehr hierlassen. Was einem gehört, ist einem mehr wert als vorher
//! (Kahneman, Knetsch und Thaler 1990). Nur passen nicht mehr als drei hinein.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp, sanft};
use crate::spiel::klang;

const BODEN: f32 = 232.0;
const VIELE: usize = 6;
const KOFFER: f32 = 318.0;
const TUER: f32 = 430.0;
const PASST: usize = 3;
/// Der Deckel braucht so lange, bis er wieder aufspringt.
const DECKEL: f32 = 1.1;

#[derive(Clone, Copy, PartialEq)]
enum Wo {
    Regal,
    Hand,
    Drin,
    /// Herausgesprungen, liegt auf dem Boden.
    Boden(f32),
}

pub struct Koffer {
    er: f32,
    links: bool,
    laeuft: bool,
    schritt: f32,
    dinge: [Wo; VIELE],
    /// Wie viel Farbe jedes schon hat.
    farbe: [f32; VIELE],
    deckel: f32,
    zu: bool,
    traegt: bool,
    abgestellt: f32,
    versuche: i32,
    zeit: f32,
    faul: f32,
    ende: f32,
}

fn platz(i: usize) -> f32 {
    52.0 + 36.0 * i as f32
}

impl Koffer {
    pub fn neu() -> Self {
        Koffer {
            er: 268.0,
            links: true,
            laeuft: false,
            schritt: 0.0,
            dinge: [Wo::Regal; VIELE],
            farbe: [0.0; VIELE],
            deckel: 0.0,
            zu: false,
            traegt: false,
            abgestellt: 0.0,
            versuche: 0,
            zeit: 0.0,
            faul: 0.0,
            ende: 0.0,
        }
    }

    fn drin(&self) -> usize {
        self.dinge.iter().filter(|d| **d == Wo::Drin).count()
    }

    fn ort(&self, i: usize) -> f32 {
        match self.dinge[i] {
            Wo::Regal => platz(i),
            Wo::Hand => self.er,
            Wo::Drin => KOFFER,
            Wo::Boden(x) => x,
        }
    }

    fn zugreifen(&mut self) {
        if self.traegt || self.deckel > 0.0 {
            return;
        }
        let am_koffer = (self.er - KOFFER).abs() < 26.0;
        if let Some(i) = self.dinge.iter().position(|d| *d == Wo::Hand) {
            if am_koffer && !self.zu {
                self.dinge[i] = Wo::Drin;
                klang::spiele("blaettern", -19.0, 0.8, 0.05);
            } else {
                self.dinge[i] = Wo::Boden(self.er);
                klang::spiele("schritt_holz", -17.0, 1.2, 0.05);
            }
            return;
        }
        let nah = (0..VIELE)
            .filter(|&i| self.dinge[i] != Wo::Drin)
            .min_by(|&a, &b| (self.ort(a) - self.er).abs().total_cmp(&(self.ort(b) - self.er).abs()))
            .filter(|&i| (self.ort(i) - self.er).abs() < 17.0);
        if let Some(i) = nah {
            self.dinge[i] = Wo::Hand;
            klang::spiele("gloeckchen", -21.0, 0.9 + 0.1 * i as f32, 0.0);
        } else if am_koffer && self.drin() > 0 {
            if self.zu {
                self.traegt = true;
                klang::spiele("greifen", -14.0, 0.9, 0.0);
            } else {
                self.deckel = 0.001;
                self.versuche += 1;
                klang::spiele("klappe", -15.0, 1.1, 0.04);
            }
        }
    }

    /// Entweder er schnappt zu, oder etwas springt heraus.
    fn deckel_weiter(&mut self, delta: f32) {
        if self.deckel <= 0.0 || self.zu {
            return;
        }
        self.deckel += delta;
        if self.deckel < DECKEL {
            return;
        }
        self.deckel = 0.0;
        if self.drin() <= PASST {
            self.zu = true;
            klang::spiele("schalter", -12.0, 0.8, 0.0);
            return;
        }
        klang::spiele("klappe", -13.0, 0.7, 0.04);
        if let Some(i) = (0..VIELE).rev().find(|&i| self.dinge[i] == Wo::Drin) {
            self.dinge[i] = Wo::Boden(KOFFER - 46.0 - 9.0 * (self.versuche % 3) as f32);
        }
    }
}

impl Bild for Koffer {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        for i in 0..VIELE {
            if self.dinge[i] == Wo::Hand {
                self.farbe[i] = hin_zu(self.farbe[i], 1.0, delta / 0.8);
            }
        }
        self.laeuft = false;
        if self.ende > 0.0 {
            self.ende += delta;
            // Vor der Tür ist er leicht wie nichts. Da kann er auch hierbleiben.
            self.abgestellt = sanft(0.8, 1.6, self.ende);
            if self.ende > 2.2 {
                self.er = hin_zu(self.er, TUER, 34.0 * delta);
                self.laeuft = self.er < TUER - 1.0;
                self.schritt += delta * 9.0;
            }
            return self.ende > 6.0;
        }
        self.deckel_weiter(delta);
        let drueckt = e.quer.abs() > 0.3 || e.hoch;
        self.faul = if drueckt { 0.0 } else { self.faul + delta };
        if e.quer.abs() > 0.3 && self.deckel <= 0.0 {
            self.links = e.quer < 0.0;
            self.laeuft = true;
            let vorher = self.schritt;
            self.schritt += delta * 11.0;
            self.er = (self.er + e.quer.signum() * 58.0 * delta).clamp(30.0, TUER);
            if (vorher / 6.0) as i32 != (self.schritt / 6.0) as i32 {
                klang::spiele("schritt_holz", -23.0, 1.0, 0.08);
            }
        }
        if e.hoch_neu {
            self.zugreifen();
        }
        // Mit dem Koffer kommt er bis kurz vor die Tür. Ohne ihn dreht er wieder um.
        if self.er > TUER - 44.0 {
            if self.traegt {
                self.ende = 0.01;
                klang::spiele("tuer_auf", -17.0, 0.8, 0.0);
            } else {
                self.er = TUER - 44.0;
            }
        }
        if self.faul > 46.0 {
            self.traegt = true;
            self.zu = true;
            self.ende = 0.01;
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("koffer_zimmer", Vector2::ZERO, Color::WHITE);
        let weht = (self.zeit * 1.3).sin() * 0.06;
        t.schein(Vector2::new(TUER + 10.0, 170.0), 96.0, Color::from_rgba(0.75, 0.95, 0.8, 0.42 + weht));
        // Der Koffer: offen, halb zu, zu
        let voll = self.drin();
        if !self.traegt {
            let bild = if self.zu {
                2
            } else if self.deckel > 0.0 {
                1 + ((self.deckel * 9.0) as i32 % 2) * (voll <= PASST) as i32
            } else {
                0
            };
            if bild == 0 {
                t.stueck("koffer", 3, 0, Vector2::new(KOFFER, 194.0), false, Color::WHITE);
                let mut k = 0;
                for i in 0..VIELE {
                    if self.dinge[i] == Wo::Drin {
                        let x = KOFFER - 15.0 + 10.0 * (k % 4) as f32;
                        let y = 187.0 - 8.0 * (k / 4) as f32;
                        self.ding(t, i, Vector2::new(x, y));
                        k += 1;
                    }
                }
                t.stueck("koffer_rand", 1, 0, Vector2::new(KOFFER, 194.0), false, Color::WHITE);
            } else {
                let huepft =
                    if voll > PASST && self.deckel > 0.0 { (self.deckel * 21.0).sin().abs() * 3.0 } else { 0.0 };
                t.stueck("koffer", 3, bild, Vector2::new(KOFFER, 194.0 - huepft), false, Color::WHITE);
            }
        }
        for i in 0..VIELE {
            match self.dinge[i] {
                Wo::Regal => self.ding(t, i, Vector2::new(platz(i), 171.0)),
                Wo::Boden(x) => self.ding(t, i, Vector2::new(x, BODEN + 1.0)),
                _ => {}
            }
        }
        let haelt = self.dinge.iter().position(|d| *d == Wo::Hand);
        let voll = haelt.is_some() || self.traegt && self.abgestellt < 0.5;
        let was = match (voll, self.laeuft) {
            (true, true) => "tragen",
            (true, false) => "tragen_stehen",
            (false, true) => "laufen",
            (false, false) => "stehen",
        };
        let bild = if self.laeuft { self.schritt } else { self.zeit * 4.0 };
        let blick = if self.links { -1.0 } else { 1.0 };
        t.er(was, bild as i32, Vector2::new(self.er, BODEN), self.links, weiss(1.0 - sanft(4.2, 5.6, self.ende)));
        if let Some(i) = haelt {
            self.ding(t, i, Vector2::new(self.er + 9.0 * blick, BODEN - 9.0));
        }
        if self.traegt {
            let vorn = Vector2::new(self.er + 9.0 * blick, BODEN - 4.0);
            let unten = Vector2::new(TUER - 58.0, BODEN + 1.0);
            let ort = Vector2::new(lerp(vorn.x, unten.x, self.abgestellt), lerp(vorn.y, unten.y, self.abgestellt));
            t.stueck("koffer_klein", 1, 0, ort, false, Color::WHITE);
        }
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(0.88, 0.98, 0.86, sanft(4.4, 6.0, self.ende)));
    }

    fn danach(&self) -> &'static str {
        "was war da … alles drin"
    }

    fn stand(&self) -> Vec<f32> {
        let hand = self.dinge.iter().position(|d| *d == Wo::Hand).map_or(-1.0, |i| i as f32);
        let naechstes = (0..VIELE).find(|&i| self.dinge[i] == Wo::Regal).map_or(-1.0, platz);
        vec![
            self.er,
            hand,
            naechstes,
            self.drin() as f32,
            self.zu as i32 as f32,
            self.traegt as i32 as f32,
            self.versuche as f32,
            self.ende,
            self.deckel,
        ]
    }
}

impl Koffer {
    fn ding(&self, t: &mut Tafel, i: usize, ort: Vector2) {
        t.stueck("dinge_grau", 8, i as i32 + 2, ort, false, Color::WHITE);
        if self.farbe[i] > 0.0 {
            t.stueck("dinge", 8, i as i32 + 2, ort, false, weiss(self.farbe[i]));
        }
    }
}
