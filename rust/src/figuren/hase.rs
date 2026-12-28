//! Sitzt im Gras. Kommt jemand zu nah, läuft er davon und ist weg.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::figuren::spielkatze::naeherer;
use crate::hilfe;
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Hase {
    #[export]
    #[init(val = 74.0)]
    pub scheu: f32,
    #[export]
    #[init(val = 185.0)]
    pub tempo: f32,

    /// So lange läuft er schon.
    laeuft: Option<f32>,
    richtung: f32,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Hase {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.koerper.bind_mut().zeige("sitzen", 1.0);
        self.koerper.set_flip_h(true);
    }

    fn physics_process(&mut self, delta: f64) {
        let mut ort = self.base().get_global_position();
        let Some(seit) = &mut self.laeuft else {
            let weg = ort.x - naeherer(ort, self.hauptperson.get_global_position()).x;
            if weg.abs() < self.scheu {
                self.richtung = hilfe::vorzeichen(weg);
                self.laeuft = Some(0.0);
                self.koerper.set_flip_h(weg < 0.0);
                self.koerper.bind_mut().zeige("rennen", 1.0);
                klang::spiele_bei(&self.to_gd().upcast(), "schritt_gras", -12.0, 300.0, 0.1);
            }
            return;
        };
        *seit += delta as f32;
        if *seit > 3.5 {
            self.base_mut().queue_free();
            return;
        }
        ort.x += self.richtung * self.tempo * delta as f32;
        let welt = self.base().get_world_2d();
        if let Some(y) = hilfe::boden_unter(welt, Vector2::new(ort.x, ort.y - 30.0), 90.0) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
    }
}

#[godot_api]
impl Hase {
    #[func]
    fn weggelaufen(&self) -> bool {
        self.laeuft.is_some()
    }
}
