//! Fester Gegenstand mit Bild. Der Ursprung liegt unten in der Mitte.

use godot::classes::{CollisionShape2D, Engine, IStaticBody2D, RectangleShape2D, StaticBody2D, Texture2D};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, tool, base = StaticBody2D)]
pub struct Hindernis {
    #[export]
    #[var(set = set_textur)]
    pub textur: Option<Gd<Texture2D>>,
    /// Feste Rechtecke, gemessen vom Ursprung aus.
    #[export]
    #[var(set = set_formen)]
    pub formen: Array<Rect2>,
    #[export]
    pub einweg: bool,
    #[export]
    #[var(set = set_tonung)]
    #[init(val = Color::WHITE)]
    pub tonung: Color,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Hindernis {
    fn ready(&mut self) {
        let (formen, einweg) = (self.formen.clone(), self.einweg);
        let mut ich = self.base_mut();
        ich.set_collision_layer(1);
        ich.set_collision_mask(0);
        if Engine::singleton().is_editor_hint() {
            return;
        }
        for r in formen.iter_shared() {
            let mut kasten = RectangleShape2D::new_gd();
            kasten.set_size(r.size);
            let mut f = CollisionShape2D::new_alloc();
            f.set_shape(&kasten);
            f.set_position(r.center());
            f.set_one_way_collision(einweg);
            ich.add_child(&f);
        }
    }

    fn draw(&mut self) {
        let (textur, formen, tonung) = (self.textur.clone(), self.formen.clone(), self.tonung);
        let mut ich = self.base_mut();
        if let Some(textur) = textur {
            let ecke = Vector2::new(-(textur.get_width() as f32 / 2.0).floor(), -textur.get_height() as f32);
            ich.draw_texture_ex(&textur, ecke).modulate(tonung).done();
        } else {
            for r in formen.iter_shared() {
                ich.draw_rect(r, Color::from_rgb(0.1, 0.12, 0.15) * tonung);
            }
        }
        if Engine::singleton().is_editor_hint() {
            for r in formen.iter_shared() {
                ich.draw_rect_ex(r, Color::from_rgba(0.3, 0.9, 1.0, 0.5)).filled(false).width(1.0).done();
            }
        }
    }
}

#[godot_api]
impl Hindernis {
    #[func]
    fn set_textur(&mut self, wert: Option<Gd<Texture2D>>) {
        self.textur = wert;
        self.base_mut().queue_redraw();
    }

    #[func]
    fn set_formen(&mut self, wert: Array<Rect2>) {
        self.formen = wert;
        self.base_mut().queue_redraw();
    }

    #[func]
    fn set_tonung(&mut self, wert: Color) {
        self.tonung = wert;
        self.base_mut().queue_redraw();
    }
}
