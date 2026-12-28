//! Eine Sprechblase, die ihrer Figur folgt. Sitzt seitlich vom Kopf, damit der Faden frei bleibt.

use godot::classes::Font;
use godot::prelude::*;

use crate::hilfe::{hin_zu, lebt, vorzeichen};
use crate::spiel::bild::raste;
use crate::spiel::klang;
use crate::ui::{SCHRIFTGROESSE, schrift, textbreite};

const BREIT: f32 = 156.0;
const ZEILE: f32 = 12.0;
const RAND: Vector2 = Vector2::new(7.0, 5.0);
const ZEICHEN_PRO_SEKUNDE: f32 = 34.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Sprechblase {
    #[export]
    #[init(val = Color::from_rgba(0.055, 0.07, 0.09, 0.93))]
    pub grund: Color,
    #[export]
    #[init(val = Color::from_rgba(0.36, 0.43, 0.48, 0.9))]
    pub kante: Color,
    #[export]
    #[init(val = Color::from_rgb(0.9, 0.93, 0.93))]
    pub schriftfarbe: Color,

    pub figur: Option<Gd<Node2D>>,
    /// -1: Blase links vom Kopf, 1: rechts.
    #[init(val = 1.0)]
    pub seite: f32,
    pub stimme: String,
    #[init(val = 1.0)]
    pub stimmhoehe: f32,

    /// Der Satz, in Zeilen und Zeichen zerlegt.
    zeilen: Vec<Vec<char>>,
    gesamt: usize,
    gezeigt: f32,
    warten: f32,
    laeuft: bool,
    zoegert: bool,
    zeit: f32,
    groesse: Vector2,
    ziel_alpha: f32,
    spitze: Vector2,
    #[init(val = OnReady::new(schrift))]
    schrift: OnReady<Gd<Font>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Sprechblase {
    fn ready(&mut self) {
        self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let mut ton = self.base().get_modulate();
        ton.a = hin_zu(ton.a, self.ziel_alpha, delta * 6.0);
        self.base_mut().set_modulate(ton);
        if ton.a <= 0.0 {
            return;
        }
        self.folgen();
        if self.zoegert {
            self.zeit += delta;
            self.base_mut().queue_redraw();
        } else if self.laeuft {
            self.schreiben(delta);
        }
    }

    fn draw(&mut self) {
        if self.groesse == Vector2::ZERO {
            return;
        }
        let (b, h) = (self.groesse.x, self.groesse.y);
        let (grund, kante, farbe) = (self.grund, self.kante, self.schriftfarbe);
        // Kante und Fläche mit abgeschrägten Ecken
        self.kasten(Rect2::from_components(-1.0, -1.0, b + 2.0, h + 2.0), kante);
        self.kasten(Rect2::from_components(0.0, 0.0, b, h), grund);
        let fuss = self.spitze.x.clamp(7.0, b - 8.0);
        let zur_seite = vorzeichen(self.spitze.x - fuss);
        for i in 0..5 {
            let schritt = i as f32;
            let links = fuss - 3.0
                + if zur_seite > 0.0 {
                    schritt
                } else if zur_seite < 0.0 {
                    0.0
                } else {
                    schritt * 0.5
                };
            let links = links.round();
            let weit = 6.0 - schritt;
            let (oben, hoch) = if i == 0 { (h - 1.0, 2.0) } else { (h + schritt, 1.0) };
            let mut ich = self.base_mut();
            ich.draw_rect(Rect2::from_components(links - 1.0, h + schritt, weit + 2.0, 1.0), kante);
            ich.draw_rect(Rect2::from_components(links, oben, weit, hoch), grund);
        }
        if self.zoegert {
            for i in 0..3 {
                if self.zeit > 0.22 * i as f32 {
                    let punkt = Rect2::from_components(RAND.x + 4.0 + i as f32 * 5.0, h / 2.0, 2.0, 2.0);
                    self.base_mut().draw_rect(punkt, farbe);
                }
            }
            return;
        }
        let schrift = self.schrift.clone();
        let mut rest = self.gezeigt as usize;
        let mut y = RAND.y + 9.0;
        for nummer in 0..self.zeilen.len() {
            if rest == 0 {
                break;
            }
            let zeile = &self.zeilen[nummer];
            let da = rest.min(zeile.len());
            let text: String = zeile[..da].iter().collect();
            rest -= da;
            self.base_mut()
                .draw_string_ex(&schrift, Vector2::new(RAND.x, y), &text)
                .font_size(SCHRIFTGROESSE)
                .modulate(farbe)
                .done();
            y += ZEILE;
        }
    }
}

#[godot_api]
impl Sprechblase {
    /// Schreibt einen Satz Zeichen für Zeichen.
    pub fn sprich(&mut self, text: &str) {
        self.umbrechen(text);
        self.gezeigt = 0.0;
        self.warten = 0.0;
        self.laeuft = true;
        self.zoegert = false;
        self.ziel_alpha = 1.0;
        self.base_mut().queue_redraw();
    }

    /// Drei Punkte, die nach und nach erscheinen.
    pub fn zoegere(&mut self) {
        self.zoegert = true;
        self.laeuft = false;
        self.zeit = 0.0;
        self.zeilen.clear();
        self.groesse = Vector2::new(20.0, ZEILE) + RAND * 2.0;
        self.ziel_alpha = 1.0;
        self.base_mut().queue_redraw();
    }

    pub fn sofort(&mut self) {
        if self.laeuft {
            self.gezeigt = self.gesamt as f32;
            self.laeuft = false;
            self.base_mut().queue_redraw();
        }
    }

    pub fn verschwinde(&mut self) {
        self.ziel_alpha = 0.0;
        self.laeuft = false;
        self.zoegert = false;
    }

    pub fn schreibt(&self) -> bool {
        self.laeuft
    }

    /// Möglichst gleich lange Zeilen: erst zählen, dann die Breite so weit verringern wie es geht.
    fn umbrechen(&mut self, text: &str) {
        let schrift = &*self.schrift;
        let mut grenze = BREIT;
        let mut zeilen = teile(schrift, text, grenze);
        while zeilen.len() > 1 && grenze > 50.0 {
            grenze -= 6.0;
            let versuch = teile(schrift, text, grenze);
            if versuch.len() > zeilen.len() {
                break;
            }
            zeilen = versuch;
        }
        let weit = zeilen.iter().map(|z| textbreite(schrift, z, SCHRIFTGROESSE)).fold(0.0, f32::max);
        self.groesse = Vector2::new(weit.ceil(), zeilen.len() as f32 * ZEILE) + RAND * 2.0;
        self.zeilen = zeilen.iter().map(|z| z.chars().collect()).collect();
        self.gesamt = self.zeilen.iter().map(Vec::len).sum();
    }

    fn schreiben(&mut self, delta: f32) {
        if self.warten > 0.0 {
            self.warten -= delta;
            return;
        }
        let vorher = self.gezeigt as usize;
        self.gezeigt = (self.gezeigt + ZEICHEN_PRO_SEKUNDE * delta).min(self.gesamt as f32);
        let jetzt = self.gezeigt as usize;
        if jetzt > vorher {
            self.base_mut().queue_redraw();
            match self.zeilen.iter().flatten().nth(jetzt - 1) {
                Some('.' | '!' | '?') if jetzt < self.gesamt => self.warten = 0.3,
                Some('…') => self.warten = 0.45,
                Some(',') => self.warten = 0.13,
                Some(' ') | None => {}
                Some(_) if jetzt % 3 == 1 && !self.stimme.is_empty() => {
                    klang::spiele(&self.stimme, -17.0, self.stimmhoehe, 0.09);
                }
                Some(_) => {}
            }
        }
        if jetzt >= self.gesamt {
            self.laeuft = false;
        }
    }

    /// Bleibt am Kopf der Figur, auch wenn sich die Kamera bewegt, und immer im Bild.
    fn folgen(&mut self) {
        let Some(mut figur) = lebt(&self.figur) else {
            return;
        };
        let Some(fenster) = self.base().get_viewport() else {
            return;
        };
        let kopf: Vector2 = figur.call("sprechpunkt", &[]).to();
        let punkt = fenster.get_canvas_transform() * kopf;
        let x = if self.seite > 0.0 { punkt.x + 5.0 } else { punkt.x - 5.0 - self.groesse.x };
        let ecke = Vector2::new(x.min(475.0 - self.groesse.x).max(5.0), (punkt.y - self.groesse.y - 9.0).max(5.0));
        let ecke = raste(ecke);
        self.base_mut().set_position(ecke);
        let spitze = (punkt - ecke).round();
        if spitze != self.spitze {
            self.spitze = spitze;
            self.base_mut().queue_redraw();
        }
    }

    fn kasten(&mut self, r: Rect2, f: Color) {
        let (x, y, b, h) = (r.position.x, r.position.y, r.size.x, r.size.y);
        let mut ich = self.base_mut();
        ich.draw_rect(Rect2::from_components(x + 2.0, y, b - 4.0, h), f);
        ich.draw_rect(Rect2::from_components(x, y + 2.0, 1.0, h - 4.0), f);
        ich.draw_rect(Rect2::from_components(x + 1.0, y + 1.0, 1.0, h - 2.0), f);
        ich.draw_rect(Rect2::from_components(x + b - 2.0, y + 1.0, 1.0, h - 2.0), f);
        ich.draw_rect(Rect2::from_components(x + b - 1.0, y + 2.0, 1.0, h - 4.0), f);
    }
}

fn teile(schrift: &Gd<Font>, text: &str, grenze: f32) -> Vec<String> {
    let mut aus = Vec::new();
    let mut zeile = String::new();
    for wort in text.split(' ') {
        let probe = if zeile.is_empty() { wort.to_string() } else { format!("{zeile} {wort}") };
        if !zeile.is_empty() && textbreite(schrift, &probe, SCHRIFTGROESSE) > grenze {
            aus.push(std::mem::replace(&mut zeile, wort.to_string()));
        } else {
            zeile = probe;
        }
    }
    aus.push(zeile);
    aus
}
