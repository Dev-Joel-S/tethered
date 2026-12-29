//! Das Blau ganz hinten unter Wasser, hinter allen Häusern. Es fängt am Wasserspiegel an.

use godot::classes::control::MouseFilter;
use godot::classes::{ColorRect, INode2D, Node2D, Shader, ShaderMaterial};
use godot::prelude::*;

/// Hier steht das Wasser in der versunkenen Stadt.
const SPIEGEL: f32 = 200.0;
const TIEF: f32 = 420.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Wasserwand {
    #[export]
    pub von: f32,
    #[export]
    #[init(val = 1000.0)]
    pub bis: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Wasserwand {
    fn ready(&mut self) {
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&load::<Shader>("res://gebiete/shader/tiefe.gdshader"));
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_position(Vector2::new(self.von, SPIEGEL));
        flaeche.set_size(Vector2::new(self.bis - self.von, TIEF));
        flaeche.set_material(&material);
        flaeche.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&flaeche);
    }
}
