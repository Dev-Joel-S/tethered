//! Wand im Vordergrund, die aufgeht wie ein Schnitt, sobald die Hauptperson dahinter ist.

use godot::classes::{CanvasItem, ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{hin_zu, mit_alpha};

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Vorderwand {
    /// Der Raum dahinter, in Weltkoordinaten.
    #[export]
    pub raum: Rect2,
    /// So lange dauert das Aufblenden in Sekunden.
    #[export]
    #[init(val = 0.7)]
    pub dauer: f32,

    /// Verschwindet mit, damit ganz vorn nichts den Blick verstellt.
    #[export]
    pub mit: Option<Gd<CanvasItem>>,

    #[init(val = 1.0)]
    deckung: f32,
    #[init(node = "../../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Vorderwand {
    fn physics_process(&mut self, delta: f64) {
        let mitte = self.hauptperson.get_global_position() - Vector2::new(0.0, 14.0);
        let soll = if self.raum.contains_point(mitte) { 0.0 } else { 1.0 };
        if self.deckung == soll {
            return;
        }
        self.deckung = hin_zu(self.deckung, soll, delta as f32 / self.dauer);
        let farbe = mit_alpha(Color::WHITE, self.deckung);
        self.base_mut().set_self_modulate(farbe);
        if let Some(mit) = &mut self.mit {
            mit.set_modulate(farbe);
        }
    }
}
