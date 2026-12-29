//! Sein Zimmer, aus dem Kopf. Jedes Mal, wenn das Licht angeht, steht etwas anders da, und was er richtigstellt, stellt er auch
//! nur so hin, wie er es zuletzt im Kopf hatte. Bridge und Paller (2012) haben gemessen, dass man sich beim dritten Mal nicht
//! mehr an den Ort erinnert, sondern an das letzte Erinnern. Am Ende ist kein Stück mehr das von vorhin, und es ist trotzdem
//! sein Zimmer.

use godot::prelude::*;

use super::tafel::Tafel;
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, sanft};
use crate::spiel::klang;

const BODEN: f32 = 224.0;
const RUNDEN: usize = 6;
/// Name, linke obere Ecke, Mitte.
const PLAETZE: [(&str, f32, f32, f32); 6] = [
    ("fenster", 176.0, 74.0, 208.0),
    ("bild", 270.0, 74.0, 290.0),
    ("bett", 62.0, 160.0, 110.0),
    ("tisch", 222.0, 162.0, 253.0),
    ("stuhl", 300.0, 156.0, 317.0),
    ("ecke", 366.0, 128.0, 384.0),
];
/// Was in welcher Runde nicht mehr stimmt.
const FOLGE: [usize; RUNDEN] = [3, 1, 4, 0, 5, 2];

#[derive(Clone, Copy, PartialEq)]
enum Licht {
    An,
    Aus,
    /// Für einen Augenblick steht alles wieder da wie am Anfang.
    Damals,
    Jetzt,
}

pub struct Zimmer {
    er: f32,
    links: bool,
    laeuft: bool,
    schritt: f32,
    /// Welche von vier Fassungen gerade dasteht. Null ist die von vorhin.
    fassung: [i32; 6],
    runde: usize,
    licht: Licht,
    hell: f32,
    seit: f32,
    geirrt: i32,
    getroffen: i32,
    flackert: f32,
    zeit: f32,
}

impl Zimmer {
    pub fn neu() -> Self {
        Zimmer {
            er: 168.0,
            links: false,
            laeuft: false,
            schritt: 0.0,
            fassung: [0; 6],
            runde: 0,
            licht: Licht::An,
            hell: 1.0,
            seit: 0.0,
            geirrt: 0,
            getroffen: 0,
            flackert: 0.0,
            zeit: 0.0,
        }
    }

    fn schalte(&mut self, licht: Licht) {
        self.licht = licht;
        self.seit = 0.0;
        klang::spiele("schalter", -15.0, if licht == Licht::Aus { 0.85 } else { 1.1 }, 0.02);
    }

    /// Die nächste Fassung, aber nie wieder die von vorhin.
    fn veraendere(&mut self, platz: usize) {
        self.fassung[platz] = self.fassung[platz] % 3 + 1;
    }

    fn zugreifen(&mut self) {
        // Vor der ersten Runde ist noch nichts verkehrt.
        if self.runde == 0 {
            return;
        }
        let weit = |i: usize| (self.er - PLAETZE[i].3).abs();
        let naechster = (0..6).min_by(|a, b| weit(*a).total_cmp(&weit(*b))).unwrap_or(0);
        if weit(naechster) > 26.0 {
            return;
        }
        let gemeint = FOLGE[self.runde - 1];
        // Fenster und Tisch stehen nah beieinander, da zählt das, was gemeint war.
        let platz = if weit(gemeint) < 26.0 { gemeint } else { naechster };
        self.veraendere(platz);
        klang::spiele("schritt_holz", -16.0, 0.8, 0.08);
        if platz == gemeint {
            self.getroffen += 1;
            klang::spiele("gloeckchen", -23.0, 0.9 + 0.06 * self.runde as f32, 0.0);
            self.seit = 100.0;
        } else {
            self.geirrt += 1;
            self.flackert = 0.5;
            if self.geirrt >= 2 {
                self.seit = 100.0;
            }
        }
    }
}

impl Bild for Zimmer {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.seit += delta;
        self.flackert = (self.flackert - delta).max(0.0);
        self.laeuft = false;
        let soll = (self.licht != Licht::Aus) as i32 as f32;
        self.hell = hin_zu(self.hell, soll, delta / 0.12);
        if matches!(self.licht, Licht::An | Licht::Aus) && e.quer.abs() > 0.3 {
            self.links = e.quer < 0.0;
            self.laeuft = true;
            let vorher = self.schritt;
            self.schritt += delta * 12.0;
            self.er = (self.er + e.quer.signum() * 66.0 * delta).clamp(64.0, 416.0);
            if (vorher / 6.0) as i32 != (self.schritt / 6.0) as i32 {
                klang::spiele("schritt_holz", -25.0, 1.0, 0.08);
            }
        }
        match self.licht {
            Licht::An => {
                // Beim ersten Mal darf er sich in Ruhe umsehen.
                let lange = if self.runde == 0 { 6.0 } else { 13.0 };
                if self.seit < lange && e.hoch_neu {
                    self.zugreifen();
                }
                if self.seit >= 100.6 || (self.seit > lange && self.seit < 100.0) {
                    self.schalte(Licht::Aus);
                }
            }
            Licht::Aus => {
                if self.seit > 1.0 {
                    if self.runde == RUNDEN {
                        self.schalte(Licht::Damals);
                    } else {
                        self.veraendere(FOLGE[self.runde]);
                        self.runde += 1;
                        self.geirrt = 0;
                        self.schalte(Licht::An);
                    }
                }
            }
            Licht::Damals => {
                if self.seit > 2.0 {
                    self.schalte(Licht::Jetzt);
                }
            }
            Licht::Jetzt => return self.seit > 3.4,
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("zimmer_wand", Vector2::ZERO, Color::WHITE);
        for (i, (name, x, y, _)) in PLAETZE.iter().enumerate() {
            let bild = if self.licht == Licht::Damals { 0 } else { self.fassung[i] };
            let breit = [64.0, 40.0, 96.0, 62.0, 34.0, 36.0][i];
            let hoch = [74.0, 40.0, 52.0, 50.0, 56.0, 84.0][i];
            t.stueck(&format!("zimmer_{name}"), 4, bild, Vector2::new(x + breit / 2.0, y + hoch), false, Color::WHITE);
        }
        let was = if self.laeuft { "laufen" } else { "stehen" };
        let bild = if self.laeuft { self.schritt } else { self.zeit * 4.0 };
        t.er(was, bild as i32, Vector2::new(self.er, BODEN), self.links, Color::WHITE);
        let zuckt = self.flackert > 0.0 && (self.flackert * 13.0).fract() > 0.5;
        let hell = self.hell * if zuckt { 0.45 } else { 1.0 };
        t.schein(Vector2::new(240.0, 120.0), 230.0, Color::from_rgba(1.0, 0.86, 0.56, 0.16 * hell));
        if self.licht == Licht::Damals {
            // Wie auf einem alten Foto
            let a = 0.3 * sanft(0.0, 0.3, self.seit);
            t.kasten(50.0, 34.0, 380.0, 196.0, Color::from_rgba(0.93, 0.82, 0.58, a));
        }
        t.kasten(44.0, 28.0, 392.0, 208.0, Color::from_rgba(0.03, 0.04, 0.06, 0.95 * (1.0 - hell)));
    }

    fn danach(&self) -> &'static str {
        "stand das … schon immer so"
    }

    fn stand(&self) -> Vec<f32> {
        let hin = if self.runde == 0 { self.er } else { PLAETZE[FOLGE[self.runde - 1]].3 };
        let darf = self.runde > 0 && self.licht == Licht::An && self.seit < 13.0;
        let anders = self.fassung.iter().filter(|f| **f != 0).count();
        vec![self.er, hin, darf as i32 as f32, self.runde as f32, self.getroffen as f32, anders as f32]
    }
}
