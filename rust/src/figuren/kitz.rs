//! Ein Zicklein, das in eine Kuhle gerutscht ist und nicht mehr herauskommt. Daneben liegt ein Ast. Legt er ihn hinein,
//! klettert es heraus und läuft ihm von da an nach. Nur den Berg hinauf geht es nicht mit.

use godot::classes::{INode2D, Input, Node2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, lerp, zufall};
use crate::spiel::{klang, spielstand};

const GEHT: f32 = 46.0;
const RENNT: f32 = 128.0;
/// So nah bleibt es bei ihm.
const NAH: f32 = 30.0;
const WEIT: f32 = 62.0;
const RETTUNG: &str = "tal/kitz";

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Tut {
    #[default]
    Unten,
    Klettert(f32),
    Folgt,
    /// Er ist zu weit oben. Es bleibt, wo es ist, und schaut ihm nach.
    Bleibt,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Kitz {
    /// Linker Rand, rechter Rand (x), Höhe oben und unten.
    #[export]
    pub kuhle: Vector4,
    /// Wo der Ast liegt (x).
    #[export]
    pub ast: f32,
    /// Weiter geht es nicht mit (x).
    #[export]
    pub bis: f32,

    tut: Tut,
    #[var]
    pub traegt: bool,
    seit: f32,
    ruft: f32,
    steht: f32,
    tempo: f32,
    holz: Option<Gd<Sprite2D>>,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Kitz {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.koerper.bind_mut().set_blattname("ziege_jung".into());
        self.koerper.bind_mut().zeige("stehen", 1.0);
        self.base_mut().add_to_group("kitz");
        let mut holz = Sprite2D::new_alloc();
        holz.set_texture(&load::<Texture2D>("res://assets/grafik/tal/ast.png"));
        holz.set_as_top_level(true);
        holz.set_z_index(3);
        let k = self.kuhle;
        holz.set_position(Vector2::new(self.ast, k.z - 5.0));
        self.base_mut().add_child(&holz);
        self.holz = Some(holz);
        if spielstand::spielstand().bind().welt.contains_key(RETTUNG) {
            self.tut = Tut::Folgt;
            self.hineingelegt();
            let er = self.hauptperson.get_global_position();
            let x = (er.x - 40.0).min(self.bis);
            let welt = self.base().get_world_2d();
            let y = hilfe::boden_unter(welt, Vector2::new(x, er.y - 60.0), 400.0).unwrap_or(er.y);
            self.base_mut().set_global_position(Vector2::new(x, y));
        } else {
            self.base_mut().set_global_position(Vector2::new((k.x + k.y) / 2.0, k.w));
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        let er = self.hauptperson.get_global_position();
        let hier = self.base().get_global_position();
        match self.tut {
            Tut::Unten => self.unten(er, hier, delta),
            Tut::Klettert(t) => self.klettern(t + delta / 1.5),
            Tut::Folgt | Tut::Bleibt => self.folgen(er, hier, delta),
        }
    }
}

#[godot_api]
impl Kitz {
    fn rufen(&mut self, db: f32) {
        klang::spiele_bei(&self.to_gd().upcast(), "ziege", db, 460.0, 0.05);
    }

    fn unten(&mut self, er: Vector2, hier: Vector2, delta: f32) {
        if (er - hier).length() > 620.0 {
            return;
        }
        self.ruft -= delta;
        if self.ruft < 0.0 {
            self.ruft = zufall(3.2, 6.0);
            self.rufen(-13.0);
        }
        // Es läuft hin und her und springt an der Wand hoch, aber es reicht nicht.
        let k = self.kuhle;
        let t = self.seit * 0.7;
        let x = lerp(k.x + 15.0, k.y - 15.0, 0.5 + 0.5 * t.sin());
        let huepft = (self.seit * 5.0).sin().max(0.0) * if t.sin().abs() > 0.9 { 9.0 } else { 0.0 };
        self.koerper.set_flip_h(t.cos() < 0.0);
        self.koerper.bind_mut().zeige(if t.sin().abs() > 0.9 { "stehen" } else { "laufen" }, 0.8);
        self.base_mut().set_global_position(Vector2::new(x, k.w - huepft));
        self.ast_nehmen(er);
    }

    fn ast_nehmen(&mut self, er: Vector2) {
        let k = self.kuhle;
        if self.traegt && !self.hauptperson.bind().haende_voll {
            self.traegt = false;
            if let Some(h) = &mut self.holz {
                h.set_position(Vector2::new(er.x, er.y - 5.0));
            }
        }
        if self.traegt {
            let blick = self.hauptperson.bind().blick;
            if let Some(h) = &mut self.holz {
                h.set_position(er + Vector2::new(5.0 * blick, -13.0));
            }
        }
        let kann = {
            let e = self.hauptperson.bind();
            e.steuerbar && e.zustand == Zustand::Frei && !e.geduckt && self.hauptperson.is_on_floor()
        };
        if !kann || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        if self.traegt {
            let am_rand = er.x > k.x - 34.0 && er.x < k.y + 34.0;
            self.traegt = false;
            self.hauptperson.bind_mut().haende_voll = false;
            if am_rand {
                self.hineingelegt();
                self.tut = Tut::Klettert(-0.5);
                klang::spiele("holz_schlag", -11.0, 0.8, 0.05);
            } else if let Some(h) = &mut self.holz {
                h.set_position(Vector2::new(er.x, er.y - 5.0));
                klang::spiele("holz_schlag", -15.0, 1.0, 0.05);
            }
            return;
        }
        let liegt = self.holz.as_ref().map_or(Vector2::ZERO, |h| h.get_position());
        if !self.hauptperson.bind().haende_voll && (liegt.x - er.x).abs() < 36.0 && (liegt.y - er.y).abs() < 20.0 {
            self.hauptperson.bind_mut().greife("pfluecken", liegt.x);
            self.hauptperson.bind_mut().haende_voll = true;
            self.traegt = true;
            klang::spiele("greifen", -12.0, 0.9, 0.05);
        }
    }

    /// Schräg von unten links nach oben rechts.
    fn hineingelegt(&mut self) {
        let k = self.kuhle;
        if let Some(h) = &mut self.holz {
            h.set_position(Vector2::new((k.x + k.y) / 2.0 + 4.0, (k.z + k.w) / 2.0 - 2.0));
            h.set_rotation(-((k.w - k.z) / (k.y - k.x)).atan());
            h.set_z_index(-1);
        }
    }

    fn klettern(&mut self, t: f32) {
        self.tut = Tut::Klettert(t);
        if t < 0.0 {
            self.koerper.bind_mut().zeige("stehen", 1.0);
            return;
        }
        let k = self.kuhle;
        let ort = Vector2::new(lerp(k.x + 12.0, k.y + 14.0, t), lerp(k.w, k.z, (t * 1.15).min(1.0)));
        self.base_mut().set_global_position(ort);
        self.koerper.set_flip_h(false);
        self.koerper.bind_mut().zeige("laufen", 1.2);
        if t >= 1.0 {
            self.tut = Tut::Folgt;
            self.seit = 0.0;
            self.rufen(-12.0);
            spielstand::spielstand().bind_mut().welt.set(RETTUNG, true);
            spielstand::geschafft(&self.to_gd().upcast());
        }
    }

    fn folgen(&mut self, er: Vector2, hier: Vector2, delta: f32) {
        let zu_weit = er.x > self.bis;
        if zu_weit && self.tut == Tut::Folgt && hier.x > self.bis - 40.0 {
            self.tut = Tut::Bleibt;
            self.rufen(-12.0);
        } else if !zu_weit && self.tut == Tut::Bleibt {
            self.tut = Tut::Folgt;
        }
        let weg = er.x - hier.x;
        let ziel = if weg.abs() > WEIT || self.tempo > 0.0 && weg.abs() > NAH {
            (er.x - NAH * weg.signum()).min(self.bis)
        } else {
            hier.x
        };
        let eilt = weg.abs() > 110.0;
        let soll = if (ziel - hier.x).abs() < 2.0 {
            0.0
        } else if eilt {
            RENNT
        } else {
            GEHT + 0.6 * (weg.abs() - NAH)
        };
        self.tempo = hin_zu(self.tempo, soll, 260.0 * delta);
        let mut ort = hier;
        // Ist er schon weit voraus, holt es ihn außerhalb des Bildes ein.
        if weg.abs() > 420.0 && !zu_weit {
            ort.x = er.x - 300.0 * weg.signum();
        }
        ort.x = hin_zu(ort.x, ziel, self.tempo * delta);
        let welt = self.base().get_world_2d();
        let hoch = if weg.abs() > 420.0 { 300.0 } else { 40.0 };
        if let Some(y) = hilfe::boden_unter(welt, Vector2::new(ort.x, ort.y - hoch), 2.5 * hoch) {
            ort.y = if (y - ort.y).abs() > 90.0 { y } else { hin_zu(ort.y, y, 190.0 * delta) };
        }
        self.base_mut().set_global_position(ort);
        if self.tempo > 6.0 {
            self.steht = 0.0;
            self.koerper.set_flip_h(ziel < hier.x);
            let rennt = self.tempo > 86.0;
            let wie = self.tempo / if rennt { RENNT } else { GEHT };
            self.koerper.bind_mut().zeige(if rennt { "rennen" } else { "laufen" }, wie.clamp(0.7, 1.4));
        } else {
            self.steht += delta;
            self.koerper.set_flip_h(weg < 0.0);
            // Bleibt er eine Weile, frisst es, und irgendwann legt es sich hin.
            let was = if self.tut == Tut::Bleibt || self.steht < 2.0 {
                "stehen"
            } else if self.steht < 9.0 {
                "grasen"
            } else {
                "ducken"
            };
            self.koerper.bind_mut().zeige(was, 0.9);
        }
        self.ruft -= delta;
        if self.ruft < 0.0 {
            self.ruft = zufall(9.0, 19.0);
            if (er - hier).length() < 300.0 {
                self.rufen(-20.0);
            }
        }
    }

    #[func]
    pub fn was(&self) -> GString {
        GString::from(&format!("{:?}", self.tut))
    }
}
