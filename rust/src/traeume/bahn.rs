//! Die letzte Bahn, eine Bank, eine Fremde. Rückt er zu schnell, rückt sie weg. Bleibt er sitzen, gewöhnt sie sich. Der
//! Gedanke ist alt (wie nah ist zu nah), hier steckt neuere Forschung dahinter: Pendler glauben, die anderen wollten ihre
//! Ruhe, und liegen damit meistens falsch (Schroeder, Lyons, Epley 2022). Und nach Coan und Sbarra (2015) rechnet das Gehirn
//! damit, dass jemand da ist. Allein kostet alles mehr.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft, zufall};
use crate::spiel::klang;

const BODEN: f32 = 251.0;
/// Schulter an Schulter.
const SCHULTER: f32 = 27.0;
/// Ab hier merkt sie, dass da einer sitzt.
const MERKT: f32 = 112.0;
const RUTSCH: f32 = 9.0;

pub struct Bahn {
    sie: f32,
    er: f32,
    /// Wie weit er gerade noch rutscht, mit Vorzeichen, und wann er wieder kann.
    rutscht: f32,
    pause: f32,
    links: bool,
    vertraut: f32,
    kalt: f32,
    /// So lange lehnt sie sich noch weg, und so oft ist das passiert.
    scheut: f32,
    gescheut: i32,
    schaut: f32,
    tasche: bool,
    ruhe: f32,
    faul: f32,
    schlaf: f32,
    zeit: f32,
    gefahren: f32,
    klack: f32,
    morgen: f32,
}

impl Bahn {
    pub fn neu() -> Self {
        Bahn {
            sie: 198.0,
            er: 432.0,
            rutscht: 0.0,
            pause: 0.0,
            links: true,
            vertraut: 0.0,
            kalt: 0.6,
            scheut: 0.0,
            gescheut: 0,
            schaut: 0.0,
            tasche: false,
            ruhe: 0.0,
            faul: 0.0,
            schlaf: 0.0,
            zeit: 0.0,
            gefahren: zufall(0.0, 900.0),
            klack: 0.0,
            morgen: 0.0,
        }
    }

    fn weit(&self) -> f32 {
        self.er - self.sie
    }

    /// Näher lässt sie ihn noch nicht, ohne wegzurücken.
    fn erlaubt(&self) -> f32 {
        (MERKT - self.vertraut * 100.0).max(SCHULTER)
    }

    fn rutschen(&mut self, delta: f32, e: Eingabe) {
        self.pause = (self.pause - delta).max(0.0);
        let will = if e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        self.faul = if will == 0.0 { self.faul + delta } else { 0.0 };
        if will != 0.0 && self.pause == 0.0 && self.rutscht == 0.0 {
            self.rutscht = will * RUTSCH;
            self.links = will < 0.0;
            self.pause = 0.62;
            self.ruhe = 0.0;
            klang::spiele("schritt_holz", -27.0, 0.7, 0.1);
            if self.schlaf > 0.0 {
                // Sie wird wach und schaut ihn an, mehr nicht.
                self.schlaf = 0.0;
                self.schaut = 1.6;
                self.vertraut = (self.vertraut - 0.08).max(0.0);
            }
        }
        if self.rutscht != 0.0 {
            let stueck = self.rutscht.signum() * (32.0 * delta).min(self.rutscht.abs());
            self.rutscht = hin_zu(self.rutscht, 0.0, 32.0 * delta);
            self.er += stueck;
            // Die Tasche steht im Weg.
            let schranke = if self.tasche { 48.0 } else { SCHULTER };
            self.er = self.er.clamp(self.sie + schranke, 450.0);
            if stueck < 0.0 && self.weit() < self.erlaubt() - 3.0 && self.scheut == 0.0 && self.weit() > SCHULTER {
                self.scheut = 1.5;
                self.gescheut += 1;
                self.vertraut = (self.vertraut - 0.14).max(0.0);
                klang::spiele("schritt_holz", -25.0, 1.1, 0.1);
            }
        }
    }

    fn sie_lebt(&mut self, delta: f32) {
        self.schaut = (self.schaut - delta).max(0.0);
        if self.scheut > 0.0 {
            self.scheut = (self.scheut - delta).max(0.0);
            if self.scheut > 0.9 {
                self.sie = (self.sie - 22.0 * delta).max(166.0);
            }
        }
        let vorher = self.tasche;
        // Kommt jemand, stellt sie erst einmal die Tasche dazwischen.
        if self.weit() < 92.0 && self.vertraut < 0.45 {
            self.tasche = true;
        } else if self.vertraut > 0.6 {
            self.tasche = false;
        }
        if vorher != self.tasche {
            klang::spiele("schritt_erde", -26.0, 1.3, 0.1);
            self.schaut = 1.2;
        }
        if self.tasche && self.weit() < 48.0 {
            self.er = self.sie + 48.0;
        }
        if self.ruhe > 0.8 && self.scheut == 0.0 {
            let nah = if self.weit() < MERKT + 20.0 { 0.075 } else { 0.02 };
            self.vertraut = (self.vertraut + nah * delta).min(1.0);
        }
        // Und wer sich gar nicht traut, zu dem rückt sie irgendwann selbst.
        if self.faul > 16.0 && self.weit() > SCHULTER + 2.0 && self.schlaf == 0.0 {
            self.sie += 4.0 * delta;
            self.vertraut = self.vertraut.max(0.62);
        }
    }
}

impl Bild for Bahn {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.gefahren += 88.0 * delta;
        self.klack += delta;
        if self.klack > 1.3 {
            self.klack = 0.0;
            klang::spiele("schritt_oben", -31.0, 0.5, 0.04);
        }
        self.ruhe += delta;
        self.rutschen(delta, e);
        self.sie_lebt(delta);
        let weit = self.weit();
        let zieht = sanft(60.0, 200.0, weit);
        let soll = if weit < 60.0 { 0.0 } else { zieht };
        self.kalt = hin_zu(self.kalt, soll, 0.09 * delta);
        if weit < SCHULTER + 9.0 && self.vertraut > 0.78 && self.ruhe > 2.0 {
            self.schlaf += delta;
        }
        self.morgen = hin_zu(self.morgen, sanft(4.0, 9.0, self.schlaf), 0.4 * delta);
        self.schlaf > 11.0
    }

    fn male(&self, t: &mut Tafel) {
        t.reihe("bahn_draussen", -self.gefahren, 84.0, Color::WHITE);
        if self.morgen > 0.0 {
            t.kasten(0.0, 84.0, 480.0, 72.0, Color::from_rgba(0.95, 0.82, 0.54, 0.62 * self.morgen));
        }
        let schaukelt = (self.zeit * 2.1).sin() * 0.7;
        t.bild("bahn_wagen", Vector2::ZERO, Color::WHITE);
        let atmet = |i: f32| ((self.zeit * 0.42 + i * 0.31).fract() < 0.5) as i32;
        let bei = |x: f32| Vector2::new(x + schaukelt.round(), BODEN);
        let alter = if self.morgen > 0.6 { atmet(0.1) } else { 4 };
        t.stueck("bahn_alter", 7, alter, bei(58.0), false, Color::WHITE);
        t.stueck("bahn_junge", 7, atmet(0.6), bei(112.0), false, Color::WHITE);
        if self.tasche {
            t.stueck("bahn_tasche", 1, 0, Vector2::new(self.sie + 24.0, BODEN - 28.0), false, Color::WHITE);
        }
        // Er zuerst, damit ihr Kopf auf seiner Schulter liegt.
        let zittert = if self.kalt > 0.45 { ((self.zeit * 33.0).sin() * (self.kalt - 0.2)).round() } else { 0.0 };
        let (bild, links) = if self.rutscht.abs() > 1.0 {
            (2, !self.links)
        } else if self.kalt > 0.5 {
            (6, false)
        } else {
            (atmet(0.8), false)
        };
        let blass = Color::WHITE.lerp(Color::from_rgb(0.7, 0.84, 1.0), self.kalt as f64);
        t.stueck("bahn_er", 7, bild, bei(self.er + zittert), links, blass);
        let sie = if self.schlaf > 3.2 {
            5
        } else if self.schlaf > 0.8 {
            4
        } else if self.scheut > 0.0 {
            2
        } else if self.schaut > 0.0 {
            3
        } else {
            atmet(0.3)
        };
        t.stueck("bahn_frau", 7, sie, bei(self.sie), false, Color::WHITE);
        let puste = (self.zeit * 0.42 + 0.8).fract();
        if self.kalt > 0.4 && puste > 0.5 {
            let hoch = (puste - 0.5) * 22.0;
            t.kasten(
                self.er - 6.0 - hoch * 0.3,
                BODEN - 60.0 - hoch,
                3.0 + hoch * 0.4,
                2.0,
                weiss((1.0 - puste) * self.kalt),
            );
        }
        let warm = (1.0 - self.kalt) * (1.0 - sanft(40.0, 110.0, self.weit()));
        t.schein(
            Vector2::new((self.er + self.sie) / 2.0, BODEN - 36.0),
            86.0,
            Color::from_rgba(0.98, 0.85, 0.54, 0.3 * warm),
        );
        // Vom Ende des Wagens zieht es.
        for i in 0..12 {
            let a = 0.05 * self.kalt * (12 - i) as f32 / 12.0;
            t.kasten(
                480.0 - (i + 1) as f32 * 14.0,
                0.0,
                (i + 1) as f32 * 14.0,
                270.0,
                Color::from_rgba(0.55, 0.72, 0.95, a),
            );
        }
    }

    fn danach(&self) -> &'static str {
        "war ganz warm … die Schulter"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.weit(), self.kalt, self.vertraut, self.gescheut as f32, self.schlaf, self.erlaubt()]
    }
}
