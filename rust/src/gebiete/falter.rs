//! Schmetterlinge über den Blumen. Läuft er hindurch, stieben sie auseinander. Steht er eine Weile still, setzen sie sich
//! auf ihn, als wäre er auch nur etwas, das hier wächst.

use godot::classes::Node2D;
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, zufall};
use crate::spiel::{klang, spielstand};

const FARBEN: [(f32, f32, f32); 5] =
    [(0.96, 0.84, 0.34), (0.55, 0.62, 0.95), (0.97, 0.96, 0.88), (0.95, 0.66, 0.26), (0.6, 0.86, 0.84)];
/// So lange muss er still sein.
const RUHE: f32 = 2.4;
/// Wo sie sich hinsetzen, von seinen Füßen aus.
const PLAETZE: [(f32, f32); 5] = [(-4.0, -21.0), (4.0, -19.0), (1.0, -30.0), (-3.0, -13.0), (5.0, -12.0)];

struct Falter {
    ort: Vector2,
    tempo: Vector2,
    ziel: Vector2,
    zeit: f32,
    sitzt: bool,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schmetterlinge {
    #[export]
    #[init(val = 8)]
    pub anzahl: i32,
    #[export]
    #[init(val = 150.0)]
    pub weite: f32,

    tiere: Vec<Falter>,
    still: f32,
    besucht: bool,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schmetterlinge {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        for _ in 0..self.anzahl {
            let ort = self.irgendwo();
            self.tiere.push(Falter { ort, tempo: Vector2::ZERO, ziel: ort, zeit: zufall(0.0, 6.0), sitzt: false });
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let hier = self.base().get_global_position();
        let er = self.hauptperson.get_global_position() - hier;
        if er.x.abs() > self.weite + 320.0 {
            return;
        }
        let tempo = self.hauptperson.get_velocity().length();
        self.still = if tempo < 6.0 { self.still + delta } else { 0.0 };
        let besuch = self.still > RUHE && er.x.abs() < self.weite;
        let mut sitzen = 0;
        for i in 0..self.tiere.len() {
            let platz = PLAETZE.get(i).filter(|_| besuch).map(|p| er + Vector2::new(p.0, p.1));
            let neu = self.irgendwo();
            let t = &mut self.tiere[i];
            t.zeit += delta;
            if let Some(p) = platz {
                t.ziel = p;
                t.sitzt = (t.ort - p).length() < 2.0;
            } else {
                t.sitzt = false;
                if (t.ort - t.ziel).length() < 6.0 || t.zeit > 5.0 {
                    t.ziel = neu;
                    t.zeit = 0.0;
                }
                let weg = t.ort - (er - Vector2::new(0.0, 16.0));
                if weg.length() < 26.0 && tempo > 20.0 {
                    t.tempo += weg.normalized_or_zero() * 240.0 * delta + Vector2::new(0.0, -90.0 * delta);
                }
            }
            if t.sitzt {
                t.tempo = Vector2::ZERO;
                sitzen += 1;
                continue;
            }
            let hin = (t.ziel - t.ort).limit_length(Some(30.0));
            t.tempo += hin * 3.2 * delta;
            t.tempo *= 1.0 - 1.9 * delta;
            let zittert = Vector2::new((t.zeit * 7.0 + i as f32).sin(), (t.zeit * 9.3 + 2.0 * i as f32).cos()) * 9.0;
            t.ort += (t.tempo + if platz.is_some() { zittert * 0.4 } else { zittert }) * delta;
            if platz.is_some() && (t.ort - t.ziel).length() < 5.0 {
                t.ort = t.ziel;
            }
        }
        if sitzen >= 3 && !self.besucht {
            self.besucht = true;
            klang::spiele("summen", -20.0, 1.3, 0.0);
            spielstand::geschafft(&self.to_gd().upcast());
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let alle: Vec<(Vector2, f32, bool)> = self.tiere.iter().map(|t| (t.ort, t.zeit, t.sitzt)).collect();
        for (i, (ort, zeit, sitzt)) in alle.into_iter().enumerate() {
            let f = FARBEN[i % FARBEN.len()];
            let farbe = Color::from_rgb(f.0, f.1, f.2);
            let schlag = (zeit * if sitzt { 2.2 } else { 17.0 } + i as f32).sin();
            let breit = if schlag > 0.0 { 2.0 } else { 1.0 };
            let o = ort.round();
            let mut ich = self.base_mut();
            ich.draw_rect(Rect2::new(o - Vector2::new(breit, 1.0), Vector2::new(breit, 2.0)), farbe);
            ich.draw_rect(Rect2::new(o + Vector2::new(1.0, -1.0), Vector2::new(breit, 2.0)), farbe);
            ich.draw_rect(
                Rect2::new(o - Vector2::new(0.0, 1.0), Vector2::new(1.0, 3.0)),
                Color::from_rgb(0.25, 0.24, 0.22),
            );
        }
    }
}

#[godot_api]
impl Schmetterlinge {
    fn irgendwo(&self) -> Vector2 {
        Vector2::new(zufall(-self.weite, self.weite), zufall(-46.0, -10.0))
    }

    #[func]
    fn sitzen(&self) -> i32 {
        self.tiere.iter().filter(|t| t.sitzt).count() as i32
    }
}
