//! Flache Steine im Bach. Jeder klingt anders, wenn er darauftritt. Hört er auf, kommt es von den Bergen noch einmal
//! zurück, leiser und genauso, wie er es gespielt hat. Sonst antwortet hier ja niemand.

use godot::classes::Node2D;
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe;
use crate::spiel::{klang, spielstand};

/// Eine Tonleiter ohne Halbtöne. Da klingt jede Reihenfolge gut.
const TOENE: [f32; 8] = [1.0, 1.125, 1.25, 1.5, 1.6667, 2.0, 2.25, 2.5];
/// Nach so viel Stille kommt es zurück.
const PAUSE: f32 = 1.5;
const LAENGSTENS: usize = 16;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Klangsteine {
    /// Mitte der Oberseite von jedem Stein, in Weltkoordinaten.
    #[export]
    pub steine: PackedVector2Array,

    auf: Option<usize>,
    seit: f32,
    /// Was er gespielt hat: welcher Stein, und wie lange nach dem vorigen.
    lied: Vec<(usize, f32)>,
    echo: Option<(usize, f32)>,
    ringe: Vec<(usize, f32, bool)>,
    /// So oft kam schon etwas zurück.
    #[var]
    pub antworten: i32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Klangsteine {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        for r in &mut self.ringe {
            r.1 += delta;
        }
        let vorher = self.ringe.len();
        self.ringe.retain(|r| r.1 < 1.1);
        if vorher > 0 {
            self.base_mut().queue_redraw();
        }
        let er = self.hauptperson.get_global_position();
        let steht = self.hauptperson.is_on_floor();
        let auf = (0..self.steine.len()).find(|&i| {
            let weg = er - self.steine[i];
            steht && weg.x.abs() < 17.0 && weg.y.abs() < 4.0
        });
        self.seit += delta;
        if auf.is_some() && auf != self.auf {
            let i = auf.unwrap_or(0);
            // Spielt er weiter, hören die Berge erst einmal zu.
            self.echo = None;
            let warten = if self.lied.is_empty() { 0.0 } else { self.seit.min(PAUSE) };
            self.lied.push((i, warten));
            if self.lied.len() > LAENGSTENS {
                self.lied.remove(0);
            }
            self.seit = 0.0;
            self.toenen(i, false);
        }
        if steht || auf.is_some() {
            self.auf = auf;
        }
        self.zurueck(delta);
    }

    fn draw(&mut self) {
        let hier = self.base().get_global_position();
        let ringe = self.ringe.clone();
        for (i, t, echo) in ringe {
            let ort = self.steine[i] - hier;
            let weit = 9.0 + 26.0 * t;
            let a = (1.0 - t / 1.1) * if echo { 0.35 } else { 0.8 };
            for k in [-1.0f32, 1.0] {
                let p = ort + Vector2::new(k * weit, 1.0);
                self.base_mut()
                    .draw_rect(Rect2::new(p.round(), Vector2::new(5.0, 1.0)), Color::from_rgba(0.86, 0.98, 1.0, a));
            }
        }
    }
}

#[godot_api]
impl Klangsteine {
    fn toenen(&mut self, i: usize, echo: bool) {
        let hoch = TOENE[i % TOENE.len()];
        klang::spiele("glas", if echo { -25.0 } else { -13.0 }, hoch * 0.75, 0.0);
        if !echo {
            klang::spiele("gloeckchen", -22.0, hoch * 0.8, 0.0);
        }
        self.ringe.push((i, 0.0, echo));
        self.base_mut().queue_redraw();
    }

    fn zurueck(&mut self, delta: f32) {
        if let Some((n, t)) = self.echo {
            let t = t - delta;
            if t > 0.0 {
                self.echo = Some((n, t));
                return;
            }
            self.toenen(self.lied[n].0, true);
            if n + 1 < self.lied.len() {
                self.echo = Some((n + 1, self.lied[n + 1].1));
            } else {
                self.echo = None;
                self.lied.clear();
                self.antworten += 1;
                if self.antworten == 1 {
                    spielstand::geschafft(&self.to_gd().upcast());
                }
            }
        } else if self.lied.len() > 1 && self.seit > PAUSE {
            self.echo = Some((0, 0.4));
        } else if self.seit > 4.0 {
            self.lied.clear();
        }
    }
}
