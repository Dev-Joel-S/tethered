//! Regen von oben gesehen, und unten nur Schirme. Einer davon ist er, aber welcher, merkt man erst beim Bewegen.
//! Dahinter steht, dass wir uns selbst an dem erkennen, was sich mit uns bewegt (Wen und Haggard 2020: drei Punkte, einer
//! gehorcht der eigenen Hand). In der dritten Runde geht seiner um ein Viertel gedreht. Auch das findet man heraus, denn es
//! bleibt immer dieselbe Drehung.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft, wurf, zufall};
use crate::spiel::klang;

const VIELE: usize = 15;
const FARBEN: usize = 8;
const TEMPO: f32 = 44.0;
/// Hier geht eine Haustür auf und wirft Licht aufs Pflaster, je Runde eine andere.
const LICHT: [Vector2; 3] = [Vector2::new(428.0, 64.0), Vector2::new(54.0, 212.0), Vector2::new(400.0, 214.0)];
/// Wo er in jeder Runde anfängt.
const ANFANG: [Vector2; 3] = [Vector2::new(120.0, 176.0), Vector2::new(352.0, 74.0), Vector2::new(96.0, 84.0)];

struct Schirm {
    ort: Vector2,
    richtung: Vector2,
    bis: f32,
    dreht: f32,
}

pub struct Schirme {
    leute: Vec<Schirm>,
    ich: usize,
    runde: usize,
    licht: f32,
    /// So lange hat niemand etwas gedrückt.
    faul: f32,
    zeit: f32,
    ende: f32,
    tropfen: Vec<(Vector2, f32)>,
}

fn irgendwohin() -> Vector2 {
    Vector2::from_angle(zufall(0.0, std::f32::consts::TAU))
}

impl Schirme {
    pub fn neu() -> Self {
        let mut leute: Vec<Schirm> = Vec::new();
        for i in 0..VIELE {
            let ort = Vector2::new(40.0 + (i % 5) as f32 * 98.0, 50.0 + (i / 5) as f32 * 82.0);
            let ort = ort + Vector2::new(zufall(-22.0, 22.0), zufall(-18.0, 18.0));
            leute.push(Schirm { ort, richtung: irgendwohin(), bis: zufall(0.5, 3.0), dreht: zufall(0.0, 3.0) });
        }
        let mut ich = Schirme {
            leute,
            ich: 0,
            runde: 0,
            licht: 0.0,
            faul: 0.0,
            zeit: 0.0,
            ende: 0.0,
            tropfen: (0..46)
                .map(|_| (Vector2::new(zufall(0.0, 480.0), zufall(0.0, 270.0)), zufall(0.0, 0.5)))
                .collect(),
        };
        ich.suche_mich();
        ich
    }

    /// Wer dem Anfang der Runde am nächsten steht, der ist er jetzt. Es ist nie zweimal derselbe.
    fn suche_mich(&mut self) {
        let hier = ANFANG[self.runde.min(2)];
        let vorher = self.ich;
        let weit = |i: &usize| self.leute[*i].ort.distance_squared_to(hier);
        let neu = (0..VIELE)
            .filter(|i| *i != vorher && i % FARBEN != vorher % FARBEN)
            .min_by(|a, b| weit(a).total_cmp(&weit(b)));
        self.ich = neu.unwrap_or(0);
    }

    fn gedreht(&self) -> bool {
        self.runde == 2
    }

    /// Wohin er sich bewegt, wenn man das drückt.
    fn folgt(&self, drueckt: Vector2) -> Vector2 {
        if self.gedreht() { Vector2::new(-drueckt.y, drueckt.x) } else { drueckt }
    }

    fn die_anderen(&mut self, delta: f32, bewegt: bool) {
        let licht = LICHT[self.runde.min(2)];
        for i in 0..VIELE {
            if i == self.ich {
                continue;
            }
            // Erst geht jeder, wie er will. Später gehen alle los, wenn er losgeht, und bleiben stehen, wenn er stehen bleibt.
            let geht = self.runde == 0 || bewegt;
            let s = &mut self.leute[i];
            if !geht {
                continue;
            }
            s.bis -= delta;
            if s.bis < 0.0 {
                s.bis = zufall(1.4, 3.6);
                s.richtung = if self.runde == 0 && wurf() < 0.25 { Vector2::ZERO } else { irgendwohin() };
            }
            if s.ort.x < 16.0 || s.ort.x > 464.0 {
                s.richtung.x = (240.0 - s.ort.x).signum() * s.richtung.x.abs().max(0.4);
            }
            if s.ort.y < 16.0 || s.ort.y > 254.0 {
                s.richtung.y = (135.0 - s.ort.y).signum() * s.richtung.y.abs().max(0.4);
            }
            if s.ort.distance_to(licht) < 46.0 {
                s.richtung = (s.ort - licht).normalized_or_zero();
            }
            let schnell = if self.runde == 0 { 24.0 } else { TEMPO * 0.9 };
            s.ort += s.richtung * schnell * delta;
            s.dreht += s.richtung.length() * delta * 1.4;
        }
        // Keiner rennt in den anderen.
        for i in 0..VIELE {
            for k in i + 1..VIELE {
                let weg = self.leute[k].ort - self.leute[i].ort;
                let d = weg.length();
                if d < 25.0 && d > 0.1 {
                    let schub = weg / d * (25.0 - d) * 0.5;
                    if i != self.ich {
                        self.leute[i].ort -= schub;
                    }
                    if k != self.ich {
                        self.leute[k].ort += schub;
                    }
                }
            }
        }
    }
}

impl Bild for Schirme {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        for (ort, seit) in &mut self.tropfen {
            *seit += delta;
            if *seit > 0.5 && self.ende == 0.0 {
                *seit = zufall(-0.3, 0.0);
                *ort = Vector2::new(zufall(0.0, 480.0), zufall(0.0, 270.0));
            }
        }
        if self.ende > 0.0 {
            // Alle gehen heim. Nur einer steht noch da und macht den Schirm zu.
            self.ende += delta;
            self.licht = hin_zu(self.licht, 0.0, delta);
            for (i, s) in self.leute.iter_mut().enumerate() {
                if i != self.ich {
                    s.ort += (s.ort - Vector2::new(240.0, 135.0)).normalized_or_zero() * 52.0 * delta;
                    s.dreht += delta;
                }
            }
            return self.ende > 8.5;
        }
        self.licht = hin_zu(self.licht, 1.0, delta / 0.8);
        let mut drueckt = Vector2::new(e.quer, e.runter as i32 as f32 - e.hoch as i32 as f32);
        drueckt = if drueckt.length() < 0.3 { Vector2::ZERO } else { drueckt.normalized() };
        self.faul = if drueckt == Vector2::ZERO { self.faul + delta } else { 0.0 };
        let ziel = LICHT[self.runde];
        let mut geht = self.folgt(drueckt);
        if self.faul > 12.0 {
            geht = (ziel - self.leute[self.ich].ort).normalized_or_zero();
        }
        self.die_anderen(delta, geht != Vector2::ZERO);
        let s = &mut self.leute[self.ich];
        s.ort += geht * TEMPO * delta;
        s.ort = s.ort.clamp(Vector2::new(14.0, 14.0), Vector2::new(466.0, 256.0));
        s.dreht += geht.length() * delta * 1.4;
        if s.ort.distance_to(ziel) < 17.0 {
            klang::spiele("tuer_zu", -24.0, 1.2, 0.05);
            klang::spiele("gloeckchen", -26.0, 0.8 + 0.12 * self.runde as f32, 0.0);
            self.licht = 0.0;
            self.runde += 1;
            // Wer eben hier angekommen ist, geht wieder als einer von vielen.
            self.leute[self.ich].richtung = irgendwohin();
            if self.runde == 3 {
                self.ende = 0.01;
            } else {
                self.suche_mich();
            }
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("schirme_welt", Vector2::ZERO, Color::WHITE);
        if self.licht > 0.0 {
            let ort = LICHT[self.runde.min(2)];
            let hell = self.licht * (0.94 + 0.06 * (self.zeit * 1.7).sin());
            t.schein(ort, 78.0, Color::from_rgba(1.0, 0.86, 0.5, 0.5 * hell));
            t.schein(ort, 34.0, Color::from_rgba(1.0, 0.92, 0.68, 0.75 * hell));
        }
        let regnet = 1.0 - sanft(0.5, 3.0, self.ende);
        for (ort, seit) in &self.tropfen {
            if (0.0..0.5).contains(seit) {
                let r = 1.0 + (seit * 10.0).floor();
                let a = (0.5 - seit) * 1.3 * regnet;
                t.kasten(ort.x - r, ort.y, 1.0, 1.0, weiss(a));
                t.kasten(ort.x + r, ort.y, 1.0, 1.0, weiss(a));
                t.kasten(ort.x - r / 2.0, ort.y - r / 2.0, r, 1.0, weiss(a * 0.7));
                t.kasten(ort.x - r / 2.0, ort.y + r / 2.0, r, 1.0, weiss(a * 0.7));
            }
        }
        for (i, s) in self.leute.iter().enumerate() {
            let fuss = s.ort + Vector2::new(0.0, 15.0);
            if self.ende > 5.0 && i == self.ich {
                t.stueck("von_oben", 1, 0, s.ort + Vector2::new(0.0, 7.0), false, Color::WHITE);
                t.stueck("schirm_zu", 8, (i % FARBEN) as i32, s.ort + Vector2::new(17.0, 13.0), false, Color::WHITE);
                continue;
            }
            t.stueck("schirm", 24, 0, fuss + Vector2::new(3.0, 5.0), false, Color::from_rgba(0.0, 0.0, 0.0, 0.3));
            let bild = (i % FARBEN) as i32 * 3 + (s.dreht as i32).rem_euclid(3);
            t.stueck("schirm", 24, bild, fuss, false, Color::WHITE);
        }
    }

    fn danach(&self) -> &'static str {
        "welcher davon … war ich"
    }

    fn stand(&self) -> Vec<f32> {
        let ort = self.leute[self.ich].ort;
        let hin = (LICHT[self.runde.min(2)] - ort).normalized_or_zero();
        // Was man drücken muss, damit er zum Licht geht.
        let druck = if self.gedreht() { Vector2::new(hin.y, -hin.x) } else { hin };
        vec![self.runde as f32, ort.x, ort.y, druck.x, druck.y, self.ende]
    }
}
