//! Die Treppe am Ende der Straße und die Terrasse darüber.
//!
//! Unten führt die Straße an ihr vorbei. Hinauf kommt, wer am Fuß nach oben drückt oder auf die Stufen
//! springt. Bis dahin liegt sie auf einer eigenen Kollisionsebene, die die Hauptperson nicht berührt.
//! Der Ursprung ist die vordere Kante der ersten Stufe.

use godot::classes::{CollisionPolygon2D, IStaticBody2D, Input, Sprite2D, StaticBody2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::spiel::klang;
use crate::ui::gedanken;

/// Kollisionsebene 4, siehe Projekteinstellungen.
pub const EBENE: i32 = 4;
/// So weit steht der Kasten einer Figur über ihrer Mitte vor.
const HALBE_BREITE: f32 = 4.0;
/// So nah am Fuß zählt der Druck nach oben.
const GRIFF: f32 = 14.0;

#[derive(GodotClass)]
#[class(init, base = StaticBody2D)]
pub struct Treppe {
    #[export]
    #[init(val = 32)]
    pub stufen: i32,
    #[export]
    #[init(val = 6.0)]
    pub tritt: f32,
    #[export]
    #[init(val = 4.0)]
    pub steigung: f32,
    /// Länge der Terrasse hinter der obersten Stufe.
    #[export]
    #[init(val = 900.0)]
    pub terrasse: f32,
    /// Ist das Törchen am Fuß offen?
    #[export]
    pub offen: bool,

    /// Die Hauptperson ist gerade auf der Treppe oder oben auf der Terrasse.
    #[var]
    pub drauf: bool,

    #[init(node = "Tor")]
    tor: OnReady<Gd<Sprite2D>>,
    #[init(node = "../../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Treppe {
    fn ready(&mut self) {
        let (breite, hoehe) = (self.breite(), self.hoehe());
        // Der Kasten der Figur stößt mit der Kante an, deshalb beginnt die Schräge einen Punkt später.
        let schraege = [
            Vector2::new(1.0, 0.0),
            Vector2::new(1.0 + breite, -hoehe),
            Vector2::new(1.0 + breite, 14.0 - hoehe),
            Vector2::new(23.0, 0.0),
        ];
        let ende = breite + self.terrasse;
        let oben = [
            Vector2::new(1.0 + breite, -hoehe),
            Vector2::new(ende, -hoehe),
            Vector2::new(ende, 14.0 - hoehe),
            Vector2::new(1.0 + breite, 14.0 - hoehe),
        ];
        let mut ich = self.base_mut();
        ich.set_physics_process_priority(-10);
        ich.set_collision_layer(0);
        ich.set_collision_layer_value(EBENE, true);
        ich.set_collision_mask(0);
        ich.add_to_group("treppe");
        for ecken in [schraege, oben] {
            let mut form = CollisionPolygon2D::new_alloc();
            form.set_polygon(&PackedVector2Array::from(ecken));
            ich.add_child(&form);
        }
    }

    fn physics_process(&mut self, _delta: f64) {
        self.tor.set_frame(self.offen as i32);
        self.ruetteln();
        let vorher = self.drauf;
        self.drauf = self.offen && self.traegt();
        if self.drauf != vorher {
            let drauf = self.drauf;
            self.hauptperson.set_collision_mask_value(EBENE, drauf);
        }
    }
}

#[godot_api]
impl Treppe {
    fn breite(&self) -> f32 {
        self.stufen as f32 * self.tritt
    }

    fn hoehe(&self) -> f32 {
        self.stufen as f32 * self.steigung
    }

    /// Höhe der Füße einer Figur, deren Mitte bei x steht (Weltkoordinaten). Links vom Fuß gibt es keine.
    pub fn stand(&self, x: f32) -> Option<f32> {
        let hier = self.base().get_global_position();
        let weg = x + HALBE_BREITE - hier.x - 1.0;
        (weg >= 0.0).then(|| hier.y - (weg * self.steigung / self.tritt).min(self.hoehe()))
    }

    /// Steigt es bei x an?
    pub fn schraeg(&self, x: f32) -> bool {
        let weg = x - self.base().get_global_position().x;
        (-3.0..self.breite()).contains(&weg)
    }

    /// Mitte der Stufe mit dieser Nummer, von 1 an gezählt.
    #[func]
    pub fn stufe_x(&self, nummer: i32) -> f32 {
        self.base().get_global_position().x + (nummer as f32 - 0.5) * self.tritt
    }

    /// Steht die Hauptperson unten so, dass „hoch“ sie auf die Treppe bringt?
    #[func]
    pub fn am_fuss(&self) -> bool {
        self.offen && !self.drauf && self.davor()
    }

    fn davor(&self) -> bool {
        let hier = self.base().get_global_position();
        let ort = self.hauptperson.get_global_position();
        (ort.x - hier.x).abs() < GRIFF && ort.y > hier.y - 14.0
    }

    #[func]
    pub fn oeffnen(&mut self) {
        if !self.offen {
            self.offen = true;
            klang::spiele_bei(&self.to_gd().upcast(), "tor", -13.0, 420.0, 0.0);
        }
    }

    /// Solange das Törchen zu ist, rüttelt er daran. So merkt man, dass hier später etwas geht.
    fn ruetteln(&mut self) {
        if self.offen || !self.davor() || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let h = self.hauptperson.bind();
        if !h.steuerbar || h.auswahl_offen || h.zustand != Zustand::Frei {
            return;
        }
        drop(h);
        klang::spiele_bei(&self.to_gd().upcast(), "tor", -17.0, 420.0, 0.1);
        gedanken::denke(&self.to_gd().upcast(), &"zu … noch".into());
    }

    fn traegt(&mut self) -> bool {
        let hier = self.base().get_global_position();
        let ort = self.hauptperson.get_global_position();
        let Some(boden) = self.stand(ort.x) else {
            return false;
        };
        if self.drauf {
            return ort.y < boden + 6.0;
        }
        // Von oben kommt er nach einem Sprung. Knapp über der Straße ist es nur die Straße.
        if ort.y <= boden + 0.5 && boden < hier.y - 3.0 {
            return true;
        }
        let will = self.hauptperson.bind().steuerbar
            && self.hauptperson.bind().zustand == Zustand::Frei
            && !self.hauptperson.bind().auswahl_offen
            && Input::singleton().is_action_pressed("hochziehen");
        if !will || !self.am_fuss() {
            return false;
        }
        // Er steht schon ein Stück unter der Schräge: sanft anheben statt springen.
        let y = (ort.y - 1.5).max(boden);
        self.hauptperson.set_global_position(Vector2::new(ort.x, y));
        y <= boden + 0.01
    }
}
