//! Der Wald. Je weiter die Hauptperson läuft, desto straffer der Faden, desto zäher der Schritt.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::klippe::{Klippe, Lage};
use crate::gebiete::nebel::Nebel;
use crate::hilfe::{hin_zu, lerp, sanft, zufall};
use crate::spiel::klang;

/// Nebelschichten und wie dicht sie vor der Klippe werden.
const NEBEL: [(&str, f32); 4] = [
    ("../Hintergrund/NebelFern", 0.95),
    ("../Hintergrund/NebelMitte", 0.85),
    ("../Hintergrund/NebelNah", 0.8),
    ("../Vordergrund/NebelVorn", 0.62),
];

struct Schicht {
    nebel: Gd<Nebel>,
    anfang: f32,
    ziel: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Wald {
    /// Ab hier wird es zäher und neblig, bis zur Klippe.
    #[export]
    #[init(val = 520.0)]
    pub zaeh_ab: f32,
    #[export]
    #[init(val = 3250.0)]
    pub zaeh_bis: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Klippe")]
    klippe: OnReady<Gd<Klippe>>,
    #[init(node = "../Vordergrund/Vorn")]
    dickicht: OnReady<Gd<Node2D>>,
    schichten: Vec<Schicht>,
    glocke: f32,
    /// Dreht er um, lässt der Faden locker. 1 heißt, er ist auf dem Rückweg.
    zurueck: f32,
    wind_an: bool,

    base: Base<Node>,
}

#[godot_api]
impl INode for Wald {
    fn ready(&mut self) {
        self.gebiet.signals().bereit().connect_other(&*self, Self::bereit);
    }

    fn physics_process(&mut self, delta: f64) {
        let geht = self.gebiet.bind().hauptperson.get_velocity().x;
        if geht.abs() > 8.0 {
            self.zurueck = hin_zu(self.zurueck, if geht < 0.0 { 1.0 } else { 0.0 }, delta as f32 * 1.6);
        }
        self.weg_wirkt();
        // Die Katze ist im Nebel verschwunden, nur ihr Glöckchen ist noch zu hören.
        if self.hauptperson_x() > 3080.0 && self.klippe.bind().lage == Lage::Ruhe {
            self.glocke -= delta as f32;
            if self.glocke <= 0.0 {
                self.glocke = zufall(1.8, 3.0);
                klang::spiele("gloeckchen", -20.0, 0.95, 0.04);
            }
            if !self.wind_an {
                self.wind_an = true;
                klang::umgebung("klippe_schleife", 5.0, -5.0);
            }
        }
    }
}

#[godot_api]
impl Wald {
    fn bereit(&mut self) {
        let mut hauptperson = self.gebiet.bind().hauptperson.clone();
        hauptperson.bind_mut().faden_bremst = true;
        self.klippe.signals().abgestuerzt().connect_other(&*self, |ich: &mut Self| {
            let grau = Color::from_rgb(0.02, 0.025, 0.035);
            ich.gebiet.signals().weiter().emit("sturz", grau, 0.22, 0.25);
        });
        for (pfad, ziel) in NEBEL {
            let nebel = self.base().get_node_as::<Nebel>(pfad);
            let anfang = nebel.bind().dichte;
            self.schichten.push(Schicht { nebel, anfang, ziel });
        }
        if self.gebiet.bind().einstieg == "klippe" {
            hauptperson.set_global_position(Vector2::new(3170.0, 200.0));
            self.gebiet.get_node_as::<Node>("Figuren/Katze").queue_free();
            let mut kamera = self.gebiet.bind().kamera.clone();
            kamera.bind_mut().springen();
        }
        self.weg_wirkt();
    }

    fn hauptperson_x(&self) -> f32 {
        self.gebiet.bind().hauptperson.get_global_position().x
    }

    fn weg_wirkt(&mut self) {
        let x = self.hauptperson_x();
        let t = sanft(self.zaeh_ab, self.zaeh_bis, x);
        let (faden, gebremst) = {
            let gebiet = self.gebiet.bind();
            let hauptperson = gebiet.hauptperson.bind();
            (hauptperson.faden.clone(), hauptperson.gebremst)
        };
        // Hält ihn etwas auf, ist auch der Faden straff.
        let halt = 1.0 - gebremst;
        if let Some(mut faden) = faden {
            // Den Faden spürt er nur, solange er dorthin geht, wohin er nicht soll.
            faden.bind_mut().spannung = (t * (1.0 - 0.8 * self.zurueck)).max(halt);
        }
        self.gebiet.bind_mut().spannung = halt * 0.6;
        // Vor der Klippe endet das Dickicht im Vordergrund.
        let mut ton = self.dickicht.get_modulate();
        ton.a = 1.0 - sanft(2850.0, 3150.0, x);
        self.dickicht.set_modulate(ton);
        for s in &mut self.schichten {
            s.nebel.bind_mut().dichte = lerp(s.anfang, s.ziel, t);
        }
    }
}
