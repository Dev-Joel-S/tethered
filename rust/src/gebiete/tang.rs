//! Tang und Seegras. Es wiegt sich im Wasser und weicht zur Seite, wenn er hindurchschwimmt.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, hin_zu};

struct Halm {
    x: f32,
    hoch: f32,
    phase: f32,
    ton: f32,
    /// Wie weit er gerade zur Seite gedrückt wird.
    schub: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Tang {
    #[export]
    #[init(val = 9)]
    pub anzahl: i32,
    #[export]
    #[init(val = 60.0)]
    pub breite: f32,
    #[export]
    #[init(val = 48.0)]
    pub hoehe: f32,
    #[export]
    #[init(val = Color::from_rgb(0.3, 0.56, 0.42))]
    pub farbe: Color,

    halme: Vec<Halm>,
    zeit: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Tang {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let ort = self.base().get_global_position().x;
        let wuerfel =
            |i: i32, k: f32| ((i as f32 * 12.9898 + ort * 0.7 + k * 78.233).sin() * 43758.547).rem_euclid(1.0);
        self.halme = (0..self.anzahl)
            .map(|i| Halm {
                x: ((i as f32 + wuerfel(i, 1.0)) / self.anzahl as f32 - 0.5) * self.breite,
                hoch: self.hoehe * (0.45 + 0.55 * wuerfel(i, 2.0)),
                phase: wuerfel(i, 3.0) * 6.3,
                ton: 0.78 + 0.44 * wuerfel(i, 4.0),
                schub: 0.0,
            })
            .collect();
    }

    fn process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let er = self.hauptperson.get_global_position() - self.base().get_global_position();
        if er.x.abs() > 330.0 + self.breite {
            return;
        }
        let v = self.hauptperson.get_velocity().x;
        for h in &mut self.halme {
            let nah = (er.x - h.x).abs() < 15.0 && er.y > -h.hoch && er.y < 26.0;
            let ziel = if nah { (v * 0.16).clamp(-11.0, 11.0) } else { 0.0 };
            h.schub = hin_zu(h.schub, ziel, delta * if nah { 70.0 } else { 9.0 });
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let zeit = self.zeit;
        let farbe = self.farbe;
        let mut linien: Vec<(Vector2, Vector2, Color, f32)> = Vec::new();
        for h in &self.halme {
            let glieder = (h.hoch / 7.0).ceil().max(2.0) as i32;
            let bei = |i: i32| {
                let t = i as f32 / glieder as f32;
                let x = h.x + ((zeit * 0.9 + h.phase - t * 2.6).sin() * 5.0 + h.schub) * t * t.sqrt();
                Vector2::new(x.round(), -(h.hoch * t).round())
            };
            for i in 0..glieder {
                let hell = h.ton * (0.75 + 0.4 * i as f32 / glieder as f32);
                let f = Color::from_rgb(farbe.r * hell, farbe.g * hell, farbe.b * hell);
                let (a, b) = (bei(i), bei(i + 1));
                linien.push((a, b, f, if i < glieder / 2 { 2.0 } else { 1.0 }));
                if i > 0 {
                    let s = if (i + (h.phase * 10.0) as i32) % 2 == 0 { 1.0 } else { -1.0 };
                    linien.push((a, a + Vector2::new(s * 4.0, -3.0), f, 1.0));
                }
            }
        }
        let mut ich = self.base_mut();
        for (a, b, f, dick) in linien {
            ich.draw_line_ex(a, b, f).width(dick).done();
        }
    }
}
