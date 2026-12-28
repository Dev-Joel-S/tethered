//! Schwerer Gegenstand auf Rädern. Geht die Hauptperson dagegen, schiebt sie ihn vor sich her.
//! Der Ursprung liegt unten in der Mitte.

use godot::classes::{CollisionShape2D, IStaticBody2D, RectangleShape2D, Sprite2D, StaticBody2D, Texture2D};
use godot::prelude::*;

use crate::hilfe::zahl;
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = StaticBody2D)]
pub struct Schiebbar {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    pub rad: Option<Gd<Texture2D>>,
    /// Stellen der Räder, von der Mitte aus.
    #[export]
    pub raeder: Array<f64>,
    #[export]
    #[init(val = Rect2::from_components(-24.0, -20.0, 48.0, 20.0))]
    pub form: Rect2,
    /// Zwischen diesen Stellen lässt er sich bewegen (x der Mitte).
    #[export]
    pub von: f32,
    #[export]
    pub bis: f32,
    #[export]
    #[init(val = 30.0)]
    pub tempo: f32,
    #[export]
    #[init(val = "karren".into())]
    pub ton: GString,

    raeder_bilder: Vec<Gd<Sprite2D>>,
    #[init(val = 1.0)]
    radius: f32,
    #[init(val = 99.0)]
    seit_ton: f32,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Schiebbar {
    fn ready(&mut self) {
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(self.form.size);
        let mut f = CollisionShape2D::new_alloc();
        f.set_shape(&kasten);
        f.set_position(self.form.center());
        {
            let mut ich = self.base_mut();
            ich.set_collision_layer(1);
            ich.set_collision_mask(0);
            ich.add_child(&f);
        }
        self.base_mut().add_to_group("merkt");
        if let Some(x) = spielstand::gemerkt(&self.to_gd().upcast()) {
            let mut ort = self.base().get_position();
            ort.x = zahl(&x).clamp(self.von, self.bis);
            self.base_mut().set_position(ort);
        }
        if let Some(textur) = self.textur.clone() {
            let mitte = Vector2::new(0.0, self.form.position.y + textur.get_height() as f32 / 2.0);
            self.bild(&textur, mitte);
        }
        if let Some(rad) = self.rad.clone() {
            self.radius = rad.get_height() as f32 / 2.0;
            for x in self.raeder.clone().iter_shared() {
                let r = self.bild(&rad, Vector2::new(x as f32, -self.radius));
                self.raeder_bilder.push(r);
            }
        }
    }
}

#[godot_api]
impl Schiebbar {
    fn bild(&mut self, textur: &Gd<Texture2D>, ort: Vector2) -> Gd<Sprite2D> {
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(textur);
        bild.set_position(ort);
        self.base_mut().add_child(&bild);
        bild
    }

    /// Vor dem Speichern.
    #[func]
    fn merken(&mut self) {
        let x = self.base().get_position().x;
        spielstand::merke(&self.to_gd().upcast(), x);
    }

    /// Lässt er sich in diese Richtung noch bewegen?
    #[func]
    pub fn frei(&self, richtung: f32) -> bool {
        let x = self.base().get_global_position().x;
        if richtung > 0.0 { x < self.bis - 0.01 } else { x > self.von + 0.01 }
    }

    #[func]
    pub fn schiebe(&mut self, weg: f32) {
        let mut ort = self.base().get_global_position();
        let vorher = ort.x;
        ort.x = (vorher + weg).min(self.bis).max(self.von);
        self.base_mut().set_global_position(ort);
        let ging = ort.x - vorher;
        if ging > 0.0 && ort.x == self.bis {
            spielstand::geschafft(&self.to_gd().upcast());
        }
        for r in &mut self.raeder_bilder {
            r.rotate(ging / self.radius);
        }
        self.seit_ton += ging.abs();
        if self.seit_ton > 13.0 {
            self.seit_ton = 0.0;
            klang::spiele(&self.ton.to_string(), -15.0, 1.0, 0.14);
        }
    }
}
