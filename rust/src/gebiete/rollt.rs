//! Ein schweres Ding, dessen Bremse nachgibt, sobald die Hauptperson darauf weit genug gegangen ist. Es rollt mit ihr los und
//! bleibt an einem Hindernis stehen. Der Ursprung liegt unten in der Mitte.

use godot::classes::{AnimatableBody2D, CollisionShape2D, IAnimatableBody2D, RectangleShape2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe;
use crate::kamera::Kamera;
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = AnimatableBody2D)]
pub struct Rollt {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    pub formen: Array<Rect2>,
    /// Steht die Hauptperson oben und ist über dieser Stelle (x vom Ursprung aus), geht es los.
    #[export]
    pub ausloeser: f32,
    /// So weit rollt es.
    #[export]
    #[init(val = 110.0)]
    pub strecke: f32,
    #[export]
    #[init(val = 34.0)]
    pub beschleunigung: f32,

    #[var]
    pub unterwegs: bool,
    #[var]
    pub angekommen: bool,
    v: f32,
    gerollt: f32,
    seit_ton: f32,
    warten: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<AnimatableBody2D>,
}

#[godot_api]
impl IAnimatableBody2D for Rollt {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let formen = self.formen.clone();
        let mut ich = self.base_mut();
        ich.add_to_group("rollt");
        ich.set_collision_layer(1);
        ich.set_collision_mask(0);
        for r in formen.iter_shared() {
            let mut kasten = RectangleShape2D::new_gd();
            kasten.set_size(r.size);
            let mut f = CollisionShape2D::new_alloc();
            f.set_shape(&kasten);
            f.set_position(r.center());
            ich.add_child(&f);
        }
        drop(ich);
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.angekommen = true;
            let weit = Vector2::new(self.strecke, 0.0);
            self.base_mut().translate(weit);
        }
    }

    fn draw(&mut self) {
        if let Some(textur) = self.textur.clone() {
            let ecke = Vector2::new(-(textur.get_width() as f32 / 2.0).floor(), -textur.get_height() as f32);
            self.base_mut().draw_texture(&textur, ecke);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.angekommen {
            return;
        }
        if !self.unterwegs {
            let weg = self.base().to_local(self.hauptperson.get_global_position());
            let drauf = weg.y < -30.0 && weg.x > self.ausloeser && self.hauptperson.is_on_floor();
            if drauf || self.warten > 0.0 {
                if self.warten == 0.0 {
                    klang::spiele("bremse", -6.0, 1.0, 0.0);
                    self.wackeln(1.2, 0.3);
                }
                self.warten += delta;
            }
            // Erst knirscht es nur.
            if self.warten > 0.7 {
                self.unterwegs = true;
                self.signals().losgerollt().emit();
            }
            return;
        }
        // Steht er davor, bleibt es stehen, bis er aus dem Weg ist.
        let davor = self.base().to_local(self.hauptperson.get_global_position());
        let vorn = self.formen.iter_shared().map(|r| r.end().x).fold(0.0, f32::max);
        if davor.y > -52.0 && davor.x > 0.0 && davor.x < vorn + 13.0 {
            self.v = 0.0;
            return;
        }
        self.v = (self.v + self.beschleunigung * delta).min(72.0);
        let weg = (self.v * delta).min(self.strecke - self.gerollt);
        self.gerollt += weg;
        self.base_mut().translate(Vector2::new(weg, 0.0));
        self.seit_ton += weg;
        if self.seit_ton > 11.0 {
            self.seit_ton = 0.0;
            klang::spiele("karren", -9.0, 0.7, 0.1);
        }
        if self.gerollt >= self.strecke - 0.01 {
            self.angekommen = true;
            spielstand::geschafft(&self.to_gd().upcast());
            spielstand::merke(&self.to_gd().upcast(), true);
            klang::spiele("aufprall_blech", -2.0, 1.0, 0.0);
            self.wackeln(4.0, 0.5);
            self.signals().aufgeprallt().emit();
        }
    }
}

#[godot_api]
impl Rollt {
    #[signal]
    pub fn losgerollt();
    #[signal]
    pub fn aufgeprallt();

    fn wackeln(&self, staerke: f32, dauer: f32) {
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        if let Some(mut kamera) = kamera.and_then(|k| k.try_cast::<Kamera>().ok()) {
            kamera.bind_mut().wackeln(staerke, dauer);
        }
    }
}
