//! Leiter. Mit Hochziehen klettert die Hauptperson hinauf, mit Ducken hinunter. Der Ursprung ist ihr Fuß.

use godot::classes::{Engine, Texture2D};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, tool, base = Node2D)]
pub struct Leiter {
    #[export]
    #[var(set = set_hoehe)]
    #[init(val = 80.0)]
    pub hoehe: f32,
    /// Auf dieser Seite geht es oben weiter, 1 rechts und -1 links.
    #[export]
    #[init(val = 1.0)]
    pub richtung: f32,
    /// Eine Sprosse mit ihrem Stück Holm.
    #[export]
    pub textur: Option<Gd<Texture2D>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Leiter {
    fn ready(&mut self) {
        if !Engine::singleton().is_editor_hint() {
            self.base_mut().add_to_group("leiter");
        }
    }

    fn draw(&mut self) {
        let Some(textur) = self.textur.clone() else {
            return;
        };
        let (b, h) = (textur.get_width() as f32, textur.get_height() as f32);
        let mut y = 0.0;
        while y < self.hoehe {
            y += h;
            self.base_mut().draw_texture(&textur, Vector2::new(-(b / 2.0).floor(), -y));
        }
    }
}

#[godot_api]
impl Leiter {
    #[func]
    fn set_hoehe(&mut self, wert: f32) {
        self.hoehe = wert;
        self.base_mut().queue_redraw();
    }

    /// Höhe der Kante, an der sie endet (y in der Welt).
    #[func]
    pub fn oben(&self) -> f32 {
        self.base().get_global_position().y - self.hoehe
    }
}
