//! Himmel und Licht über einen ganzen Tag. 0 ist der Abend, an dem er heimkommt, 1 ist derselbe Abend wieder.

use godot::prelude::*;

use crate::hilfe::sanft;

pub struct Stimmung {
    pub oben: Color,
    pub unten: Color,
    pub licht: Color,
    /// Damit wird alles malgenommen, was in der Welt steht.
    pub ton: Color,
    pub sterne: f32,
}

const fn f(r: f32, g: f32, b: f32) -> Color {
    Color::from_rgb(r, g, b)
}

const fn stimmung(oben: Color, unten: Color, licht: Color, ton: Color, sterne: f32) -> Stimmung {
    Stimmung { oben, unten, licht, ton, sterne }
}

/// Wann die Sonne auf- und untergeht.
pub const AUFGANG: f32 = 0.7;
const UNTERGANG: f32 = 1.04;

const TAG: [(f32, Stimmung); 8] = [
    (0.0, stimmung(f(0.247, 0.435, 0.62), f(0.941, 0.855, 0.596), f(1.0, 0.914, 0.627), f(1.0, 1.0, 1.0), 0.0)),
    (0.12, stimmung(f(0.15, 0.2, 0.4), f(0.56, 0.5, 0.52), f(0.72, 0.62, 0.56), f(0.7, 0.68, 0.82), 0.25)),
    (0.26, stimmung(f(0.035, 0.055, 0.13), f(0.1, 0.15, 0.27), f(0.2, 0.26, 0.42), f(0.34, 0.42, 0.64), 1.0)),
    (0.56, stimmung(f(0.035, 0.055, 0.13), f(0.1, 0.15, 0.27), f(0.2, 0.26, 0.42), f(0.34, 0.42, 0.64), 1.0)),
    (0.66, stimmung(f(0.13, 0.21, 0.4), f(0.58, 0.6, 0.6), f(0.9, 0.84, 0.66), f(0.6, 0.67, 0.82), 0.35)),
    (0.76, stimmung(f(0.33, 0.57, 0.8), f(0.98, 0.91, 0.68), f(1.0, 0.95, 0.72), f(1.02, 0.99, 0.92), 0.0)),
    (0.88, stimmung(f(0.27, 0.55, 0.85), f(0.74, 0.87, 0.94), f(1.0, 0.98, 0.86), f(1.08, 1.08, 1.04), 0.0)),
    (1.0, stimmung(f(0.247, 0.435, 0.62), f(0.941, 0.855, 0.596), f(1.0, 0.914, 0.627), f(1.0, 1.0, 1.0), 0.0)),
];

impl Stimmung {
    /// Ein Stück hin zu einer anderen, bei 1 ganz.
    pub fn misch(&self, zu: &Stimmung, t: f32) -> Stimmung {
        let misch = |x: Color, y: Color| x.lerp(y, t as f64);
        Stimmung {
            oben: misch(self.oben, zu.oben),
            unten: misch(self.unten, zu.unten),
            licht: misch(self.licht, zu.licht),
            ton: misch(self.ton, zu.ton),
            sterne: self.sterne + (zu.sterne - self.sterne) * t,
        }
    }
}

pub fn stimmung_um(zeit: f32) -> Stimmung {
    let zeit = zeit.clamp(0.0, 1.0);
    let i = TAG.iter().rposition(|(t, _)| *t <= zeit).unwrap_or(0).min(TAG.len() - 2);
    let ((von, a), (bis, b)) = (&TAG[i], &TAG[i + 1]);
    a.misch(b, sanft(*von, *bis, zeit))
}

/// Die Sonne zieht von links nach rechts über den Himmel: Mitte und Halbmesser. Halbmesser 0, solange sie nicht zu
/// sehen ist. `horizont` ist die Bildzeile, hinter der sie verschwindet.
pub fn sonne_um(zeit: f32, horizont: f32) -> Vector3 {
    if !(AUFGANG..UNTERGANG).contains(&zeit) {
        return Vector3::ZERO;
    }
    let weg = (zeit - AUFGANG) / (UNTERGANG - AUFGANG);
    let hoch = (weg * std::f32::consts::PI).sin();
    Vector3::new(60.0 + 400.0 * weg, horizont + 14.0 - hoch * (horizont - 10.0), 11.0)
}
