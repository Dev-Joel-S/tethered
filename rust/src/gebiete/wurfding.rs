//! Eine Dose oder ein Stein. Die Hauptperson hebt sie mit Hochziehen auf und wirft sie damit auch wieder, geduckt legt
//! sie sie nur hin. Wo sie aufschlägt, macht sie Lärm, und wer lauert, geht dorthin.

use godot::classes::{Input, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe;
use crate::spiel::klang;

const GREIFWEITE: f32 = 13.0;
const SCHWERKRAFT: f32 = 560.0;
/// Boden und Hindernisse, dazu loser Kram.
const MASKE: u32 = 1 | 4;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Wo {
    #[default]
    Liegt,
    Getragen,
    Fliegt,
    Treibt,
    /// Weg, bis er nicht mehr hinschaut.
    Fehlt,
    /// Jemand anders hat es in der Hand, siehe figuren/npc.rs.
    Vergeben,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Wurfding {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    #[export]
    #[init(val = "blech".into())]
    pub ton: GString,
    /// So weit hört man den Aufschlag.
    #[export]
    #[init(val = 300.0)]
    pub weite: f32,

    /// Es brennt gut, siehe kochstelle.rs.
    #[export]
    pub brennholz: bool,
    /// Hunde fressen es.
    #[export]
    pub futter: bool,
    /// Es geht nicht unter. Hat es jemand gefressen, liegt später wieder eins an derselben Stelle.
    #[export]
    pub schwimmt: bool,
    nass: f32,
    heim: Vector2,
    fehlt: f32,
    /// So viele Sekunden haben sie daran zu fressen.
    #[init(val = 7.0)]
    rest: f32,

    wo: Wo,
    /// Gerade erst genommen: Derselbe Druck wirft es nicht gleich wieder.
    gerade: bool,
    v: Vector2,
    /// Er hat es geworfen und nicht nur hingelegt.
    wurf: bool,
    pub halb: f32,
    bild: Option<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

/// Alle, die lauschen, hören das.
pub fn laerm(knoten: &Gd<Node>, x: f32, weite: f32) {
    if knoten.is_inside_tree() {
        knoten.get_tree().call_group("lauscher", "hoeren", &[x.to_variant(), weite.to_variant()]);
    }
}

#[godot_api]
impl INode2D for Wurfding {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Wurfding braucht eine Textur.");
        self.halb = textur.get_height() as f32 / 2.0;
        self.heim = self.base().get_global_position();
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(&textur);
        self.base_mut().add_to_group("wurfding");
        if self.brennholz {
            self.base_mut().add_to_group("brennholz");
        }
        self.base_mut().add_child(&bild);
        self.bild = Some(bild);
        self.base_mut().set_physics_process_priority(20);
        if self.futter && crate::spiel::spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.base_mut().queue_free();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        match self.wo {
            Wo::Liegt => self.liegen(),
            Wo::Getragen => self.tragen(),
            Wo::Fliegt => self.fliegen(delta),
            Wo::Treibt => self.treiben(delta),
            Wo::Fehlt => self.fehlen(delta),
            Wo::Vergeben => {}
        }
    }
}

#[godot_api]
impl Wurfding {
    #[func]
    pub fn getragen(&self) -> bool {
        self.wo == Wo::Getragen
    }

    #[func]
    pub fn liegt(&self) -> bool {
        self.wo == Wo::Liegt
    }

    /// Die Hauptperson hat es ab jetzt in der Hand.
    pub fn nimm(&mut self) {
        self.wurf = false;
        self.wo = Wo::Getragen;
        self.gerade = true;
        self.hauptperson.bind_mut().haende_voll = true;
        klang::spiele(&self.ton.to_string(), -22.0, 1.3, 0.1);
    }

    /// Jemand anders hat es ab jetzt in der Hand.
    pub fn gib_ab(&mut self) {
        if self.wo == Wo::Getragen {
            self.hauptperson.set_deferred("haende_voll", &false.to_variant());
        }
        self.wo = Wo::Vergeben;
        self.wurf = false;
        if let Some(b) = &mut self.bild {
            b.set_rotation(0.0);
        }
    }

    /// Ein Hund ist dran. Irgendwann ist nichts mehr da.
    pub fn angefressen(&mut self, delta: f32) {
        self.rest -= delta;
        if self.rest <= 0.0 {
            crate::spiel::spielstand::merke(&self.to_gd().upcast(), true);
            self.base_mut().queue_free();
        }
    }

    /// Jemand anders gibt ihm einen Stoß.
    pub fn anstossen(&mut self, v: Vector2) {
        self.wo = Wo::Fliegt;
        self.v = v;
    }

    #[func]
    pub fn fliegt(&self) -> bool {
        self.wo == Wo::Fliegt
    }

    /// So lange liegt es schon im Wasser.
    #[func]
    pub fn wie_nass(&self) -> f32 {
        if self.wo == Wo::Treibt { self.nass } else { 0.0 }
    }

    #[func]
    pub fn verschluckt(&mut self) {
        let ich = self.to_gd().upcast();
        klang::spiele_bei(&ich, "platsch", -4.0, 640.0, 0.08);
        self.wo = Wo::Fehlt;
        self.fehlt = 12.0;
        self.base_mut().remove_from_group("treibt");
        self.base_mut().set_visible(false);
    }

    fn fehlen(&mut self, delta: f32) {
        self.fehlt -= delta;
        let weit = (self.hauptperson.get_global_position().x - self.heim.x).abs();
        if self.fehlt < 0.0 && (weit > 300.0 || self.fehlt < -8.0) {
            let heim = self.heim;
            self.wo = Wo::Liegt;
            let mut ich = self.base_mut();
            ich.set_global_position(heim);
            ich.set_visible(true);
        }
    }

    fn treiben(&mut self, delta: f32) {
        self.nass += delta;
        self.v.x *= 1.0 - 1.1 * delta;
        let mut ort = self.base().get_global_position();
        let spiegel = self.v.y;
        ort.x += self.v.x * delta;
        ort.y = spiegel + (self.nass * 2.1).sin() * 1.1;
        self.base_mut().set_global_position(ort);
        if let Some(b) = &mut self.bild {
            b.set_rotation((self.nass * 1.6).sin() * 0.12);
        }
    }

    pub fn geworfen(&self) -> bool {
        self.wurf
    }

    pub fn tempo(&self) -> Vector2 {
        self.v
    }

    pub fn drehung(&self) -> f32 {
        self.bild.as_ref().map_or(0.0, |b| b.get_rotation())
    }

    fn griff(&self) -> bool {
        let hauptperson = self.hauptperson.bind();
        hauptperson.steuerbar
            && hauptperson.zustand == Zustand::Frei
            && self.hauptperson.is_on_floor()
            && Input::singleton().is_action_just_pressed("hochziehen")
    }

    fn liegen(&mut self) {
        if !self.griff() || self.hauptperson.bind().haende_voll {
            return;
        }
        let weg = self.base().get_global_position() - self.hauptperson.get_global_position();
        if weg.x.abs() < GREIFWEITE && weg.y.abs() < 14.0 {
            self.nimm();
            self.gerade = false;
        }
    }

    fn tragen(&mut self) {
        let (hand, blick, geduckt, haelt) = {
            let hauptperson = self.hauptperson.bind();
            let koerper = &hauptperson.koerper;
            let hand = koerper.get_position() + koerper.bind().hand();
            let haelt = !matches!(hauptperson.zustand, Zustand::Gestossen | Zustand::Gefuehrt);
            (hand, hauptperson.blick, hauptperson.geduckt, haelt)
        };
        let ort = self.hauptperson.get_global_position() + hand + Vector2::new(blick * 2.0, 0.0);
        self.base_mut().set_global_position(ort);
        if !haelt {
            self.loslassen(Vector2::new(-blick * 40.0, -60.0));
        } else if !std::mem::take(&mut self.gerade) && self.griff() {
            if geduckt {
                self.loslassen(Vector2::new(blick * 14.0, 0.0));
            } else {
                let schwung = self.hauptperson.get_velocity().x * 0.4;
                let v = self.gezielt(blick).unwrap_or(Vector2::new(blick * 215.0 + schwung, -185.0));
                self.loslassen(v);
                self.wurf = true;
                klang::spiele("schwung", -13.0, 1.2, 0.08);
            }
        }
    }

    /// Steht ein Hund vor ihm, wirft er flach auf ihn, sonst im Bogen. Futter wirft er immer im Bogen.
    fn gezielt(&self, blick: f32) -> Option<Vector2> {
        let hier = self.base().get_global_position();
        let hunde = self.base().get_tree().get_nodes_in_group("rudelhund");
        let weg = hunde
            .iter_shared()
            .filter_map(|h| h.try_cast::<Node2D>().ok())
            .map(|h| h.get_global_position() + Vector2::new(0.0, -8.0) - hier)
            .filter(|w| w.x * blick > 8.0 && w.x * blick < 165.0 && w.y.abs() < 32.0)
            .min_by(|a, b| a.x.abs().total_cmp(&b.x.abs()))?;
        let tempo = 260.0;
        let t = weg.x.abs() / tempo;
        (!self.futter).then(|| Vector2::new(blick * tempo, weg.y / t - 0.5 * SCHWERKRAFT * t))
    }

    fn loslassen(&mut self, v: Vector2) {
        self.wo = Wo::Fliegt;
        self.v = v;
        // Erst nach diesem Bild, sonst hebt derselbe Druck gleich das nächste Ding auf.
        self.hauptperson.set_deferred("haende_voll", &false.to_variant());
    }

    fn fliegen(&mut self, delta: f32) {
        self.v.y += SCHWERKRAFT * delta;
        let von = self.base().get_global_position();
        let nach = von + self.v * delta;
        if let Some(b) = &mut self.bild {
            b.rotate(self.v.x * 0.05 * delta);
        }
        for w in self.base().get_tree().get_nodes_in_group("wasser").iter_shared() {
            if let Ok(mut w) = w.try_cast::<crate::gebiete::wasser::Wasser>()
                && w.bind_mut().platschen(von, nach, 3.6)
            {
                self.v *= 0.45;
                let w = w.bind();
                if self.schwimmt && w.tief {
                    // Ab hier ist v.y die Höhe, auf der es liegt.
                    self.v.y = w.base().get_global_position().y;
                    self.nass = 0.0;
                    self.wo = Wo::Treibt;
                    drop(w);
                    self.base_mut().add_to_group("treibt");
                    return;
                }
            }
        }
        for z in self.base().get_tree().get_nodes_in_group("wurfziel").iter_shared() {
            let mut z = z.cast::<Node2D>();
            let weg = z.get_global_position() - nach;
            if weg.x.abs() < 13.0 && weg.y.abs() < 16.0 && self.v.length() > 90.0 {
                z.call("getroffen", &[]);
                self.v = Vector2::new(-self.v.x * 0.3, self.v.y * 0.3);
            }
        }
        let voraus = self.v.normalized_or_zero() * self.halb;
        let Some(treffer) = hilfe::strahl(self.base().get_world_2d(), von, nach + voraus, MASKE, None) else {
            self.base_mut().set_global_position(nach);
            if nach.y > 900.0 {
                self.base_mut().queue_free();
            }
            return;
        };
        let wucht = self.v.length();
        let ort = treffer.ort + treffer.normale * self.halb;
        self.base_mut().set_global_position(ort);
        if wucht > 70.0 {
            klang::spiele(&self.ton.to_string(), -13.0 + (wucht / 60.0).min(6.0), 1.25, 0.1);
            laerm(&self.to_gd().upcast(), treffer.ort.x, self.weite);
            if let Some(mut was) = treffer.was
                && was.has_method("umstossen")
            {
                was.call("umstossen", &[self.v.x.signum().to_variant(), 0.5.to_variant()]);
            }
        }
        let quer = self.v.dot(treffer.normale);
        self.v = (self.v - treffer.normale * quer * 1.35) * 0.55;
        if wucht < 55.0 && treffer.normale.y < -0.5 {
            self.v = Vector2::ZERO;
            self.wo = Wo::Liegt;
        }
    }
}
