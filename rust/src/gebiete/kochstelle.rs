//! Eine Feuerstelle mit Topf. Unter der Asche glimmt es noch. Pustet er hinein, brennt es wieder, und er kann sich
//! dazusetzen. Hat er unterwegs etwas gesammelt, kommt es in den Topf. Wenn der Deckel klappert, ist es fertig.
//! Der Ursprung ist die Mitte des Feuers am Boden, er sitzt links davon.

use godot::classes::{AudioStreamPlayer2D, CpuParticles2D, Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::koerper::Koerper;
use crate::gebiete::licht::Licht;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe::{self, hin_zu, lerp, mit_alpha, sanft, vorzeichen};
use crate::spiel::{klang, spielstand};

/// So weit davon entfernt geht es noch, links beim Sitzplatz und rechts.
const NAH: [f32; 2] = [-66.0, 52.0];
const GEHT: f32 = 44.0;
const PUSTET: f32 = 2.75;
const RUEHRT: f32 = 1.9;
const ISST: f32 = 5.0;
/// So lange braucht es, bis etwas gar ist.
const GAR: f32 = 9.0;
/// Am Feuer erholt sich das Bein so viel schneller.
const WAERME: f32 = 5.0;
/// Und so viel bringt eine warme Mahlzeit.
const MAHLZEIT: f32 = 0.35;

/// So lange brennt ein Scheit, und so lange die Reste, wenn er nur hineinpustet.
const SCHEIT: f32 = 34.0;
const REST: f32 = 24.0;
/// Ist weniger Holz da, wird die Flamme kleiner.
const KLEIN: f32 = 22.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tut {
    #[default]
    Nichts,
    Geht,
    Pustet,
    Sitzt,
    Ruehrt,
    Isst,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Kochstelle {
    /// Hier sitzt er, von der Mitte aus.
    #[export]
    #[init(val = -31.0)]
    pub platz: f32,

    /// 0 glimmt nur, 1 brennt.
    #[var]
    pub feuer: f32,
    brennt: bool,
    /// So viele Sekunden brennt es noch. Unter 0 geht es nicht aus.
    #[export]
    #[init(val = -1.0)]
    pub holz: f32,
    /// Was gerade im Topf ist.
    #[var]
    pub drin: i32,
    #[var]
    pub gegessen: i32,
    gar: f32,
    tut: Tut,
    seit: f32,
    zeit: f32,
    deckel_hoch: f32,
    /// Gerade ist Holz hineingefallen.
    zischt: f32,

    #[init(node = "Glut")]
    glut: OnReady<Gd<Sprite2D>>,
    #[init(node = "Flammen")]
    flammen: OnReady<Gd<Sprite2D>>,
    #[init(node = "Topf")]
    topf: OnReady<Gd<Sprite2D>>,
    #[init(node = "Topf/Deckel")]
    deckel: OnReady<Gd<Sprite2D>>,
    #[init(node = "Dampf")]
    dampf: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "Rauch")]
    rauch: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "Funken")]
    funken: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "Schein")]
    schein: OnReady<Gd<Licht>>,
    #[init(node = "Feuerton")]
    feuerton: OnReady<Gd<AudioStreamPlayer2D>>,
    #[init(node = "Topfton")]
    topfton: OnReady<Gd<AudioStreamPlayer2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Kochstelle {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("kochstelle");
        self.zeigen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        self.brennen(delta);
        match self.tut {
            Tut::Nichts => self.warten(),
            Tut::Geht => self.gehen(delta),
            Tut::Pustet => self.pusten(delta),
            Tut::Sitzt => self.sitzen(delta),
            Tut::Ruehrt => self.ruehren(delta),
            Tut::Isst => self.essen(delta),
        }
        self.zeigen();
    }
}

#[godot_api]
impl Kochstelle {
    #[func]
    pub fn sitzt(&self) -> bool {
        matches!(self.tut, Tut::Sitzt | Tut::Ruehrt | Tut::Isst)
    }

    #[func]
    pub fn fertig(&self) -> bool {
        self.gar >= GAR
    }

    /// Er sitzt nur da und tut nichts.
    pub fn ruhig(&self) -> bool {
        self.tut == Tut::Sitzt
    }

    /// So hell ist die Glut, wenn kein Feuer brennt.
    pub fn glimmen(&self) -> f32 {
        if self.tut == Tut::Pustet { 0.8 } else { 0.42 }
    }

    /// Über Nacht ist es heruntergebrannt.
    pub fn ausgebrannt(&mut self) {
        self.brennt = false;
        self.holz = self.holz.min(0.0);
    }

    /// Trägt er Holz, legt er es ins Feuer. Das geht von beiden Seiten.
    fn nachlegen(&mut self) -> bool {
        let gruppe = self.base().get_tree().get_nodes_in_group("brennholz");
        let traegt = gruppe.iter_shared().filter_map(|w| w.try_cast::<Wurfding>().ok()).find(|w| w.bind().getragen());
        let Some(mut scheit) = traegt else {
            return false;
        };
        scheit.bind_mut().gib_ab();
        scheit.queue_free();
        self.holz = self.holz.max(0.0) + SCHEIT;
        self.zischt = 1.0;
        klang::spiele("feuer_an", -15.0, 1.15, 0.05);
        klang::spiele("schritt_holz", -14.0, 0.9, 0.05);
        true
    }

    fn druckt() -> bool {
        Input::singleton().is_action_just_pressed("hochziehen")
    }

    fn koerper(&self) -> Gd<Koerper> {
        self.hauptperson.bind().koerper.clone()
    }

    fn tue(&mut self, was: Tut) {
        self.tut = was;
        self.seit = 0.0;
        match was {
            Tut::Pustet => self.koerper().bind_mut().spiele_neu("pusten", 1.0),
            Tut::Sitzt => self.koerper().bind_mut().zeige("am_feuer", 1.0),
            Tut::Ruehrt => self.koerper().bind_mut().zeige("ruehren", 1.0),
            Tut::Isst => self.koerper().bind_mut().zeige("essen", 1.0),
            Tut::Geht => self.koerper().bind_mut().zeige("laufen", 0.7),
            Tut::Nichts => {}
        }
    }

    fn warten(&mut self) {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if weg.x < NAH[0] || weg.x > NAH[1] || weg.y.abs() > 12.0 || !Self::druckt() {
            return;
        }
        if self.hauptperson.bind().steuerbar && self.nachlegen() {
            return;
        }
        let kann = {
            let hauptperson = self.hauptperson.bind();
            hauptperson.steuerbar
                && !hauptperson.haende_voll
                && !hauptperson.auswahl_offen
                && hauptperson.zustand == Zustand::Frei
                && self.hauptperson.is_on_floor()
        };
        if kann {
            self.hauptperson.bind_mut().fuehren();
            self.tue(Tut::Geht);
        }
    }

    fn gehen(&mut self, delta: f32) {
        // Zum Pusten kniet er näher am Feuer.
        let platz = self.platz + if self.brennt { 0.0 } else { 6.0 };
        let ziel = self.base().get_global_position().x + platz;
        let mut ort = self.hauptperson.get_global_position();
        let weg = ziel - ort.x;
        if weg.abs() > 0.5 {
            self.hauptperson.bind_mut().blick = vorzeichen(weg);
            ort.x = hin_zu(ort.x, ziel, GEHT * delta);
            self.hauptperson.set_global_position(ort);
            return;
        }
        self.hauptperson.bind_mut().blick = 1.0;
        self.tue(if self.brennt { Tut::Sitzt } else { Tut::Pustet });
    }

    fn pusten(&mut self, delta: f32) {
        for wann in [0.55, 1.35] {
            if self.seit >= wann && self.seit - delta < wann {
                klang::spiele("pusten", -15.0, 1.0, 0.06);
            }
        }
        if self.seit > 1.75 && !self.brennt {
            self.brennt = true;
            if self.holz >= 0.0 {
                self.holz = self.holz.max(REST);
            }
            klang::spiele("feuer_an", -11.0, 1.0, 0.04);
            spielstand::geschafft(&self.to_gd().upcast());
        }
        if self.seit > PUSTET {
            self.loslassen();
        }
    }

    /// Es wärmt. Wahr, wenn er wieder aufstehen will, das geht jederzeit.
    fn am_feuer(&mut self, delta: f32) -> bool {
        spielstand::heilen(delta * (WAERME - 1.0));
        let input = Input::singleton();
        let will = ["links", "rechts", "springen"].iter().any(|a| input.is_action_just_pressed(*a));
        if will && self.seit > 0.2 {
            self.loslassen();
            return true;
        }
        false
    }

    fn sitzen(&mut self, delta: f32) {
        if self.am_feuer(delta) || self.seit < 0.4 {
            return;
        }
        if Self::druckt() {
            self.tue(if self.fertig() { Tut::Isst } else { Tut::Ruehrt });
        }
    }

    fn ruehren(&mut self, delta: f32) {
        if self.am_feuer(delta) {
            return;
        }
        if self.seit >= 0.3 && self.seit - delta < 0.3 {
            let gesammelt = std::mem::take(&mut spielstand::spielstand().bind_mut().zutaten);
            if gesammelt > 0 {
                self.drin += gesammelt;
                klang::spiele("platsch", -17.0, 1.5, 0.05);
            }
        }
        if self.seit > RUEHRT {
            self.tue(Tut::Sitzt);
        }
    }

    fn essen(&mut self, delta: f32) {
        if self.am_feuer(delta) {
            return;
        }
        if self.seit > ISST {
            spielstand::staerken(MAHLZEIT);
            self.gegessen += self.drin;
            self.drin = 0;
            self.gar = 0.0;
            self.tue(Tut::Sitzt);
        }
    }

    fn loslassen(&mut self) {
        self.hauptperson.bind_mut().freigeben();
        self.tue(Tut::Nichts);
    }

    // ------------------------------------------------------------ Feuer und Topf

    fn brennen(&mut self, delta: f32) {
        if self.brennt && self.holz >= 0.0 {
            self.holz = (self.holz - delta).max(0.0);
            self.brennt = self.holz > 0.0;
        }
        self.zischt = (self.zischt - 1.4 * delta).max(0.0);
        // Je weniger Holz noch da ist, desto kleiner die Flamme.
        let flamme = if self.holz >= 0.0 { lerp(0.3, 1.0, sanft(0.0, KLEIN, self.holz)) } else { 1.0 };
        self.feuer = hin_zu(self.feuer, if self.brennt { flamme } else { 0.0 }, 0.8 * delta);
        if self.brennt && self.drin > 0 {
            let vorher = self.fertig();
            self.gar = (self.gar + delta).min(GAR);
            if self.fertig() && !vorher {
                self.deckel_hoch = 1.0;
            }
        }
        self.deckel_hoch = (self.deckel_hoch - 5.0 * delta).max(0.0);
        if self.fertig() && self.deckel_hoch == 0.0 && hilfe::wurf() < 3.4 * delta {
            self.deckel_hoch = hilfe::zufall(0.6, 1.0);
            let ort = self.to_gd().upcast();
            klang::spiele_bei(&ort, "deckel", -19.0, 420.0, 0.12);
        }
    }

    fn zeigen(&mut self) {
        let puster = if self.tut == Tut::Pustet { sanft(0.5, 1.5, self.seit) } else { 0.0 };
        let atmen = 0.5 + 0.5 * (self.zeit * 1.3).sin();
        let hell = (0.4 + 0.7 * atmen + 2.2 * puster).max(3.0 * self.feuer);
        self.glut.set_frame((hell as i32).clamp(0, 3));
        self.flammen.set_visible(self.feuer > 0.0);
        self.flammen.set_frame((self.zeit * 11.0) as i32 % 8);
        self.flammen.set_scale(Vector2::new(lerp(0.6, 1.0, self.feuer), lerp(0.2, 1.0, self.feuer)));
        let flackern = 1.0 + 0.07 * (self.zeit * 9.0).sin() + 0.05 * (self.zeit * 23.0).sin();
        let schein = (0.09 + 0.06 * atmen + 0.2 * puster).max(0.34 * self.feuer * flackern);
        self.schein.set_self_modulate(mit_alpha(Color::from_rgb(1.0, 0.87, 0.44), schein));
        self.funken.set_emitting(self.feuer > 0.4 || self.zischt > 0.0);
        self.rauch.set_emitting(self.feuer < 0.6);
        self.dampf.set_emitting(self.feuer > 0.6 && (self.drin > 0 || self.gegessen > 0));
        // Er zieht den Topf beim Rühren ein wenig hin und her.
        let schwingt =
            if self.tut == Tut::Ruehrt { 0.05 * (self.zeit * 7.0).sin() } else { 0.012 * (self.zeit * 1.7).sin() };
        self.topf.set_rotation(schwingt);
        let offen = self.tut == Tut::Ruehrt || self.tut == Tut::Isst;
        self.deckel.set_visible(!offen);
        self.deckel.set_position(Vector2::new(0.0, 6.0 - 2.6 * self.deckel_hoch));
        self.deckel.set_rotation(0.16 * self.deckel_hoch);
        self.feuerton.set_volume_db(lerp(-46.0, -9.0, self.feuer.sqrt()));
        let koechelt = if self.drin > 0 { sanft(0.0, 5.0, self.gar) } else { 0.0 };
        self.topfton.set_volume_db(lerp(-60.0, -14.0, koechelt.sqrt()));
    }
}
