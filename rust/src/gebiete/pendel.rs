//! Last an einem Kranseil, die hin und her schwingt. Man kann darauf stehen. Der Ursprung ist die Rolle oben.

use godot::classes::{AnimatableBody2D, CollisionShape2D, RectangleShape2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Pendel {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    #[init(val = 46.0)]
    pub breite: f32,
    #[export]
    #[init(val = 150.0)]
    pub laenge: f32,
    /// Ausschlag nach jeder Seite in Bildpunkten.
    #[export]
    #[init(val = 60.0)]
    pub ausschlag: f32,
    /// Sekunden für einmal hin und zurück.
    #[export]
    #[init(val = 8.0)]
    pub dauer: f32,
    #[export]
    #[init(val = Color::from_rgb(0.72, 0.69, 0.54))]
    pub seil: Color,
    /// Von unten kommt man hindurch.
    #[export]
    pub durchlaessig: bool,

    zeit: f32,
    last: Option<Gd<AnimatableBody2D>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Pendel {
    fn ready(&mut self) {
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(self.breite, 6.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 3.0));
        form.set_one_way_collision(self.durchlaessig);
        let mut last = AnimatableBody2D::new_alloc();
        last.set_collision_layer(1);
        last.set_collision_mask(0);
        last.add_child(&form);
        if let Some(textur) = &self.textur {
            let mut b = Sprite2D::new_alloc();
            b.set_texture(textur);
            b.set_centered(false);
            b.set_offset(Vector2::new(-(textur.get_width() as f32 / 2.0).floor(), 0.0));
            last.add_child(&b);
        }
        last.set_position(self.ort());
        self.base_mut().add_child(&last);
        self.last = Some(last);
        self.base_mut().add_to_group("pendel");
    }

    fn physics_process(&mut self, delta: f64) {
        let vorher = self.phase();
        self.zeit += delta as f32;
        let ort = self.ort();
        if let Some(l) = &mut self.last {
            l.set_position(ort);
        }
        if vorher.signum() != self.phase().signum() {
            klang::spiele_bei(&self.to_gd().upcast(), "seil", -19.0, 380.0, 0.1);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let (ort, halb, farbe) = (self.ort(), self.breite / 2.0 - 3.0, self.seil);
        let knoten = ort + Vector2::new(0.0, -44.0);
        for (von, nach) in
            [(Vector2::ZERO, knoten), (knoten, ort + Vector2::new(-halb, 0.0)), (knoten, ort + Vector2::new(halb, 0.0))]
        {
            self.base_mut().draw_line_ex(von, nach, farbe).width(1.0).done();
        }
    }
}

#[godot_api]
impl Pendel {
    fn phase(&self) -> f32 {
        (self.zeit * std::f32::consts::TAU / self.dauer).sin()
    }

    fn ort(&self) -> Vector2 {
        // Der Bogen ist flach, an den Enden ist die Trittfläche nur drei Bildpunkte höher.
        let t = self.phase();
        Vector2::new(t * self.ausschlag, self.laenge - 3.0 * t * t)
    }

    /// Von wo bis wo (x in der Welt) die Trittfläche reicht, wenn sie ganz außen ist.
    #[func]
    pub fn von_bis(&self) -> Vector2 {
        let x = self.base().get_global_position().x;
        let weit = self.ausschlag + self.breite / 2.0;
        Vector2::new(x - weit, x + weit)
    }

    /// Mitte der Trittfläche in der Welt.
    #[func]
    pub fn mitte(&self) -> Vector2 {
        self.base().get_global_position() + self.ort()
    }
}
