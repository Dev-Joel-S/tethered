//! Das Brett schwingt langsam aus. Im Vorbeigehen gerät es wieder in Bewegung.

use godot::classes::Sprite2D;
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, vorzeichen};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schaukel {
    #[export]
    #[init(val = 0.16)]
    pub schwung: f32,

    winkel: f32,
    tempo: f32,
    vorher: f32,
    #[init(node = "Brett")]
    brett: OnReady<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schaukel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.winkel = self.schwung;
        self.base_mut().add_to_group("schlagziel");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let weg = (self.hauptperson.get_global_position().x - self.base().get_global_position().x).abs();
        let lauf = self.hauptperson.get_velocity().x;
        if weg < 14.0 && lauf.abs() > 20.0 && self.tempo.abs() < 0.6 {
            self.tempo += lauf.signum() * 1.1;
        }
        self.tempo -= 9.0 * self.winkel.sin() * delta;
        self.tempo *= 1.0 - 0.05 * delta;
        // Ein Rest Bewegung bleibt immer.
        if self.winkel.abs() < 0.02 && self.tempo.abs() < self.schwung * 2.0 {
            self.tempo = vorzeichen(self.tempo) * self.schwung * 3.0;
        }
        self.winkel += self.tempo * delta;
        let gerastet = (self.winkel / 0.03).round() * 0.03;
        self.brett.set_rotation(gerastet);
        if self.vorher < 0.0 && self.tempo >= 0.0 && weg < 260.0 {
            klang::spiele("ast_knarren", -27.0 + 8.0 * (self.winkel.abs() * 3.0).min(1.0), 2.1, 0.05);
        }
        self.vorher = self.tempo;
    }
}

#[godot_api]
impl Schaukel {
    /// Ein Schlag schleudert das Brett herum.
    #[func]
    pub fn umstossen(&mut self, richtung: f32, #[opt(default = 1.0)] wucht: f32) {
        self.tempo += vorzeichen(richtung) * 5.0 * wucht;
        klang::spiele("holz_splittern", -14.0, 1.3, 0.0);
    }
}
