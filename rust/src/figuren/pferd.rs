//! Ein wildes Pferd. Es grast und schaut auf, wenn jemand kommt. Wer stehen bleibt, zu dem kommt eins und senkt den
//! Kopf. Wer rennt, mit dem rennen alle mit. Zu tun gibt es dabei nichts.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, vorzeichen, zufall};
use crate::spiel::klang;

/// So nah muss er sein, damit es ihn bemerkt.
const BEMERKT: f32 = 150.0;
/// Näher darf ihm niemand kommen, der sich bewegt.
const ABSTAND: f32 = 36.0;
/// So lange steht er still, bis es kommt.
const GEDULD: f32 = 2.2;
const GALOPP: f32 = 158.0;
const SCHRITT: f32 = 27.0;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Tut {
    #[default]
    Grast,
    Schaut,
    Kommt,
    Beugt,
    Begleitet,
    Weicht,
    Rennt,
    Wandert,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Pferd {
    #[export]
    #[init(val = "pferd_falbe".into())]
    pub blattname: GString,
    /// Weiter läuft es nicht (x).
    #[export]
    pub von: f32,
    #[export]
    pub bis: f32,
    /// Damit am Ende nicht alle auf demselben Fleck stehen.
    #[export]
    pub platz: f32,

    #[var]
    pub tut: Tut,
    /// Es hat schon einmal den Kopf vor ihm gesenkt.
    #[var]
    pub vertraut: bool,
    seit: f32,
    bleibt: f32,
    ziel: f32,
    tempo: f32,
    verzug: f32,
    huf: f32,
    /// So lange steht er schon still.
    still: f32,

    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Pferd {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let blattname = self.blattname.clone();
        self.koerper.bind_mut().set_blattname(blattname);
        self.koerper.set_flip_h(hilfe::wurf() < 0.5);
        self.koerper.bind_mut().zeige("grasen", 0.8);
        self.bleibt = zufall(3.0, 8.0);
        self.base_mut().add_to_group("pferd");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        let v = self.hauptperson.get_velocity().x;
        let ruhig = v.abs() < 4.0 && self.hauptperson.is_on_floor();
        self.still = if ruhig { self.still + delta } else { 0.0 };
        let zu_ihm = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        let weg = zu_ihm.abs();
        if self.hauptperson.bind().rennt() && weg < 175.0 && !matches!(self.tut, Tut::Rennt | Tut::Wandert) {
            let ziel = if v > 0.0 { self.bis - self.platz } else { self.von + self.platz };
            if (ziel - self.base().get_global_position().x) * v > 40.0 {
                self.ziel = ziel;
                self.verzug = zufall(0.0, 0.4);
                self.beginne(Tut::Rennt);
                if self.erstes() {
                    klang::spiele_bei(&self.to_gd().upcast(), "wiehern", -13.0, 420.0, 0.08);
                }
            }
        }
        match self.tut {
            Tut::Grast => {
                self.gehe(0.0, delta);
                self.koerper.bind_mut().zeige("grasen", 0.8);
                if weg < BEMERKT && !ruhig || self.kommt_dran(weg) {
                    self.beginne(Tut::Schaut);
                    self.koerper.bind_mut().spiele_neu("heben", 1.0);
                } else if self.seit > self.bleibt {
                    self.schlendern();
                }
            }
            Tut::Schaut => {
                self.gehe(0.0, delta);
                self.wende(zu_ihm);
                if self.koerper.bind().bewegung() != "heben" || !self.koerper.is_playing() {
                    self.koerper.bind_mut().zeige("stehen", 1.0);
                }
                if weg < ABSTAND && !ruhig {
                    self.weiche(zu_ihm);
                } else if self.seit > 0.8 && self.kommt_dran(weg) {
                    self.beginne(Tut::Kommt);
                } else if weg > BEMERKT + 30.0 && self.seit > 2.5 || self.seit > 7.0 && !ruhig {
                    self.beginne(Tut::Grast);
                }
            }
            Tut::Kommt => {
                self.wende(zu_ihm);
                if !ruhig {
                    self.beginne(Tut::Schaut);
                } else if weg > ABSTAND - 4.0 {
                    self.gehe(vorzeichen(zu_ihm) * SCHRITT, delta);
                } else {
                    self.tempo = 0.0;
                    self.beginne(Tut::Beugt);
                    self.vertraut = true;
                    self.koerper.bind_mut().spiele_neu("beugen", 1.0);
                    klang::spiele_bei(&self.to_gd().upcast(), "schnauben", -12.0, 300.0, 0.08);
                }
            }
            Tut::Beugt => {
                if !ruhig {
                    // Einen Moment schaut es noch, dann kommt es mit.
                    self.koerper.bind_mut().zeige("stehen", 1.0);
                    self.beginne(Tut::Begleitet);
                } else {
                    self.koerper.bind_mut().zeige("beugen", 1.0);
                }
            }
            Tut::Begleitet => self.begleiten(zu_ihm, v, delta),
            Tut::Weicht => {
                self.gehe(-vorzeichen(zu_ihm) * SCHRITT * 1.9, delta);
                let x = self.base().get_global_position().x;
                if weg > 78.0 || x <= self.von + 1.0 || x >= self.bis - 1.0 {
                    self.beginne(Tut::Schaut);
                }
            }
            Tut::Rennt => {
                let rest = self.ziel - self.base().get_global_position().x;
                if self.seit < self.verzug {
                    self.wende(rest);
                } else if rest.abs() < 8.0 {
                    self.tempo = 0.0;
                    self.beginne(Tut::Schaut);
                } else {
                    let v = GALOPP.min(30.0 + rest.abs() * 1.6);
                    self.gehe(vorzeichen(rest) * v, delta);
                }
            }
            Tut::Wandert => {
                let rest = self.ziel - self.base().get_global_position().x;
                if rest.abs() < 3.0 {
                    self.tempo = 0.0;
                    self.beginne(Tut::Grast);
                } else {
                    self.gehe(vorzeichen(rest) * SCHRITT, delta);
                }
            }
        }
    }
}

#[godot_api]
impl Pferd {
    fn beginne(&mut self, tut: Tut) {
        self.tut = tut;
        self.seit = 0.0;
        self.bleibt = zufall(4.0, 10.0);
    }

    fn wende(&mut self, richtung: f32) {
        if richtung.abs() > 3.0 {
            self.koerper.set_flip_h(richtung < 0.0);
        }
    }

    /// Alle paar Sekunden ein Stück weiter, dort ist das Gras höher.
    fn schlendern(&mut self) {
        let x = self.base().get_global_position().x;
        let mitte = (self.von + self.bis) / 2.0;
        let weit = zufall(14.0, 40.0) * if wuerfelt_links(x, mitte) { -1.0 } else { 1.0 };
        self.ziel = (x + weit).clamp(self.von, self.bis);
        self.beginne(Tut::Wandert);
    }

    fn weiche(&mut self, zu_ihm: f32) {
        self.wende(-zu_ihm);
        self.beginne(Tut::Weicht);
    }

    /// Steht er lange genug still, kommt eins. Und zwar das, das ihm am nächsten ist.
    fn kommt_dran(&self, weg: f32) -> bool {
        self.still > GEDULD && weg < 200.0 && self.erstes()
    }

    fn erstes(&self) -> bool {
        let er = self.hauptperson.get_global_position().x;
        let ich = self.base().instance_id();
        let meins = (self.base().get_global_position().x - er).abs();
        self.base()
            .get_tree()
            .get_nodes_in_group("pferd")
            .iter_shared()
            .all(|p| p.instance_id() == ich || (p.cast::<Node2D>().get_global_position().x - er).abs() >= meins)
    }

    /// Geht hinter ihm her, bis dorthin, wo sein Land aufhört. Von dort schaut es ihm nach.
    fn begleiten(&mut self, zu_ihm: f32, v: f32, delta: f32) {
        if self.seit < 0.7 {
            self.wende(zu_ihm);
            return;
        }
        let x = self.base().get_global_position().x;
        let er = x + zu_ihm;
        let ziel = (er - vorzeichen(self.hauptperson.bind().blick) * 40.0).clamp(self.von, self.bis);
        let rest = ziel - x;
        if v.abs() < 4.0 && rest.abs() < 40.0 || rest.abs() < 4.0 {
            self.gehe(0.0, delta);
            self.wende(zu_ihm);
            self.koerper.bind_mut().zeige("stehen", 1.0);
        } else {
            self.gehe(vorzeichen(rest) * (rest.abs() * 2.2).clamp(18.0, 80.0), delta);
        }
        if er > self.bis + 260.0 || er < self.von - 260.0 {
            self.beginne(Tut::Grast);
        }
    }

    /// Ein Schritt mit diesem Tempo. Es bleibt auf dem Boden und in seinem Land.
    fn gehe(&mut self, tempo: f32, delta: f32) {
        self.tempo = hin_zu(self.tempo, tempo, 260.0 * delta);
        if self.tempo.abs() < 1.0 {
            return;
        }
        let mut ort = self.base().get_global_position();
        ort.x += self.tempo * delta;
        if !matches!(self.tut, Tut::Wandert) {
            ort.x = ort.x.clamp(self.von, self.bis);
        }
        let welt = self.base().get_world_2d();
        if let Some(y) = hilfe::boden_unter(welt, Vector2::new(ort.x, ort.y - 30.0), 90.0) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
        let (v, rennt) = (self.tempo.abs(), self.tempo.abs() > 85.0);
        self.wende(self.tempo * 10.0);
        let bewegung = if rennt { "rennen" } else { "laufen" };
        self.koerper.bind_mut().zeige(bewegung, if rennt { v / GALOPP } else { (v / 34.0).clamp(0.6, 1.8) });
        self.huf -= delta;
        if self.huf <= 0.0 {
            self.huf = if rennt { zufall(0.09, 0.17) } else { 0.42 * SCHRITT / v.max(20.0) };
            klang::spiele_bei(&self.to_gd().upcast(), "huf", if rennt { -13.0 } else { -24.0 }, 340.0, 0.16);
        }
    }

    #[func]
    fn koerper_bewegung(&self) -> GString {
        self.koerper.bind().bewegung().into()
    }

    /// Kommt von außerhalb des Bildes an eine andere Stelle und grast dort.
    #[func]
    pub fn kommt_nach(&mut self, her: Vector2, ziel: f32) {
        self.base_mut().set_global_position(her);
        (self.von, self.bis) = (ziel - 40.0, ziel + 40.0);
        self.ziel = ziel;
        self.beginne(Tut::Wandert);
    }
}

fn wuerfelt_links(x: f32, mitte: f32) -> bool {
    hilfe::wurf() < if x > mitte { 0.7 } else { 0.3 }
}
