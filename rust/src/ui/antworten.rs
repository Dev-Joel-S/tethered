//! Die Antworten unter der Hauptperson. Schweigen steht immer als letzter Eintrag da.

use godot::classes::Font;
use godot::prelude::*;

use crate::hilfe::{hin_zu, lebt};
use crate::spiel::bild::raste;
use crate::ui::{SCHRIFTGROESSE, schrift, textbreite};

const ZEILE: f32 = 14.0;
const HELL: Color = Color::from_rgb(0.95, 0.96, 0.93);
const MATT: Color = Color::from_rgb(0.56, 0.62, 0.65);
const GRUND: Color = Color::from_rgba(0.03, 0.04, 0.055, 0.72);

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Antworten {
    pub figur: Option<Gd<Node2D>>,
    pub texte: Vec<String>,
    pub wahl: usize,

    breite: f32,
    ziel_alpha: f32,
    #[init(val = OnReady::new(schrift))]
    schrift: OnReady<Gd<Font>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Antworten {
    fn ready(&mut self) {
        self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
    }

    fn physics_process(&mut self, delta: f64) {
        let mut ton = self.base().get_modulate();
        ton.a = hin_zu(ton.a, self.ziel_alpha, delta as f32 * 5.0);
        self.base_mut().set_modulate(ton);
        let Some(figur) = lebt(&self.figur).filter(|_| ton.a > 0.0) else {
            return;
        };
        let Some(fenster) = self.base().get_viewport() else {
            return;
        };
        let punkt = fenster.get_canvas_transform() * figur.get_global_position();
        let x = (punkt.x - self.breite / 2.0).min(474.0 - self.breite).max(6.0);
        let y = (punkt.y + 9.0).min(266.0 - self.hoehe());
        self.base_mut().set_position(raste(Vector2::new(x, y)));
    }

    fn draw(&mut self) {
        let schrift = self.schrift.clone();
        let flaeche = Rect2::from_components(0.0, 0.0, self.breite, self.hoehe());
        self.base_mut().draw_rect(flaeche, GRUND);
        for (i, text) in self.texte.clone().iter().enumerate() {
            let y = 3.0 + i as f32 * ZEILE;
            let gewaehlt = i == self.wahl;
            let mut ich = self.base_mut();
            if gewaehlt {
                ich.draw_rect(Rect2::from_components(3.0, y + 1.0, 2.0, ZEILE - 3.0), HELL);
            }
            let ort = Vector2::new(if gewaehlt { 12.0 } else { 10.0 }, y + 10.0);
            ich.draw_string_ex(&schrift, ort, text)
                .font_size(SCHRIFTGROESSE)
                .modulate(if gewaehlt { HELL } else { MATT })
                .done();
        }
    }
}

#[godot_api]
impl Antworten {
    fn hoehe(&self) -> f32 {
        self.texte.len() as f32 * ZEILE + 6.0
    }

    pub fn zeige(&mut self, eintraege: Vec<String>) {
        let breit = eintraege.iter().map(|t| textbreite(&self.schrift, t, SCHRIFTGROESSE)).fold(0.0, f32::max);
        self.breite = breit.ceil() + 24.0;
        self.texte = eintraege;
        self.wahl = 0;
        self.ziel_alpha = 1.0;
        self.base_mut().queue_redraw();
    }

    pub fn verschwinde(&mut self) {
        self.ziel_alpha = 0.0;
    }

    pub fn waehle(&mut self, schritt: i32) {
        self.wahl = (self.wahl as i32 + schritt).rem_euclid(self.texte.len().max(1) as i32) as usize;
        self.base_mut().queue_redraw();
    }
}
