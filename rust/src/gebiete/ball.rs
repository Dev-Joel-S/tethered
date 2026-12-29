//! Der Ball. Rollt, springt, lässt sich aufheben und wieder hinlegen.

use std::f32::consts::TAU;

use godot::classes::{ISprite2D, Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::treppe::Treppe;
use crate::hilfe::{hin_zu, vorzeichen};
use crate::spiel::klang;

const RADIUS: f32 = 4.0;
pub const SCHWERE: f32 = 560.0;
/// So nah muss die Hauptperson sein, um ihn aufzuheben.
const GREIFWEITE: f32 = 18.0;
/// So viel vom Schwung bleibt beim Aufspringen, und ab wann er nur noch rollt.
const PRALL: f32 = 0.56;
const ROLLT_AB: f32 = 46.0;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Lage {
    /// Das Kind spielt mit ihm und bestimmt, wo er ist.
    #[default]
    Gebunden,
    Frei,
    Getragen,
}

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Ball {
    /// Weiter rollt er in keine Richtung (x).
    #[export]
    #[init(val = 30.0)]
    pub von: f32,
    #[export]
    #[init(val = 2950.0)]
    pub bis: f32,
    /// Höhe der Straße.
    #[export]
    #[init(val = 200.0)]
    pub strasse: f32,
    /// Ab hier rollt er ein Stück, wenn man ihn mit dem Fuß streift.
    #[export]
    #[init(val = 2600.0)]
    pub stups_ab: f32,

    lage: Lage,
    tempo: Vector2,
    bremse: f32,
    drehung: f32,
    am_boden: bool,
    gehoben: f32,
    /// Liegt oder springt auf der Treppe oder der Terrasse. Auf der Straße rollt er darunter vorbei.
    oben: bool,
    /// Die Hauptperson war seit dem letzten Mal weit genug weg, um ihn wieder anzustoßen.
    stups_bereit: bool,

    #[init(node = "../Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,
    #[init(node = "../../Welt/Treppe")]
    treppe: OnReady<Gd<Treppe>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Ball {
    fn physics_process(&mut self, delta: f64) {
        let greift = self.greift();
        match self.lage {
            Lage::Gebunden => {}
            Lage::Getragen => {
                if self.hauptperson.bind().zustand != Zustand::Frei || (greift && !self.treppe.bind().am_fuss()) {
                    self.ablegen();
                } else {
                    self.in_die_hand();
                }
            }
            Lage::Frei => {
                self.rollen(delta as f32);
                if greift && self.in_reichweite() {
                    self.lage = Lage::Getragen;
                    self.gehoben = 0.0;
                    self.in_die_hand();
                    klang::spiele("greifen", -17.0, 1.5, 0.06);
                }
            }
        }
    }
}

#[godot_api]
impl Ball {
    /// Liegt still am Boden.
    #[func]
    pub fn ruht(&self) -> bool {
        self.lage == Lage::Frei && self.am_boden && self.tempo.length() < 1.0
    }

    #[func]
    pub fn getragen(&self) -> bool {
        self.lage == Lage::Getragen
    }

    /// Das Kind hat ihn wieder.
    pub fn binden(&mut self) {
        if self.lage == Lage::Getragen {
            self.hauptperson.bind_mut().zugreifen();
        }
        self.lage = Lage::Gebunden;
        self.tempo = Vector2::ZERO;
    }

    /// Fliegt und rollt los und bleibt ungefähr bei `ziel` liegen.
    pub fn los(&mut self, tempo: Vector2, ziel: f32) {
        self.lage = Lage::Frei;
        self.am_boden = false;
        self.oben = false;
        self.tempo = tempo;
        // In der Luft bremst nichts, also zählt nur, was nach den Sprüngen vom Weg noch übrig ist.
        let ort = self.base().get_global_position();
        let hoehe = (self.strasse - RADIUS - ort.y).max(0.0);
        let mut fall = (tempo.y * tempo.y + 2.0 * SCHWERE * hoehe).sqrt();
        let mut luft = (fall - tempo.y) / SCHWERE;
        while fall > ROLLT_AB {
            fall *= PRALL;
            luft += 2.0 * fall / SCHWERE;
        }
        let rest = ((ziel - ort.x).abs() - tempo.x.abs() * luft).max(1.0);
        self.bremse = tempo.x * tempo.x / (2.0 * rest);
    }

    /// Die Hauptperson legt ihn vor sich hin.
    #[func]
    pub fn ablegen(&mut self) {
        if self.lage != Lage::Getragen {
            return;
        }
        let blick = self.hauptperson.bind().blick;
        self.lage = Lage::Frei;
        self.am_boden = false;
        self.oben = self.treppe.bind().drauf;
        self.stups_bereit = false;
        self.tempo = Vector2::new(blick * 14.0, 0.0);
        self.bremse = 34.0;
        klang::spiele("greifen", -20.0, 1.3, 0.06);
    }

    fn greift(&self) -> bool {
        let hauptperson = self.hauptperson.bind();
        hauptperson.steuerbar
            && hauptperson.zustand == Zustand::Frei
            && !hauptperson.auswahl_offen
            && self.hauptperson.is_on_floor()
            && Input::singleton().is_action_just_pressed("hochziehen")
    }

    fn in_reichweite(&self) -> bool {
        let weg = self.base().get_global_position() - self.hauptperson.get_global_position();
        weg.x.abs() < GREIFWEITE && weg.y.abs() < 16.0
    }

    fn in_die_hand(&mut self) {
        let hand = {
            let hauptperson = self.hauptperson.bind();
            let koerper = &hauptperson.koerper;
            koerper.get_position() + koerper.bind().hand()
        };
        let ort =
            self.hauptperson.get_global_position() + hand + Vector2::new(self.hauptperson.bind().blick * 1.5, 1.5);
        // Beim Aufheben kommt er in ein paar Bildern hoch, danach bleibt er in der Hand.
        self.gehoben = (self.gehoben + 0.12).min(1.0);
        let ort = self.base().get_global_position().lerp(ort, self.gehoben);
        self.base_mut().set_global_position(ort);
    }

    /// Höhe des Bodens unter dem Ball und ob es dort die Treppe hinuntergeht.
    fn boden(&mut self, ort: Vector2) -> (f32, bool) {
        let treppe = self.treppe.bind();
        let stufe = treppe.stand(ort.x);
        let schraeg = treppe.schraeg(ort.x);
        drop(treppe);
        self.oben = stufe.is_some_and(|y| self.oben || (y < self.strasse - 3.0 && ort.y + RADIUS <= y + 1.0));
        match stufe {
            Some(y) if self.oben => (y, schraeg),
            _ => (self.strasse, false),
        }
    }

    fn rollen(&mut self, delta: f32) {
        self.gestupst();
        if self.ruht() {
            return;
        }
        let vorher = self.base().get_global_position();
        self.tempo.y += SCHWERE * delta;
        let mut ort = vorher + self.tempo * delta;
        if ort.x < self.von || ort.x > self.bis {
            ort.x = ort.x.clamp(self.von, self.bis);
            self.tempo.x *= -0.3;
        }
        let (boden, schraeg) = self.boden(vorher);
        self.am_boden = ort.y + RADIUS >= boden;
        if self.am_boden {
            ort.y = boden - RADIUS;
            if self.tempo.y > ROLLT_AB {
                let laut = -26.0 + (self.tempo.y / 24.0).min(12.0);
                klang::spiele_bei(&self.to_gd().upcast(), "ball", laut, 360.0, 0.07);
                self.tempo.y *= -PRALL;
            } else {
                self.tempo.y = 0.0;
            }
            self.tempo.x =
                if schraeg { self.tempo.x - 150.0 * delta } else { hin_zu(self.tempo.x, 0.0, self.bremse * delta) };
        }
        self.drehung = (self.drehung + (ort.x - vorher.x) / RADIUS).rem_euclid(TAU);
        let bild = (self.drehung / TAU * 8.0) as i32 % 8;
        let mut ich = self.base_mut();
        ich.set_global_position(ort);
        ich.set_frame(bild);
    }

    /// Hinter der Ecke stößt die Hauptperson im Vorbeigehen leicht dagegen.
    fn gestupst(&mut self) {
        let weg = self.base().get_global_position() - self.hauptperson.get_global_position();
        if weg.x.abs() > 16.0 {
            self.stups_bereit = true;
        }
        let v = self.hauptperson.get_velocity().x;
        if self.stups_bereit
            && self.ruht()
            && weg.x.abs() < 6.0
            && weg.y.abs() < 10.0
            && v.abs() > 20.0
            && self.base().get_global_position().x > self.stups_ab
        {
            self.stups_bereit = false;
            self.tempo.x = vorzeichen(v) * 30.0;
            self.bremse = 46.0;
            klang::spiele_bei(&self.to_gd().upcast(), "ball", -25.0, 300.0, 0.07);
        }
    }
}
