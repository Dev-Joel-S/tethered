//! Sprite einer Figur. Kennt für jedes Bild die Lage von Kopf und Hand.

use std::rc::Rc;

use godot::classes::{AnimatedSprite2D, IAnimatedSprite2D};
use godot::prelude::*;

use crate::figuren::blatt::{Blatt, Stelle};

#[derive(GodotClass)]
#[class(init, tool, base = AnimatedSprite2D)]
pub struct Koerper {
    /// Name des Figurenblatts in assets/grafik/figuren/ ohne Endung.
    #[export]
    #[var(set = set_blattname)]
    #[init(val = "hauptperson".into())]
    pub blattname: GString,

    blatt: Option<Rc<Blatt>>,
    /// Die Bewegung, die gerade läuft.
    jetzt: String,
    /// Das Bild, das der letzte Aufruf von `schritt` gesehen hat.
    gesehen: (String, i32),

    base: Base<AnimatedSprite2D>,
}

#[godot_api]
impl IAnimatedSprite2D for Koerper {
    fn ready(&mut self) {
        self.laden();
    }
}

#[godot_api]
impl Koerper {
    #[func]
    pub fn set_blattname(&mut self, wert: GString) {
        self.blattname = wert;
        self.laden();
    }

    fn laden(&mut self) {
        self.base_mut().set_centered(false);
        let Some(blatt) = Blatt::lade(&self.blattname.to_string()) else {
            return;
        };
        let start = if blatt.hat("stehen") { "stehen".to_string() } else { blatt.erste.clone() };
        {
            let mut ich = self.base_mut();
            ich.set_sprite_frames(&blatt.bilder);
            ich.set_offset(blatt.versatz);
        }
        self.blatt = Some(blatt);
        self.starte(&start);
    }

    fn starte(&mut self, bewegung: &str) {
        self.jetzt.clear();
        self.jetzt.push_str(bewegung);
        self.base_mut().play_ex().name(bewegung).done();
    }

    /// Wechselt zu einer Bewegung. Läuft sie schon, läuft sie einfach weiter.
    pub fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.base_mut().set_speed_scale(tempo);
        let schleife = self.blatt.as_ref().is_some_and(|b| b.schleife(bewegung));
        if self.jetzt != bewegung || (schleife && !self.base().is_playing()) {
            self.starte(bewegung);
        }
    }

    /// Startet eine Bewegung von vorn, auch wenn sie schon läuft.
    pub fn spiele_neu(&mut self, bewegung: &str, tempo: f32) {
        {
            let mut ich = self.base_mut();
            ich.set_speed_scale(tempo);
            ich.stop();
        }
        self.starte(bewegung);
    }

    /// Spielt eine Bewegung einmal rückwärts.
    pub fn rueckwaerts(&mut self, bewegung: &str) {
        self.jetzt = bewegung.to_string();
        let mut ich = self.base_mut();
        ich.set_speed_scale(1.0);
        ich.stop();
        ich.play_backwards_ex().name(bewegung).done();
    }

    /// Meldet einmal je Schritt, welcher Fuß gerade aufsetzt. 0 ist der vordere.
    pub fn schritt(&mut self) -> Option<usize> {
        let bild = self.base().get_frame();
        if self.gesehen.1 == bild && self.gesehen.0 == self.jetzt {
            return None;
        }
        self.gesehen = (self.jetzt.clone(), bild);
        self.blatt.as_ref()?.schritt(&self.jetzt, bild)
    }

    /// Wie weit die laufende Bewegung ist, 0 bis 1.
    pub fn fortschritt(&self) -> f32 {
        let ich = self.base();
        let anzahl = ich.get_sprite_frames().map_or(1, |b| b.get_frame_count(&self.jetzt)).max(1);
        (ich.get_frame() as f32 + ich.get_frame_progress()) / anzahl as f32
    }

    pub fn bewegung(&self) -> &str {
        &self.jetzt
    }

    #[func]
    pub fn kopf(&self) -> Vector2 {
        self.stelle(Stelle::Kopf)
    }

    /// Wo der Kopf in einem bestimmten Bild sitzt.
    pub fn kopf_bei(&self, bewegung: &str, bild: i32, links: bool) -> Vector2 {
        let kopf = self.blatt.as_ref().map(|b| b.punkt(Stelle::Kopf, bewegung, bild, links));
        kopf.unwrap_or_default()
    }

    #[func]
    pub fn hand(&self) -> Vector2 {
        self.stelle(Stelle::Hand)
    }

    fn stelle(&self, stelle: Stelle) -> Vector2 {
        let Some(blatt) = &self.blatt else {
            return Vector2::ZERO;
        };
        let p = blatt.punkt(stelle, &self.jetzt, self.base().get_frame(), self.base().is_flipped_h());
        p * self.base().get_scale().abs()
    }

    /// Wo die Hand in einem bestimmten Bild einer Bewegung ist.
    pub fn hand_bei(&self, bewegung: &str, bild: i32, gespiegelt: bool) -> Vector2 {
        self.blatt.as_ref().map_or(Vector2::ZERO, |b| b.punkt(Stelle::Hand, bewegung, bild, gespiegelt))
    }
}
