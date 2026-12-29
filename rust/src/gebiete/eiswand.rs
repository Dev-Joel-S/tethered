//! Ein Vorhang aus Eis, der den Gang zumacht. Mit einer brennenden Fackel davor taut er weg. Was getaut ist, bleibt es.

use godot::classes::{
    CollisionShape2D, CpuParticles2D, IStaticBody2D, RectangleShape2D, Sprite2D, StaticBody2D, Texture2D,
};
use godot::prelude::*;

use crate::hilfe::{self, zufall};
use crate::spiel::{klang, spielstand};

/// So lange muss die Flamme nah daran sein.
const TAUT: f32 = 6.0;
const NAH: f32 = 46.0;
const HOCH: f32 = 112.0;

#[derive(GodotClass)]
#[class(init, base = StaticBody2D)]
pub struct Eiswand {
    /// 0 ist fest, 1 ist weg.
    #[var]
    pub getaut: f32,
    tropft: f32,
    bild: Option<Gd<Sprite2D>>,
    form: Option<Gd<CollisionShape2D>>,
    wasser: Option<Gd<CpuParticles2D>>,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Eiswand {
    fn ready(&mut self) {
        let mut b = Sprite2D::new_alloc();
        b.set_texture(&load::<Texture2D>("res://assets/grafik/gebirge/eiswand.png"));
        b.set_hframes(8);
        b.set_centered(false);
        b.set_position(Vector2::new(-17.0, 1.0 - HOCH));
        self.base_mut().add_child(&b);
        self.bild = Some(b);
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(20.0, HOCH));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, -HOCH / 2.0));
        self.base_mut().add_child(&form);
        self.form = Some(form);
        let mut p = CpuParticles2D::new_alloc();
        p.set_emitting(false);
        p.set_amount(14);
        p.set_lifetime(0.7);
        p.set_position(Vector2::new(0.0, -HOCH * 0.6));
        p.set_emission_shape(godot::classes::cpu_particles_2d::EmissionShape::RECTANGLE);
        p.set_emission_rect_extents(Vector2::new(9.0, HOCH * 0.3));
        p.set_gravity(Vector2::new(0.0, 240.0));
        p.set_color(Color::from_rgba(0.78, 0.92, 0.98, 0.8));
        self.base_mut().add_child(&p);
        self.wasser = Some(p);
        let mut ich = self.base_mut();
        ich.set_collision_layer(1);
        ich.set_collision_mask(0);
        ich.add_to_group("eiswand");
        drop(ich);
        if spielstand::spielstand().bind().welt.contains_key(self.name_im_stand()) {
            self.getaut = 1.0;
        }
        self.zeigen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.getaut >= 1.0 {
            return;
        }
        let ort = self.base().get_global_position();
        let brennt = self.base().get_tree().get_nodes_in_group("hell").iter_shared().any(|f| {
            f.try_cast::<Node2D>().is_ok_and(|mut f| {
                let weg = f.get_global_position() - ort;
                weg.x.abs() < NAH && weg.y > -HOCH && weg.y < 20.0 && hilfe::zahl(&f.call("haelt_ab", &[])) > 0.0
            })
        });
        if let Some(w) = &mut self.wasser {
            w.set_emitting(brennt);
        }
        if !brennt {
            return;
        }
        self.getaut += delta / TAUT;
        self.tropft -= delta;
        if self.tropft < 0.0 {
            self.tropft = zufall(0.1, 0.34);
            klang::spiele_bei(&self.to_gd().upcast(), "tropft", -14.0, 260.0, 0.25);
        }
        if self.getaut >= 1.0 {
            self.getaut = 1.0;
            klang::spiele("schimmern", -12.0, 0.7, 0.0);
            klang::spiele("platsch", -13.0, 0.9, 0.05);
            if let Some(w) = &mut self.wasser {
                w.set_emitting(false);
            }
            spielstand::spielstand().bind_mut().welt.set(self.name_im_stand(), true);
            spielstand::geschafft(&self.to_gd().upcast());
        }
        self.zeigen();
    }
}

#[godot_api]
impl Eiswand {
    fn name_im_stand(&self) -> String {
        format!("eis/{}", self.base().get_name())
    }

    fn zeigen(&mut self) {
        let bild = (self.getaut * 7.0).floor() as i32;
        if let Some(b) = &mut self.bild {
            b.set_frame(bild.clamp(0, 7));
        }
        let offen = self.getaut >= 0.84;
        if let Some(f) = &mut self.form {
            f.set_deferred("disabled", &offen.to_variant());
        }
    }
}
