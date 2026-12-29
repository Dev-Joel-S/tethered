//! Ein Schwarm kleiner Fische. Jeder richtet sich nach den nächsten sieben: nicht zu dicht, in dieselbe Richtung, bei
//! den anderen bleiben (Reynolds 1987, Ballerini u. a. 2008). Kommt jemand, reißt der Schwarm auf und schließt sich
//! dahinter wieder.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, zufall};

const NACHBARN: usize = 7;
const TEMPO: f32 = 26.0;
const FLUCHT: f32 = 120.0;
/// So lange stehen sie am Ende ihrer Reise.
const RASTET: f32 = 5.0;
/// So viele um ihn herum genügen, und er ist nur noch einer von ihnen.
const VERSTECKT: usize = 12;

#[derive(Clone, Copy, Default)]
struct Kleiner {
    ort: Vector2,
    v: Vector2,
    angst: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schwarm {
    #[export]
    #[init(val = 26)]
    pub anzahl: i32,
    /// Hier halten sie sich auf, vom Knoten aus.
    #[export]
    #[init(val = Rect2::new(Vector2::new(-80.0, -30.0), Vector2::new(160.0, 60.0)))]
    pub heim: Rect2,
    #[export]
    #[init(val = Color::from_rgb(0.86, 0.95, 0.88))]
    pub farbe: Color,
    /// So nah lassen sie ihn heran.
    #[export]
    #[init(val = 34.0)]
    pub scheu: f32,
    #[export]
    #[init(val = 1.0)]
    pub ruhe: f32,
    /// So weit zieht der ganze Schwarm nach rechts und wieder zurück. An beiden Enden steht er eine Weile.
    #[export]
    pub zieht: f32,
    #[export]
    #[init(val = 44.0)]
    pub reisetempo: f32,
    /// Wo auf seiner Reise er anfängt, 0 bis 1.
    #[export]
    pub anfang: f32,

    fische: Vec<Kleiner>,
    zeit: f32,
    /// Wie weit er gerade gezogen ist, und wohin.
    weg: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schwarm {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("schwarm");
        let h = self.heim;
        self.fische = (0..self.anzahl)
            .map(|_| Kleiner {
                ort: Vector2::new(zufall(h.position.x, h.end().x), zufall(h.position.y, h.end().y)),
                v: Vector2::new(zufall(-1.0, 1.0), zufall(-0.3, 0.3)) * TEMPO,
                angst: 0.0,
            })
            .collect();
        self.zeit = zufall(0.0, 20.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let hier = self.base().get_global_position();
        self.zeit += delta;
        self.reisen();
        let er = self.hauptperson.get_global_position() - Vector2::new(0.0, 14.0) - hier;
        if (er.x - self.weg).abs() > 420.0 + self.heim.size.x {
            // Zu weit weg, um ihn zu sehen. Auf der Reise kommt er trotzdem an.
            if self.zieht > 0.0 {
                self.versetzen();
            }
            return;
        }
        self.ziehen(er, delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let grund = self.farbe;
        let hell = Color::from_rgb(1.0, 1.0, 0.94);
        let dunkel = Color::from_rgb(grund.r * 0.62, grund.g * 0.74, grund.b * 0.8);
        let striche: Vec<(Vector2, f32, Color)> = self
            .fische
            .iter()
            .enumerate()
            .map(|(i, f)| {
                // Dreht sich einer, blitzt er auf.
                let blitz = (self.zeit * 2.1 + i as f32 * 0.7).sin() > 0.93;
                (f.ort.floor(), f.v.x.signum(), if blitz { hell } else { grund })
            })
            .collect();
        let mut ich = self.base_mut();
        for (ort, seite, farbe) in striche {
            ich.draw_rect(Rect2::new(ort - Vector2::new(1.0, 0.0), Vector2::new(3.0, 1.0)), farbe);
            ich.draw_rect(Rect2::new(ort + Vector2::new(0.0, 1.0), Vector2::new(2.0, 1.0)), dunkel);
            ich.draw_rect(Rect2::new(ort - Vector2::new(seite * 3.0, 0.0), Vector2::new(1.0, 2.0)), dunkel);
        }
    }
}

#[godot_api]
impl Schwarm {
    /// Die Mitte des Schwarms in der Welt.
    #[func]
    pub fn mitte(&self) -> Vector2 {
        let summe = self.fische.iter().map(|f| f.ort).fold(Vector2::ZERO, |a, b| a + b);
        self.base().get_global_position() + summe / self.fische.len().max(1) as f32
    }

    fn reisen(&mut self) {
        if self.zieht <= 0.0 {
            return;
        }
        let hin = self.zieht / self.reisetempo;
        let ganz = 2.0 * (hin + RASTET);
        let t = (self.zeit + self.anfang * ganz).rem_euclid(ganz);
        self.weg = if t < RASTET {
            0.0
        } else if t < RASTET + hin {
            (t - RASTET) * self.reisetempo
        } else if t < 2.0 * RASTET + hin {
            self.zieht
        } else {
            self.zieht - (t - 2.0 * RASTET - hin) * self.reisetempo
        };
    }

    fn versetzen(&mut self) {
        let mitte = self.heim.center() + Vector2::new(self.weg, 0.0);
        let jetzt =
            self.fische.iter().map(|f| f.ort).fold(Vector2::ZERO, |a, b| a + b) / self.fische.len().max(1) as f32;
        for f in &mut self.fische {
            f.ort += mitte - jetzt;
        }
    }

    fn ziehen(&mut self, er: Vector2, delta: f32) {
        let mitte = self.heim.center()
            + Vector2::new((self.zeit * 0.23).sin(), (self.zeit * 0.31).sin()) * self.heim.size * 0.3
            + Vector2::new(self.weg, 0.0);
        let tempo = if self.zieht > 0.0 { self.reisetempo * 1.25 } else { TEMPO };
        let zug = if self.zieht > 0.0 { 1.3 } else { 0.35 };
        let alle = self.fische.clone();
        let mut nah: Vec<(f32, usize)> = Vec::with_capacity(alle.len());
        for (i, f) in self.fische.iter_mut().enumerate() {
            nah.clear();
            nah.extend(
                alle.iter().enumerate().filter(|(k, _)| *k != i).map(|(k, a)| ((a.ort - f.ort).length_squared(), k)),
            );
            let viele = NACHBARN.min(nah.len());
            if viele > 0 && viele < nah.len() {
                nah.select_nth_unstable_by(viele - 1, |a, b| a.0.total_cmp(&b.0));
            }
            let (mut weg, mut mit, mut hin) = (Vector2::ZERO, Vector2::ZERO, Vector2::ZERO);
            for (weit, k) in nah.iter().take(viele) {
                let a = &alle[*k];
                if *weit < 64.0 {
                    weg += (f.ort - a.ort) / weit.max(1.0);
                }
                mit += a.v;
                hin += a.ort - f.ort;
            }
            let n = viele.max(1) as f32;
            let mut kraft = weg * 420.0 + (mit / n - f.v) * 1.6 + (hin / n) * 1.3 + (mitte - f.ort) * zug;
            let flucht = f.ort - er;
            let weit = flucht.length();
            if weit < self.scheu {
                f.angst = 1.0;
                kraft += flucht / weit.max(1.0) * 900.0;
            }
            f.angst = (f.angst - delta * 0.9).max(0.0);
            f.v += kraft.limit_length(Some(260.0 + 700.0 * f.angst)) * delta;
            f.v.y *= 1.0 - 0.9 * delta;
            let hoechstens = (tempo + (FLUCHT - tempo) * f.angst) * self.ruhe;
            let v = f.v.length();
            if v > hoechstens {
                f.v *= hoechstens / v;
            } else if v < TEMPO * 0.4 * self.ruhe {
                f.v *= 1.0 + 2.0 * delta;
            }
            f.ort += f.v * delta;
            // Aus ihrem Wasser kommen sie nicht heraus.
            let mut r = self.heim.grow(26.0);
            r.position.x += self.weg;
            if !r.contains_point(f.ort) {
                f.ort = Vector2::new(f.ort.x.clamp(r.position.x, r.end().x), f.ort.y.clamp(r.position.y, r.end().y));
                f.v = (mitte - f.ort).limit_length(Some(TEMPO));
            }
        }
    }

    /// Etwas Großes kommt von hier (Welt).
    pub fn erschrecken(&mut self, von: Vector2, weit: f32) {
        let von = von - self.base().get_global_position();
        for f in &mut self.fische {
            let weg = f.ort - von;
            let l = weg.length();
            if l < weit {
                f.angst = 1.0;
                f.v += weg / l.max(1.0) * 40.0;
            }
        }
    }

    /// Ist hier so viel los, dass man einen Einzelnen nicht mehr herausfindet?
    pub fn umgibt(&self, ort: Vector2) -> bool {
        let ort = ort - self.base().get_global_position();
        self.fische.iter().filter(|f| (f.ort - ort).length() < 44.0).count() >= VERSTECKT
    }

    /// Wo sie gerade sind (Welt) und wohin sie schauen.
    pub fn alle(&self) -> Vec<(Vector2, f32)> {
        let hier = self.base().get_global_position();
        self.fische.iter().map(|f| (f.ort + hier, f.v.x.signum())).collect()
    }
}
