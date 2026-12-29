//! Aus einem Mülleimer qualmt es, und alle gehen daran vorbei. Latané und Darley haben 1968 Rauch in ein Wartezimmer
//! geleitet: Allein stand fast jeder auf, neben Leuten, die sitzen blieben, kaum jemand. Am Brunnen steht ein Blecheimer.
//! Löscht er es, bleibt es für den Abend aus. Am nächsten qualmt es wieder.

use godot::classes::{ISprite2D, Input, Sprite2D, Texture2D};
use godot::prelude::*;

use super::{denke_einmal, hat_frei};
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, wurf, zufall};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

const NAH: f32 = 15.0;
/// So weit reicht das Becken vom Brunnen.
const BECKEN: f32 = 56.0;

struct Wolke {
    ort: Vector2,
    v: Vector2,
    seit: f32,
    haelt: f32,
    dampf: bool,
}

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Rauch {
    #[export]
    pub wolke: Option<Gd<Texture2D>>,

    #[var]
    #[init(val = true)]
    pub brennt: bool,
    wolken: Vec<Wolke>,
    naechste: f32,
    zeit: f32,
    schaut: f32,
    #[init(node = "../Eimer")]
    eimer: OnReady<Gd<Eimer>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Rauch {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.brennt = !spielstand::war_heute("geloescht");
        let bild = self.brennt as i32;
        self.base_mut().set_frame(bild);
        self.base_mut().add_to_group("rauch");
        // Es qualmt nicht erst, seit er hinsieht.
        for i in 0..14 {
            if self.brennt {
                self.qualmen(false);
                let w = self.wolken.last_mut().expect("gerade erst dazugekommen");
                w.seit = i as f32 * 0.4;
                w.ort += w.v * w.seit;
            }
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.naechste -= delta;
        if self.brennt && self.naechste < 0.0 {
            self.naechste = 0.4;
            self.qualmen(false);
        }
        for w in &mut self.wolken {
            w.seit += delta;
            w.ort += w.v * delta;
            w.v.x += (w.ort.y * 0.05 + self.zeit).sin() * 6.0 * delta;
        }
        self.wolken.retain(|w| w.seit < w.haelt);
        if self.brennt {
            let bild = if wurf() < 0.03 { 0 } else { 1 };
            self.base_mut().set_frame(bild);
        }
        self.er(delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(bild) = self.wolke.clone() else {
            return;
        };
        for i in 0..self.wolken.len() {
            let w = &self.wolken[i];
            let p = w.seit / w.haelt;
            let art = ((p * 4.0) as i32).min(3) as f32;
            let a = (p * 6.0).min(1.0) * (1.0 - p) * if w.dampf { 0.9 } else { 0.72 };
            let ton = if w.dampf { Color::from_rgba(1.5, 1.55, 1.55, a) } else { Color::from_rgba(1.0, 1.0, 1.0, a) };
            let ziel = Rect2::new((w.ort - Vector2::splat(8.0)).round(), Vector2::splat(16.0));
            let von = Rect2::from_components(art * 16.0, 0.0, 16.0, 16.0);
            self.base_mut().draw_texture_rect_region_ex(&bild, ziel, von).modulate(ton).done();
        }
    }
}

#[godot_api]
impl Rauch {
    fn qualmen(&mut self, dampf: bool) {
        let quer = if dampf { zufall(-18.0, 18.0) } else { zufall(1.0, 7.0) };
        let v = Vector2::new(quer, zufall(-19.0, -13.0) * if dampf { 1.8 } else { 1.0 });
        let haelt = if dampf { zufall(0.8, 1.6) } else { zufall(4.4, 5.8) };
        self.wolken.push(Wolke { ort: Vector2::new(zufall(-3.0, 3.0), -23.0), v, seit: 0.0, haelt, dampf });
    }

    fn er(&mut self, delta: f32) {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        let steht = self.hauptperson.get_velocity().length() < 4.0;
        self.schaut = if self.brennt && weg.x.abs() < 60.0 && steht { self.schaut + delta } else { 0.0 };
        let ich: Gd<Node> = self.to_gd().upcast();
        if self.schaut > 2.6 {
            self.schaut = 0.0;
            if !denke_einmal(&ich, "rauch", "das brennt … dreht sich keiner um")
                && spielstand::spielstand().bind().welt.contains_key("gedacht/rauch_aus")
            {
                denke_einmal(&ich, "rauch_wieder", "hab ich … das nicht gestern");
            }
        }
        if !self.brennt || weg.x.abs() > NAH || weg.y.abs() > 12.0 || !self.eimer.bind().bereit_zum_giessen() {
            return;
        }
        if Input::singleton().is_action_just_pressed("hochziehen") {
            self.loeschen();
        }
    }

    fn loeschen(&mut self) {
        self.eimer.bind_mut().ausgiessen();
        self.brennt = false;
        spielstand::heute("geloescht");
        spielstand::geschafft(&self.to_gd().upcast());
        self.base_mut().set_frame(0);
        for _ in 0..12 {
            self.qualmen(true);
        }
        klang::spiele("platsch", -12.0, 1.1, 0.05);
        klang::spiele("zischen", -13.0, 1.0, 0.05);
        let ich = self.to_gd().upcast();
        if !denke_einmal(&ich, "rauch_aus", "aus. … hat keiner gesehn") {
            gedanken::denke(&ich, &"aus. … bis morgen".into());
        }
    }
}

/// Der Blecheimer am Brunnen. Er trägt ihn, füllt ihn, und wo er ihn abstellt, bleibt er bis zum nächsten Abend.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Eimer {
    /// Wo der Brunnen steht (x).
    #[export]
    pub brunnen: f32,

    #[var]
    pub voll: bool,
    #[var]
    pub getragen: bool,
    gerade: bool,
    tropft: f32,
    boden: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Eimer {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.boden = self.base().get_global_position().y;
        // Erst schaut der Mülleimer, ob er begossen wird, dann stellt er ihn ab.
        self.base_mut().set_physics_process_priority(20);
        self.base_mut().add_to_group("eimer");
    }

    fn physics_process(&mut self, delta: f64) {
        let gerade = std::mem::take(&mut self.gerade);
        let drueckt = Input::singleton().is_action_just_pressed("hochziehen") && !gerade;
        let hier = self.hauptperson.get_global_position();
        if !self.getragen {
            let weg = self.base().get_global_position() - hier;
            if drueckt && weg.x.abs() < 12.0 && weg.y.abs() < 12.0 && hat_frei(&self.hauptperson) {
                self.getragen = true;
                self.base_mut().set_z_index(12);
                let mut er = self.hauptperson.bind_mut();
                er.haende_voll = true;
                er.traegt_schwer = true;
                drop(er);
                klang::spiele("blech", -22.0, 1.3, 0.05);
            }
            return;
        }
        let (hand, blick, frei) = {
            let er = self.hauptperson.bind();
            let frei = er.steuerbar && er.zustand == Zustand::Frei && self.hauptperson.is_on_floor();
            (er.koerper.get_position() + er.koerper.bind().hand(), er.blick, frei)
        };
        self.base_mut().set_global_position(hier + Vector2::new(blick * 5.0, hand.y + 11.0));
        let laeuft = self.hauptperson.get_velocity().x.abs() > 20.0;
        self.tropft += delta as f32;
        if self.voll && laeuft && self.tropft > 0.9 {
            self.tropft = 0.0;
            klang::spiele("platsch", -36.0, 2.2, 0.2);
        }
        if !drueckt || !frei {
            return;
        }
        if !self.voll && (hier.x - self.brunnen).abs() < BECKEN {
            self.fuellen(true);
            self.hauptperson.bind_mut().greife("greifen", self.brunnen);
            klang::spiele("platsch", -15.0, 0.8, 0.05);
        } else {
            self.abstellen(hier.x + blick * 9.0);
        }
    }
}

#[godot_api]
impl Eimer {
    fn fuellen(&mut self, voll: bool) {
        self.voll = voll;
        self.base_mut().set_frame(voll as i32);
    }

    fn bereit_zum_giessen(&self) -> bool {
        self.getragen && self.voll
    }

    fn ausgiessen(&mut self) {
        self.fuellen(false);
        self.gerade = true;
        self.hauptperson.bind_mut().zugreifen();
    }

    fn abstellen(&mut self, x: f32) {
        self.getragen = false;
        self.hauptperson.set_deferred("haende_voll", &false.to_variant());
        self.hauptperson.bind_mut().traegt_schwer = false;
        let boden = self.boden;
        let mut ich = self.base_mut();
        ich.set_global_position(Vector2::new(x.round(), boden));
        ich.set_z_index(1);
        drop(ich);
        klang::spiele("blech", -20.0, 1.1, 0.05);
    }
}
