//! Nebelschicht, die mit der Kamera wandert.

use godot::classes::control::MouseFilter;
use godot::classes::{ColorRect, IColorRect, Shader, ShaderMaterial, Texture2D};
use godot::prelude::*;

use crate::daten::Palette;

#[derive(GodotClass)]
#[class(init, base = ColorRect)]
pub struct Nebel {
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.4)]
    pub dichte: f32,
    /// Wie stark der Nebel an der Kamerabewegung vorbeizieht.
    #[export]
    #[init(val = 0.5)]
    pub tiefe: f32,
    #[export]
    #[init(val = 0.008)]
    pub tempo: f32,
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.25)]
    pub beginn: f32,
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.8)]
    pub voll: f32,
    #[export(range = (0.0, 1.0))]
    pub ueberall: f32,
    /// Wie sehr er unterhalb des Bodens wieder verschwindet.
    #[export(range = (0.0, 1.0))]
    pub unten_frei: f32,
    /// Eigene Farbe statt der Nebelfarbe der Palette.
    #[export]
    pub eigene_farbe: bool,

    /// 1 heißt, man sieht nichts mehr von dem, was dahinter ist.
    #[var]
    pub zu: f32,

    #[init(val = OnReady::new(ShaderMaterial::new_gd))]
    material: OnReady<Gd<ShaderMaterial>>,

    base: Base<ColorRect>,
}

#[godot_api]
impl IColorRect for Nebel {
    fn ready(&mut self) {
        let farbe = self.base().get_color();
        let werte = [
            ("tempo", self.tempo),
            ("beginn", self.beginn),
            ("voll", self.voll),
            ("ueberall", self.ueberall),
            ("unten_frei", self.unten_frei),
        ];
        let m = &mut *self.material;
        m.set_shader(&load::<Shader>("res://gebiete/shader/nebel.gdshader"));
        m.set_shader_parameter("rauschen", &load::<Texture2D>("res://assets/grafik/rauschen.png").to_variant());
        for (name, wert) in werte {
            m.set_shader_parameter(name, &wert.to_variant());
        }
        if self.eigene_farbe {
            m.set_shader_parameter("farbe", &farbe.to_variant());
        }
        let m = m.clone();
        {
            let mut ich = self.base_mut();
            ich.set_physics_process_priority(110);
            ich.set_mouse_filter(MouseFilter::IGNORE);
            ich.set_size(Vector2::new(480.0, 270.0));
            ich.set_material(&m);
        }
        self.mitwandern();
    }

    fn physics_process(&mut self, _delta: f64) {
        self.mitwandern();
    }
}

#[godot_api]
impl Nebel {
    #[func]
    pub fn einfaerben(&mut self, palette: Gd<Palette>) {
        if !self.eigene_farbe {
            let farbe = palette.bind().nebel;
            self.material.set_shader_parameter("farbe", &farbe.to_variant());
        }
    }

    fn mitwandern(&mut self) {
        let Some(kamera) = self.base().get_viewport().and_then(|v| v.get_camera_2d()) else {
            return;
        };
        let ecke = kamera.get_global_position() - Vector2::new(240.0, 135.0);
        let zu = self.zu.clamp(0.0, 1.0);
        let dichte = self.dichte + (1.0 - self.dichte) * zu;
        let sichtbar = dichte > 0.01;
        {
            let mut ich = self.base_mut();
            ich.set_global_position(ecke);
            ich.set_visible(sichtbar);
        }
        let tiefe = self.tiefe;
        let ueberall = self.ueberall + (1.0 - self.ueberall) * zu;
        self.material.set_shader_parameter("ueberall", &ueberall.to_variant());
        self.material.set_shader_parameter("dichte", &dichte.to_variant());
        self.material.set_shader_parameter("tiefe", &tiefe.to_variant());
    }
}
