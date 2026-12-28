//! Die Losen. Schlägt weit weg die Glocke, senken sich Fäden herab, an denen niemand hängt. Sie folgen niemandem, sie
//! treiben nur. Alles Feste hält sie auf, unter jedem Dach ist man also sicher. Wen einer am Kopf berührt, den nimmt
//! er mit. Nur die Katze kann ihn durchbeißen. Wann sie kommen, sagt tageslauf.rs.

use std::f32::consts::TAU;

use godot::prelude::*;

use crate::faden::{FARBE, HAUCHDUENN};
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::mantel::{Mantel, oben};
use crate::hilfe::{self, hin_zu, lerp, mit_alpha, sanft, zufall};
use crate::spiel::klang;

/// Von der Glocke bis zu den ersten Fäden.
pub const WARNUNG: f32 = 30.0;
const DA: f32 = 34.0;
const HEBT: f32 = 9.0;
/// So lange braucht einer von oben bis unten.
const SINKT: f32 = 11.0;
const ABSTAND: f32 = 124.0;
/// So weit hebt er sich zwischendurch vom Boden, dann kann man darunter durch.
const HUB: f32 = 50.0;
const TREIBT: f32 = 15.0;
/// So viel vom Ende schwingt mit.
const SCHWANZ: f32 = 64.0;
const HIMMEL: f32 = -70.0;
/// So lange läuft er, bevor es dunkel wird.
const GEHT_MIT: f32 = 6.0;
const SCHRITT: f32 = 44.0;

struct Loser {
    x0: f32,
    x: f32,
    ende: f32,
    /// Weiter kommt er nicht, dort ist Boden oder ein Dach.
    halt: f32,
    phase: f32,
    takt: f32,
    spaeter: f32,
    pendel: f32,
    los: bool,
    mantel: Option<Gd<Mantel>>,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Losen {
    /// Von hier bis dort (x) kommen sie herunter.
    #[export]
    pub bereich: Vector2,

    /// Sekunden seit der Glocke. Nichts, wenn gerade keine da sind.
    seit: Option<f32>,
    faeden: Vec<Loser>,
    /// Welcher ihn hat und seit wann.
    hat_ihn: Option<(usize, f32)>,
    gnade: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Losen {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut ich = self.base_mut();
        ich.add_to_group("losen");
        ich.set_physics_process_priority(10);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.gnade -= delta;
        let Some(seit) = self.seit else {
            return;
        };
        let t = seit + delta;
        self.seit = Some(t);
        if t < WARNUNG {
            return;
        }
        if self.faeden.is_empty() {
            self.herunter();
        }
        self.sinken(t - WARNUNG, delta);
        self.mitnehmen(delta);
        if t > WARNUNG + DA + HEBT && self.hat_ihn.is_none() {
            self.schluss();
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let hier = self.base().get_global_position();
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        let mitte = kamera.map_or(0.0, |k| k.get_screen_center_position().x);
        let farbe = mit_alpha(FARBE, 0.95);
        let striche: Vec<(Vector2, Vector2, Option<f32>)> = self
            .faeden
            .iter()
            .enumerate()
            .filter(|(_, f)| (f.x - mitte).abs() < 280.0 && f.ende > HIMMEL + 4.0)
            .map(|(i, f)| {
                let gespannt = f.mantel.is_some() || self.hat_ihn.is_some_and(|(w, _)| w == i);
                let unten = Vector2::new(f.x, f.ende) - hier;
                (Vector2::new(f.x, HIMMEL - 40.0) - hier, unten, (!gespannt).then_some(f.pendel))
            })
            .collect();
        for (von, bis, pendel) in striche {
            let mut ich = self.base_mut();
            let Some(p) = pendel else {
                ich.draw_line_ex(von, bis, farbe).width(HAUCHDUENN).done();
                continue;
            };
            // Das lose Ende pendelt aus.
            let mut punkte = PackedVector2Array::new();
            punkte.push(von);
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                punkte.push(bis + Vector2::new(p * u * u, -SCHWANZ * (1.0 - u)));
            }
            ich.draw_polyline_ex(&punkte, farbe).width(HAUCHDUENN).done();
        }
    }
}

#[godot_api]
impl Losen {
    /// Er ist mitgegangen, und es wird dunkel.
    #[signal]
    pub fn mitgenommen();
    /// Sie haben sich wieder gehoben.
    #[signal]
    pub fn vorbei();

    /// Die Glocke hat geschlagen.
    #[func]
    pub fn kommen(&mut self) {
        self.seit = Some(0.0);
        self.faeden.clear();
        self.hat_ihn = None;
    }

    #[func]
    pub fn unterwegs(&self) -> bool {
        self.seit.is_some()
    }

    /// Hängen sie gerade herunter?
    #[func]
    pub fn da(&self) -> bool {
        self.seit.is_some_and(|t| t > WARNUNG && t < WARNUNG + DA + HEBT)
    }

    /// Hat ihn gerade einer?
    #[func]
    pub fn haelt_ihn(&self) -> bool {
        self.hat_ihn.is_some()
    }

    /// Wo die Enden gerade sind, für Prüfungen.
    #[func]
    pub fn enden(&self) -> PackedVector2Array {
        self.faeden.iter().map(|f| Vector2::new(f.x, f.ende)).collect()
    }

    /// Sofort weg, während das Bild schwarz ist.
    #[func]
    pub fn schluss(&mut self) {
        self.seit = None;
        self.faeden.clear();
        self.hat_ihn = None;
        self.base_mut().queue_redraw();
        self.signals().vorbei().emit();
    }

    fn herunter(&mut self) {
        let mut stellen: Vec<(f32, Option<Gd<Mantel>>)> = Vec::new();
        let maentel = self.base().get_tree().get_nodes_in_group("mantel");
        let er = self.hauptperson.get_global_position().x;
        for m in maentel.iter_shared() {
            // Verfangen tut sich einer nur, wenn auch jemand da ist, der es sehen kann.
            if let Ok(m) = m.try_cast::<Mantel>()
                && m.bind().haengt()
                && (m.get_global_position().x - er).abs() < 250.0
            {
                stellen.push((m.get_global_position().x, Some(m)));
                break;
            }
        }
        let mut x = self.bereich.x + zufall(0.0, ABSTAND);
        while x < self.bereich.y {
            if stellen.iter().all(|(s, _)| (s - x).abs() > 40.0) {
                stellen.push((x, None));
            }
            x += ABSTAND * zufall(0.75, 1.25);
        }
        let ich = self.to_gd();
        for (x, mantel) in stellen {
            let halt = [-TREIBT, 0.0, TREIBT].iter().map(|d| oben(&ich, x + d)).fold(f32::MAX, f32::min);
            self.faeden.push(Loser {
                x0: x,
                x,
                ende: HIMMEL,
                halt: halt - 2.0,
                phase: zufall(0.0, TAU),
                takt: zufall(0.42, 0.6),
                spaeter: if mantel.is_some() { 0.0 } else { zufall(0.5, 6.0) },
                pendel: 0.0,
                los: false,
                mantel,
            });
        }
    }

    fn sinken(&mut self, t: f32, delta: f32) {
        for (i, f) in self.faeden.iter_mut().enumerate() {
            if self.hat_ihn.is_some_and(|(w, _)| w == i) {
                continue;
            }
            if f.los {
                f.ende = (f.ende - 420.0 * delta).max(HIMMEL);
                continue;
            }
            if let Some(m) = hilfe::lebt(&f.mantel) {
                let mut m = m;
                let kragen = m.bind().kragen();
                if !m.bind().haengt() {
                    (f.x, f.ende) = (kragen.x, kragen.y);
                } else {
                    f.ende = lerp(HIMMEL, kragen.y, sanft(0.0, SINKT, t));
                    if t > SINKT + 0.4 {
                        m.bind_mut().greifen();
                    }
                }
                continue;
            }
            f.mantel = None;
            let unten = sanft(f.spaeter, f.spaeter + SINKT, t) * (1.0 - sanft(DA, DA + HEBT, t + f.spaeter * 0.3));
            f.x = f.x0 + TREIBT * (t * 0.17 + f.phase).sin();
            // Über einem Dach liegt er fast auf, über dem Boden hebt er sich zwischendurch.
            let hub = if f.halt < 150.0 { 6.0 } else { HUB };
            let auf = hub * (0.5 + 0.5 * (t * f.takt + f.phase * 2.0).sin());
            f.ende = lerp(HIMMEL, f.halt - auf, unten);
            f.pendel = 5.0 * (t * 1.15 + f.phase).sin();
        }
        self.beruehren();
    }

    fn beruehren(&mut self) {
        if self.hat_ihn.is_some() || self.gnade > 0.0 {
            return;
        }
        let (fest, geduckt) = {
            let er = self.hauptperson.bind();
            let weg = matches!(er.zustand, Zustand::Gefuehrt | Zustand::Versteckt | Zustand::Gestossen);
            (weg || !er.steuerbar, er.geduckt)
        };
        if fest {
            return;
        }
        let kopf = self.hauptperson.get_global_position() - Vector2::new(0.0, if geduckt { 13.0 } else { 25.0 });
        let wer = self.faeden.iter().position(|f| {
            f.mantel.is_none()
                && !f.los
                && (f.x + f.pendel * 0.4 - kopf.x).abs() < 6.0
                && f.ende > kopf.y
                && f.halt > kopf.y
        });
        if let Some(i) = wer {
            self.hat_ihn = Some((i, 0.0));
            let mut er = self.hauptperson.bind_mut();
            er.haende_voll = false;
            er.fuehren();
            er.blick = 1.0;
            er.koerper.bind_mut().zeige("stehen", 1.0);
            klang::spiele("loser_greift", -5.0, 1.0, 0.0);
        }
    }

    /// Aufrecht, ohne zu humpeln, immer derselbe Schritt, Richtung Stadt. Über alles, was im Weg steht, hebt es ihn.
    fn mitnehmen(&mut self, delta: f32) {
        let Some((i, seit)) = &mut self.hat_ihn else {
            return;
        };
        let i = *i;
        *seit += delta;
        let t = *seit;
        let mut ort = self.hauptperson.get_global_position();
        if t > 0.8 {
            ort.x = (ort.x + SCHRITT * delta).min(self.bereich.y);
            ort.y = hin_zu(ort.y, oben(&self.to_gd(), ort.x), 58.0 * delta);
            self.hauptperson.bind().koerper.clone().bind_mut().zeige("laufen", 0.62);
        }
        self.hauptperson.set_global_position(ort);
        let kopf = {
            let er = self.hauptperson.bind();
            ort + er.koerper.get_position() + er.koerper.bind().kopf()
        };
        (self.faeden[i].x, self.faeden[i].ende) = (kopf.x, kopf.y);
        if t > GEHT_MIT {
            self.signals().mitgenommen().emit();
        }
    }

    /// Die Katze ist nah genug und beißt zu. Falsch, wenn da nichts ist.
    #[func]
    pub fn beissen(&mut self, wo: Vector2) -> bool {
        let Some((i, _)) = self.hat_ihn else {
            return false;
        };
        let weg = wo - self.hauptperson.get_global_position();
        if weg.x.abs() > 34.0 || !(-60.0..24.0).contains(&weg.y) {
            return false;
        }
        self.hat_ihn = None;
        self.gnade = 4.0;
        self.faeden[i].los = true;
        klang::spiele("faden_riss", -8.0, 1.25, 0.0);
        let x = self.hauptperson.get_global_position().x;
        let mut er = self.hauptperson.bind_mut();
        er.freigeben();
        // Ihm knicken kurz die Knie ein.
        er.greife("pfluecken", x);
        true
    }
}
