//! Sisyphos, wie Homer ihn sieht und wie Camus ihn liest: hinauf mit dem Stein, oben rollt er wieder hinunter, und auf dem
//! Weg zurück hat man die Hände frei. Der Hang ist jedes Mal ein anderer.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft};
use crate::spiel::klang;

const HIMMEL: [&str; 4] = ["stein_morgen", "stein_tag", "stein_abend", "stein_nacht"];
const UNTEN: f32 = 86.0;
const OBEN: f32 = 402.0;
const RADIUS: f32 = 14.0;
/// So weit steht er hinter dem Stein.
const ARME: f32 = 20.0;

/// Dieselbe Kurve wie hang() in werkzeuge/traeume.py.
fn hang(x: f32) -> f32 {
    232.0 - 136.0 * sanft(80.0, 390.0, x)
}

fn steil(x: f32) -> f32 {
    (hang(x - 4.0) - hang(x + 4.0)) / 8.0
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Liegt {
    /// Unten, am Hang oder oben, wo er ihn gelassen hat.
    Da,
    /// Ganz oben. Er wackelt noch.
    Kippt,
    Rollt,
}

pub struct Stein {
    x: f32,
    /// Der Stein, sein Tempo und wie weit er gedreht ist.
    s: f32,
    v: f32,
    dreh: f32,
    liegt: Liegt,
    seit: f32,
    links: bool,
    schiebt: bool,
    schritt: f32,
    geht: bool,
    /// So oft war er oben. Danach richtet sich, wie der Hang aussieht.
    oben: i32,
    sicht: f32,
    steht: f32,
    sitzt: f32,
    zeit: f32,
    poltert: f32,
}

impl Stein {
    pub fn neu() -> Self {
        Stein {
            x: 34.0,
            s: UNTEN,
            v: 0.0,
            dreh: 0.0,
            liegt: Liegt::Da,
            seit: 0.0,
            links: false,
            schiebt: false,
            schritt: 0.0,
            geht: false,
            oben: 0,
            sicht: 0.0,
            steht: 0.0,
            sitzt: 0.0,
            zeit: 0.0,
            poltert: 0.0,
        }
    }

    fn liege(&mut self, wie: Liegt) {
        self.liegt = wie;
        self.seit = 0.0;
    }

    fn der_stein(&mut self, delta: f32) {
        self.seit += delta;
        match self.liegt {
            Liegt::Da => {}
            Liegt::Kippt => {
                if self.seit > 1.5 {
                    self.v = -6.0;
                    self.liege(Liegt::Rollt);
                }
            }
            Liegt::Rollt => {
                self.v -= (22.0 + 190.0 * steil(self.s)) * delta;
                if self.s < 110.0 {
                    self.v = hin_zu(self.v, 0.0, 420.0 * delta);
                }
                self.s += self.v * delta;
                self.dreh += self.v * delta / RADIUS;
                self.poltert -= self.v.abs() * delta;
                if self.poltert < 0.0 {
                    self.poltert = 26.0;
                    klang::spiele("stein", -26.0 + self.v.abs() / 14.0, 0.62, 0.12);
                }
                if self.s <= UNTEN || (self.s < 110.0 && self.v > -2.0) {
                    self.v = 0.0;
                    self.liege(Liegt::Da);
                    klang::spiele("landung", -18.0, 0.6, 0.0);
                }
            }
        }
    }

    fn er(&mut self, delta: f32, e: Eingabe) {
        let quer = if e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        let hinter = self.s - ARME;
        let dran = self.liegt == Liegt::Da && self.x <= hinter + 1.0 && self.x > hinter - 3.0;
        self.schiebt = dran && quer > 0.0;
        self.geht = quer != 0.0;
        if quer != 0.0 {
            self.links = quer < 0.0;
        }
        if self.schiebt {
            let v = 40.0 - 18.0 * steil(self.s);
            self.x = hinter + v * delta;
            self.s += v * delta;
            self.dreh += v * delta / RADIUS;
            self.schritt += v * delta;
            self.poltert -= v * delta;
            if self.poltert < 0.0 {
                self.poltert = 34.0;
                klang::spiele("schritt_kies", -25.0, 0.7, 0.1);
            }
            if self.s >= OBEN {
                self.oben += 1;
                self.liege(Liegt::Kippt);
                klang::spiele("glocke_fern", -26.0, [1.0, 1.125, 1.5, 1.68][(self.oben as usize - 1).min(3)], 0.0);
            }
            return;
        }
        // Lässt er am Hang los, hält ihn nichts.
        if self.liegt == Liegt::Da && self.s > 112.0 && self.s < OBEN && !dran {
            self.v = 0.0;
            self.liege(Liegt::Rollt);
        }
        let mut v = quer * if quer * steil(self.x) < 0.0 { 62.0 } else { 46.0 };
        if self.liegt == Liegt::Da && quer > 0.0 && self.x < self.s {
            v = v.min((hinter - self.x) / delta);
        }
        self.x = (self.x + v * delta).clamp(16.0, 446.0);
        self.schritt += v.abs() * delta;
    }
}

impl Bild for Stein {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.der_stein(delta);
        self.sicht = hin_zu(self.sicht, self.oben.min(3) as f32, delta / 5.0);
        if self.sitzt > 0.0 {
            self.sitzt += delta;
            return self.sitzt > 6.5;
        }
        self.er(delta, e);
        self.steht = if e.still() { self.steht + delta } else { 0.0 };
        // Oben darf man sich auch hinsetzen. Beim dritten Mal kommt er von selbst darauf.
        let ist_oben = self.x > 372.0 && self.oben > 0 && self.liegt != Liegt::Kippt;
        let will = e.runter_neu || (self.oben >= 3 && self.steht > 1.6) || self.steht > 9.0;
        if ist_oben && will {
            self.sitzt = 0.01;
            self.links = true;
        }
        self.steht > 40.0 || (self.zeit > 170.0 && self.steht > 1.0)
    }

    fn male(&self, t: &mut Tafel) {
        let i = self.sicht.floor() as usize;
        let teil = self.sicht.fract();
        t.bild(HIMMEL[i], Vector2::ZERO, Color::WHITE);
        if teil > 0.0 {
            t.bild(HIMMEL[i + 1], Vector2::ZERO, weiss(teil));
        }
        let nachts = 1.0 - 0.45 * sanft(2.0, 3.0, self.sicht);
        let ton = Color::from_rgb(nachts, nachts, nachts.powf(0.7));
        t.bild(&format!("stein_hang{i}"), Vector2::ZERO, ton);
        if teil > 0.0 {
            t.bild(&format!("stein_hang{}", i + 1), Vector2::ZERO, Color { a: teil, ..ton });
        }
        let wackelt = if self.liegt == Liegt::Kippt { (self.seit * 9.0).sin() * 1.2 * self.seit.min(1.0) } else { 0.0 };
        let quer = steil(self.s).atan().sin() * RADIUS;
        let fuss = Vector2::new(self.s - quer * 0.4 + wackelt, hang(self.s) + 3.0);
        let bild = (self.dreh / std::f32::consts::TAU * 12.0).floor() as i32;
        t.stueck("stein", 12, bild.rem_euclid(12), fuss, false, ton);
        let (was, bild) = if self.sitzt > 0.0 {
            if self.sitzt < 0.6 {
                ("hinsetzen", (self.sitzt * 8.0) as i32)
            } else {
                ("sitzen", (self.sitzt * 3.0) as i32)
            }
        } else if self.schiebt {
            ("schieben", (self.schritt / 1.8) as i32)
        } else if self.geht {
            ("laufen", (self.schritt / 1.9) as i32)
        } else if self.liegt == Liegt::Da && (self.s - ARME - self.x).abs() < 3.0 && self.s > 112.0 {
            ("schieben", 0)
        } else {
            ("stehen", (self.zeit * 5.0) as i32)
        };
        t.er(was, bild, Vector2::new(self.x, hang(self.x) + 1.0), self.links, ton);
    }

    fn danach(&self) -> &'static str {
        "wieder … unten. na gut"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.oben as f32, self.x, self.s, self.sitzt, (self.liegt == Liegt::Da) as i32 as f32]
    }
}
