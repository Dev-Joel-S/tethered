//! Bild, das sich ohne Pause dreht oder leicht pendelt, um seinen Ursprung.

use std::f32::consts::TAU;

use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::hilfe::wurf;
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Bewegt {
    /// Drehung in Bogenmaß je Sekunde.
    #[export]
    pub drehung: f32,
    /// Ausschlag des Pendelns in Bogenmaß, um die Lage herum, die in der Szene eingestellt ist.
    #[export]
    pub pendel: f32,
    /// Schwingungen je Sekunde.
    #[export]
    #[init(val = 0.3)]
    pub takt: f32,

    #[export_group(name = "Ton")]
    #[export]
    pub ton: GString,
    /// Nach so viel Drehung klingt er wieder.
    #[export]
    #[init(val = 1.05)]
    pub ton_alle: f32,
    #[export]
    #[init(val = -26.0)]
    pub ton_db: f32,
    #[export]
    #[init(val = 170.0)]
    pub reichweite: f32,

    zeit: f32,
    mitte: f32,
    seit_ton: f32,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Bewegt {
    fn ready(&mut self) {
        self.mitte = self.base().get_rotation();
        self.zeit = wurf() * 10.0;
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        if self.drehung == 0.0 {
            let weite = 0.7 + 0.3 * (self.zeit * 0.61).sin();
            let winkel = self.mitte + self.pendel * (TAU * self.takt * self.zeit).sin() * weite;
            self.base_mut().set_rotation(winkel);
            return;
        }
        let winkel = (self.base().get_rotation() + self.drehung * delta).rem_euclid(TAU);
        self.base_mut().set_rotation(winkel);
        self.seit_ton += self.drehung.abs() * delta;
        if !self.ton.is_empty() && self.seit_ton >= self.ton_alle {
            self.seit_ton = 0.0;
            let hier = self.to_gd().upcast();
            klang::spiele_bei(&hier, &self.ton.to_string(), self.ton_db, self.reichweite, 0.05);
        }
    }
}
