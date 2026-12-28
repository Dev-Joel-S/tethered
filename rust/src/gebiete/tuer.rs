//! Eine Tür, die zu ihm hin aufgeht. Wer dagegen drückt, drückt sie zu. Lässt er sie in Ruhe, geht sie von selbst auf.

use godot::classes::{
    AnimatableBody2D, CollisionShape2D, IAnimatableBody2D, Input, RectangleShape2D, Sprite2D, Texture2D,
};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::gebiete::licht::Licht;
use crate::hilfe::{self, hin_zu, mit_alpha};
use crate::spiel::{klang, spielstand};

const BILDER: i32 = 5;
/// So lange muss er sie in Ruhe lassen.
const RUHE: f32 = 0.7;

#[derive(GodotClass)]
#[class(init, base = AnimatableBody2D)]
pub struct Tuer {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// So hoch ist die Wand, in der sie sitzt.
    #[export]
    #[init(val = 190.0)]
    pub hoehe: f32,

    /// 0 zu, 1 ganz offen.
    #[var]
    #[init(val = 0.2)]
    pub weit: f32,
    #[var]
    pub auf: bool,
    ruhe: f32,
    zeit: f32,
    zu: bool,
    knarrt: bool,
    bild: Option<Gd<Sprite2D>>,
    form: Option<Gd<CollisionShape2D>>,
    licht: Option<(Gd<Licht>, f32)>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<AnimatableBody2D>,
}

#[godot_api]
impl IAnimatableBody2D for Tuer {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Die Tür braucht eine Textur.");
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(&textur);
        bild.set_hframes(BILDER);
        bild.set_centered(false);
        bild.set_offset(Vector2::new(-(textur.get_width() / BILDER) as f32, -(textur.get_height() as f32)));
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(6.0, self.hoehe));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(-3.0, -self.hoehe / 2.0));
        self.licht = self.base().get_children().iter_shared().find_map(|k| k.try_cast::<Licht>().ok()).map(|l| {
            let a = l.bind().farbe.a;
            (l, a)
        });
        let mut ich = self.base_mut();
        ich.set_collision_layer(1);
        ich.set_collision_mask(0);
        ich.set_sync_to_physics(false);
        ich.add_to_group("tuer");
        ich.add_child(&bild);
        ich.add_child(&form);
        drop(ich);
        self.bild = Some(bild);
        self.form = Some(form);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let weg = self.base().get_global_position() - self.hauptperson.get_global_position();
        if !self.auf {
            self.bewegen(weg, delta);
        } else if self.weit < 1.0 {
            self.weit = hin_zu(self.weit, 1.0, delta * 0.7);
        }
        let bild = (self.weit * (BILDER - 1) as f32).round() as i32;
        if let Some(b) = &mut self.bild {
            b.set_frame(bild);
        }
        let hell = self.weit;
        if let Some((l, a)) = &mut self.licht {
            let farbe = l.bind().farbe;
            l.set_self_modulate(mit_alpha(farbe, *a * hell));
        }
    }
}

#[godot_api]
impl Tuer {
    #[signal]
    fn aufgegangen();

    fn bewegen(&mut self, weg: Vector2, delta: f32) {
        let will = self.hauptperson.bind().steuerbar && Input::singleton().get_axis("links", "rechts") > 0.2;
        let drueckt = will && weg.x > 0.0 && weg.x < 13.0 && weg.y.abs() < 40.0;
        if drueckt {
            self.ruhe = 0.0;
            self.knarrt = false;
            self.weit = hin_zu(self.weit, 0.0, delta * 5.0);
            if !self.zu {
                self.zu = true;
                klang::spiele("tuer_zu", -8.0, 1.0, 0.04);
            }
            return;
        }
        if weg.x.abs() > 130.0 || (will && !self.knarrt) {
            // Allein bewegt sie sich nur im Wind.
            self.ruhe = 0.0;
            self.weit = hin_zu(self.weit, 0.22 + 0.08 * (self.zeit * 1.3).sin(), delta * 0.4);
            return;
        }
        self.ruhe += delta;
        if self.ruhe < RUHE {
            return;
        }
        self.zu = false;
        if !self.knarrt {
            self.knarrt = true;
            klang::spiele("tuer_auf", -11.0, 1.0, 0.04);
        }
        // Schon von Weitem sieht man, dass sie sich bewegt. Ganz auf geht sie erst, wenn er davor steht.
        let hoechstens = if weg.x < 60.0 { 1.0 } else { 0.45 };
        self.weit = hin_zu(self.weit, hoechstens, delta * 0.7);
        if self.weit > 0.62 {
            self.auf = true;
            if let Some(f) = &mut self.form {
                f.set_deferred("disabled", &true.to_variant());
            }
            spielstand::geschafft(&self.to_gd().upcast());
            self.signals().aufgegangen().emit();
        }
    }
}
