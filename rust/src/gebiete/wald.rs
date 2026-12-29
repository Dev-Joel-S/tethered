//! Der Wald. Vorn ist er hell und voller Laub. Je weiter die Hauptperson läuft, desto lichter die Bäume, desto straffer
//! der Faden, desto zäher der Schritt. Zuletzt läuft die Katze davon, und er rennt hinterher.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::katze::Katze;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::klippe::{Klippe, Lage};
use crate::gebiete::nebel::Nebel;
use crate::hilfe::{hin_zu, lebt, lerp, sanft, zufall};
use crate::spiel::{eingabe, klang};

/// Nebelschichten und wie dicht sie vor der Klippe werden.
const NEBEL: [(&str, f32); 4] = [
    ("../Hintergrund/NebelFern", 0.95),
    ("../Hintergrund/NebelMitte", 0.85),
    ("../Hintergrund/NebelNah", 0.8),
    ("../Vordergrund/NebelVorn", 0.62),
];
/// Zwischen diesen Stellen (x) geht das Grün zu Ende.
const GRUEN: (f32, f32) = (800.0, 3200.0);
/// Ab hier sieht er nur noch, dass sie wegläuft.
const JAGD: f32 = 3160.0;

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
    katze: Option<Gd<Katze>>,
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
        self.hinterher(delta as f32);
        self.katze_an_der_kante();
        // Die Katze ist im Nebel verschwunden, nur ihr Glöckchen ist noch zu hören.
        if self.hauptperson_x() > 3200.0 && self.klippe.bind().lage == Lage::Ruhe {
            // Spielt jemand die Katze, ist sie ja noch da.
            let zu_zweit = eingabe::zu_zweit();
            self.glocke -= delta as f32;
            if self.glocke <= 0.0 {
                self.glocke = zufall(1.8, 3.0);
                if !zu_zweit {
                    klang::spiele("katzenglocke", -20.0, 0.95, 0.04);
                }
            }
            if !self.wind_an {
                self.wind_an = true;
                klang::umgebung("klippe_schleife", 5.0, -2.0);
                klang::musik("", 0.0, 0.0);
            }
        }
    }
}

#[godot_api]
impl Wald {
    fn bereit(&mut self) {
        let mut hauptperson = self.gebiet.bind().hauptperson.clone();
        hauptperson.bind_mut().faden_bremst = true;
        self.katze = self.gebiet.try_get_node_as::<Katze>("Figuren/Katze");
        self.begruenen();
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
            if let Some(mut katze) = self.katze.take() {
                katze.queue_free();
            }
            let mut kamera = self.gebiet.bind().kamera.clone();
            kamera.bind_mut().springen();
        }
        self.weg_wirkt();
    }

    /// Was am Boden wächst, ist vorn grün und zur Klippe hin nur noch ein dunkler Umriss.
    fn begruenen(&mut self) {
        for k in self.gebiet.get_node_as::<Node>("Welt").get_children().iter_shared() {
            let name = k.get_name().to_string();
            let gruen = ["Busch", "Farn"].iter().any(|n| name.starts_with(n));
            let braun = ["Wurzel", "Stapel", "Stamm", "Fels", "Bruecke", "Pilz"].iter().any(|n| name.starts_with(n));
            let Ok(mut bild) = k.try_cast::<Node2D>() else {
                continue;
            };
            let hell = if gruen {
                Color::from_rgb(2.7, 3.7, 1.35)
            } else if braun {
                Color::from_rgb(2.95, 2.82, 1.7)
            } else {
                continue;
            };
            let t = sanft(GRUEN.0, GRUEN.1, bild.get_global_position().x);
            bild.set_modulate(hell.lerp(Color::from_rgb(1.25, 1.25, 1.2), t as f64));
        }
    }

    /// Die Katze ist weg, und er rennt ihr nach. So kurz hält ihn auch der Faden nicht auf.
    fn hinterher(&mut self, delta: f32) {
        let mut hauptperson = self.gebiet.bind().hauptperson.clone();
        let laeuft_weg = lebt(&self.katze).is_none_or(|k| k.bind().rennt() || !k.is_visible());
        let jagt = laeuft_weg && self.hauptperson_x() > JAGD && self.zurueck < 0.5;
        let mut er = hauptperson.bind_mut();
        er.jagt = jagt;
        er.faden_bremst = !jagt;
        if jagt {
            er.zaehigkeit = hin_zu(er.zaehigkeit, 0.0, delta * 2.2);
        }
    }

    /// Sie spürt die Kante, die er nicht sieht. Rutscht er ab, bleibt sie oben.
    fn katze_an_der_kante(&mut self) {
        let Some(begleitung) = self.gebiet.bind().begleitung.clone() else {
            return;
        };
        let kante = self.klippe.get_global_position().x;
        begleitung.clone().bind_mut().schluss = kante - 14.0;
        let faellt = self.klippe.bind().lage != Lage::Ruhe;
        let katze = begleitung.bind().katze();
        if let Some(mut katze) = katze.filter(|k| faellt && !k.bind().bleibt) {
            let mut katze = katze.bind_mut();
            katze.absteigen(Vector2::new(-46.0, -130.0));
            katze.bleibt = true;
        }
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
