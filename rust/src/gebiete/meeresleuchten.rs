//! Meeresleuchten. Nachts glimmt das Wasser, wo sich darin etwas bewegt: um ihn, um den langen Fisch, um die Schwärme.
//! Wer stillhält, sieht nichts und ist nicht zu sehen.

use godot::prelude::*;

use crate::figuren::fisch::LangerFisch;
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::schwarm::Schwarm;
use crate::hilfe::{self, sanft, zufall};
use crate::spiel::spielstand;

const HAELT: f32 = 2.6;
const HOECHSTENS: usize = 420;

struct Funke {
    ort: Vector2,
    v: Vector2,
    seit: f32,
    haelt: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Meeresleuchten {
    funken: Vec<Funke>,
    /// Eine Spur von Stellen, an denen es gerade hell ist: Ort und Alter.
    spur: Vec<(Vector2, f32)>,
    naechste: f32,
    /// Wie dunkel es ist, 0 bis 1.
    nacht: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Meeresleuchten {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("leuchtet");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let uhr = spielstand::spielstand().bind().uhr;
        self.nacht = sanft(0.08, 0.2, uhr) * (1.0 - sanft(0.56, 0.66, uhr));
        for f in &mut self.funken {
            f.seit += delta;
            f.ort += f.v * delta;
            f.v *= 1.0 - 1.6 * delta;
        }
        self.funken.retain(|f| f.seit < f.haelt);
        for s in &mut self.spur {
            s.1 += delta;
        }
        self.spur.retain(|s| s.1 < HAELT);
        if self.nacht > 0.05 {
            self.wecken(delta);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let nacht = self.nacht;
        let punkte: Vec<(Vector2, f32)> = self
            .funken
            .iter()
            .map(|f| (f.ort.floor(), (1.0 - f.seit / f.haelt) * nacht * (0.7 + 0.3 * (f.seit * 9.0 + f.ort.x).sin())))
            .collect();
        let mut ich = self.base_mut();
        for (ort, hell) in punkte {
            let farbe = Color::from_rgba(0.55, 1.0, 0.9, hell);
            ich.draw_rect(Rect2::new(ort, Vector2::ONE), farbe);
            if hell > 0.55 {
                let hof = Color::from_rgba(0.4, 0.9, 0.95, hell * 0.3);
                ich.draw_rect(Rect2::new(ort - Vector2::ONE, Vector2::new(3.0, 3.0)), hof);
            }
        }
    }
}

#[godot_api]
impl Meeresleuchten {
    /// Für das Dunkel im Bild: wo es hell ist, wie weit und wie stark.
    #[func]
    fn lampen(&self) -> PackedVector4Array {
        self.spur
            .iter()
            .map(|(ort, seit)| {
                let t = 1.0 - seit / HAELT;
                Vector4::new(ort.x, ort.y, 26.0 + 40.0 * t, 0.62 * t * self.nacht)
            })
            .collect()
    }

    #[func]
    pub fn wie_viele(&self) -> i32 {
        self.funken.len() as i32
    }

    fn wecken(&mut self, delta: f32) {
        let er = self.hauptperson.get_global_position() - Vector2::new(0.0, 13.0);
        let v = self.hauptperson.get_velocity();
        let schwimmt = self.hauptperson.bind().zustand == Zustand::Schwimmt;
        let mut wo: Vec<(Vector2, Vector2, f32)> = Vec::new();
        if schwimmt && v.length() > 14.0 {
            wo.push((er, v, 46.0));
        }
        let baum = self.base().get_tree();
        for f in baum.get_nodes_in_group("jagt").iter_shared() {
            if let Ok(f) = f.try_cast::<LangerFisch>() {
                let kopf = f.bind().wo_ist_er();
                if (kopf - er).length() < 420.0 {
                    wo.push((kopf, Vector2::ZERO, 60.0));
                }
            }
        }
        for s in baum.get_nodes_in_group("schwarm").iter_shared() {
            if let Ok(s) = s.try_cast::<Schwarm>() {
                let mitte = s.bind().mitte();
                if (mitte - er).length() < 380.0 {
                    wo.push((mitte + Vector2::new(zufall(-46.0, 46.0), zufall(-26.0, 26.0)), Vector2::ZERO, 11.0));
                }
            }
        }
        for (ort, v, viele) in &wo {
            if zufall(0.0, 1.0) < viele * delta && self.funken.len() < HOECHSTENS {
                self.funken.push(Funke {
                    ort: *ort + Vector2::new(zufall(-9.0, 9.0), zufall(-10.0, 10.0)),
                    v: *v * -0.12 + Vector2::new(zufall(-7.0, 7.0), zufall(-7.0, 5.0)),
                    seit: 0.0,
                    haelt: zufall(0.9, HAELT),
                });
            }
        }
        self.naechste -= delta;
        if self.naechste <= 0.0 {
            self.naechste = 0.55;
            if let Some((ort, _, _)) = wo.first() {
                self.spur.push((*ort, 0.0));
            }
        }
    }
}
