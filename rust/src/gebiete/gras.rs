//! Hohes Gras. Es folgt dem Boden, wiegt sich im Wind und teilt sich vor der Hauptperson. Das Biegen macht der Shader
//! gebiete/shader/halm.gdshader, hier entsteht nur der Streifen.

use godot::classes::{Shader, ShaderMaterial, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::spielkatze;
use crate::gebiete::boden::Boden;
use crate::gebiete::wind::wind;
use crate::hilfe;

/// Breiter wird kein Stück am Boden entlang.
const STUECK: i32 = 96;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gras {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// Von hier bis dort wächst es (x in der Welt).
    #[export]
    pub von: f32,
    #[export]
    pub bis: f32,
    /// So tief steckt es im Boden.
    #[export]
    #[init(val = 2.0)]
    pub tiefer: f32,
    /// Weicht es der Hauptperson aus? Hinter ihr nicht nötig.
    #[export]
    #[init(val = true)]
    pub weicht: bool,

    /// Ziel im Bild und Ausschnitt der Textur.
    stuecke: Vec<(Rect2, Rect2)>,
    material: Option<Gd<ShaderMaterial>>,
    /// Bewegt er sich gerade darin? Das Gras richtet sich langsam wieder auf.
    druck: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gras {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&load::<Shader>("res://gebiete/shader/halm.gdshader"));
        self.base_mut().set_material(&material);
        self.material = Some(material);
        self.auslegen();
    }

    fn physics_process(&mut self, delta: f64) {
        let er = self.hauptperson.get_global_position();
        if er.x < self.von - 400.0 || er.x > self.bis + 400.0 {
            return;
        }
        let laeuft = self.weicht && self.hauptperson.is_on_floor();
        self.druck = hilfe::hin_zu(self.druck, if laeuft { 1.0 } else { 0.25 }, 5.0 * delta as f32);
        let w = wind();
        if let Some(m) = &mut self.material {
            m.set_shader_parameter("ruhig", &w.ruhig.to_variant());
            m.set_shader_parameter("boe", &w.boe.to_variant());
            m.set_shader_parameter("front", &w.front.to_variant());
            m.set_shader_parameter("er", &er.x.to_variant());
            let (sie, ihr_druck) = spielkatze::druck();
            m.set_shader_parameter("sie", &sie.to_variant());
            m.set_shader_parameter("ihr_druck", &(if self.weicht { ihr_druck } else { 0.0 }).to_variant());
            m.set_shader_parameter("druck", &(if self.weicht { self.druck } else { 0.0 }).to_variant());
        }
    }

    fn draw(&mut self) {
        let Some(textur) = self.textur.clone() else {
            return;
        };
        for (ziel, teil) in self.stuecke.clone() {
            self.base_mut().draw_texture_rect_region(&textur, ziel, teil);
        }
    }
}

impl Gras {
    /// Gleich hohe Spalten nebeneinander werden ein Stück. So bleibt jeder Halm genau im Pixelraster.
    fn auslegen(&mut self) {
        let Some(textur) = &self.textur else {
            return;
        };
        let (breit, hoch) = (textur.get_width(), textur.get_height() as f32);
        let geschwister = self.base().get_parent().map(|p| p.get_children()).unwrap_or_default();
        let boeden: Vec<Gd<Boden>> = geschwister.iter_shared().filter_map(|k| k.try_cast().ok()).collect();
        let hoehe = |x: i32| boeden.iter().find_map(|b| b.bind().hoehe_bei(x as f32 + 0.5)).map(|y| y.round());
        let hier = self.base().get_global_position();
        let (mut x, bis) = (self.von as i32, self.bis as i32);
        while x < bis {
            let start = x;
            let y = hoehe(x);
            while x < bis && x - start < STUECK && hoehe(x) == y && (x == start || x.rem_euclid(breit) != 0) {
                x += 1;
            }
            if let Some(y) = y {
                let b = (x - start) as f32;
                let ecke = Vector2::new(start as f32, y - hoch + self.tiefer) - hier;
                let teil = Rect2::from_components(start.rem_euclid(breit) as f32, 0.0, b, hoch);
                self.stuecke.push((Rect2::new(ecke, Vector2::new(b, hoch)), teil));
            }
        }
        self.base_mut().queue_redraw();
    }
}
