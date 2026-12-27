//! Staub, Asche oder Laub, das durchs Bild treibt. Sehr billig: nur ein paar Punkte.

use std::f32::consts::TAU;

use godot::prelude::*;

use crate::hilfe::{mit_alpha, wurf};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schwebeteilchen {
    #[export]
    #[init(val = 26)]
    pub anzahl: i32,
    #[export]
    #[init(val = Vector2::new(-9.0, 7.0))]
    pub drift: Vector2,
    #[export]
    #[init(val = 6.0)]
    pub schwanken: f32,
    #[export]
    #[init(val = Color::from_rgba(0.85, 0.88, 0.9, 0.4))]
    pub farbe: Color,
    #[export]
    #[init(val = 1.0)]
    pub groesse: f32,

    teilchen: Vec<Teilchen>,
    zeit: f32,

    base: Base<Node2D>,
}

struct Teilchen {
    ort: Vector2,
    phase: f32,
}

#[godot_api]
impl INode2D for Schwebeteilchen {
    fn ready(&mut self) {
        self.base_mut().set_physics_process_priority(110);
        self.teilchen = (0..self.anzahl)
            .map(|_| Teilchen { ort: Vector2::new(wurf() * 500.0, wurf() * 290.0), phase: wurf() * TAU })
            .collect();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        for t in &mut self.teilchen {
            let schwanken = Vector2::new((self.zeit * 0.9 + t.phase).sin() * self.schwanken, 0.0);
            t.ort += (self.drift * (0.5 + t.phase.fract()) + schwanken) * delta;
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(kamera) = self.base().get_viewport().and_then(|v| v.get_camera_2d()) else {
            return;
        };
        let ecke = kamera.get_global_position() - Vector2::new(250.0, 145.0);
        let hier = self.base().get_global_position();
        let hoch = if self.groesse < 2.0 { 1.0 } else { 2.0 };
        let punkte: Vec<(Rect2, Color)> = self
            .teilchen
            .iter()
            .map(|t| {
                let tiefe = 0.6 + 0.8 * (t.phase * 1.7).fract();
                let q = t.ort - ecke * tiefe;
                let ort = ecke + Vector2::new(q.x.rem_euclid(500.0), q.y.rem_euclid(290.0));
                let breit = if tiefe < 1.1 { self.groesse } else { self.groesse + 1.0 };
                let deckung = self.farbe.a * (0.5 + 0.5 * (self.zeit * 0.7 + t.phase).sin());
                (Rect2::new(ort.round() - hier, Vector2::new(breit, hoch)), mit_alpha(self.farbe, deckung))
            })
            .collect();
        let mut ich = self.base_mut();
        for (r, f) in punkte {
            ich.draw_rect(r, f);
        }
    }
}
