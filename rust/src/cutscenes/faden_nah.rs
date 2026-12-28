//! Der Faden aus nächster Nähe: gedrehte Fasern, die einzeln nachgeben, bis er reißt.

use std::f32::consts::TAU;

use godot::prelude::*;

use crate::hilfe::{lerp, zufall};

const FASERN: usize = 9;
const SCHRITT: f32 = 4.0;
/// Halber Abstand der beiden Enden nach dem Riss.
const LUECKE: f32 = 34.0;
/// So lange stehen sie sich gegenüber, bevor sie verschwinden.
const HALTEN: f32 = 1.25;
const ROT_HELL: Color = Color::from_rgb(0.93, 0.16, 0.18);
const ROT_TIEF: Color = Color::from_rgb(0.42, 0.02, 0.06);
const OBEN: f32 = -12.0;
const UNTEN: f32 = 284.0;
const MITTE: f32 = 135.0;

struct Faser {
    bruch_zeit: f32,
    bruch_y: f32,
    seite: f32,
}

/// Was für alle Fasern im selben Bild gilt.
struct Lage {
    zittern: f32,
    radius: f32,
    drehung: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct FadenNah {
    #[var]
    pub spannung: f32,

    /// Wann er reißt. None: gar nicht.
    riss_bei: Option<f32>,
    zeit: f32,
    fasern: Vec<Faser>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for FadenNah {
    fn physics_process(&mut self, delta: f64) {
        if self.base().is_visible() {
            self.zeit += delta as f32;
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let nach = self.riss_bei.filter(|bei| self.zeit >= *bei).map(|bei| self.zeit - bei);
        let zittern = if nach.is_some() { 0.0 } else { (self.zeit * 71.0).sin() * self.spannung * 1.6 };
        let lage = Lage { zittern, radius: lerp(10.0, 5.5, self.spannung), drehung: lerp(0.085, 0.05, self.spannung) };
        // Nach dem Riss: Die Enden schnellen auseinander, stehen einen Moment mit Abstand da
        // und verschwinden dann, das obere nach oben, das untere fällt.
        let nach = nach.unwrap_or(0.0);
        let ganz = 1.0 - (-nach * 11.0).exp();
        let luecke = LUECKE * ganz + 5.0 * nach;
        let los = (nach - HALTEN).max(0.0);
        for i in 0..self.fasern.len() {
            let Faser { bruch_zeit, bruch_y, seite } = self.fasern[i];
            let ab = self.zeit - bruch_zeit;
            if ab < 0.0 {
                self.faser(i, OBEN, UNTEN, &lage, 0.0, 0.0);
                continue;
            }
            let zurueck = 16.0 * (1.0 - (-ab * 7.0).exp()) + 4.0 * ab.min(1.5);
            // Beim Riss rücken alle Faserenden zusammen, damit zwei klare Enden bleiben.
            let fransen = seite * 3.0 + ((i * 5) % FASERN) as f32 * 2.4;
            let oben = lerp(bruch_y - zurueck, MITTE - luecke - fransen, ganz) - los * 260.0 - los * los * 1500.0;
            let unten = lerp(bruch_y + zurueck, MITTE + luecke + fransen, ganz) + los * 60.0 + los * los * 700.0;
            let locke = 1.0 - (-ab * 9.0).exp();
            if oben > -30.0 {
                self.faser(i, OBEN, oben, &lage, locke, 1.0);
            }
            if unten < 300.0 {
                self.faser(i, unten, UNTEN, &lage, locke, -1.0);
            }
        }
    }
}

#[godot_api]
impl FadenNah {
    /// Fängt neu an. Kleiner als 0: Er reißt nicht.
    #[func]
    pub fn neu(&mut self, riss_bei: f32) {
        self.riss_bei = (riss_bei >= 0.0).then_some(riss_bei);
        self.zeit = 0.0;
        self.fasern = (0..FASERN)
            .map(|i| {
                // Die letzte Faser hält bis zum Riss, die anderen geben vorher nach.
                let bruch_zeit = match self.riss_bei {
                    None => f32::INFINITY,
                    Some(bei) if i == FASERN - 1 => bei,
                    Some(bei) => bei * lerp(0.3, 0.97, (i as f32 / (FASERN - 1) as f32).powf(0.7)),
                };
                Faser { bruch_zeit, bruch_y: MITTE + zufall(-34.0, 34.0), seite: if i % 2 == 0 { -1.0 } else { 1.0 } }
            })
            .collect();
    }

    /// ende: 1 kringelt sich unten, -1 oben, 0 gar nicht.
    fn faser(&mut self, i: usize, von: f32, bis: f32, lage: &Lage, locke: f32, ende: f32) {
        let phase = TAU * i as f32 / FASERN as f32;
        let seite = self.fasern[i].seite;
        let mut linie = Vec::new();
        let mut farben = Vec::new();
        let mut y = von;
        while y <= bis {
            let w = y * lage.drehung + phase;
            let mut x = 240.0 + lage.zittern + w.sin() * lage.radius;
            if locke > 0.0 {
                let weg = if ende > 0.0 { bis - y } else { y - von };
                x += seite * locke * 26.0 * (-weg / 13.0).exp() * (0.6 + 0.4 * (i as f32 * 2.3).sin());
            }
            linie.push(Vector2::new(x, y));
            farben.push(ROT_TIEF.lerp(ROT_HELL, 0.5 + 0.5 * w.cos() as f64));
            y += SCHRITT;
        }
        if linie.len() >= 2 {
            let (linie, farben) = (PackedVector2Array::from(linie), PackedColorArray::from(farben));
            self.base_mut().draw_polyline_colors_ex(&linie, &farben).width(2.0).done();
        }
    }
}
