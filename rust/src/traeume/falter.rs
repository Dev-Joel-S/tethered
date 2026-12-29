//! Zhuangzi träumt, er sei ein Schmetterling, und weiß nach dem Aufwachen nicht, wer hier wen träumt. Hier fliegt er von
//! Blüte zu Blüte, und hinter der Wiese steht ein Fenster offen, dahinter schläft jemand.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp, wurf, zufall};
use crate::spiel::klang;

const WEIT: f32 = 1560.0;
/// Mitte der Blüte (x, y) und welche es ist.
const BLUETEN: [(f32, f32, usize); 6] =
    [(250.0, 140.0, 0), (430.0, 118.0, 1), (620.0, 150.0, 2), (800.0, 126.0, 3), (985.0, 144.0, 4), (1130.0, 120.0, 0)];
const FENSTER: Vector2 = Vector2::new(1285.0, 44.0);
/// Auf dieser Nase landet er.
const NASE: Vector2 = Vector2::new(1285.0 + 154.0, 44.0 + 112.0);
/// Nach so vielen Blüten kommt Wind auf.
const GENUG: usize = 4;
const LEITER: [f32; 6] = [1.0, 1.125, 1.25, 1.5, 1.68, 2.0];

struct Staub {
    ort: Vector2,
    v: Vector2,
    seit: f32,
}

pub struct Falter {
    ort: Vector2,
    v: Vector2,
    links: bool,
    schlag: f32,
    /// Solange er flattert, schlagen die Flügel schnell.
    flattert: f32,
    /// Auf welcher Blüte er sitzt.
    sitzt: Option<usize>,
    offen: [f32; 6],
    zeit: f32,
    wind: f32,
    gelandet: f32,
    kamera: f32,
    staub: Vec<Staub>,
}

impl Falter {
    pub fn neu() -> Self {
        Falter {
            ort: Vector2::new(90.0, 120.0),
            v: Vector2::new(30.0, 0.0),
            links: false,
            schlag: 0.0,
            flattert: 0.0,
            sitzt: None,
            offen: [0.0; 6],
            zeit: 0.0,
            wind: 0.0,
            gelandet: 0.0,
            kamera: 0.0,
            staub: Vec::new(),
        }
    }

    fn besucht(&self) -> usize {
        self.offen.iter().filter(|o| **o > 0.0).count()
    }

    fn fliegen(&mut self, delta: f32, e: Eingabe) {
        let quer = if e.quer.abs() > 0.2 { e.quer } else { 0.0 };
        self.v.x = hin_zu(self.v.x, quer * 78.0 + self.wind * 26.0, 170.0 * delta);
        self.flattert -= delta;
        if e.hoch_neu || (e.hoch && self.flattert < 0.0) {
            self.v.y = self.v.y.min(0.0) * 0.4 - 50.0;
            self.flattert = 0.3;
            klang::spiele("fluegel", -34.0, 2.2, 0.15);
        }
        // Er sinkt kaum, wenn man ihn lässt.
        let (fall, zug) = if e.runter { (92.0, 210.0) } else { (20.0, 95.0) };
        self.v.y = hin_zu(self.v.y, fall, zug * delta);
        let taumel = Vector2::new((self.zeit * 3.1).sin() * 6.0, (self.zeit * 4.7).cos() * 11.0);
        // Das Fenster zieht ihn an, sobald er in der Nähe ist.
        let zu_ihm = NASE - self.ort;
        if zu_ihm.length() < 150.0 {
            let zug = zu_ihm.normalized_or_zero() * 46.0;
            self.v = self.v.lerp(zug, (2.0 * delta).min(1.0));
        }
        self.ort += (self.v + taumel) * delta;
        self.ort.x = self.ort.x.clamp(16.0, WEIT - 20.0);
        self.ort.y = self.ort.y.clamp(16.0, 236.0);
        if self.v.x.abs() > 8.0 {
            self.links = self.v.x < 0.0;
        }
    }
}

impl Bild for Falter {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.wind = hin_zu(self.wind, (self.besucht() >= GENUG || self.zeit > 45.0) as i32 as f32, delta / 4.0);
        for s in &mut self.staub {
            s.seit += delta;
            s.v.x = lerp(s.v.x, 14.0 + 60.0 * self.wind, delta);
            s.ort += s.v * delta;
        }
        self.staub.retain(|s| s.seit < 3.4);
        if self.wind > 0.2 && wurf() < delta * 14.0 {
            let ort = Vector2::new(self.kamera + zufall(-20.0, 460.0), zufall(20.0, 210.0));
            self.staub.push(Staub { ort, v: Vector2::new(60.0, zufall(-6.0, 6.0)), seit: 0.4 });
        }
        let flott = if self.flattert > 0.0 { 9.0 } else { 3.6 };
        self.schlag += delta * if self.sitzt.is_some() || self.gelandet > 0.0 { 0.55 } else { flott };
        if self.gelandet > 0.0 {
            self.gelandet += delta;
            self.ort = self.ort.lerp(NASE - Vector2::new(0.0, 5.0), (5.0 * delta).min(1.0));
        } else if let Some(i) = self.sitzt {
            let (x, y, _) = BLUETEN[i];
            self.ort = self.ort.lerp(Vector2::new(x, y - 7.0), (6.0 * delta).min(1.0));
            self.offen[i] = (self.offen[i] + delta * 2.2).min(1.0);
            if self.offen[i] == 1.0 && !e.still() && !e.runter {
                self.sitzt = None;
                self.v = Vector2::new(e.quer * 40.0, -46.0);
                self.flattert = 0.3;
            }
        } else {
            self.fliegen(delta, e);
            let hier = self.ort;
            let da = BLUETEN.iter().position(|(x, y, _)| hier.distance_to(Vector2::new(*x, *y - 4.0)) < 15.0);
            if let Some(i) = da
                && (self.offen[i] == 0.0 || (e.runter && self.v.y > 0.0))
            {
                if self.offen[i] == 0.0 {
                    klang::spiele("gloeckchen", -19.0, LEITER[self.besucht().min(5)], 0.0);
                    self.offen[i] = 0.01;
                    for _ in 0..16 {
                        let v = Vector2::new(zufall(-22.0, 26.0), zufall(-34.0, 4.0));
                        self.staub.push(Staub { ort: Vector2::new(BLUETEN[i].0, BLUETEN[i].1), v, seit: 0.0 });
                    }
                }
                self.sitzt = Some(i);
                self.v = Vector2::ZERO;
            }
            if hier.distance_to(NASE) < 13.0 {
                self.gelandet = 0.01;
                klang::spiele("gloeckchen", -20.0, 0.75, 0.0);
            }
        }
        let soll = (self.ort.x - 205.0).clamp(0.0, WEIT - 480.0);
        self.kamera = lerp(self.kamera, soll, 1.0 - (-3.0 * delta).exp());
        // Wer nur schwebt, den trägt der Wind irgendwann hin.
        if self.zeit > 70.0 && self.gelandet == 0.0 {
            let hin = (NASE - self.ort).normalized_or_zero() * 95.0;
            self.v = self.v.lerp(hin, (3.0 * delta).min(1.0));
        }
        self.gelandet > 3.6
    }

    fn male(&self, t: &mut Tafel) {
        let k = self.kamera;
        t.bild("falter_himmel", Vector2::ZERO, Color::WHITE);
        t.reihe("falter_fern", -k * 0.25, 0.0, Color::WHITE);
        t.bild("falter_fenster", FENSTER - Vector2::new(k, 0.0), Color::WHITE);
        t.reihe("falter_nah", -k * 0.8, 0.0, Color::WHITE);
        for (i, (x, y, art)) in BLUETEN.into_iter().enumerate() {
            let wiegt = (self.zeit * 1.1 + i as f32).sin() * 1.4 + self.wind * 2.0;
            let fuss = Vector2::new(x - k + wiegt, y - 28.0 + 150.0);
            t.stueck(&format!("bluete{art}"), 2, (self.offen[i] > 0.45) as i32, fuss, false, Color::WHITE);
        }
        for s in &self.staub {
            let a = (s.seit * 3.0).min(1.0) * (1.0 - s.seit / 3.4);
            t.kasten(s.ort.x - k, s.ort.y, 1.0, 1.0, Color::from_rgba(1.0, 0.94, 0.68, a));
        }
        // Im Sitzen klappt er die Flügel langsam auf und zu.
        let bild = if self.sitzt.is_some() || self.gelandet > 0.0 {
            [0, 1, 2, 1][(self.schlag * 4.0) as usize % 4]
        } else {
            (self.schlag * 6.0) as i32 % 6
        };
        t.stueck("falter", 6, bild, self.ort + Vector2::new(-k, 24.0), self.links, Color::WHITE);
        t.reihe("falter_vorn", -k * 1.5, 0.0, Color::WHITE);
        if self.gelandet > 1.4 {
            t.kasten(0.0, 0.0, 480.0, 270.0, weiss(((self.gelandet - 1.4) / 2.0).min(1.0)));
        }
    }

    fn danach(&self) -> &'static str {
        "war ich … leicht. eben noch"
    }

    fn stand(&self) -> Vec<f32> {
        let offen = self.offen.iter().position(|o| *o == 0.0).filter(|_| self.besucht() < GENUG);
        let ziel = offen.map_or(NASE, |i| Vector2::new(BLUETEN[i].0, BLUETEN[i].1 - 4.0));
        vec![self.besucht() as f32, self.ort.x, self.ort.y, self.gelandet, ziel.x, ziel.y]
    }
}
