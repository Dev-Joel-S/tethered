//! Womit die Träume malen: Bilder aus assets/grafik/traum/ und die Figuren aus dem Spiel, alles auf dem Pixelraster.

use std::collections::HashMap;
use std::rc::Rc;

use godot::classes::{Font, Node2D, Texture2D};
use godot::prelude::*;

use crate::figuren::blatt::Blatt;
use crate::spiel::bild::raste;
use crate::ui;

#[derive(Default)]
pub struct Vorrat {
    bilder: HashMap<String, Gd<Texture2D>>,
    er: Option<Rc<Blatt>>,
    schrift: Option<Gd<Font>>,
}

pub struct Tafel<'a> {
    pub auf: Gd<Node2D>,
    pub vorrat: &'a mut Vorrat,
}

impl Tafel<'_> {
    fn hole(&mut self, name: &str) -> Gd<Texture2D> {
        if let Some(da) = self.vorrat.bilder.get(name) {
            return da.clone();
        }
        let pfad = if name.contains('/') {
            format!("res://assets/{name}.png")
        } else {
            format!("res://assets/grafik/traum/{name}.png")
        };
        let neu: Gd<Texture2D> = load(&pfad);
        self.vorrat.bilder.insert(name.to_string(), neu.clone());
        neu
    }

    pub fn kasten(&mut self, x: f32, y: f32, b: f32, h: f32, farbe: Color) {
        let ort = raste(Vector2::new(x, y));
        self.auf.draw_rect(Rect2::new(ort, Vector2::new(b, h)), farbe);
    }

    /// Ein ganzes Bild, `ort` ist die linke obere Ecke.
    pub fn bild(&mut self, name: &str, ort: Vector2, farbe: Color) {
        let textur = self.hole(name);
        self.auf.draw_texture_ex(&textur, raste(ort)).modulate(farbe).done();
    }

    /// Dasselbe, aber `weg` Pixel sind schon oben verschwunden, wie bei einer Klappe, die hochgeht.
    pub fn oben_weg(&mut self, name: &str, ort: Vector2, weg: f32, farbe: Color) {
        let textur = self.hole(name);
        let g = textur.get_size();
        let von = Rect2::from_components(0.0, weg, g.x, g.y - weg);
        self.auf.draw_texture_rect_region_ex(&textur, Rect2::new(raste(ort), von.size), von).modulate(farbe).done();
    }

    /// Dasselbe, aber auf eine Breite zusammengeschoben, wie eine Tür, die aufgeht.
    pub fn schmal(&mut self, name: &str, ort: Vector2, breit: f32) {
        let textur = self.hole(name);
        let ziel = Rect2::new(raste(ort), Vector2::new(breit, textur.get_height() as f32));
        self.auf.draw_texture_rect(&textur, ziel, false);
    }

    /// Ein Blatt, das über die Mitte vom Buch kippt. `hin` ist 1 nach vorn und -1 zurück.
    pub fn umschlagen(&mut self, hin: f32, wie: f32) {
        let x = 240.0 + 166.0 * (wie * std::f32::consts::PI).cos() * hin;
        let (von, bis) = (x.min(240.0), x.max(240.0));
        let grau = 0.8 + 0.12 * (wie * std::f32::consts::PI).sin();
        self.kasten(von, 31.0, bis - von, 204.0, Color::from_rgb(grau, grau * 0.95, grau * 0.82));
        self.kasten(x - 1.0, 31.0, 2.0, 204.0, Color::from_rgb(0.55, 0.49, 0.39));
    }

    /// Ein Bild, das sich waagerecht wiederholt.
    pub fn reihe(&mut self, name: &str, x: f32, y: f32, farbe: Color) {
        let breit = self.hole(name).get_width() as f32;
        let mut x = x.rem_euclid(breit) - breit;
        while x < 480.0 {
            self.bild(name, Vector2::new(x, y), farbe);
            x += breit;
        }
    }

    /// Ein Bild aus einem Streifen. `fuss` ist die Mitte unten, `links` spiegelt es.
    pub fn stueck(&mut self, name: &str, bilder: i32, bild: i32, fuss: Vector2, links: bool, farbe: Color) {
        let textur = self.hole(name);
        let groesse = textur.get_size();
        let b = groesse.x / bilder as f32;
        let teil = Rect2::from_components(b * bild.clamp(0, bilder - 1) as f32, 0.0, b, groesse.y);
        self.gespiegelt(fuss, links);
        let ziel = Rect2::new(Vector2::new(-b / 2.0, -groesse.y), teil.size);
        self.auf.draw_texture_rect_region_ex(&textur, ziel, teil).modulate(farbe).done();
        self.gerade();
    }

    /// Er selbst, in einer Bewegung aus seinem Figurenblatt.
    pub fn er(&mut self, bewegung: &str, bild: i32, fuss: Vector2, links: bool, farbe: Color) {
        let blatt = self.vorrat.er.get_or_insert_with(|| Blatt::lade("hauptperson").expect("Sein Figurenblatt fehlt."));
        let blatt = blatt.clone();
        let viele = blatt.bilder.get_frame_count(bewegung).max(1);
        let Some(textur) = blatt.bilder.get_frame_texture(bewegung, bild.rem_euclid(viele)) else {
            return;
        };
        self.gespiegelt(fuss, links);
        self.auf.draw_texture_ex(&textur, blatt.versatz).modulate(farbe).done();
        self.gerade();
    }

    fn gespiegelt(&mut self, ort: Vector2, links: bool) {
        let breit = if links { -1.0 } else { 1.0 };
        self.auf.draw_set_transform_ex(raste(ort)).scale(Vector2::new(breit, 1.0)).done();
    }

    fn gerade(&mut self) {
        self.auf.draw_set_transform(Vector2::ZERO);
    }

    /// Weicher Schein um einen Punkt.
    pub fn schein(&mut self, mitte: Vector2, radius: f32, farbe: Color) {
        let textur = self.hole("grafik/schein");
        let ziel = Rect2::new(raste(mitte - Vector2::splat(radius)), Vector2::splat(2.0 * radius));
        self.auf.draw_texture_rect_ex(&textur, ziel, false).modulate(farbe).done();
    }

    pub fn text(&mut self, ort: Vector2, text: &str, farbe: Color) {
        let schrift = self.vorrat.schrift.get_or_insert_with(ui::schrift).clone();
        self.auf.draw_string_ex(&schrift, raste(ort), text).font_size(ui::SCHRIFTGROESSE).modulate(farbe).done();
    }
}

/// Weiß mit Deckkraft.
pub fn weiss(a: f32) -> Color {
    Color::from_rgba(1.0, 1.0, 1.0, a)
}
