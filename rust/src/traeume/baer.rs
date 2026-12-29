//! Der Bär aus Kleists Marionettentheater, angebunden auf dem Hof. Er pariert jeden ernsten Stoß, und auf Finten geht er gar
//! nicht erst ein. Wer kurz drückt, täuscht nur an. Wer drückt und hält, meint es ernst.

use godot::prelude::*;

use super::tafel::Tafel;
use super::{Bild, Eingabe};
use crate::hilfe::{hin_zu, lerp};
use crate::spiel::klang;

const BODEN: f32 = 218.0;
const BAER: f32 = 338.0;
/// Erst nach dieser Zeit steht fest, dass er es ernst meint. Der Bär weiß es im selben Augenblick.
const ERNST: f32 = 0.16;
const STOSS: f32 = 0.52;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stoss {
    Hoch,
    Tief,
}

pub struct Baer {
    x: f32,
    v: f32,
    schritt: f32,
    links: bool,
    stoss: Option<(Stoss, f32, bool)>,
    /// Wohin die Tatze gerade zeigt und wie lange noch.
    tatze: Option<(Stoss, f32)>,
    pariert: i32,
    finten: i32,
    ruhe: f32,
    sitzt: f32,
    zeit: f32,
    funke: f32,
    /// So weit ist die Klinge gesenkt.
    gesenkt: f32,
}

impl Baer {
    pub fn neu() -> Self {
        Baer {
            x: 176.0,
            v: 0.0,
            schritt: 0.0,
            links: false,
            stoss: None,
            tatze: None,
            pariert: 0,
            finten: 0,
            ruhe: 0.0,
            sitzt: 0.0,
            zeit: 0.0,
            funke: 0.0,
            gesenkt: 0.0,
        }
    }

    fn fechten(&mut self, delta: f32, e: Eingabe) {
        if self.stoss.is_none() {
            let neu = if e.hoch_neu {
                Some(Stoss::Hoch)
            } else if e.runter_neu {
                Some(Stoss::Tief)
            } else {
                None
            };
            if let Some(s) = neu {
                self.stoss = Some((s, 0.0, false));
                self.ruhe = 0.0;
                klang::spiele("schritt_erde", -20.0, 1.2, 0.1);
            }
        }
        let Some((was, seit, ernst)) = &mut self.stoss else {
            return;
        };
        let vorher = *seit;
        *seit += delta;
        let haelt = match was {
            Stoss::Hoch => e.hoch,
            Stoss::Tief => e.runter,
        };
        if vorher < ERNST && !haelt {
            // Eine Finte. Er rührt sich nicht.
            self.finten += 1;
            self.stoss = None;
            return;
        }
        if vorher < ERNST && *seit >= ERNST {
            *ernst = true;
            // Nur wer nah genug steht, muss pariert werden.
            if self.x > 214.0 {
                self.tatze = Some((*was, 0.62));
            }
        }
        if *ernst && vorher < 0.26 && *seit >= 0.26 && self.x > 214.0 {
            self.pariert += 1;
            self.funke = 0.16;
            self.v = -70.0;
            klang::spiele("klinge", -13.0, 1.0, 0.08);
        }
        if *seit > STOSS {
            self.stoss = None;
        }
    }
}

impl Bild for Baer {
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool {
        self.zeit += delta;
        self.funke -= delta;
        if let Some((_, noch)) = &mut self.tatze {
            *noch -= delta;
            if *noch < 0.0 {
                self.tatze = None;
            }
        }
        self.gesenkt = hin_zu(self.gesenkt, (self.ruhe > 1.6) as i32 as f32, delta / 0.6);
        if self.sitzt > 0.0 {
            self.sitzt += delta;
            self.v = 0.0;
            return self.sitzt > 6.5;
        }
        let quer = if self.stoss.is_some() || e.quer.abs() < 0.3 { 0.0 } else { e.quer.signum() };
        self.v = hin_zu(self.v, quer * 44.0, 260.0 * delta);
        self.x = (self.x + self.v * delta).clamp(40.0, 248.0);
        self.schritt += self.v.abs() * delta;
        self.fechten(delta, e);
        self.ruhe = if e.still() { self.ruhe + delta } else { 0.0 };
        // Erst wenn er es sein lässt, setzt sich auch der andere.
        let versucht = self.pariert + self.finten;
        if (self.ruhe > 4.0 && versucht >= 4) || self.ruhe > 14.0 || self.zeit > 100.0 {
            self.sitzt = 0.01;
            klang::spiele("knurren", -30.0, 0.8, 0.0);
        }
        false
    }

    fn male(&self, t: &mut Tafel) {
        t.bild("baer_welt", Vector2::ZERO, Color::WHITE);
        t.linie(Vector2::new(BAER + 14.0, 150.0), Vector2::new(402.0, 158.0), Color::from_rgb(0.25, 0.22, 0.18), 1.0);
        let bild = if self.sitzt > 0.7 {
            4
        } else {
            match self.tatze {
                Some((Stoss::Hoch, _)) => 2,
                Some((Stoss::Tief, _)) => 3,
                None => ((self.zeit * 0.4).fract() > 0.5) as i32,
            }
        };
        t.stueck("baer", 5, bild, Vector2::new(BAER, BODEN + 1.0), false, Color::WHITE);
        // Wie weit er gerade ausfällt
        let aus = self.stoss.map_or(0.0, |(_, seit, _)| {
            let vor = (seit / 0.2).min(1.0);
            vor * (1.0 - ((seit - 0.3) / 0.22).clamp(0.0, 1.0))
        });
        let (was, bild) = if self.sitzt > 1.6 {
            if self.sitzt < 2.2 {
                ("hinsetzen", ((self.sitzt - 1.6) * 8.0) as i32)
            } else {
                ("sitzen", (self.zeit * 3.0) as i32)
            }
        } else if aus > 0.25 {
            ("schieben", 6)
        } else if self.v.abs() > 5.0 {
            ("laufen", (self.schritt / 1.9) as i32 * if self.v < 0.0 { -1 } else { 1 })
        } else {
            ("stehen", (self.zeit * 5.0) as i32)
        };
        let x = self.x + aus * 13.0;
        t.er(was, bild, Vector2::new(x, BODEN), self.links, Color::WHITE);
        if self.sitzt < 1.6 {
            let ziel = match self.stoss {
                Some((Stoss::Hoch, ..)) => -26.0,
                Some((Stoss::Tief, ..)) => 12.0,
                None => -9.0,
            };
            let hand = Vector2::new(x + lerp(8.0, 13.0, aus), BODEN - 20.0);
            let mut spitze = hand + Vector2::new(27.0, lerp(-9.0, ziel, aus));
            spitze = spitze.lerp(hand + Vector2::new(13.0, 19.0), self.gesenkt);
            if self.tatze.is_some() && self.funke > -0.2 {
                spitze += Vector2::new(-6.0, -11.0);
            }
            t.linie(hand, spitze, Color::from_rgb(0.86, 0.89, 0.9), 1.0);
            t.kasten(hand.x - 1.0, hand.y - 2.0, 2.0, 4.0, Color::from_rgb(0.79, 0.67, 0.36));
            if self.funke > 0.0 {
                for i in 0..5 {
                    let a = i as f32 * 1.3 + self.zeit * 40.0;
                    let ort = spitze + Vector2::new(a.cos(), a.sin()) * (4.0 + 30.0 * (0.16 - self.funke));
                    t.kasten(ort.x, ort.y, 1.0, 1.0, Color::from_rgb(1.0, 0.95, 0.74));
                }
            }
        } else {
            // Der Degen liegt im Stroh.
            let y = BODEN + 3.0;
            t.linie(Vector2::new(x + 14.0, y), Vector2::new(x + 41.0, y + 2.0), Color::from_rgb(0.8, 0.83, 0.84), 1.0);
        }
    }

    fn danach(&self) -> &'static str {
        "der wusste das … vor mir"
    }

    fn stand(&self) -> Vec<f32> {
        vec![self.pariert as f32, self.finten as f32, self.x, self.sitzt, self.tatze.is_some() as i32 as f32]
    }
}
