//! Morsches Brett. Es knarrt, sobald jemand darauf steht, gibt kurz darauf nach und fällt in zwei Hälften hinunter.
//! Der Ursprung ist die Mitte der Oberkante.

use godot::classes::{CollisionShape2D, IStaticBody2D, RectangleShape2D, Sprite2D, StaticBody2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::gebiete::wurfding::laerm;
use crate::hilfe::{self, zufall};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = StaticBody2D)]
pub struct Bruch {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// Trittfläche. Null heißt so breit wie das Bild.
    #[export]
    pub breite: f32,
    /// So viele Sekunden trägt es noch, wenn der erste Fuß darauf steht.
    #[export]
    #[init(val = 2.6)]
    pub haelt: f32,
    /// Es knarrt nur, solange er darauf ist, und bricht erst hinter ihm.
    #[export]
    pub hinter_ihm: bool,
    /// So weit steht das Bild über der Trittfläche.
    #[export]
    #[init(val = 2.0)]
    pub ueberstand: f32,
    #[export]
    #[init(val = "holz_splittern".into())]
    pub ton: GString,
    /// So weit fallen die Hälften, bevor sie liegen bleiben.
    #[export]
    #[init(val = 46.0)]
    pub tiefe: f32,

    /// Von unten springt er hindurch.
    #[export]
    pub einweg: bool,

    #[var]
    pub gebrochen: bool,
    /// Seit jemand darauf steht. Kleiner als 0: noch niemand.
    #[init(val = -1.0)]
    seit: f32,
    gesenkt: f32,
    fall: f32,
    naechstes_knarren: f32,
    haelften: Vec<Gd<Sprite2D>>,
    form: Option<Gd<CollisionShape2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Bruch {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Bruch braucht eine Textur.");
        let (b, h) = (textur.get_width() as f32, textur.get_height() as f32);
        if self.breite == 0.0 {
            self.breite = b;
        }
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(self.breite, 5.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_one_way_collision(self.einweg);
        form.set_position(Vector2::new(0.0, 2.5));
        let ueberstand = self.ueberstand;
        for seite in 0..2 {
            let halb = (b / 2.0).floor();
            let mut bild = Sprite2D::new_alloc();
            bild.set_texture(&textur);
            bild.set_region_enabled(true);
            bild.set_region_rect(Rect2::from_components(halb * seite as f32, 0.0, halb, h));
            bild.set_position(Vector2::new(halb * (seite as f32 - 0.5), h / 2.0 - ueberstand));
            self.base_mut().add_child(&bild);
            self.haelften.push(bild);
        }
        let mut ich = self.base_mut();
        ich.add_to_group("bruch");
        ich.set_collision_layer(1);
        ich.set_collision_mask(0);
        ich.add_child(&form);
        drop(ich);
        self.form = Some(form);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.gebrochen {
            self.fallen(delta);
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        let drauf = weg.x.abs() < self.breite / 2.0 + 3.0 && weg.y.abs() < 5.0 && self.hauptperson.is_on_floor();
        if drauf && self.seit < 0.0 {
            self.seit = 0.0;
            klang::spiele("ast_knarren", -11.0, 1.15, 0.1);
        }
        if self.seit < 0.0 {
            return;
        }
        self.seit += delta;
        self.naechstes_knarren -= delta;
        if drauf && self.naechstes_knarren < 0.0 {
            self.naechstes_knarren = zufall(0.4, 0.8);
            klang::spiele("ast_knarren", -15.0, 1.3, 0.15);
        }
        // Es biegt sich durch und zittert, bevor es nachgibt.
        let ende =
            if self.hinter_ihm { weg.x > self.breite / 2.0 + 7.0 && weg.y < 8.0 } else { self.seit > self.haelt };
        self.gesenkt = (self.seit / self.haelt).min(1.0) * 2.0;
        let zittern = if self.seit % 0.12 < 0.06 { 0.0 } else { 1.0 };
        let unruhe = if self.seit > self.haelt * 0.45 { zittern } else { 0.0 };
        let neigung = self.gesenkt * 0.03;
        for (i, h) in self.haelften.iter_mut().enumerate() {
            h.set_offset(Vector2::new(0.0, (self.gesenkt * 0.5).round() + unruhe));
            h.set_rotation(if i == 0 { neigung } else { -neigung });
        }
        if ende {
            self.brechen();
        }
    }
}

#[godot_api]
impl Bruch {
    #[signal]
    pub fn durchgebrochen();

    #[func]
    pub fn brechen(&mut self) {
        if self.gebrochen {
            return;
        }
        self.gebrochen = true;
        if let Some(form) = &mut self.form {
            form.set_deferred("disabled", &true.to_variant());
        }
        klang::spiele(&self.ton.to_string(), -5.0, 0.9, 0.08);
        let ort = self.base().get_global_position();
        laerm(&self.to_gd().upcast(), ort.x, 260.0);
        self.signals().durchgebrochen().emit();
    }

    fn fallen(&mut self, delta: f32) {
        if self.fall < 0.0 {
            return;
        }
        self.fall += 480.0 * delta;
        let mut unten = true;
        for (i, h) in self.haelften.iter_mut().enumerate() {
            let mut ort = h.get_position();
            if ort.y < self.tiefe {
                ort.y = (ort.y + self.fall * delta).min(self.tiefe);
                h.set_position(ort);
                h.rotate(delta * if i == 0 { 1.5 } else { -1.9 });
                unten = false;
            }
        }
        if unten {
            self.fall = -1.0;
            klang::spiele_bei(&self.to_gd().upcast(), "holz_splittern", -17.0, 320.0, 0.2);
        }
    }
}
