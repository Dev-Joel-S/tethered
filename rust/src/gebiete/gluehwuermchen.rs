//! Glühwürmchen im Dunkeln unter den Bäumen. Jedes blinkt in seinem eigenen Takt. Steht er still, sehen sie einander,
//! und nach und nach blinken alle zusammen. Dann ist es für einen Augenblick hell, und man sieht den Weg. Läuft er,
//! ist es damit vorbei.
//!
//! Niemand gibt den Takt vor: Jedes rückt sein nächstes Blinken nur ein bisschen vor, wenn es andere blinken sieht
//! (Mirollo und Strogatz 1990; im Freien gefilmt von Sarfati, Hayes und Peleg 2021).

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, hin_zu, lerp, zufall};
use crate::spiel::klang;

/// So lange dauert es von einem Blinken zum nächsten.
const TAKT: f32 = 1.7;
/// Wie stark ein Blinken die anderen mitzieht.
const ZIEHT: f32 = 0.085;
/// Ab so viel Einigkeit gilt es als gemeinsam, und so lange muss es halten.
const EINIG: f32 = 0.93;
const HAELT: f32 = 3.4;
/// So nah muss er sein, damit sie sich um ihn sammeln.
const NAH: f32 = 170.0;

struct Tier {
    ort: Vector2,
    /// Wo es um die Mitte herum schwebt.
    neben: Vector2,
    phase: f32,
    eigen: f32,
    glimmt: f32,
    dreht: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gluehwuermchen {
    /// Hier sammeln sie sich, einer nach dem anderen.
    #[export]
    pub plaetze: PackedVector2Array,
    #[export]
    #[init(val = 54)]
    pub anzahl: i32,

    #[var]
    pub platz: i32,
    /// Wie einig sie sich gerade sind, 0 bis 1.
    #[var]
    pub einig: f32,
    seit_einig: f32,
    still: f32,
    /// Sie sind unterwegs zum nächsten Platz.
    zieht: f32,
    zeit: f32,
    tiere: Vec<Tier>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gluehwuermchen {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mitte = self.mitte();
        self.tiere = (0..self.anzahl)
            .map(|_| {
                let w = zufall(0.0, std::f32::consts::TAU);
                let r = zufall(0.1, 1.0_f32).sqrt();
                let neben = Vector2::new(w.cos() * r * 118.0, w.sin() * r * 40.0);
                Tier {
                    ort: mitte + neben,
                    neben,
                    phase: zufall(0.0, 1.0),
                    eigen: zufall(0.94, 1.06),
                    glimmt: 0.0,
                    dreht: zufall(0.0, 6.0),
                }
            })
            .collect();
        self.base_mut().add_to_group("leuchtet");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let er = self.hauptperson.get_global_position() - self.base().get_global_position();
        let fern = (er.x - self.mitte().x).abs();
        self.einholen(er.x);
        if fern > 900.0 {
            return;
        }
        let ruhig = self.hauptperson.get_velocity().length() < 8.0;
        self.still = if ruhig && fern < NAH { self.still + delta } else { (self.still - 2.6 * delta).max(0.0) };
        self.fliegen(delta);
        self.blinken(delta);
        self.weiterziehen(delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let punkte: Vec<(Vector2, f32)> = self.tiere.iter().map(|t| (t.ort.round(), t.glimmt)).collect();
        for (ort, hell) in punkte {
            let farbe = Color::from_rgb(0.62, 0.74, 0.3).lerp(Color::from_rgb(0.95, 1.0, 0.68), hell as f64);
            let mut ich = self.base_mut();
            if hell > 0.3 {
                let schein = Color::from_rgba(0.8, 0.95, 0.45, 0.28 * hell);
                ich.draw_rect(Rect2::new(ort - Vector2::new(1.0, 1.0), Vector2::new(3.0, 3.0)), schein);
                ich.draw_rect(Rect2::new(ort - Vector2::new(2.0, 0.0), Vector2::new(5.0, 1.0)), schein);
                ich.draw_rect(Rect2::new(ort - Vector2::new(0.0, 2.0), Vector2::new(1.0, 5.0)), schein);
            }
            let deckung = lerp(0.22, 1.0, hell);
            ich.draw_rect(Rect2::new(ort, Vector2::ONE), hilfe::mit_alpha(farbe, deckung));
        }
    }
}

#[godot_api]
impl Gluehwuermchen {
    /// Eine Weile haben alle gemeinsam geblinkt.
    #[signal]
    pub fn alle_zusammen(platz: i32);

    fn mitte(&self) -> Vector2 {
        let p = self.plaetze.as_slice();
        p.get(self.platz as usize).copied().unwrap_or_default()
    }

    fn fliegen(&mut self, delta: f32) {
        let mitte = self.mitte();
        let zeit = self.zeit;
        let hin = if self.zieht > 0.0 { 0.55 } else { 1.3 };
        for (i, t) in self.tiere.iter_mut().enumerate() {
            let w = zeit * 0.7 + t.dreht;
            let schwebt = Vector2::new((w * 1.1).sin() * 7.0, (w * 1.7).cos() * 4.0);
            // Auf dem Weg ziehen sie sich zu einer Kette auseinander. So sieht man, wo es langgeht.
            let spaeter = if self.zieht > 0.0 { 0.25 + 0.75 * (i % 9) as f32 / 9.0 } else { 1.0 };
            let ziel = mitte + t.neben + schwebt;
            let weg = ziel - t.ort;
            let tempo = 86.0 * hin * spaeter;
            let schritt = (weg * 1.6).limit_length(Some(tempo)) * delta;
            t.ort += schritt;
        }
    }

    /// Wer an der Reihe ist, blinkt und schiebt die anderen ein Stück vor.
    fn blinken(&mut self, delta: f32) {
        let zug = ZIEHT * ((self.still - 0.7) / 2.4).clamp(0.0, 1.0);
        let mut neu = 0;
        for t in &mut self.tiere {
            t.phase += delta / (TAKT * t.eigen);
            if self.still == 0.0 && self.einig > 0.4 {
                t.phase += zufall(-0.05, 0.05);
            }
            if t.phase >= 1.0 {
                t.phase = 0.0;
                t.glimmt = 1.0;
                neu += 1;
            }
            t.glimmt = hin_zu(t.glimmt, 0.0, delta * 2.6);
        }
        if neu > 0 && zug > 0.0 {
            let schub = 1.0 + zug * (neu as f32).sqrt();
            for t in &mut self.tiere {
                if t.phase > 0.04 {
                    t.phase = (t.phase * schub).min(1.0);
                }
            }
        }
        let (mut x, mut y) = (0.0, 0.0);
        for t in &self.tiere {
            let w = t.phase * std::f32::consts::TAU;
            x += w.cos();
            y += w.sin();
        }
        let vorher = self.einig;
        self.einig = (x * x + y * y).sqrt() / self.tiere.len().max(1) as f32;
        if vorher < 0.6 && self.einig >= 0.6 && self.still > 1.0 {
            klang::spiele("schimmern", -20.0, 0.8, 0.05);
        }
    }

    fn weiterziehen(&mut self, delta: f32) {
        self.zieht = (self.zieht - delta).max(0.0);
        let letzter = self.platz as usize + 1 >= self.plaetze.len();
        self.seit_einig = if self.einig > EINIG && self.still > 1.0 { self.seit_einig + delta } else { 0.0 };
        if self.seit_einig > HAELT && !letzter {
            self.seit_einig = 0.0;
            let platz = self.platz;
            self.platz += 1;
            self.zieht = 6.0;
            klang::spiele("schimmern", -15.0, 1.0, 0.0);
            self.signals().alle_zusammen().emit(platz);
        }
    }

    /// Ist er vorbeigelaufen, holen sie ihn wieder ein.
    fn einholen(&mut self, x: f32) {
        let naechster = self.plaetze.as_slice().get(self.platz as usize + 1).copied();
        if naechster.is_some_and(|p| p.x < x + 20.0) {
            self.platz += 1;
            self.zieht = 4.0;
        }
    }

    /// Ort in der Welt, Halbmesser und Stärke. Siehe Sumpf.
    #[func]
    fn lampen(&self) -> PackedVector4Array {
        let hier = self.base().get_global_position();
        let n = self.tiere.len().max(1) as f32;
        let summe: f32 = self.tiere.iter().map(|t| t.glimmt * t.glimmt).sum();
        let alle = summe / n;
        let mut aus = Vec::new();
        let mitte = self.tiere.iter().fold(Vector2::ZERO, |a, t| a + t.ort) / n + hier;
        aus.push(Vector4::new(mitte.x, mitte.y + 26.0, lerp(92.0, 292.0, alle), lerp(0.2, 1.0, alle)));
        // Solange sie ziehen, leuchtet auch der Weg dazwischen ein wenig.
        if self.zieht > 0.0 {
            for i in 0..3 {
                let teil: Vec<_> = self.tiere.iter().filter(|t| t.dreht as i32 / 2 == i).collect();
                if let Some(t) = teil.first() {
                    aus.push(Vector4::new(t.ort.x + hier.x, t.ort.y + hier.y + 14.0, 70.0, 0.4));
                }
            }
        }
        PackedVector4Array::from(aus)
    }
}
