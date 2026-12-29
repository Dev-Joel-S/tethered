//! Zenon: Wer irgendwohin will, muss erst die Hälfte des Wegs schaffen, dann die Hälfte vom Rest, und so weiter. Hier kommt
//! er deshalb nie an der Tür an, solange er geht. Bleibt er stehen, kommt sie zu ihm.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp};
use crate::spiel::klang;

const ANFANG: f32 = 330.0;
const TEMPO: f32 = 62.0;
/// Hier steht er im Bild, die Wand zieht vorbei.
const ER: f32 = 150.0;
const BODEN: f32 = 204.0;
/// So lange steht er, bis sie kommt.
const GEDULD: f32 = 2.6;

pub struct Flur {
    /// Wie weit es noch ist.
    rest: f32,
    /// Wie weit die Wand schon gelaufen ist.
    weit: f32,
    tempo: f32,
    links: bool,
    schritt: f32,
    steht: f32,
    versucht: f32,
    tick: f32,
    zeit: f32,
    offen: f32,
}

impl Flur {
    pub fn neu() -> Self {
        Flur {
            rest: ANFANG,
            weit: 0.0,
            tempo: 0.0,
            links: false,
            schritt: 0.0,
            steht: 0.0,
            versucht: 0.0,
            tick: 0.0,
            zeit: 0.0,
            offen: 0.0,
        }
    }
}

impl Bild for Flur {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        if self.offen > 0.0 {
            self.offen += delta;
            if self.offen > 1.1 && self.offen < 2.0 {
                self.schritt += 30.0 * delta;
                self.tempo = 30.0;
            }
            return self.offen > 3.4;
        }
        let quer = if e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        // Ein Schritt ist immer nur ein Stück vom Rest.
        let soll = if quer > 0.0 { TEMPO * (self.rest / ANFANG).min(1.0) } else { quer * TEMPO };
        self.tempo = hin_zu(self.tempo, soll, 220.0 * delta);
        self.rest = (self.rest - self.tempo * delta).max(0.4);
        self.weit += self.tempo * delta;
        // Er geht wie immer. Nur kommt er dabei kaum vom Fleck.
        let fuesse =
            if quer > 0.0 { lerp(TEMPO * 0.45, TEMPO, (self.rest / ANFANG).min(1.0)) } else { self.tempo.abs() };
        self.schritt += fuesse * delta;
        if quer != 0.0 {
            self.links = quer < 0.0;
            self.versucht += delta;
            self.steht = 0.0;
        } else {
            self.steht += delta;
        }
        self.tick -= delta * lerp(0.35, 1.0, (self.rest / ANFANG).min(1.0));
        if self.tick < 0.0 {
            self.tick = 1.0;
            klang::spiele("uhr", -20.0, 0.9, 0.0);
        }
        let genug = self.versucht > 5.0 || self.zeit > 25.0;
        if (self.steht > GEDULD && genug) || self.zeit > 80.0 {
            // Jetzt kommt sie.
            let kommt = 58.0 * ((self.steht - GEDULD) / 1.2).clamp(0.2, 1.0);
            self.rest -= kommt * delta;
            self.weit += kommt * delta;
            self.links = false;
            if self.rest < 9.0 {
                self.offen = 0.01;
                self.tempo = 0.0;
                klang::spiele("tuer_auf", -14.0, 1.0, 0.0);
            }
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.reihe("flur_wand", -self.weit, 0.0, Color::WHITE);
        // Jemand hat die Hälften an die Wand geschrieben, eine nach der anderen.
        let kreide = Color::from_rgba(0.93, 0.93, 0.88, 0.8);
        let tuer = ER + self.rest + 18.0;
        let mut stueck = ANFANG;
        for bruch in ["1/2", "1/4", "1/8", "1/16", "", "", ""] {
            stueck /= 2.0;
            let x = tuer - 18.0 - stueck;
            t.kasten(x, 134.0, 1.0, 11.0, kreide);
            if !bruch.is_empty() {
                t.text(Vector2::new(x - 7.0, 130.0 - if bruch == "1/16" { 12.0 } else { 0.0 }), bruch, kreide);
            }
        }
        let bild = if self.offen > 0.5 { 2 } else { (self.offen > 0.0) as i32 };
        t.stueck("flur_tuer", 3, bild, Vector2::new(tuer + 4.0, 193.0), false, Color::WHITE);
        if self.offen > 0.0 {
            let hell = (self.offen / 1.2).min(1.0);
            t.schein(Vector2::new(tuer, 150.0), 120.0, Color::from_rgba(1.0, 0.95, 0.75, 0.55 * hell));
        }
        let rein = ((self.offen - 1.1) * 26.0).clamp(0.0, 20.0);
        let a = 1.0 - ((self.offen - 1.6) / 0.5).clamp(0.0, 1.0);
        let geht =
            self.tempo.abs() > 1.0 && (self.offen == 0.0 || self.offen > 1.1) || (self.steht == 0.0 && self.zeit > 0.1);
        let (was, bild) =
            if geht { ("laufen", (self.schritt / 1.9) as i32) } else { ("stehen", (self.zeit * 5.0) as i32) };
        t.er(was, bild, Vector2::new(ER + rein, BODEN - rein * 0.3), self.links, weiss(a));
        if self.offen > 1.8 {
            let hell = ((self.offen - 1.8) / 1.4).min(1.0);
            t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(1.0, 0.97, 0.86, hell));
        }
    }

    fn danach(&self) -> &'static str {
        "stehen geblieben … dann kam sie"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.rest, self.versucht, self.steht, self.offen]
    }
}
