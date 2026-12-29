//! Eine Bergziege. Sie kennt den Weg und geht ihn, ein Stück vor ihm her. Wo sie nicht hintritt, hält der Schnee nicht.
//! Fällt der Schatten des großen Vogels auf den Hang, rennt sie unter den nächsten Fels und duckt sich.

use godot::classes::Node2D;
use godot::prelude::*;

use crate::figuren::grosser_vogel::GrosserVogel;
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, lerp, zufall};
use crate::spiel::klang;

/// Kommt er näher, geht sie weiter.
const ABSTAND: f32 = 92.0;
/// Rennt er auf sie zu, rennt sie auch.
const SCHRECKT: f32 = 58.0;
const SCHRITT: f32 = 44.0;
const LAUF: f32 = 118.0;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Tut {
    #[default]
    Grast,
    Schaut,
    Geht,
    Springt,
    Duckt,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Ziege {
    #[export]
    #[init(val = "ziege_braun".into())]
    pub blattname: GString,
    /// Ihr Weg, Punkt für Punkt, in Weltkoordinaten.
    #[export]
    pub weg: PackedVector2Array,
    /// Von diesen Punkten springt sie zum nächsten, statt zu gehen.
    #[export]
    pub spruenge: PackedInt32Array,
    /// Hier ist sie unter dem Fels sicher (x).
    #[export]
    pub unterstand: PackedFloat32Array,
    /// Wie viel näher oder weiter sie ihn heranlässt.
    #[export]
    pub scheu: f32,

    #[var]
    pub tut: Tut,
    /// Am wievielten Punkt sie gerade steht.
    #[var]
    pub punkt: i32,
    seit: f32,
    bleibt: f32,
    tempo: f32,
    huf: f32,
    ab: Vector2,
    flucht: Option<f32>,
    vogel: Option<Gd<GrosserVogel>>,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Ziege {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let blattname = self.blattname.clone();
        self.koerper.bind_mut().set_blattname(blattname);
        self.koerper.bind_mut().zeige("grasen", zufall(0.7, 1.0));
        self.base_mut().add_to_group("ziege");
        self.bleibt = zufall(2.0, 6.0);
        // Kommt er mitten auf dem Weg dazu, sind sie auch schon so weit.
        self.vogel = self.base().get_tree().get_first_node_in_group("grosser_vogel").and_then(|v| v.try_cast().ok());
        let er = self.hauptperson.get_global_position().x;
        while (self.punkt as usize) + 1 < self.weg.len() && self.weg[self.punkt as usize].x < er + 40.0 {
            self.punkt += 1;
        }
        if let Some(p) = self.weg.as_slice().get(self.punkt as usize).copied() {
            self.base_mut().set_global_position(p);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let hier = self.base().get_global_position();
        let zu_ihm = self.hauptperson.get_global_position() - hier;
        if zu_ihm.x.abs() > 900.0 {
            return;
        }
        self.seit += delta;
        let gefahr = self.vogel.as_ref().is_some_and(|v| v.bind().sucht());
        if self.tut == Tut::Springt {
            self.springen(delta);
            return;
        }
        if gefahr {
            self.fliehen(hier, delta);
            return;
        }
        self.flucht = None;
        let naechster = self.punkt as usize + 1;
        let grenze = ABSTAND + self.scheu;
        // Er steht hinter ihr und kommt näher: weiter. Ist er schon vorbei, geht sie hinterher.
        let soll_weiter = naechster < self.weg.len() && zu_ihm.x > -grenze && zu_ihm.y.abs() < 190.0;
        match self.tut {
            Tut::Grast | Tut::Schaut | Tut::Duckt => {
                if soll_weiter && self.seit > 0.35 {
                    self.beginne(Tut::Geht);
                } else if zu_ihm.length() < 190.0 && self.tut == Tut::Grast && self.seit > 1.0 {
                    self.beginne(Tut::Schaut);
                    self.koerper.set_flip_h(zu_ihm.x < 0.0);
                    self.koerper.bind_mut().zeige("stehen", 1.0);
                    if hilfe::wurf() < 0.3 {
                        self.ton("ziege", -19.0);
                    }
                } else if self.tut != Tut::Grast && self.seit > self.bleibt {
                    self.beginne(Tut::Grast);
                    self.koerper.bind_mut().zeige("grasen", zufall(0.7, 1.0));
                }
            }
            Tut::Geht => {
                let Some(ziel) = self.weg.as_slice().get(naechster).copied() else {
                    self.beginne(Tut::Grast);
                    return;
                };
                if self.spruenge.as_slice().contains(&self.punkt) {
                    self.ab = hier;
                    self.koerper.set_flip_h(ziel.x < hier.x);
                    self.koerper.bind_mut().spiele_neu("springen", 1.0);
                    self.beginne(Tut::Springt);
                    return;
                }
                let eilig = zu_ihm.x.abs() < SCHRECKT || self.hauptperson.bind().rennt();
                self.gehe(ziel.x, if eilig { LAUF } else { SCHRITT }, delta);
                if (ziel.x - self.base().get_global_position().x).abs() < 2.0 {
                    self.punkt += 1;
                    let weiter = self.punkt as usize + 1 < self.weg.len()
                        && (self.spruenge.as_slice().contains(&self.punkt) || zu_ihm.x > -grenze);
                    if !weiter {
                        self.beginne(Tut::Schaut);
                        self.koerper.bind_mut().zeige("stehen", 1.0);
                    }
                }
            }
            Tut::Springt => {}
        }
    }
}

#[godot_api]
impl Ziege {
    fn beginne(&mut self, tut: Tut) {
        self.tut = tut;
        self.seit = 0.0;
        self.bleibt = zufall(2.5, 6.0);
        if tut != Tut::Geht {
            self.tempo = 0.0;
        }
    }

    fn ton(&self, name: &str, db: f32) {
        klang::spiele_bei(&self.to_gd().upcast(), name, db, 420.0, 0.1);
    }

    fn springen(&mut self, delta: f32) {
        let _ = delta;
        let ziel = self.weg[self.punkt as usize + 1];
        let weg = ziel - self.ab;
        let dauer = (weg.length() / 150.0).clamp(0.34, 0.8);
        let t = (self.seit / dauer).min(1.0);
        let bogen = 4.0 * t * (1.0 - t) * (16.0 + 0.5 * weg.y.abs().min(40.0));
        let ort = Vector2::new(lerp(self.ab.x, ziel.x, t), lerp(self.ab.y, ziel.y, t) - bogen);
        self.base_mut().set_global_position(ort);
        if t >= 1.0 {
            self.punkt += 1;
            self.ton("schritt_schnee", -14.0);
            self.beginne(Tut::Geht);
            if self.punkt as usize + 1 >= self.weg.len() {
                self.beginne(Tut::Schaut);
            }
        }
    }

    /// Weg unter den nächsten Fels, egal in welche Richtung er liegt.
    fn fliehen(&mut self, hier: Vector2, delta: f32) {
        let nah = |x: &&f32| (**x - hier.x).abs();
        let sicher = self.unterstand.as_slice().iter().min_by(|a, b| nah(a).total_cmp(&nah(b))).copied();
        let ziel = self.flucht.or(sicher.map(|x| x + zufall(-13.0, 13.0)));
        self.flucht = ziel;
        let Some(ziel) = ziel.filter(|z| (z - hier.x).abs() < 420.0) else {
            return;
        };
        if (ziel - hier.x).abs() < 3.0 {
            if self.tut != Tut::Duckt {
                self.beginne(Tut::Duckt);
                self.koerper.bind_mut().zeige("ducken", 1.0);
                // Von hier aus geht es nachher weiter.
                let weiter = self.weg.as_slice().iter().position(|p| p.x > hier.x).unwrap_or(self.weg.len());
                self.punkt = (weiter as i32 - 1).max(0);
            }
            return;
        }
        if self.tut != Tut::Geht {
            self.beginne(Tut::Geht);
            if hilfe::wurf() < 0.4 {
                self.ton("ziege", -13.0);
            }
        }
        self.gehe(ziel, LAUF * 1.15, delta);
    }

    fn gehe(&mut self, ziel: f32, tempo: f32, delta: f32) {
        self.tempo = hin_zu(self.tempo, tempo, 220.0 * delta);
        let mut ort = self.base().get_global_position();
        self.koerper.set_flip_h(ziel < ort.x);
        ort.x = hin_zu(ort.x, ziel, self.tempo * delta);
        let welt = self.base().get_world_2d();
        if let Some(y) = hilfe::boden_unter(welt, Vector2::new(ort.x, ort.y - 26.0), 80.0) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
        let rennt = self.tempo > 80.0;
        let wie = if rennt { self.tempo / LAUF } else { self.tempo / SCHRITT };
        self.koerper.bind_mut().zeige(if rennt { "rennen" } else { "laufen" }, wie.clamp(0.6, 1.4));
        self.huf -= delta;
        if self.huf < 0.0 {
            self.huf = if rennt { 0.16 } else { 0.32 };
            klang::spiele_bei(&self.to_gd().upcast(), "schritt_schnee", -25.0, 260.0, 0.2);
        }
    }

    #[func]
    fn duckt_sich(&self) -> bool {
        self.tut == Tut::Duckt
    }
}
