//! Holz, das der Reihe nach über den Platz treibt. Meistens kommt es nicht weit, dafür sorgt der lange Fisch.

use godot::classes::Texture2D;
use godot::prelude::*;

use crate::hilfe::zufall;
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Treibholz {
    #[export]
    pub bilder: Array<Gd<Texture2D>>,
    /// So weit kommt es, wenn es niemand holt.
    #[export]
    #[init(val = 800.0)]
    pub weg: f32,
    #[export]
    #[init(val = 13.0)]
    pub tempo: f32,
    /// So lange dauert es, bis das nächste kommt.
    #[export]
    #[init(val = 21.0)]
    pub pause: f32,

    da: bool,
    nass: f32,
    wartet: f32,
    welches: usize,
    start: Vector2,
    zeit: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Treibholz {
    fn ready(&mut self) {
        self.start = self.base().get_global_position();
        self.wartet = 1.0;
        self.base_mut().add_to_group("treibt");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        if !self.da {
            self.wartet -= delta;
            if self.wartet < 0.0 {
                self.da = true;
                self.nass = 0.0;
                self.welches = (self.welches + 1) % self.bilder.len().max(1);
                let start = self.start;
                self.base_mut().set_global_position(start);
            }
            return;
        }
        self.nass += delta;
        let mut ort = self.base().get_global_position();
        ort.x += self.tempo * delta;
        ort.y = self.start.y + (self.zeit * 1.7).sin() * 1.2;
        self.base_mut().set_global_position(ort);
        if (ort.x - self.start.x).abs() > self.weg {
            self.da = false;
            self.wartet = self.pause;
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(bild) = self.bilder.get(self.welches).filter(|_| self.da) else {
            return;
        };
        let ecke = Vector2::new(-(bild.get_width() as f32 / 2.0).floor(), -bild.get_height() as f32 / 2.0).round();
        self.base_mut().draw_texture(&bild, ecke);
    }
}

#[godot_api]
impl Treibholz {
    #[func]
    pub fn wie_nass(&self) -> f32 {
        if self.da { self.nass } else { 0.0 }
    }

    #[func]
    pub fn verschluckt(&mut self) {
        self.da = false;
        self.wartet = self.pause * zufall(0.85, 1.15);
        let ich = self.to_gd().upcast();
        klang::spiele_bei(&ich, "platsch", -4.0, 640.0, 0.08);
        self.base_mut().queue_redraw();
    }
}
