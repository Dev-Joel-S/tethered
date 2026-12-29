//! Das Schiff des Theseus, wie Plutarch es erzählt: Eine morsche Planke nach der anderen wird ersetzt, bis keine alte mehr
//! da ist. Ist es noch dasselbe? Hobbes legt die alten Planken wieder zusammen, und dann sind es zwei.

use godot::prelude::*;

use super::tafel::Tafel;
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp, wurf, zufall};
use crate::spiel::klang;

const REIHE: [usize; 7] = [3, 1, 5, 0, 6, 2, 4];
/// Linke obere Ecke des Rumpfs, darin die erste Planke.
const BOOT: Vector2 = Vector2::new(214.0, 160.0);
const ERSTE: f32 = 32.0;
/// Von hier kommt das andere angetrieben.
const DRUEBEN: f32 = -196.0;
const NEBENAN: f32 = 214.0 - 202.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Planke {
    Alt,
    Morsch,
    Neu,
}

/// Eine herausgenommene Planke auf dem Weg ins andere Boot.
struct Treibt {
    platz: usize,
    seit: f32,
}

struct Tropfen {
    ort: Vector2,
    v: Vector2,
    seit: f32,
}

pub struct Boot {
    planken: [Planke; 7],
    /// Wie viele schon morsch waren.
    dran: usize,
    pause: f32,
    x: f32,
    v: f32,
    links: bool,
    schritt: f32,
    arbeitet: f32,
    treibt: Vec<Treibt>,
    drueben: [bool; 7],
    drueben_x: f32,
    wasser: f32,
    tropfen: Vec<Tropfen>,
    zeit: f32,
    fertig: f32,
    im_alten: f32,
    /// So lange hat er nichts mehr getan.
    ruht: f32,
    ende: f32,
}

impl Boot {
    pub fn neu() -> Self {
        Boot {
            planken: [Planke::Alt; 7],
            dran: 0,
            pause: 2.4,
            x: BOOT.x + 60.0,
            v: 0.0,
            links: false,
            schritt: 0.0,
            arbeitet: 0.0,
            treibt: Vec::new(),
            drueben: [false; 7],
            drueben_x: DRUEBEN,
            wasser: 0.0,
            tropfen: Vec::new(),
            zeit: 0.0,
            fertig: 0.0,
            im_alten: 0.0,
            ruht: 0.0,
            ende: 0.0,
        }
    }

    fn mitte(platz: usize) -> f32 {
        BOOT.x + ERSTE + 10.0 + 20.0 * platz as f32
    }

    fn schaukelt(&self, wo: f32) -> f32 {
        ((self.zeit * 0.9 + wo).sin() * 1.6).round()
    }

    fn neue(&self) -> usize {
        self.planken.iter().filter(|p| **p == Planke::Neu).count()
    }

    fn lecken(&mut self, delta: f32) {
        if !self.planken.contains(&Planke::Morsch) && self.arbeitet == 0.0 && self.dran < 7 {
            self.pause -= delta;
            if self.pause < 0.0 {
                self.planken[REIHE[self.dran]] = Planke::Morsch;
                self.dran += 1;
                self.pause = 1.3;
                klang::spiele("holz_splittern", -22.0, 1.3, 0.1);
            }
        }
        let leck = self.planken.iter().position(|p| *p == Planke::Morsch);
        self.wasser = hin_zu(self.wasser, if leck.is_some() { 1.0 } else { 0.0 }, delta / 16.0);
        if let Some(i) = leck
            && wurf() < 26.0 * delta
        {
            let ort = Vector2::new(Self::mitte(i) + zufall(-2.0, 2.0), BOOT.y + 22.0);
            self.tropfen.push(Tropfen { ort, v: Vector2::new(zufall(-14.0, 14.0), zufall(-52.0, -20.0)), seit: 0.0 });
        }
        for t in &mut self.tropfen {
            t.seit += delta;
            t.v.y += 130.0 * delta;
            t.ort += t.v * delta;
        }
        self.tropfen.retain(|t| t.seit < 0.8);
    }

    fn ersetzen(&mut self, delta: f32) {
        if self.arbeitet == 0.0 {
            return;
        }
        self.arbeitet += delta;
        let Some(i) = self.planken.iter().position(|p| *p == Planke::Morsch) else {
            if self.arbeitet > 1.1 {
                self.arbeitet = 0.0;
            }
            return;
        };
        if self.arbeitet > 0.55 {
            self.planken[i] = Planke::Neu;
            self.treibt.push(Treibt { platz: i, seit: 0.0 });
            klang::spiele("schritt_holz", -14.0, 0.8, 0.05);
            klang::spiele("platsch", -22.0, 1.4, 0.1);
        }
    }

    /// Wie weit eine Planke auf dem Weg ist, und wo sie gerade schwimmt.
    fn unterwegs(&self, t: &Treibt) -> Vector2 {
        let k = (t.seit / 4.0).min(1.0);
        let von = Vector2::new(Self::mitte(t.platz), BOOT.y + 12.0);
        let zu = Vector2::new(self.drueben_x.max(-40.0) + ERSTE + 10.0 + 20.0 * t.platz as f32, 150.0);
        let bogen = (k * std::f32::consts::PI).sin() * 26.0 * (1.0 - k);
        Vector2::new(lerp(von.x, zu.x, k), lerp(von.y, zu.y, k) - bogen)
    }
}

impl Bild for Boot {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.lecken(delta);
        self.ersetzen(delta);
        for t in &mut self.treibt {
            t.seit += delta;
        }
        for t in self.treibt.extract_if(.., |t| t.seit > 4.0) {
            self.drueben[t.platz] = true;
        }
        let alle = self.drueben.iter().all(|d| *d);
        // Je mehr davon wieder beisammen ist, desto näher kommt das andere.
        let da = self.drueben.iter().filter(|d| **d).count() as f32 / 7.0;
        let soll = if alle { NEBENAN } else { lerp(DRUEBEN, -128.0, da) };
        self.drueben_x = hin_zu(self.drueben_x, soll, if alle { 20.0 } else { 9.0 } * delta);
        let daneben = alle && self.drueben_x == NEBENAN;
        let frei = self.arbeitet == 0.0 && self.ende == 0.0;
        let quer = if !frei || e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        self.v = hin_zu(self.v, quer * 46.0, 300.0 * delta);
        let links_bis = if daneben { NEBENAN + 40.0 } else { BOOT.x + 26.0 };
        self.x = (self.x + self.v * delta).clamp(links_bis, BOOT.x + 178.0);
        self.schritt += self.v.abs() * delta;
        if quer != 0.0 {
            self.links = quer < 0.0;
        }
        let leck = self.planken.iter().position(|p| *p == Planke::Morsch);
        if frei
            && (e.hoch_neu || e.runter_neu)
            && let Some(i) = leck
            && (Self::mitte(i) - self.x).abs() < 18.0
        {
            self.arbeitet = 0.01;
            klang::spiele("knarren_brett", -16.0, 1.2, 0.05);
        }
        self.ruht = if e.still() { self.ruht + delta } else { 0.0 };
        if daneben {
            self.fertig += delta;
        }
        self.im_alten = if self.x < BOOT.x - 6.0 { self.im_alten + delta } else { 0.0 };
        if self.ende == 0.0 && (self.im_alten > 3.0 || self.fertig > 13.0 || self.ruht > 45.0 || self.zeit > 200.0) {
            self.ende = 0.01;
        }
        if self.ende > 0.0 {
            // Er sitzt in dem einen, das andere treibt weiter.
            self.ende += delta;
        }
        self.ende > 5.0
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("boot_welt", Vector2::ZERO, Color::WHITE);
        let weg = (self.ende * 9.0).max(0.0);
        let im_alten = self.x < BOOT.x - 6.0;
        let (alt_weg, neu_weg) = if im_alten { (0.0, weg) } else { (-weg, 0.0) };
        // Das andere, aus den alten Planken
        let hier = Vector2::new(self.drueben_x + alt_weg, BOOT.y - 2.0 + self.schaukelt(2.0));
        let unser = Vector2::new(BOOT.x + neu_weg, BOOT.y + self.schaukelt(0.0));
        let erste = self.drueben.iter().any(|d| *d);
        if im_alten {
            self.male_ihn(t, hier.y + 20.0);
        }
        if erste {
            t.bild("boot_alt", hier, Color::WHITE);
            for i in (0..7).filter(|i| self.drueben[*i]) {
                let fuss = Vector2::new(hier.x + ERSTE + 10.0 + 20.0 * i as f32, hier.y + 39.0);
                t.stueck("planke", 3, 0, fuss, false, Color::WHITE);
            }
            self.spiegelt(t, hier);
        }
        // Und das, in dem er steht
        let innen = Color::from_rgb(0.2, 0.17, 0.13);
        t.kasten(unser.x + 30.0, unser.y + 8.0, 144.0, 28.0, innen);
        let hoch = (self.wasser * 9.0).round();
        t.kasten(unser.x + 30.0, unser.y + 36.0 - hoch, 144.0, hoch, Color::from_rgb(0.33, 0.52, 0.6));
        if !im_alten {
            self.male_ihn(t, unser.y + 20.0);
        }
        let rumpf = if self.neue() > 3 { "boot_neu" } else { "boot_alt" };
        t.bild(rumpf, unser, Color::WHITE);
        for (i, p) in self.planken.iter().enumerate() {
            let fuss = Vector2::new(unser.x + ERSTE + 10.0 + 20.0 * i as f32, unser.y + 39.0);
            let art = match p {
                Planke::Alt => 0,
                Planke::Morsch => 1,
                Planke::Neu => 2,
            };
            t.stueck("planke", 3, art, fuss, false, Color::WHITE);
        }
        self.spiegelt(t, unser);
        for d in &self.tropfen {
            t.kasten(d.ort.x, d.ort.y, 1.0, 2.0, Color::from_rgb(0.72, 0.87, 0.92));
        }
        for p in &self.treibt {
            let ort = self.unterwegs(p) + Vector2::new(0.0, self.schaukelt(p.platz as f32));
            t.kasten(ort.x - 14.0, ort.y + 24.0, 28.0, 3.0, Color::from_rgb(0.43, 0.39, 0.32));
            t.kasten(ort.x - 14.0, ort.y + 27.0, 28.0, 1.0, Color::from_rgb(0.29, 0.26, 0.21));
        }
    }

    fn danach(&self) -> &'static str {
        if self.im_alten > 0.0 { "bin umgestiegen … ins selbe" } else { "alles neu … und trotzdem. meins" }
    }

    fn stand(&self) -> Vec<f32> {
        let leck = self.planken.iter().position(|p| *p == Planke::Morsch);
        vec![self.neue() as f32, self.x, leck.map_or(-1.0, Self::mitte), self.fertig, self.im_alten, self.ende]
    }
}

impl Boot {
    fn male_ihn(&self, t: &mut Tafel, boden: f32) {
        let (was, bild) = if self.arbeitet > 0.0 {
            ("greifen", (self.arbeitet * 7.0) as i32)
        } else if self.v.abs() > 4.0 {
            ("laufen", (self.schritt / 1.9) as i32)
        } else {
            ("stehen", (self.zeit * 5.0) as i32)
        };
        t.er(was, bild, Vector2::new(self.x, boden), self.links, Color::WHITE);
    }

    /// Unter dem Rumpf ist das Wasser dunkel.
    fn spiegelt(&self, t: &mut Tafel, ort: Vector2) {
        for i in 0..5 {
            let i = i as f32;
            let schmal = 14.0 + i * 9.0 + (self.zeit * 1.4 + i).sin() * 3.0;
            let farbe = Color::from_rgba(0.13, 0.22, 0.3, 0.55 - i * 0.1);
            t.kasten(ort.x + schmal, ort.y + 40.0 + i * 3.0, 204.0 - 2.0 * schmal, 2.0, farbe);
        }
    }
}
