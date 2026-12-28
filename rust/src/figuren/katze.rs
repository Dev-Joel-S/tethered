//! Läuft der Hauptperson voraus und macht ihr vor, wie es weitergeht.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::figuren::wegpunkt::{Art, Wegpunkt};
use crate::hilfe::{self, hin_zu};
use crate::spiel::klang;

const TEMPO: f32 = 112.0;
const SCHLEICH_TEMPO: f32 = 62.0;

/// Ein Wegpunkt, einmal ausgelesen.
struct Station {
    ort: Vector2,
    art: Art,
    warten: bool,
    naehe: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Katze {
    /// Knoten mit den Wegpunkten als Kindern.
    #[export]
    pub weg: Option<Gd<Node2D>>,

    stationen: Vec<Station>,
    /// Wohin sie gerade unterwegs ist. Vor dem ersten Schritt gibt es noch kein Ziel.
    ziel: Option<usize>,
    von: Vector2,
    sprungzeit: f32,
    #[init(val = 1.0)]
    sprungdauer: f32,
    /// Seit wann sie wartet. Kleiner als 0: ist unterwegs.
    wartezeit: f32,
    fertig: bool,

    #[var]
    #[init(node = "Koerper")]
    pub koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Katze {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        if let Some(weg) = &self.weg {
            for k in weg.get_children().iter_shared() {
                if let Ok(punkt) = k.try_cast::<Wegpunkt>() {
                    let p = punkt.bind();
                    let ort = punkt.get_global_position();
                    self.stationen.push(Station { ort, art: p.art, warten: p.warten, naehe: p.naehe });
                }
            }
        }
        self.koerper.bind_mut().zeige("sitzen", 1.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.fertig || self.stationen.is_empty() {
            return;
        }
        let Some(nummer) = self.ziel else {
            self.warten(delta, 90.0);
            return;
        };
        let Station { ort, art, warten, naehe } = self.stationen[nummer];
        if warten && self.wartezeit >= 0.0 {
            self.warten(delta, naehe);
            return;
        }
        match art {
            Art::Springen => self.springen(delta, ort),
            Art::Schleichen => self.laufen(delta, ort, SCHLEICH_TEMPO, "schleichen"),
            Art::Laufen => self.laufen(delta, ort, TEMPO, "laufen"),
        }
    }
}

#[godot_api]
impl Katze {
    #[signal]
    fn angekommen();

    fn warten(&mut self, delta: f32, naehe: f32) {
        self.wartezeit += delta;
        let weg = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        // Ab und zu blickt sie zurück, und das Glöckchen klingt.
        let takt = self.wartezeit % 4.2;
        let bild = if takt > 1.4 && takt < 3.4 { "zurueckblicken" } else { "sitzen" };
        self.koerper.bind_mut().zeige(bild, 1.0);
        if takt - delta < 2.4 && takt >= 2.4 {
            klang::spiele("gloeckchen", -14.0, 1.0, 0.05);
        }
        let genug_gewartet = self.ziel.is_none() && self.wartezeit > 5.0;
        if (weg.abs() < naehe && self.wartezeit > 0.35) || genug_gewartet || weg > 20.0 {
            self.naechster();
        }
    }

    fn naechster(&mut self) {
        let nummer = self.ziel.map_or(0, |n| n + 1);
        self.ziel = Some(nummer);
        self.von = self.base().get_global_position();
        self.sprungzeit = 0.0;
        self.wartezeit = -1.0;
        let Some(station) = self.stationen.get(nummer) else {
            self.fertig = true;
            self.koerper.bind_mut().zeige("sitzen", 1.0);
            self.signals().angekommen().emit();
            return;
        };
        let ort = station.ort;
        if station.art == Art::Springen {
            self.sprungdauer = (self.von.distance_to(ort) / 135.0).clamp(0.36, 1.0);
        }
        let links = ort.x < self.von.x;
        self.koerper.set_flip_h(links);
        klang::spiele("gloeckchen", -18.0, 1.06, 0.06);
    }

    fn erreicht(&mut self) {
        if self.ziel.is_some_and(|n| self.stationen[n].warten) {
            self.wartezeit = 0.0;
        } else {
            self.naechster();
        }
    }

    fn laufen(&mut self, delta: f32, ziel: Vector2, tempo: f32, bewegung: &str) {
        self.koerper.bind_mut().zeige(bewegung, 1.0);
        let mut ort = self.base().get_global_position();
        ort.x = hin_zu(ort.x, ziel.x, tempo * delta);
        if let Some(y) = hilfe::boden_unter(self.base().get_world_2d(), ort + Vector2::new(0.0, -12.0), 60.0) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
        if (ort.x - ziel.x).abs() < 0.5 {
            self.erreicht();
        }
    }

    fn springen(&mut self, delta: f32, ziel: Vector2) {
        self.sprungzeit += delta / self.sprungdauer;
        let t = self.sprungzeit.min(1.0);
        let hoch = 16.0 + (ziel.y - self.von.y).abs() * 0.35;
        self.koerper.bind_mut().zeige("springen", 0.0);
        self.koerper.set_frame(if t < 0.5 { 0 } else { 1 });
        let ort = self.von.lerp(ziel, t) + Vector2::new(0.0, -4.0 * hoch * t * (1.0 - t));
        self.base_mut().set_global_position(ort);
        if t >= 1.0 {
            self.erreicht();
        }
    }
}
