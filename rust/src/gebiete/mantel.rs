//! Ein Mantel an der Wäscheleine. Verfängt sich ein Loser darin, richtet er sich auf und geht davon, Richtung Stadt.
//! Das passiert nur einmal. Bild 0 hängt, 1 und 2 richten sich auf, ab 3 geht er. Der Ursprung ist sein Saum.

use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::hilfe::{self, hin_zu, sanft};
use crate::spiel::{klang, spielstand};

const RICHTET: f32 = 2.4;
const GEHT: f32 = 23.0;

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Mantel {
    /// Seit wann hat ihn einer? Vorher hängt er nur da.
    seit: Option<f32>,
    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Mantel {
    fn ready(&mut self) {
        self.base_mut().add_to_group("mantel");
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.base_mut().queue_free();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let Some(seit) = &mut self.seit else {
            return;
        };
        *seit += delta;
        let t = *seit;
        let mut ort = self.base().get_global_position();
        if t < RICHTET {
            let bild = if t < 0.9 {
                0
            } else if t < 1.7 {
                1
            } else {
                2
            };
            ort.y -= 2.0 * delta;
            let mut ich = self.base_mut();
            ich.set_frame(bild);
            ich.set_global_position(ort);
            return;
        }
        let geht = t - RICHTET;
        ort.x += GEHT * sanft(0.0, 1.2, geht) * delta;
        ort.y = hin_zu(ort.y, oben(&self.to_gd(), ort.x) - 3.0, 46.0 * delta);
        let mut ich = self.base_mut();
        ich.set_global_position(ort);
        ich.set_frame(3 + (geht * 3.4) as i32 % 4);
        if t > 45.0 {
            ich.queue_free();
        }
    }
}

/// Die oberste feste Fläche rund um diese Stelle. Darüber geht es weg, auch über Dächer.
pub fn oben<T: Inherits<Node2D>>(knoten: &Gd<T>, x: f32) -> f32 {
    let welt = knoten.upcast_ref::<Node2D>().get_world_2d();
    [-6.0, 4.0, 16.0]
        .iter()
        .filter_map(|d| hilfe::boden_unter(welt.clone(), Vector2::new(x + d, -60.0), 420.0))
        .fold(260.0, f32::min)
}

use godot::obj::Inherits;

#[godot_api]
impl Mantel {
    #[func]
    pub fn haengt(&self) -> bool {
        self.seit.is_none()
    }

    /// Hier hat ihn der Faden.
    pub fn kragen(&self) -> Vector2 {
        self.base().get_global_position() + Vector2::new(0.0, -40.0)
    }

    pub fn greifen(&mut self) {
        self.seit = Some(0.0);
        spielstand::merke(&self.to_gd().upcast(), true);
        klang::spiele_bei(&self.to_gd().upcast(), "loser_greift", -13.0, 420.0, 0.0);
    }
}
