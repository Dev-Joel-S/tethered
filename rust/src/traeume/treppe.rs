//! Ein Kaufhaus, und die Rolltreppe fährt nach unten. Oben steht etwas, das leuchtet. Er geht dagegen an, kommt hin, nimmt
//! es in die Hand, und nach zwei Atemzügen ist es grau. Dafür leuchtet es ein Stockwerk höher. An das, was man hat, gewöhnt
//! man sich, und dann muss es das Nächste sein (Brickman und Campbell 1971). Bleibt er stehen, fährt sie ihn hinunter bis
//! ganz unten. Da ist eine Bank.

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp, sanft};
use crate::spiel::klang;

const UNTEN: f32 = 226.0;
const OBEN: f32 = 106.0;
/// Zwischen diesen beiden Stellen läuft die Treppe.
const TREPPE: (f32, f32) = (132.0, 352.0);
const DING: f32 = 438.0;
const GEHT: f32 = 60.0;
/// So schnell fährt sie nach unten, und in jedem Stockwerk etwas schneller.
const BAND: f32 = 20.0;
const SCHNELLER: f32 = 6.0;
/// So lange leuchtet, was er hat.
const FREUT: f32 = 2.6;
/// Höher hinauf reichen die Beine nicht.
const MUEDE: i32 = 5;

pub struct Treppe {
    x: f32,
    links: bool,
    laeuft: bool,
    schritt: f32,
    stock: i32,
    /// Bis hier ist das Bild schon gefahren, in Stockwerken.
    blick: f32,
    band: f32,
    /// Wie lange er das von diesem Stockwerk schon hat.
    hat: f32,
    steht: f32,
    faehrt: f32,
    zeit: f32,
    ende: f32,
}

/// Wo der Fuß an dieser Stelle ist.
fn hoehe(x: f32) -> f32 {
    lerp(UNTEN, OBEN, ((x - TREPPE.0) / (TREPPE.1 - TREPPE.0)).clamp(0.0, 1.0))
}

impl Treppe {
    pub fn neu() -> Self {
        Treppe {
            x: 74.0,
            links: false,
            laeuft: false,
            schritt: 0.0,
            stock: 0,
            blick: 0.0,
            band: 0.0,
            hat: 0.0,
            steht: 0.0,
            faehrt: 0.0,
            zeit: 0.0,
            ende: 0.0,
        }
    }

    /// Jedes zweite Stockwerk ist gespiegelt.
    fn seite(stock: i32) -> f32 {
        if stock.rem_euclid(2) == 0 { 1.0 } else { -1.0 }
    }

    fn quer(x: f32, stock: i32) -> f32 {
        if Self::seite(stock) > 0.0 { x } else { 480.0 - x }
    }

    fn oben_ankommen(&mut self, delta: f32) {
        if self.hat <= 0.0 && (self.x - DING).abs() < 16.0 {
            self.hat = 0.001;
            klang::spiele("gloeckchen", -15.0, 1.0 + 0.12 * self.stock as f32, 0.0);
            klang::spiele("schimmern", -20.0, 1.2, 0.0);
        }
        if self.hat > 0.0 {
            self.hat += delta;
        }
    }

    /// Am Ende ist unten, und nur noch die Bank.
    fn hinunter(&mut self, delta: f32) -> bool {
        self.faehrt += delta;
        self.blick = hin_zu(self.blick, 0.0, delta * (0.45 + 0.14 * self.stock as f32));
        if self.blick > 0.0 {
            self.x = lerp(TREPPE.1, TREPPE.0, 1.0 - self.blick.fract()).min(self.x + 40.0 * delta);
        } else {
            self.stock = 0;
            self.x = hin_zu(self.x.min(TREPPE.0), 62.0, 34.0 * delta);
            self.laeuft = self.x > 62.5;
            self.links = true;
            self.schritt += delta * 9.0;
            self.ende += delta;
        }
        self.ende > 6.4
    }
}

impl Bild for Treppe {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        let tempo = BAND + SCHNELLER * self.stock as f32;
        self.band += tempo * delta;
        self.laeuft = false;
        if self.faehrt > 0.0 {
            return self.hinunter(delta);
        }
        let ziel = self.stock as f32;
        let da = (self.blick - ziel).abs() < 0.01;
        self.blick = hin_zu(self.blick, ziel, delta / 1.3);
        if !da {
            return false;
        }
        let will = e.quer * Self::seite(self.stock);
        let drueckt = will.abs() > 0.3;
        self.steht = if drueckt { 0.0 } else { self.steht + delta };
        let vorher = self.x;
        if drueckt {
            self.links = will < 0.0;
            self.laeuft = true;
            let davor = self.schritt;
            self.schritt += delta * 12.0;
            self.x += will.signum() * GEHT * delta;
            if (davor / 6.0) as i32 != (self.schritt / 6.0) as i32 {
                klang::spiele("schritt_stein", -23.0, 1.15, 0.08);
            }
        }
        let auf_treppe = self.x > TREPPE.0 && self.x < TREPPE.1;
        if auf_treppe {
            self.x -= tempo * delta;
        }
        // Zurück geht es nicht mehr, wenn oben schon etwas auf ihn gewartet hat.
        self.x = self.x.clamp(if auf_treppe { TREPPE.0 } else { 26.0 }, 456.0);
        if vorher >= TREPPE.0 && self.x < TREPPE.0 && !drueckt {
            self.x = TREPPE.0;
        }
        self.oben_ankommen(delta);
        if self.hat > FREUT + 0.6 {
            if self.stock >= MUEDE {
                self.faehrt = 0.01;
            } else {
                self.stock += 1;
                self.hat = 0.0;
                self.x = 480.0 - DING;
            }
        }
        // Steht er still, nimmt sie ihn mit. Bis ganz unten.
        let genug = if self.stock > 0 { 3.2 } else { 30.0 };
        if self.steht > genug && self.hat <= 0.0 {
            self.faehrt = 0.01;
            klang::spiele("schalter", -20.0, 0.6, 0.0);
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgb(0.2, 0.25, 0.27));
        for stock in (self.blick.floor() as i32 - 1)..=(self.blick.ceil() as i32 + 1) {
            if stock < 0 {
                continue;
            }
            self.stockwerk(t, stock, (self.blick - stock as f32) * 270.0);
        }
        // Er selbst
        let stock = if self.faehrt > 0.0 { self.blick.floor() as i32 } else { self.stock };
        let fuss = Vector2::new(
            Self::quer(self.x, stock),
            hoehe(self.x) + if self.faehrt > 0.0 { 0.0 } else { (self.blick - stock as f32) * 270.0 },
        );
        let links = self.links != (Self::seite(stock) < 0.0);
        if self.ende > 2.4 && !self.laeuft {
            t.er("sitzen", 0, fuss, false, Color::WHITE);
        } else {
            let was = if self.laeuft { "laufen" } else { "stehen" };
            let bild = if self.laeuft { self.schritt } else { self.zeit * 4.0 };
            t.er(was, bild as i32, fuss, links, Color::WHITE);
        }
        self.vorn(t, stock, (self.blick - stock as f32) * 270.0);
        // Unten geht die Sonne durch die Türen.
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(1.0, 0.86, 0.56, 0.3 * sanft(0.5, 3.0, self.ende)));
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(1.0, 0.95, 0.8, sanft(4.6, 6.4, self.ende)));
    }

    fn danach(&self) -> &'static str {
        "eins höher … wär noch was gewesen"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.x, self.stock as f32, self.hat, self.faehrt, self.ende, Self::seite(self.stock)]
    }
}

impl Treppe {
    fn stockwerk(&self, t: &mut Tafel, stock: i32, y: f32) {
        let links = Self::seite(stock) < 0.0;
        let name = if stock == 0 { "treppe_unten" } else { "treppe_halle" };
        t.stueck(name, 1, 0, Vector2::new(240.0, 270.0 + y), links, Color::WHITE);
        // Die Stufen laufen nach unten.
        let mut x = TREPPE.0 - self.band.rem_euclid(16.0) + 16.0;
        while x < TREPPE.1 {
            let hell = ((x - TREPPE.0) / 14.0).clamp(0.0, 1.0) * ((TREPPE.1 - x) / 14.0).clamp(0.0, 1.0);
            let h = hoehe(x);
            let kante = Self::quer(x, stock) - if links { 16.0 } else { 0.0 };
            t.kasten(kante, y + h - 8.0, 16.0, 2.0, Color::from_rgba(0.72, 0.8, 0.8, hell));
            t.kasten(kante, y + h - 6.0, 16.0, 9.0, Color::from_rgba(0.24, 0.31, 0.34, hell));
            x += 16.0;
        }
        let (bild, an) = if stock < self.stock || self.faehrt > 0.0 {
            (true, 0.0)
        } else if stock == self.stock {
            (self.hat > FREUT, 1.0 - sanft(0.4, FREUT, self.hat))
        } else {
            (false, 0.8)
        };
        let ort = Vector2::new(Self::quer(DING, stock), y + OBEN - 22.0);
        t.schein(
            ort - Vector2::new(0.0, 10.0),
            58.0 + 6.0 * (self.zeit * 2.0).sin(),
            Color::from_rgba(1.0, 0.9, 0.55, 0.8 * an),
        );
        t.stueck("dinge_grau", 8, stock.rem_euclid(8), ort, false, Color::WHITE);
        if !bild {
            t.stueck("dinge", 8, stock.rem_euclid(8), ort, false, weiss(an.min(1.0).max(0.0)));
        }
    }

    /// Das Geländer ist vor ihm.
    fn vorn(&self, t: &mut Tafel, stock: i32, y: f32) {
        t.stueck("treppe_vorn", 1, 0, Vector2::new(240.0, 270.0 + y), Self::seite(stock) < 0.0, Color::WHITE);
    }
}
