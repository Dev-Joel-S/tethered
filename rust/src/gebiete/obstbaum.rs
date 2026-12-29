//! Ein Baum voller Obst. Er schüttelt, etwas fällt herunter, und er isst es. Über Nacht wächst alles nach.
//! Wie gut es schmeckt, entscheidet nicht der Baum, siehe gebiete/tal.rs.

use godot::classes::{INode2D, Input, Node2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, zufall};
use crate::spiel::klang;

const SCHWER: f32 = 420.0;

#[derive(Clone, Copy, PartialEq)]
enum Wo {
    Haengt,
    Faellt(f32),
    Liegt,
    Weg,
}

struct Frucht {
    daheim: Vector2,
    wo: Wo,
    bild: Gd<Sprite2D>,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Obstbaum {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// 0 Birnen, 1 Pflaumen, 2 Orangen
    #[export]
    pub sorte: i32,
    /// Wo etwas hängt, vom Fuß des Stamms aus.
    #[export]
    pub fruechte: PackedVector2Array,

    wackelt: f32,
    zeit: f32,
    /// Er hat es in der Hand und beißt gleich hinein.
    isst: Option<f32>,
    baum: Option<Gd<Sprite2D>>,
    obst: Vec<Frucht>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Obstbaum {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("obstbaum");
        if let Some(t) = self.textur.clone() {
            let mut b = Sprite2D::new_alloc();
            b.set_texture(&t);
            b.set_centered(false);
            b.set_offset(Vector2::new(-(t.get_width() as f32 / 2.0).floor(), 3.0 - t.get_height() as f32));
            self.base_mut().add_child(&b);
            self.baum = Some(b);
        }
        let blatt = load::<Texture2D>("res://assets/grafik/tal/obst.png");
        for ort in self.fruechte.to_vec() {
            let mut b = Sprite2D::new_alloc();
            b.set_texture(&blatt);
            b.set_hframes(4);
            b.set_frame(self.sorte.clamp(0, 2));
            b.set_position(ort);
            self.base_mut().add_child(&b);
            self.obst.push(Frucht { daheim: ort, wo: Wo::Haengt, bild: b });
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let hier = self.base().get_global_position();
        let er = self.hauptperson.get_global_position() - hier;
        if er.x.abs() > 500.0 {
            return;
        }
        self.zeit += delta;
        self.wackelt = (self.wackelt - delta).max(0.0);
        let neigt = 0.02 * self.wackelt * (self.zeit * 38.0).sin();
        if let Some(b) = &mut self.baum {
            b.set_rotation(neigt);
        }
        self.fallen(hier, delta);
        if let Some(rest) = &mut self.isst {
            *rest -= delta;
            if *rest < 0.0 {
                self.isst = None;
                let (sorte, ort) = (self.sorte, self.hauptperson.get_global_position() - Vector2::new(0.0, 20.0));
                self.signals().gegessen().emit(sorte, ort);
            }
            return;
        }
        let kann = {
            let e = self.hauptperson.bind();
            e.steuerbar && e.zustand == Zustand::Frei && !e.geduckt && !e.haende_voll && self.hauptperson.is_on_floor()
        };
        if !kann || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let nah = (0..self.obst.len())
            .filter(|&i| self.obst[i].wo == Wo::Liegt)
            .find(|&i| (self.obst[i].bild.get_position() - er).length() < 20.0);
        if let Some(i) = nah {
            let x = hier.x + self.obst[i].bild.get_position().x;
            self.obst[i].wo = Wo::Weg;
            self.obst[i].bild.hide();
            self.hauptperson.bind_mut().greife("pfluecken", x);
            self.isst = Some(0.9);
        } else if er.x.abs() < 22.0 && er.y.abs() < 16.0 {
            self.schuetteln(hier.x);
        }
    }
}

#[godot_api]
impl Obstbaum {
    #[signal]
    pub fn gegessen(sorte: i32, ort: Vector2);

    fn schuetteln(&mut self, x: f32) {
        self.wackelt = 0.7;
        self.hauptperson.bind_mut().greife("greifen", x + 6.0);
        klang::spiele_bei(&self.to_gd().upcast(), "schritt_laub", -9.0, 300.0, 0.1);
        let haengt: Vec<usize> = (0..self.obst.len()).filter(|&i| self.obst[i].wo == Wo::Haengt).collect();
        if !haengt.is_empty() {
            self.obst[haengt[hilfe::zufallszahl(haengt.len())]].wo = Wo::Faellt(0.0);
        }
    }

    fn fallen(&mut self, hier: Vector2, delta: f32) {
        let welt = self.base().get_world_2d();
        let mut auf = None;
        for f in &mut self.obst {
            let Wo::Faellt(tempo) = f.wo else {
                continue;
            };
            let tempo = tempo + SCHWER * delta;
            let mut ort = f.bild.get_position() + Vector2::new(0.0, tempo * delta);
            let unten = hilfe::boden_unter(welt.clone(), hier + ort - Vector2::new(0.0, 12.0), 30.0);
            f.wo = Wo::Faellt(tempo);
            if let Some(y) = unten.filter(|y| hier.y + ort.y > y - 5.0) {
                ort.y = y - 4.0 - hier.y;
                f.wo = Wo::Liegt;
                auf = Some(f.bild.clone());
            }
            f.bild.set_position(ort);
        }
        if let Some(b) = auf {
            klang::spiele_bei(&b.upcast(), "obst_faellt", -12.0, 300.0, 0.1);
        }
    }

    #[func]
    fn neuer_tag(&mut self) {
        for f in &mut self.obst {
            f.wo = Wo::Haengt;
            f.bild.set_position(f.daheim + Vector2::new(zufall(-1.0, 1.0).round(), 0.0));
            f.bild.show();
        }
    }

    /// Wo das Nächste liegt, das er aufheben kann. Für den Bot.
    #[func]
    fn liegt_bei(&self) -> f32 {
        let hier = self.base().get_global_position().x;
        let da = self.obst.iter().find(|f| f.wo == Wo::Liegt);
        da.map_or(-1.0, |f| hier + f.bild.get_position().x)
    }
}
