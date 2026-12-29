//! Eine Strömung. Wer darin schwimmt, den nimmt sie mit. Dagegen kommt man nicht an, aber unten läuft sie oft anders
//! herum als oben.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu, zufall};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Stroemung {
    /// Die linke obere Ecke ist der Ort des Knotens.
    #[export]
    #[init(val = Vector2::new(200.0, 60.0))]
    pub groesse: Vector2,
    /// Bildpunkte je Sekunde, minus geht nach links.
    #[export]
    #[init(val = -90.0)]
    pub kraft: f32,

    /// Was dieser Knoten gerade zu `stroemt` beiträgt.
    gibt: f32,
    striche: Vec<Vector3>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Stroemung {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let g = self.groesse;
        let zahl = (g.x * g.y / 900.0) as usize;
        self.striche = (0..zahl).map(|_| Vector3::new(zufall(0.0, g.x), zufall(4.0, g.y), zufall(0.6, 1.25))).collect();
        self.base_mut().add_to_group("stroemung");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let ort = self.hauptperson.get_global_position() - Vector2::new(0.0, 12.0) - self.base().get_global_position();
        let drin = Rect2::new(Vector2::ZERO, self.groesse).contains_point(ort);
        let schwimmt = self.hauptperson.bind().zustand == Zustand::Schwimmt;
        let ziel = if drin && schwimmt { self.kraft } else { 0.0 };
        if self.gibt != ziel {
            let neu = hin_zu(self.gibt, ziel, 260.0 * delta);
            self.hauptperson.bind_mut().stroemt += neu - self.gibt;
            self.gibt = neu;
        }
        if (ort.x - self.groesse.x / 2.0).abs() > self.groesse.x / 2.0 + 320.0 {
            return;
        }
        let g = self.groesse;
        for s in &mut self.striche {
            s.x += self.kraft * s.z * delta;
            if s.x < 0.0 || s.x > g.x {
                s.x = s.x.rem_euclid(g.x);
                s.y = zufall(4.0, g.y);
            }
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let g = self.groesse;
        let lang = self.kraft * 0.17;
        let striche: Vec<(Vector2, Vector2, f32)> = self
            .striche
            .iter()
            .map(|s| {
                let rand = (s.x.min(g.x - s.x) / 40.0).clamp(0.0, 1.0);
                let bis = (s.x - lang * s.z).clamp(0.0, g.x);
                (Vector2::new(s.x.round(), s.y.round()), Vector2::new(bis.round(), s.y.round()), rand * 0.42 * s.z)
            })
            .collect();
        for (a, b, deckt) in striche {
            self.base_mut().draw_line(a, b, Color::from_rgba(0.9, 1.0, 0.97, deckt));
        }
    }
}
