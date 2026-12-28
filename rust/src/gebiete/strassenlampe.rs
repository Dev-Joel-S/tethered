//! Laterne, die sich ein- und ausschalten lässt. Bild 0 aus, 1 an, 2 kaputt.

use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::gebiete::licht::Licht;
use crate::hilfe::{hin_zu, lade_szene, mit_alpha, zufall};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Strassenlampe {
    /// Mitte der Lampe, vom Fuß aus.
    #[export]
    #[init(val = Vector2::new(0.0, -98.0))]
    pub kopf: Vector2,
    #[export]
    #[init(val = Color::from_rgba(1.0, 0.92, 0.66, 0.4))]
    pub farbe: Color,

    #[var]
    pub an: bool,
    #[var]
    pub kaputt: bool,
    /// Flackert beim Einschalten und wird dann ruhig.
    zeit: f32,
    helligkeit: f32,
    schein: Option<Gd<Licht>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Strassenlampe {
    fn ready(&mut self) {
        let mut schein = lade_szene("res://gebiete/licht.tscn").cast::<Licht>();
        schein.set_position(self.kopf);
        schein.set_scale(Vector2::new(0.55, 0.55));
        schein.bind_mut().farbe = mit_alpha(self.farbe, 0.0);
        let mut ich = self.base_mut();
        ich.add_to_group("lampe");
        ich.add_to_group("schlagziel");
        ich.add_child(&schein);
        drop(ich);
        self.schein = Some(schein);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.an {
            self.zeit += delta;
        }
        let zuckt = self.zeit < 0.7 && (self.zeit * 9.0).fract() > 0.45 + self.zeit * 0.5;
        let ziel = if self.an && !zuckt { 1.0 } else { 0.0 };
        self.helligkeit = hin_zu(self.helligkeit, ziel, delta * 14.0);
        let bild = if self.kaputt { 2 } else { (self.helligkeit > 0.5) as i32 };
        let farbe = mit_alpha(self.farbe, self.farbe.a * self.helligkeit);
        self.base_mut().set_frame(bild);
        if let Some(schein) = &mut self.schein {
            schein.set_self_modulate(farbe);
        }
    }
}

#[godot_api]
impl Strassenlampe {
    #[func]
    pub fn anschalten(&mut self) {
        if !self.an && !self.kaputt {
            self.an = true;
            self.zeit = 0.0;
            klang::spiele_bei(&self.to_gd().upcast(), "lampe_an", -13.0, 420.0, 0.05);
        }
    }

    /// Der Verrückte schlägt dagegen.
    #[func]
    pub fn umstossen(&mut self, _richtung: f32, #[opt(default = 1.0)] _wucht: f32) {
        self.an = false;
        self.kaputt = true;
        klang::spiele("holz_splittern", -9.0, zufall(1.5, 1.7), 0.0);
        klang::spiele("blech", -12.0, zufall(1.2, 1.4), 0.0);
    }

    /// Wie hell sie gerade ist, 0 bis 1.
    #[func]
    pub fn hell(&self) -> f32 {
        self.helligkeit
    }
}
