//! Hintergrund- oder Vordergrundebene. Silhouetten bekommen ihre Farbe aus der Palette des Gebiets.

use godot::classes::{IParallax2D, Parallax2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::daten::Palette;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Rolle {
    EigeneFarbe,
    Fern,
    #[default]
    Mittel,
    Nah,
    Vordergrund,
    Laub,
}

/// Zeile im Bild, die auf Bodenhöhe liegt.
const BODENZEILE: f32 = 300.0;

#[derive(GodotClass)]
#[class(init, tool, base = Parallax2D)]
pub struct Ebene {
    #[export]
    #[var(set = set_textur)]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    pub rolle: Rolle,
    /// Verschiebt die Ebene waagerecht und senkrecht.
    #[export]
    #[var(set = set_versatz)]
    pub versatz: Vector2,
    #[export]
    #[init(val = 200.0)]
    pub bodenhoehe: f32,
    #[export]
    #[init(val = true)]
    pub wiederholen: bool,

    bild: Option<Gd<Sprite2D>>,

    base: Base<Parallax2D>,
}

#[godot_api]
impl IParallax2D for Ebene {
    fn ready(&mut self) {
        self.aufbauen();
    }
}

#[godot_api]
impl Ebene {
    #[func]
    fn set_textur(&mut self, wert: Option<Gd<Texture2D>>) {
        self.textur = wert;
        self.aufbauen();
    }

    #[func]
    fn set_versatz(&mut self, wert: Vector2) {
        self.versatz = wert;
        self.aufbauen();
    }

    fn aufbauen(&mut self) {
        let Some(textur) = self.textur.clone().filter(|_| self.base().is_inside_tree()) else {
            return;
        };
        let mut bild = match self.bild.clone() {
            Some(bild) => bild,
            None => {
                let mut bild = Sprite2D::new_alloc();
                bild.set_centered(false);
                self.base_mut().add_child(&bild);
                self.bild = Some(bild.clone());
                bild
            }
        };
        bild.set_texture(&textur);
        bild.set_position(Vector2::new(0.0, self.bodenhoehe - BODENZEILE) + self.versatz);
        if self.wiederholen {
            let breit = textur.get_width() as f32;
            let mut ich = self.base_mut();
            ich.set_repeat_size(Vector2::new(breit, 0.0));
            ich.set_repeat_times(1 + (960.0 / breit).ceil() as i32);
        }
    }

    #[func]
    pub fn einfaerben(&mut self, palette: Gd<Palette>) {
        let p = palette.bind();
        let ton = match self.rolle {
            Rolle::EigeneFarbe => return,
            Rolle::Fern => p.fern,
            Rolle::Mittel => p.mittel,
            Rolle::Nah => p.nah,
            Rolle::Vordergrund => p.vordergrund,
            Rolle::Laub => p.laub,
        };
        self.base_mut().set_visible(ton.a > 0.01);
        self.base_mut().set_modulate(ton);
    }
}
