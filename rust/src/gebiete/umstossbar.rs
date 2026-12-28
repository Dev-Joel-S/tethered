//! Loser Gegenstand, der umfallen und wegfliegen kann. Der Ursprung liegt unten in der Mitte.
//! Die Hauptperson läuft daran vorbei, nur Stöße von außen bewegen ihn.

use godot::classes::rigid_body_2d::CenterOfMassMode;
use godot::classes::{CollisionShape2D, IRigidBody2D, RectangleShape2D, RigidBody2D, Sprite2D, Texture2D};
use godot::global::linear_to_db;
use godot::prelude::*;

use crate::hilfe::{vorzeichen, zufall};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = RigidBody2D)]
pub struct Umstossbar {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    #[init(val = "blech".into())]
    pub ton: GString,

    #[var]
    pub umgestossen: bool,
    laut: f32,
    hoehe: f32,

    base: Base<RigidBody2D>,
}

#[godot_api]
impl IRigidBody2D for Umstossbar {
    fn ready(&mut self) {
        let textur = self.textur.clone().expect("Umstossbar braucht eine Textur.");
        let (b, h) = (textur.get_width() as f32, textur.get_height() as f32);
        self.hoehe = h;
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(b - 2.0, h));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, -h / 2.0));
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(&textur);
        bild.set_offset(Vector2::new(0.0, -h / 2.0));
        {
            let mut ich = self.base_mut();
            ich.add_to_group("schlagziel");
            ich.set_collision_layer(4);
            ich.set_collision_mask(5);
            ich.set_contact_monitor(true);
            ich.set_max_contacts_reported(2);
            ich.set_center_of_mass_mode(CenterOfMassMode::CUSTOM);
            ich.set_center_of_mass(Vector2::new(0.0, -h * 0.45));
            ich.set_mass(1.0);
            ich.add_child(&form);
            ich.add_child(&bild);
        }
        self.signals().body_entered().connect_self(|ich: &mut Self, _| ich.aufschlag());
    }
}

#[godot_api]
impl Umstossbar {
    #[func]
    pub fn umstossen(&mut self, richtung: f32, #[opt(default = 1.0)] wucht: f32) {
        self.umgestossen = true;
        self.laut = 1.0;
        let d = vorzeichen(richtung);
        let hoch = zufall(70.0, 150.0) * wucht;
        let stoss = Vector2::new(d * zufall(90.0, 160.0) * wucht, -hoch);
        let wo = Vector2::new(0.0, -self.hoehe * 0.85);
        let dreh = d * zufall(3.0, 8.0) * wucht;
        let mut ich = self.base_mut();
        ich.apply_impulse_ex(stoss).position(wo).done();
        let bisher = ich.get_angular_velocity();
        ich.set_angular_velocity(bisher + dreh);
        drop(ich);
        klang::spiele(&self.ton.to_string(), -4.0, zufall(0.85, 1.15), 0.0);
    }

    fn aufschlag(&mut self) {
        let v = self.base().get_linear_velocity().length();
        if self.umgestossen && v > 40.0 && self.laut > 0.15 {
            let laut = linear_to_db(((v / 260.0).clamp(0.05, 0.6) * self.laut) as f64) as f32;
            klang::spiele(&self.ton.to_string(), laut, zufall(0.9, 1.3), 0.0);
            self.laut *= 0.55;
        }
    }
}
