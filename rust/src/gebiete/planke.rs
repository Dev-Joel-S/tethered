//! Eine lange Planke und die Lücken, in die sie passt. Er nimmt sie auf die Schulter, legt sie über die nächste Lücke,
//! geht hinüber und holt sie von drüben nach. Fällt er damit ins Wasser, treibt sie dahin zurück, wo sie zuletzt lag.

use godot::classes::{AnimatableBody2D, CollisionShape2D, INode2D, Input, RectangleShape2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, vorzeichen};
use crate::spiel::klang;

/// So weit vom Ende der Planke kann er noch zufassen.
const GREIFWEITE: f32 = 22.0;
/// So weit steht sie an beiden Seiten auf.
const AUFLAGE: f32 = 5.0;
const SCHULTER: f32 = 23.0;

/// Hier fehlt ein Stück Steg. Der Ursprung ist die Mitte der Lücke auf Höhe der Bretter.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Luecke {
    #[export]
    #[init(val = 116.0)]
    pub breite: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Luecke {
    fn ready(&mut self) {
        self.base_mut().add_to_group("luecke");
    }
}

/// Der Ursprung ist die Mitte der Oberseite.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Planke {
    #[export]
    pub textur: Option<Gd<Texture2D>>,

    /// Er hat sie auf der Schulter.
    #[var]
    pub getragen: bool,
    /// Sie liegt über dieser Lücke.
    ueber: Option<Gd<Luecke>>,
    zuletzt: Vector2,
    halb: f32,
    dick: f32,
    /// Noch nicht ganz unten.
    fall: f32,
    wippt: f32,
    brett: Option<Gd<AnimatableBody2D>>,
    bild: Option<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Planke {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Planke braucht eine Textur.");
        (self.halb, self.dick) = (textur.get_width() as f32 / 2.0, textur.get_height() as f32);
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(self.halb * 2.0, 4.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 2.0));
        form.set_one_way_collision(true);
        let mut brett = AnimatableBody2D::new_alloc();
        brett.set_collision_layer(0);
        brett.set_collision_mask(0);
        // Sonst merkt die Physik nicht, dass sie jetzt woanders liegt.
        brett.set_sync_to_physics(false);
        brett.add_child(&form);
        self.base_mut().add_child(&brett);
        self.brett = Some(brett);
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(&textur);
        bild.set_centered(false);
        bild.set_offset(Vector2::new(-self.halb, 0.0));
        self.base_mut().add_child(&bild);
        self.bild = Some(bild);
        self.zuletzt = self.base().get_global_position();
        self.base_mut().add_to_group("planke");
        // Nach der Hauptperson, damit sie nicht hinterherhängt.
        self.base_mut().set_physics_process_priority(20);
        let ich = self.to_gd();
        ich.clone().call_deferred("einlegen", &[]);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let drueckt = Input::singleton().is_action_just_pressed("hochziehen");
        if self.getragen {
            self.tragen(drueckt);
            return;
        }
        self.fall = (self.fall - 60.0 * delta).max(0.0);
        self.wippt = (self.wippt - 1.8 * delta).max(0.0);
        let durch = if self.ueber.is_some() && self.steht_drauf() { 1.0 } else { 0.0 };
        let schwingt = (self.wippt * 26.0).sin() * self.wippt * 1.6;
        if let Some(b) = &mut self.bild {
            b.set_position(Vector2::new(0.0, (durch + schwingt - self.fall).round()));
        }
        if drueckt && self.erreichbar() {
            self.nehmen();
        }
    }
}

#[godot_api]
impl Planke {
    #[signal]
    pub fn gelegt(ort: Vector2);

    /// Liegt sie von Anfang an über einer Lücke?
    #[func]
    fn einlegen(&mut self) {
        let hier = self.base().get_global_position();
        let nah = self.luecken().into_iter().find(|l| (l.get_global_position() - hier).length() < 6.0);
        if let Some(l) = nah {
            self.auf(l);
        }
    }

    fn luecken(&self) -> Vec<Gd<Luecke>> {
        let alle = self.base().get_tree().get_nodes_in_group("luecke");
        alle.iter_shared().filter_map(|l| l.try_cast::<Luecke>().ok()).collect()
    }

    fn auf(&mut self, l: Gd<Luecke>) {
        let ort = l.get_global_position();
        self.base_mut().set_global_position(ort);
        self.zuletzt = ort;
        self.ueber = Some(l);
        self.fest(true);
    }

    fn fest(&mut self, an: bool) {
        if let Some(b) = &mut self.brett {
            b.set_collision_layer(an as u32);
        }
    }

    fn steht_drauf(&self) -> bool {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        weg.x.abs() < self.halb && weg.y.abs() < 3.0 && self.hauptperson.is_on_floor()
    }

    /// Über einer Lücke kann er sie nur von der Seite nehmen, nicht, solange er darauf steht.
    #[func]
    pub fn erreichbar(&self) -> bool {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        let er = self.hauptperson.bind();
        let kann = er.steuerbar
            && !er.haende_voll
            && !er.geduckt
            && er.zustand == Zustand::Frei
            && self.hauptperson.is_on_floor();
        if !kann || weg.y.abs() > 9.0 {
            return false;
        }
        if self.ueber.is_none() {
            return weg.x.abs() < self.halb;
        }
        let neben = weg.x.abs() - self.halb;
        neben > -AUFLAGE - 5.0 && neben < GREIFWEITE
    }

    fn nehmen(&mut self) {
        self.getragen = true;
        self.ueber = None;
        self.fest(false);
        klang::spiele("greifen", -12.0, 0.8, 0.06);
        let mut er = self.hauptperson.bind_mut();
        er.haende_voll = true;
        er.traegt_schwer = true;
        er.traegt_lang = true;
        drop(er);
        self.base_mut().set_z_index(9);
    }

    fn tragen(&mut self, drueckt: bool) {
        let ort = self.hauptperson.get_global_position();
        let (zustand, blick, geduckt) = {
            let er = self.hauptperson.bind();
            (er.zustand, er.blick, er.geduckt)
        };
        if zustand != Zustand::Frei && zustand != Zustand::Gefuehrt {
            self.verloren();
            return;
        }
        let tiefer = if geduckt { 11.0 } else { 0.0 };
        let kopf = {
            let er = self.hauptperson.bind();
            er.koerper.bind().kopf().y
        };
        // Sie wippt mit jedem Schritt ein bisschen mit.
        let wippen = ((kopf + 29.0) * 0.6).round().clamp(-2.0, 2.0);
        self.base_mut().set_global_position(ort + Vector2::new(6.0 * blick, -SCHULTER + tiefer + wippen));
        if !drueckt || !self.hauptperson.is_on_floor() || zustand != Zustand::Frei {
            return;
        }
        if let Some(l) = self.luecke_vor_ihm(ort, blick) {
            self.loslassen();
            self.auf(l);
            (self.fall, self.wippt) = (9.0, 1.0);
            klang::spiele("holz_schlag", -8.0, 0.8, 0.06);
            self.wellen();
            let ort = self.base().get_global_position();
            self.signals().gelegt().emit(ort);
        } else if self.boden_reicht(ort) {
            self.loslassen();
            self.base_mut().set_global_position(ort);
            self.zuletzt = ort;
            self.fall = 9.0;
            klang::spiele("holz_schlag", -12.0, 1.0, 0.06);
        }
    }

    /// Er steht an ihrem Rand und schaut hinüber. Es darf noch keine andere Planke darin liegen.
    fn luecke_vor_ihm(&self, ort: Vector2, blick: f32) -> Option<Gd<Luecke>> {
        let andere: Vec<Gd<Planke>> = {
            let alle = self.base().get_tree().get_nodes_in_group("planke");
            alle.iter_shared().filter_map(|p| p.try_cast::<Planke>().ok()).filter(|p| *p != self.to_gd()).collect()
        };
        self.luecken().into_iter().find(|l| {
            let weg = l.get_global_position() - ort;
            let rand = weg.x.abs() - l.bind().breite / 2.0;
            let frei = !andere.iter().any(|p| p.bind().ueber.as_ref() == Some(l));
            frei && weg.x * blick > 0.0 && rand > -4.0 && rand < 30.0 && weg.y.abs() < 9.0
        })
    }

    /// Ablegen geht nur, wo unter ihm wirklich Boden ist und nicht nur ein Pfosten.
    fn boden_reicht(&self, ort: Vector2) -> bool {
        [-26.0, 26.0].iter().all(|dx| {
            let von = ort + Vector2::new(*dx, -4.0);
            hilfe::strahl(self.base().get_world_2d(), von, von + Vector2::new(0.0, 14.0), 1, None).is_some()
        })
    }

    fn loslassen(&mut self) {
        self.getragen = false;
        self.base_mut().set_z_index(3);
        // Erst nach diesem Bild, sonst hebt derselbe Druck gleich noch etwas anderes auf.
        self.hauptperson.set_deferred("haende_voll", &false.to_variant());
        let mut er = self.hauptperson.bind_mut();
        er.traegt_schwer = false;
        er.traegt_lang = false;
    }

    fn verloren(&mut self) {
        self.loslassen();
        let ort = self.zuletzt;
        self.base_mut().set_global_position(ort);
        self.einlegen();
        self.base_mut().reset_physics_interpolation();
    }

    /// Das Holz schlägt auf, und die Pfosten geben es ans Wasser weiter.
    fn wellen(&mut self) {
        let x = self.base().get_global_position().x;
        self.base().get_tree().call_group(
            "spuert_wellen",
            "welle",
            &[(x + 40.0 * vorzeichen(x)).to_variant(), 1.1.to_variant()],
        );
    }
}
