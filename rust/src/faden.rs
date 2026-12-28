//! Der Faden. Eine Verlet-Kette vom Kopf (Position dieses Knotens) nach oben aus dem Bild.
//!
//! An einen Kopf hängen: `faden/faden.tscn` als Kind des Kopf-Markers einsetzen, fertig.
//! Loses Stück: `oben_frei` einschalten, zum Fallenlassen `loslassen()` aufrufen.

use godot::classes::{INode2D, Node2D};
use godot::prelude::*;

use crate::hilfe::{lerp, mit_alpha, sanft, wurf, zufall};
use crate::spiel::bild;

/// Das Rot, das im ganzen Spiel nur die Fäden haben.
pub const FARBE: Color = Color::from_rgb(0.8, 0.06, 0.1);
/// Breite bei allen anderen, in Spielpixeln.
pub const HAUCHDUENN: f32 = 0.5;
const DURCHGAENGE: usize = 7;
const RAND: f32 = 60.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Faden {
    /// Länge in Pixeln.
    #[export(range = (8.0, 600.0))]
    #[var(set = set_laenge)]
    #[init(val = 230.0)]
    pub laenge: f32,
    /// 0 hängt locker, 1 ist straff.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.15)]
    pub spannung: f32,
    /// 0 unsichtbar, 1 voll sichtbar.
    #[export(range = (0.0, 1.0))]
    #[init(val = 1.0)]
    pub sichtbarkeit: f32,
    /// Stelle, an der er reißt: 0 am Kopf, 1 ganz oben.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.2)]
    pub riss: f32,
    /// Einschalten lässt ihn reißen, Ausschalten setzt ihn neu.
    #[export]
    #[var(set = set_gerissen)]
    pub gerissen: bool,

    #[export_group(name = "Feinheiten")]
    #[export(range = (4.0, 60.0))]
    #[init(val = 22)]
    pub abschnitte: i32,
    #[export]
    #[init(val = FARBE)]
    pub farbe: Color,
    #[export]
    #[init(val = 1.0)]
    pub dicke: f32,
    /// Nur halb so breit wie ein Spielpixel, wie bei allen anderen Menschen.
    #[export]
    pub hauchduenn: bool,
    /// Weicher Schein um den Faden. 0 lässt nur die feine Linie übrig.
    #[export(range = (0.0, 1.0))]
    pub schein: f32,
    #[export]
    #[init(val = 1.0)]
    pub wind: f32,
    /// Wie sehr der ganze Faden waagerecht mit dem Kopf wandert: 0 schleppt nach, 1 bleibt senkrecht.
    #[export(range = (0.0, 1.0))]
    pub mitgehen: f32,
    /// Ab diesem Anteil der Länge verblasst er nach oben.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.45)]
    pub verblassen_ab: f32,
    /// Kein Anker oben: ein loses Stück.
    #[export]
    pub oben_frei: bool,
    /// Loses Stück bleibt auf dieser Höhe liegen (Weltkoordinaten).
    #[export]
    #[init(val = f32::INFINITY)]
    pub boden_y: f32,

    /// Fester Anker oben, zum Beispiel für den Sturz. Sonst schwebt der Anker über dem Kopf.
    #[var]
    pub anker: Vector2,
    #[var]
    pub anker_fest: bool,

    p: Vec<Vector2>,
    alt: Vec<Vector2>,
    schnitt: Option<usize>,
    oben_rest: f32,
    unten_los: bool,
    letzter_kopf: Vector2,
    zeit: f32,
    schlaeft: bool,
    ruhe: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Faden {
    fn ready(&mut self) {
        self.zeit = wurf() * 100.0;
        if self.gerissen {
            // In der Szene schon gerissen eingestellt.
            self.gerissen = false;
            self.auslegen();
            self.reissen();
        } else {
            self.auslegen();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        // Unsichtbar oder außerhalb des Bildes wird nicht gerechnet.
        if self.sichtbarkeit <= 0.004 || (!self.oben_frei && !self.im_bild()) {
            if !self.schlaeft {
                self.schlaeft = true;
                self.base_mut().queue_redraw();
            }
            return;
        }
        if self.schlaeft {
            self.schlaeft = false;
            if !self.gerissen {
                self.auslegen();
            }
        }
        self.zeit += delta;
        let kopf = self.base().get_global_position();
        let sprung = kopf - self.letzter_kopf;
        if sprung.length() > 60.0 && !self.unten_los {
            self.verschieben(sprung);
        } else if self.mitgehen > 0.0 && !self.gerissen && !self.oben_frei && !self.anker_fest {
            self.verschieben(Vector2::new(sprung.x * self.mitgehen, 0.0));
        }
        self.letzter_kopf = kopf;
        if !self.anker_fest && !self.gerissen {
            let traegheit = lerp(1.1, 7.0, self.spannung);
            self.anker.x = lerp(self.anker.x, kopf.x, 1.0 - (-traegheit * delta).exp());
            self.anker.y = kopf.y - self.laenge;
        }
        if self.ruhe > 1.5 {
            return;
        }
        self.schritt(delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        if self.schlaeft || self.p.len() < 2 || self.sichtbarkeit <= 0.004 {
            return;
        }
        let ende = self.p.len() - 1;
        match self.schnitt {
            None => self.zeichne(0, ende, 1.0),
            Some(schnitt) => {
                self.zeichne(0, schnitt, 1.0);
                if self.oben_rest > 0.0 {
                    self.zeichne(schnitt + 1, ende, (self.oben_rest * 1.6).min(1.0));
                }
            }
        }
    }
}

#[godot_api]
impl Faden {
    /// Der Faden ist gerade gerissen. Der Punkt liegt an der Rissstelle (Weltkoordinaten).
    #[signal]
    fn riss_passiert(punkt: Vector2);

    #[func]
    pub fn set_laenge(&mut self, wert: f32) {
        self.laenge = wert.max(8.0);
        if self.base().is_inside_tree() && !self.gerissen {
            self.auslegen();
        }
    }

    #[func]
    pub fn set_gerissen(&mut self, wert: bool) {
        if wert == self.gerissen {
            return;
        }
        if !wert {
            self.gerissen = false;
            self.auslegen();
        } else if self.p.is_empty() {
            self.gerissen = true;
        } else {
            self.reissen();
        }
    }

    /// Setzt einen festen oberen Anker (Weltkoordinaten).
    #[func]
    pub fn verankern(&mut self, punkt: Vector2) {
        self.anker_fest = true;
        self.anker = punkt;
        self.auslegen();
    }

    /// Weiter als bis `grenze` (x) geht der Anker nicht mit. Dahinter zieht der Faden schräg zurück.
    #[func]
    pub fn halten_bei(&mut self, grenze: f32) {
        let kopf = self.base().get_global_position();
        self.anker_fest = kopf.x > grenze;
        if self.anker_fest {
            self.anker = Vector2::new(grenze, kopf.y - self.laenge);
        }
    }

    /// Kraft, mit der ein gedehnter Faden am Kopf zieht. Null, solange er nicht länger ist als laenge.
    #[func]
    pub fn zugkraft(&self, #[opt(default = 6.0)] steifheit: f32) -> Vector2 {
        if self.gerissen || self.oben_frei {
            return Vector2::ZERO;
        }
        let weg = self.anker - self.base().get_global_position();
        let zuviel = weg.length() - self.laenge;
        if zuviel > 0.0 { weg.normalized_or_zero() * zuviel * steifheit } else { Vector2::ZERO }
    }

    /// Wie weit er gerade über seine Länge gedehnt ist (0 = gar nicht).
    #[func]
    pub fn dehnung(&self) -> f32 {
        ((self.anker - self.base().get_global_position()).length() / self.laenge - 1.0).max(0.0)
    }

    #[func]
    pub fn reissen(&mut self) {
        if self.gerissen || self.p.is_empty() {
            return;
        }
        self.gerissen = true;
        let n = self.p.len() - 1;
        let schnitt = ((self.riss * n as f32).round() as usize).clamp(1, n - 1);
        self.schnitt = Some(schnitt);
        self.oben_rest = 1.0;
        // Beide Enden schnellen auseinander.
        for i in 0..=n {
            self.alt[i] = self.p[i]
                + if i > schnitt {
                    Vector2::new(zufall(-1.5, 1.5), zufall(5.0, 8.0))
                } else {
                    Vector2::new(zufall(-2.0, 2.0), zufall(-3.0, -1.0))
                };
        }
        let stelle = self.p[schnitt];
        self.signals().riss_passiert().emit(stelle);
    }

    /// Lässt das untere Ende los, der Faden fällt.
    #[func]
    pub fn loslassen(&mut self) {
        self.unten_los = true;
        self.ruhe = 0.0;
    }

    /// Aktuelle Punkte in Weltkoordinaten, zum Beispiel für Cutscenes und Prüfungen.
    #[func]
    pub fn punkte(&self) -> PackedVector2Array {
        self.p.iter().copied().collect()
    }

    /// Ein Rechenschritt der Kette.
    #[func]
    pub fn schritt(&mut self, delta: f32) {
        let n = self.p.len() - 1;
        let kopf = self.base().get_global_position();
        let lose = self.oben_frei || self.gerissen;
        let daempfung = lerp(0.985, 0.95, self.spannung);
        if self.gerissen && self.oben_rest > 0.0 {
            self.oben_rest = (self.oben_rest - delta * 0.55).max(0.0);
            self.anker.y -= (260.0 + (1.0 - self.oben_rest) * 900.0) * delta;
        }
        let mut letzte: f32 = 0.0;
        for i in 0..=n {
            let mut jetzt = self.p[i];
            let v = (jetzt - self.alt[i]) * daempfung;
            self.alt[i] = jetzt;
            let unten = lose && self.schnitt.is_none_or(|s| i <= s);
            let mut kraft = Vector2::new(0.0, if unten { 330.0 } else { -46.0 });
            let i_f = i as f32;
            let welle = (self.zeit * 1.3 + i_f * 0.42).sin() + 0.6 * (self.zeit * 2.1 - i_f * 0.27).sin();
            kraft.x += welle * self.wind * if unten { 10.0 } else { lerp(26.0, 5.0, self.spannung) };
            if self.spannung > 0.75 && !unten {
                kraft.x += (self.zeit * 74.0 + i_f * 1.7).sin() * (self.spannung - 0.75) * 900.0;
            }
            jetzt += v + kraft * (delta * delta);
            if jetzt.y > self.boden_y {
                jetzt.y = self.boden_y;
                self.alt[i] = Vector2::new(lerp(self.alt[i].x, jetzt.x, 0.6), self.boden_y);
            }
            letzte = letzte.max(v.x.abs() + v.y.abs());
            self.p[i] = jetzt;
        }
        if self.unten_los {
            self.ruhe = if letzte < 0.12 { self.ruhe + delta } else { 0.0 };
        }

        // Ruhelänge: straff ist kürzer als der Abstand zum Anker, locker etwas länger.
        let ganz = if lose {
            self.laenge
        } else {
            self.laenge.max((self.anker - kopf).length()) * lerp(1.05, 0.985, self.spannung)
        };
        let stueck = ganz / n as f32;
        for _ in 0..DURCHGAENGE {
            if !self.unten_los {
                self.p[0] = kopf;
            }
            if !self.oben_frei && (!self.gerissen || self.oben_rest > 0.0) {
                self.p[n] = self.anker;
            }
            for i in 0..n {
                if self.schnitt == Some(i) {
                    continue;
                }
                let (a, b) = (self.p[i], self.p[i + 1]);
                let weg = b - a;
                let d = weg.length();
                if d < 0.0001 || (lose && self.schnitt.is_some_and(|s| i < s) && d < stueck) {
                    continue;
                }
                let k = weg * ((d - stueck) / d * 0.5);
                if i == 0 && !self.unten_los {
                    self.p[i + 1] = b - k * 2.0;
                } else if i + 1 == n && !lose {
                    self.p[i] = a + k * 2.0;
                } else {
                    self.p[i] = a + k;
                    self.p[i + 1] = b - k;
                }
            }
        }
        if !self.unten_los {
            self.p[0] = kopf;
        }
    }

    /// Legt die Kette gerade aus.
    fn auslegen(&mut self) {
        let kopf = self.base().get_global_position();
        self.letzter_kopf = kopf;
        self.schnitt = None;
        self.unten_los = false;
        self.ruhe = 0.0;
        if !self.anker_fest {
            self.anker = kopf + Vector2::new(0.0, -self.laenge);
        }
        let ende = if self.oben_frei { kopf + Vector2::new(0.0, self.laenge) } else { self.anker };
        let n = self.abschnitte.max(2);
        self.p = (0..=n).map(|i| kopf.lerp(ende, i as f32 / n as f32)).collect();
        self.alt = self.p.clone();
    }

    fn verschieben(&mut self, weg: Vector2) {
        for q in self.p.iter_mut().chain(self.alt.iter_mut()) {
            *q += weg;
        }
        if !self.anker_fest {
            self.anker += weg;
        }
    }

    fn im_bild(&self) -> bool {
        let Some(kamera) = self.base().get_viewport().and_then(|v| v.get_camera_2d()) else {
            return true;
        };
        let halb = self.base().get_viewport_rect().size / 2.0 / kamera.get_zoom();
        let mitte = kamera.get_screen_center_position();
        let hier = self.base().get_global_position();
        (hier.x - mitte.x).abs() < halb.x + RAND && hier.y > mitte.y - halb.y - 20.0
    }

    fn zeichne(&mut self, von: usize, bis: usize, staerke: f32) {
        if bis <= von {
            return;
        }
        let hier = self.base().get_global_position();
        let ganz = (self.p.len() - 1) as f32;
        let linie: PackedVector2Array = self.p[von..=bis].iter().map(|q| *q - hier).collect();
        let deckung = |i: usize| {
            let a = self.sichtbarkeit * staerke;
            if self.oben_frei { a } else { a * (1.0 - sanft(self.verblassen_ab, 1.0, i as f32 / ganz)) }
        };
        let farben: PackedColorArray = (von..=bis).map(|i| mit_alpha(self.farbe, deckung(i))).collect();
        // Feiner als ein Bildpunkt geht nicht. Auch wenn die Kamera heranfährt, bleibt er gleich breit.
        let dicke = if self.hauchduenn { HAUCHDUENN } else { self.dicke };
        let dicke = dicke.max(1.0 / bild::feinheit() as f32);
        let breite = dicke / self.base().get_canvas_transform().scale().x;
        if self.schein > 0.0 {
            let rand: PackedColorArray = (von..=bis).map(|i| mit_alpha(self.farbe, deckung(i) * self.schein)).collect();
            let weit = self.dicke + 2.0;
            self.base_mut().draw_polyline_colors_ex(&linie, &rand).width(weit).done();
        }
        self.base_mut().draw_polyline_colors_ex(&linie, &farben).width(breite).done();
    }
}
