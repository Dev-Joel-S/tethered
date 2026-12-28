//! Weicher Lichtschein, wird zum Bild addiert.

use godot::classes::{Engine, ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::hilfe::{mit_alpha, wurf, zufall};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, tool, base = Sprite2D)]
pub struct Licht {
    #[export]
    #[var(set = set_farbe)]
    #[init(val = Color::from_rgba(0.88, 0.78, 0.4, 0.3))]
    pub farbe: Color,
    /// 0 ruhig, 1 flackert stark.
    #[export(range = (0.0, 1.0))]
    pub flackern: f32,
    /// Fällt ab und zu ganz aus, wie eine sterbende Laterne.
    #[export]
    pub aussetzer: bool,
    /// Blinkt im Takt dieser Sekunden, 0 schaltet das ab.
    #[export]
    pub blinken: f32,
    #[export]
    pub blinkton: GString,

    /// Bis zu dieser Weite hält es Tiere fern, die kein Licht mögen. 0 heißt, es ist dafür zu schwach.
    #[export]
    pub hell: f32,

    zeit: f32,
    aus: f32,
    an: bool,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Licht {
    fn ready(&mut self) {
        self.zeit = wurf() * 50.0;
        let farbe = self.farbe;
        if self.hell > 0.0 {
            self.base_mut().add_to_group("hell");
        }
        let bewegt = self.flackern > 0.0 || self.aussetzer || self.blinken > 0.0;
        let mut ich = self.base_mut();
        ich.set_self_modulate(farbe);
        ich.set_process(bewegt && !Engine::singleton().is_editor_hint());
    }

    fn process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let mut s = 1.0 + self.flackern * (0.24 * (self.zeit * 9.0).sin() + 0.17 * (self.zeit * 23.7 + 1.0).sin());
        if self.aussetzer {
            self.aus -= delta;
            if self.aus < -3.0 && wurf() < delta * 0.6 {
                self.aus = zufall(0.1, 0.9);
            }
            if self.aus > 0.0 {
                s *= if (self.zeit * 11.0).fract() < 0.7 { 0.12 } else { 0.8 };
            }
        }
        if self.blinken > 0.0 {
            let an = self.zeit % self.blinken < self.blinken * 0.5;
            if an != self.an && !self.blinkton.is_empty() {
                let hier = self.to_gd().upcast();
                klang::spiele_bei(&hier, &self.blinkton.to_string(), if an { -20.0 } else { -23.0 }, 240.0, 0.0);
            }
            self.an = an;
            if !an {
                s = 0.0;
            }
        }
        let farbe = mit_alpha(self.farbe, self.farbe.a * s);
        self.base_mut().set_self_modulate(farbe);
    }
}

#[godot_api]
impl Licht {
    /// So weit reicht es gerade. Ist es aus, reicht es nirgendwohin.
    #[func]
    pub fn haelt_ab(&self) -> f32 {
        let an = self.base().is_visible_in_tree() && self.base().get_self_modulate().a > self.farbe.a * 0.35;
        if an { self.hell } else { 0.0 }
    }

    #[func]
    fn set_farbe(&mut self, wert: Color) {
        self.farbe = wert;
        self.base_mut().set_self_modulate(wert);
    }
}
