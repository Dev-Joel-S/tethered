//! Schopenhauer, Parerga II, § 396: Stachelschweine drängen sich an einem kalten Wintertag zusammen, stechen sich, gehen
//! auseinander, frieren wieder und finden mit der Zeit den Abstand, in dem es auszuhalten ist. Er ist das rechte außen.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft, wurf, zufall};
use crate::spiel::klang;

const BODEN: f32 = 232.0;
const STICHT: f32 = 27.0;
const FRIERT: f32 = 56.0;
/// So lange muss es gut sein, bis alle schlafen.
const RUHIG: f32 = 17.0;

struct Flocke {
    ort: Vector2,
    tempo: f32,
    nah: bool,
}

pub struct Stachel {
    /// Abstand der anderen untereinander. Auch sie suchen noch.
    g: f32,
    /// Wo der sitzt, der ihm am nächsten ist.
    mitte: f32,
    mitte_soll: f32,
    x: f32,
    v: f32,
    links: bool,
    schritt: f32,
    kalt: f32,
    ruhe: f32,
    /// So lange stehen bei ihm und bei den anderen die Stacheln noch hoch.
    hoch: [f32; 2],
    zeit: f32,
    naechstes: f32,
    schlaf: f32,
    flocken: Vec<Flocke>,
}

impl Stachel {
    pub fn neu() -> Self {
        let flocke = |i: i32| Flocke {
            ort: Vector2::new(zufall(0.0, 480.0), zufall(0.0, 250.0)),
            tempo: zufall(13.0, 26.0),
            nah: i % 3 == 0,
        };
        Stachel {
            g: 64.0,
            mitte: 262.0,
            mitte_soll: 262.0,
            x: 404.0,
            v: 0.0,
            links: true,
            schritt: 0.0,
            kalt: 0.55,
            ruhe: 0.0,
            hoch: [0.0; 2],
            zeit: 0.0,
            naechstes: 13.0,
            schlaf: 0.0,
            flocken: (0..70).map(flocke).collect(),
        }
    }

    /// Die anderen rücken zusammen, stechen sich, fahren auseinander, jedes Mal ein bisschen weniger.
    fn die_anderen(&mut self, delta: f32) {
        let vorher = self.g;
        let t = self.zeit;
        // Näher als so geht es nicht, dann sticht es.
        self.g = (41.0 + 25.0 * (-t / 15.0).exp() * (t * 0.62).cos()).max(29.0);
        if vorher > 29.0 && self.g == 29.0 {
            self.hoch[1] = 0.7;
            klang::spiele("winseln", -27.0, 1.7, 0.1);
        }
        // Ab und zu rückt der Nachbar ein Stück, und der Abstand stimmt nicht mehr.
        self.naechstes -= delta;
        if self.naechstes < 0.0 {
            self.naechstes = zufall(7.0, 10.0);
            self.mitte_soll = (self.mitte_soll + if wurf() < 0.5 { -17.0 } else { 17.0 }).clamp(238.0, 290.0);
        }
        // Und wer gar nicht will, zu dem kommen sie.
        if self.zeit > 75.0 {
            self.mitte_soll = self.x - 40.0;
        }
        self.mitte = hin_zu(self.mitte, self.mitte_soll, 13.0 * delta);
    }
}

impl Bild for Stachel {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        for f in &mut self.flocken {
            f.ort += Vector2::new(-7.0 + (self.zeit + f.tempo).sin() * 5.0, f.tempo) * delta;
            if f.ort.y > 262.0 {
                f.ort = Vector2::new(zufall(0.0, 500.0), -4.0);
            }
            f.ort.x = f.ort.x.rem_euclid(484.0);
        }
        for h in &mut self.hoch {
            *h = (*h - delta).max(0.0);
        }
        if self.schlaf > 0.0 {
            self.schlaf += delta;
            self.kalt = hin_zu(self.kalt, 0.0, 0.3 * delta);
            return self.schlaf > 5.0;
        }
        self.die_anderen(delta);
        let quer = if self.hoch[0] > 0.35 || e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        self.v = hin_zu(self.v, quer * 34.0, 230.0 * delta);
        self.x = (self.x + self.v * delta).clamp(200.0, 456.0);
        if quer != 0.0 {
            self.links = quer < 0.0;
        }
        self.schritt += self.v.abs() * delta / 9.0;
        let weg = self.x - self.mitte;
        if weg < STICHT {
            // Beide fahren auseinander.
            self.v = 96.0;
            self.x = self.mitte + STICHT;
            self.mitte_soll = (self.mitte_soll - 9.0).max(232.0);
            self.hoch = [0.8, 0.8];
            self.ruhe = (self.ruhe - 1.5).max(0.0);
            klang::spiele("winseln", -20.0, 1.45, 0.08);
            klang::spiele("schritt_laub", -20.0, 1.6, 0.1);
        }
        if weg > FRIERT {
            self.kalt = (self.kalt + (0.05 + (weg - FRIERT) / 60.0 * 0.1) * delta).min(1.0);
            self.ruhe = (self.ruhe - 0.3 * delta).max(0.0);
        } else if self.hoch[0] == 0.0 {
            self.kalt = hin_zu(self.kalt, 0.0, 0.16 * delta);
            self.ruhe += delta;
        }
        if self.ruhe > RUHIG && self.zeit > 20.0 {
            self.schlaf = 0.01;
            klang::spiele("pusten", -30.0, 0.7, 0.0);
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("stachel_welt", Vector2::ZERO, Color::WHITE);
        for f in self.flocken.iter().filter(|f| !f.nah) {
            t.kasten(f.ort.x, f.ort.y, 1.0, 1.0, weiss(0.6));
        }
        let warm = 1.0 - self.kalt;
        let nah = 1.0 - sanft(34.0, 60.0, (self.x - self.mitte - 38.0).abs());
        let zwischen = Vector2::new((self.x + self.mitte) / 2.0, BODEN - 10.0);
        t.schein(zwischen, 74.0, Color::from_rgba(1.0, 0.88, 0.6, 0.34 * warm * nah));
        t.schein(Vector2::new(self.mitte - self.g * 1.6, BODEN - 8.0), 120.0, Color::from_rgba(1.0, 0.88, 0.6, 0.16));
        let schlaeft = self.schlaf > 0.0;
        let atmet = |i: f32| ((self.zeit * 0.55 + i * 0.27).fract() < 0.5) as i32;
        for i in (0..4).rev() {
            let i = i as f32;
            let zittert = if self.g > 50.0 && !schlaeft { (self.zeit * 31.0 + i).sin().round() * 0.5 } else { 0.0 };
            let x = self.mitte - i * self.g + zittert;
            let bild = if schlaeft && self.schlaf > 0.5 + i * 0.4 {
                7 + atmet(i)
            } else if self.hoch[1] > 0.0 {
                6
            } else {
                atmet(i)
            };
            t.stueck("stachel", 9, bild, Vector2::new(x, BODEN + 2.0), i % 2.0 == 1.0, Color::WHITE);
        }
        let zittert = if self.kalt > 0.5 { (self.zeit * 37.0).sin().round() * (self.kalt - 0.3) } else { 0.0 };
        let bild = if schlaeft {
            7 + atmet(0.4)
        } else if self.hoch[0] > 0.0 {
            6
        } else if self.v.abs() > 4.0 {
            2 + (self.schritt * 4.0) as i32 % 4
        } else {
            atmet(0.4)
        };
        let blass = Color::WHITE.lerp(Color::from_rgb(0.72, 0.86, 1.0), self.kalt as f64);
        t.stueck("stachel_er", 9, bild, Vector2::new(self.x + zittert, BODEN + 2.0), self.links, blass);
        // Der Atem steht in der Luft.
        let puste = (self.zeit * 0.55 + 0.4).fract();
        if !schlaeft && puste > 0.5 {
            let seite = if self.links { -1.0 } else { 1.0 };
            let weit = (puste - 0.5) * 22.0;
            let a = (1.0 - puste) * 0.9;
            t.kasten(self.x + seite * (21.0 + weit) - 1.0, BODEN - 8.0 - weit * 0.4, 2.0 + weit * 0.3, 2.0, weiss(a));
        }
        for f in self.flocken.iter().filter(|f| f.nah) {
            t.kasten(f.ort.x, f.ort.y, 2.0, 2.0, weiss(0.85));
        }
        // Vom Rand her friert das Bild zu.
        for i in 0..14 {
            let i = i as f32;
            let a = 0.5 * self.kalt * self.kalt * (1.0 - i / 14.0).powi(2);
            let eis = Color::from_rgba(0.82, 0.92, 1.0, a);
            t.kasten(0.0, i * 5.0, 480.0, 5.0, eis);
            t.kasten(0.0, 265.0 - i * 5.0, 480.0, 5.0, eis);
            t.kasten(i * 8.0, 0.0, 8.0, 270.0, eis);
            t.kasten(472.0 - i * 8.0, 0.0, 8.0, 270.0, eis);
        }
    }

    fn danach(&self) -> &'static str {
        "nicht so nah … und nicht so weit weg"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.x - self.mitte, self.kalt, self.ruhe, self.hoch[0], self.schlaf]
    }
}
