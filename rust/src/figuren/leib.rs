//! Ein langer Leib aus lauter Punkten, jeder folgt dem davor. Fische und Aale werden damit gezeichnet.

use godot::classes::Node2D;
use godot::prelude::*;

#[derive(Default)]
pub struct Leib {
    punkte: Vec<Vector2>,
    abstand: f32,
    zeit: f32,
}

pub struct Farben {
    pub ruecken: Color,
    pub seite: Color,
    pub bauch: Color,
    pub flosse: Color,
    pub punkt: Color,
}

impl Leib {
    pub fn neu(kopf: Vector2, zahl: usize, abstand: f32, richtung: f32) -> Self {
        let punkte = (0..zahl).map(|i| kopf - Vector2::new(richtung * abstand * i as f32, 0.0)).collect();
        Self { punkte, abstand, zeit: 0.0 }
    }

    pub fn folgen(&mut self, kopf: Vector2, delta: f32) {
        self.zeit += delta;
        self.punkte[0] = kopf;
        for i in 1..self.punkte.len() {
            let weg = self.punkte[i] - self.punkte[i - 1];
            let weg = weg.try_normalized().unwrap_or(Vector2::LEFT);
            self.punkte[i] = self.punkte[i - 1] + weg * self.abstand;
        }
    }

    /// Wohin der Kopf zeigt.
    pub fn richtung(&self) -> Vector2 {
        (self.punkte[0] - self.punkte[1]).try_normalized().unwrap_or(Vector2::RIGHT)
    }

    /// `dicke` gibt für 0 (Kopf) bis 1 (Schwanz) den halben Durchmesser, `schlag` ist, wie weit der Schwanz ausschlägt.
    pub fn zeichnen(&self, ziel: &mut Gd<Node2D>, dicke: impl Fn(f32) -> f32, f: &Farben, schlag: f32, takt: f32) {
        let hier = ziel.get_global_position();
        let n = self.punkte.len();
        // Mitte, und die Seite, auf der der Rücken ist
        let mut mitte = Vec::with_capacity(n);
        let mut quer = Vec::with_capacity(n);
        for i in 0..n {
            let (a, b) = (self.punkte[i.saturating_sub(1)], self.punkte[(i + 1).min(n - 1)]);
            let laengs = (a - b).try_normalized().unwrap_or(Vector2::RIGHT);
            let mut q = Vector2::new(laengs.y, -laengs.x);
            if q.y > 0.0 || (q.y == 0.0 && q.x < 0.0) {
                q = -q;
            }
            let t = i as f32 / (n - 1) as f32;
            let aus = (self.zeit * takt - t * 7.5).sin() * schlag * t * t;
            mitte.push(self.punkte[i] - hier + q * aus);
            quer.push(q);
        }
        let weit = |i: usize| dicke(i as f32 / (n - 1) as f32);
        // Der Flossensaum auf dem Rücken
        for i in (n / 7)..(n - 1) {
            let hoch = |i: usize| {
                let t = i as f32 / (n - 1) as f32;
                weit(i) + (4.5 + 1.5 * (self.zeit * 5.0 - i as f32 * 0.9).sin()) * (1.0 - (2.0 * t - 1.0).powi(4))
            };
            let p = [
                mitte[i] + quer[i] * weit(i) * 0.8,
                mitte[i] + quer[i] * hoch(i),
                mitte[i + 1] + quer[i + 1] * hoch(i + 1),
                mitte[i + 1] + quer[i + 1] * weit(i + 1) * 0.8,
            ];
            viereck(ziel, p, f.flosse);
        }
        for i in 0..n - 1 {
            let (d, e) = (weit(i), weit(i + 1));
            let bei = |k: f32, l: f32| [mitte[i] + quer[i] * d * k, mitte[i + 1] + quer[i + 1] * e * l];
            for (von, bis, farbe) in [(1.0, 0.25, f.ruecken), (0.25, -0.4, f.seite), (-0.4, -1.0, f.bauch)] {
                let ([a, b], [c, g]) = (bei(von, von), bei(bis, bis));
                viereck(ziel, [a, b, g, c], farbe);
            }
        }
        // Die Reihe heller Flecken an der Seite
        for i in (3..n - 3).step_by(2) {
            let ort = (mitte[i] + quer[i] * 0.4).floor();
            ziel.draw_rect(Rect2::new(ort, Vector2::new(2.0, 1.0)), f.punkt);
        }
        // Schwanzflosse
        let (s, v) = (mitte[n - 1], (mitte[n - 1] - mitte[n - 2]).try_normalized().unwrap_or(Vector2::LEFT));
        let q = quer[n - 1];
        let lang = self.abstand * 1.9;
        viereck(ziel, [s, s + v * lang + q * lang * 0.8, s + v * lang * 0.55, s + v * lang - q * lang * 0.7], f.flosse);
    }

    /// Kopf, Auge und Maul. `auf` ist, wie weit es offen steht.
    pub fn kopf_zeichnen(&self, ziel: &mut Gd<Node2D>, dick: f32, f: &Farben, auf: f32) {
        let hier = ziel.get_global_position();
        let v = self.richtung();
        let mut q = Vector2::new(v.y, -v.x);
        if q.y > 0.0 {
            q = -q;
        }
        let k = self.punkte[0] - hier;
        let lang = dick * 1.7;
        let spalt = auf * dick * 0.95;
        viereck(
            ziel,
            [
                k + q * dick,
                k + v * lang * 0.6 + q * (dick * 0.7 + spalt * 0.5),
                k + v * lang + q * (spalt + 0.8),
                k + q * 0.1,
            ],
            f.ruecken,
        );
        viereck(
            ziel,
            [
                k + q * 0.2,
                k + v * lang * 0.9 - q * spalt,
                k + v * lang * 0.5 - q * (dick * 0.7 + spalt * 0.7),
                k - q * dick,
            ],
            f.bauch,
        );
        if auf > 0.15 {
            let dunkel = Color::from_rgb(0.09, 0.22, 0.29);
            viereck(
                ziel,
                [k + q * 0.6, k + v * lang * 0.85 + q * spalt * 0.8, k + v * lang * 0.8 - q * spalt * 0.8, k - q * 0.6],
                dunkel,
            );
        }
        let auge = (k + v * lang * 0.32 + q * dick * 0.42).floor();
        ziel.draw_rect(Rect2::new(auge - Vector2::ONE, Vector2::new(3.0, 3.0)), f.punkt);
        ziel.draw_rect(Rect2::new(auge, Vector2::ONE), Color::from_rgb(0.05, 0.12, 0.16));
    }
}

fn viereck(ziel: &mut Gd<Node2D>, p: [Vector2; 4], farbe: Color) {
    let punkte = PackedVector2Array::from(p);
    let farben = PackedColorArray::from([farbe; 4]);
    ziel.draw_primitive(&punkte, &farben, &PackedVector2Array::new());
}
