//! Drei Teile, ein kleines Haus. Das Band nimmt es mit, hinten wird es zerlegt, und oben kommen dieselben Teile zurück. Ariely,
//! Kamenica und Prelec (2008) haben Leute Figuren bauen lassen und sie vor ihren Augen wieder auseinandergenommen: Bei
//! gleichem Lohn hörten sie nach 7 statt nach 11 auf. Wer hier eins auf die Fensterbank stellt, statt es fahren zu lassen,
//! behält es, und drüben geht ein Licht an.

use std::collections::VecDeque;

use godot::prelude::*;

use super::tafel::{Tafel, weiss};
use super::{Bild, Eingabe};
use crate::hilfe::sanft;
use crate::spiel::klang;

const BODEN: f32 = 216.0;
const TISCH: f32 = 184.0;
const BANK: f32 = 168.0;
const MULDE: f32 = 167.0;
/// Hier wird gebaut, und hier ist das Band zu Ende.
const PLATZ: f32 = 246.0;
const LUKE: f32 = 412.0;
const PLAETZE: [f32; 3] = [38.0, 68.0, 98.0];
const FARBEN: usize = 4;

#[derive(Clone, Copy, PartialEq)]
enum Ding {
    /// Farbe und welches: Sockel, Wände, Dach.
    Teil(usize, i32),
    Haus(usize),
}

struct Rest {
    farbe: usize,
    teil: i32,
    x: f32,
}

pub struct Band {
    er: f32,
    links: bool,
    laeuft: bool,
    schritt: f32,
    haelt: Option<Ding>,
    /// Was die Rutsche herunterkommt, und wie weit das erste schon ist (1 liegt in der Mulde).
    kommt: VecDeque<(usize, i32)>,
    faellt: f32,
    bau: Option<(usize, i32)>,
    haus: Option<(usize, f32, f32)>,
    kammer: Option<(usize, f32)>,
    oben: Vec<Rest>,
    bank: Vec<usize>,
    naechste: usize,
    zerlegt: i32,
    faul: f32,
    zeit: f32,
    dreht: f32,
    ende: f32,
}

impl Band {
    pub fn neu() -> Self {
        Band {
            er: 206.0,
            links: true,
            laeuft: false,
            schritt: 0.0,
            haelt: None,
            kommt: (0..3).map(|t| (0, t)).collect(),
            faellt: 0.0,
            bau: None,
            haus: None,
            kammer: None,
            oben: Vec::new(),
            bank: Vec::new(),
            naechste: 1,
            zerlegt: 0,
            faul: 0.0,
            zeit: 0.0,
            dreht: 0.0,
            ende: 0.0,
        }
    }

    fn nah(&self, x: f32, weite: f32) -> bool {
        (self.er - x).abs() < weite
    }

    /// Nimmt, was vor ihm liegt, oder legt ab, was er hat.
    fn zugreifen(&mut self) {
        match self.haelt {
            None => {
                if let Some((farbe, x, _)) = self.haus
                    && self.nah(x, 18.0)
                {
                    self.haus = None;
                    self.haelt = Some(Ding::Haus(farbe));
                    klang::spiele("greifen", -20.0, 1.0, 0.05);
                } else if self.nah(MULDE, 20.0) && self.faellt >= 1.0 {
                    if let Some((farbe, teil)) = self.kommt.pop_front() {
                        self.haelt = Some(Ding::Teil(farbe, teil));
                        self.faellt = 0.0;
                        klang::spiele("greifen", -20.0, 1.1, 0.05);
                    }
                }
            }
            Some(Ding::Teil(farbe, teil)) => {
                if !self.nah(PLATZ, 22.0) || self.haus.is_some() {
                    return;
                }
                self.haelt = None;
                klang::spiele("schritt_holz", -15.0, 0.9 + 0.12 * teil as f32, 0.02);
                if teil < 2 {
                    self.bau = Some((farbe, teil));
                } else {
                    self.bau = None;
                    self.haus = Some((farbe, PLATZ, 0.0));
                    klang::spiele("lampe_an", -18.0, 1.1, 0.0);
                }
            }
            Some(Ding::Haus(farbe)) => {
                if self.er < 128.0 && self.bank.len() < PLAETZE.len() {
                    self.bank.push(farbe);
                    self.haelt = None;
                    self.kommt.extend((0..3).map(|t| (self.naechste % FARBEN, t)));
                    self.naechste += 1;
                    klang::spiele("schritt_holz", -14.0, 0.8, 0.0);
                    klang::spiele("gloeckchen", -22.0, 0.9 + 0.15 * self.bank.len() as f32, 0.0);
                } else if self.er > 228.0 && self.haus.is_none() {
                    self.haus = Some((farbe, self.er.min(380.0), 1.0));
                    self.haelt = None;
                    klang::spiele("schritt_holz", -16.0, 0.9, 0.0);
                }
            }
        }
    }

    fn maschine(&mut self, delta: f32) {
        if !self.kommt.is_empty() && self.faellt < 1.0 {
            let vorher = self.faellt;
            self.faellt = (self.faellt + delta / 0.7).min(1.0);
            if vorher < 1.0 && self.faellt == 1.0 {
                klang::spiele("schritt_holz", -22.0, 0.7, 0.05);
            }
        }
        if let Some((farbe, x, seit)) = &mut self.haus {
            *seit += delta;
            if *seit > 1.8 {
                *x += 17.0 * delta;
            }
            if *x > LUKE {
                self.kammer = Some((*farbe, 0.0));
                self.haus = None;
                klang::spiele("klappe", -20.0, 0.7, 0.0);
            }
        }
        if let Some((farbe, seit)) = &mut self.kammer {
            let vorher = *seit;
            *seit += delta;
            // Dach, Wände, Sockel, eins nach dem anderen
            for (k, teil) in [2, 1, 0].into_iter().enumerate() {
                let wann = 1.0 + k as f32 * 0.9;
                if vorher < wann && *seit >= wann {
                    self.oben.push(Rest { farbe: *farbe, teil, x: 440.0 });
                    klang::spiele("schalter", -20.0, 0.8, 0.05);
                }
            }
            if *seit > 3.6 {
                self.kammer = None;
                self.zerlegt += 1;
            }
        }
        for r in &mut self.oben {
            r.x -= 62.0 * delta;
        }
        // Der Sockel ist zuletzt dran, wird aber zuerst gebraucht. Also wartet alles, bis er da ist.
        if self.oben.len() == 3 && self.oben.iter().all(|r| r.x <= MULDE) {
            let farbe = self.oben[0].farbe;
            self.oben.clear();
            self.kommt.extend((0..3).map(|t| (farbe, t)));
        }
        for r in &mut self.oben {
            r.x = r.x.max(MULDE);
        }
    }

    /// Was er als Nächstes tun kann, für den Bot.
    fn wohin(&self) -> f32 {
        match self.haelt {
            Some(Ding::Teil(..)) => PLATZ,
            Some(Ding::Haus(_)) => 80.0,
            None => match self.haus {
                Some((_, x, _)) => x,
                None if self.faellt >= 1.0 => MULDE,
                None => self.er,
            },
        }
    }
}

impl Bild for Band {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.laeuft = false;
        if self.ende > 0.0 {
            self.ende += delta;
            return self.ende > 6.0;
        }
        self.dreht += 17.0 * delta;
        let drueckt = e.quer.abs() > 0.3 || e.hoch;
        self.faul = if drueckt { 0.0 } else { self.faul + delta };
        if e.quer.abs() > 0.3 {
            self.links = e.quer < 0.0;
            self.laeuft = true;
            let vorher = self.schritt;
            self.schritt += delta * 12.0;
            self.er = (self.er + e.quer.signum() * 64.0 * delta).clamp(28.0, 384.0);
            if (vorher / 6.0) as i32 != (self.schritt / 6.0) as i32 {
                klang::spiele("schritt_stein", -27.0, 1.0, 0.08);
            }
        }
        if e.hoch_neu {
            self.zugreifen();
        }
        self.maschine(delta);
        // Zwei hat er behalten. Oder das Band hat dreimal gewonnen und bleibt beim vierten stehen.
        let genug = self.bank.len() >= 2 || (self.zerlegt >= 3 && self.haus.is_some_and(|h| h.2 > 1.7));
        if genug || self.faul > 70.0 {
            self.ende = 0.01;
            klang::spiele("bremse", -24.0, 0.8, 0.0);
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        let fenster = if self.ende > 2.2 && !self.bank.is_empty() { 2 } else { !self.bank.is_empty() as i32 };
        t.bild(&format!("band_fenster{fenster}"), Vector2::new(22.0, 88.0), Color::WHITE);
        t.bild("band_halle", Vector2::ZERO, Color::WHITE);
        // Man sieht, dass die Bänder laufen.
        for i in 0..10 {
            let x = 228.0 + (i as f32 * 18.0 + self.dreht).rem_euclid(170.0);
            t.kasten(x, TISCH + 2.0, 3.0, 1.0, Color::from_rgb(0.45, 0.5, 0.5));
        }
        for i in 0..22 {
            let x = 478.0 - (i as f32 * 22.0 + self.dreht * 3.6).rem_euclid(478.0);
            t.kasten(x, 43.0, 4.0, 1.0, Color::from_rgb(0.5, 0.56, 0.56));
        }
        let teil = |t: &mut Tafel, farbe: usize, bild: i32, x: f32, y: f32| {
            t.stueck(&format!("band_haus{farbe}"), 5, bild, Vector2::new(x, y), false, Color::WHITE);
        };
        for (i, farbe) in self.bank.iter().enumerate() {
            teil(t, *farbe, 4, PLAETZE[i], BANK);
            t.schein(Vector2::new(PLAETZE[i], BANK - 12.0), 30.0, Color::from_rgba(0.98, 0.85, 0.52, 0.35));
        }
        for r in &self.oben {
            teil(t, r.farbe, r.teil, r.x, 40.0);
        }
        if let Some((farbe, stueck)) = self.kommt.front() {
            let y = 128.0 + (TISCH - 128.0) * self.faellt * self.faellt;
            teil(t, *farbe, *stueck, MULDE, y);
        }
        if let Some((farbe, bis)) = self.bau {
            teil(t, farbe, 0, PLATZ, TISCH);
            if bis >= 1 {
                teil(t, farbe, 1, PLATZ, TISCH - 5.0);
            }
        }
        if let Some((farbe, x, seit)) = self.haus {
            let an = seit > 0.5;
            teil(t, farbe, 3 + an as i32, x, TISCH);
            if an {
                t.schein(Vector2::new(x, TISCH - 12.0), 28.0, Color::from_rgba(0.98, 0.85, 0.52, 0.32));
            }
        }
        let mut greifer = 70.0;
        if let Some((farbe, seit)) = self.kammer {
            let teile = 3 - ((seit - 0.1) / 0.9).floor().clamp(0.0, 3.0) as i32;
            if teile == 3 {
                teil(t, farbe, 3, 440.0, TISCH);
            } else {
                if teile >= 1 {
                    teil(t, farbe, 0, 440.0, TISCH);
                }
                if teile >= 2 {
                    teil(t, farbe, 1, 440.0, TISCH - 5.0);
                }
            }
            greifer += 36.0 * (1.0 - ((seit * 2.2).fract() * 2.0 - 1.0).abs());
        }
        t.stueck("band_greifer", 1, 0, Vector2::new(440.0, 52.0 + greifer), false, Color::WHITE);
        let was = if self.laeuft { "laufen" } else { "stehen" };
        let bild = if self.laeuft { self.schritt } else { self.zeit * 4.0 };
        t.er(was, bild as i32, Vector2::new(self.er, BODEN), self.links, Color::WHITE);
        let vorn = if self.links { -9.0 } else { 9.0 };
        match self.haelt {
            Some(Ding::Teil(farbe, stueck)) => teil(t, farbe, stueck, self.er + vorn, BODEN - 11.0),
            Some(Ding::Haus(farbe)) => teil(t, farbe, 4, self.er + vorn, BODEN - 9.0),
            None => {}
        }
        // Zum Schluss kommt der Morgen durchs Fenster.
        let hell = sanft(1.5, 5.0, self.ende) * !self.bank.is_empty() as i32 as f32;
        t.schein(Vector2::new(70.0, 130.0), 210.0, Color::from_rgba(1.0, 0.87, 0.56, 0.5 * hell));
        t.kasten(0.0, 0.0, 480.0, 270.0, weiss(0.06 * hell));
    }

    fn danach(&self) -> &'static str {
        if self.bank.is_empty() { "hab ich das nicht … schon mal gebaut" } else { "eins … hab ich behalten" }
    }

    fn stand(&self) -> Vec<f32> {
        let hin = self.wohin();
        let greift = self.haelt.is_some() || self.haus.is_some() || self.faellt >= 1.0;
        vec![self.er, hin, greift as i32 as f32, self.bank.len() as f32, self.zerlegt as f32, self.ende]
    }
}
