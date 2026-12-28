//! Verlassene Häuser. Leere Fenster, offene Türen, eine Schaukel, die nicht zur Ruhe kommt.
//! In drei davon kann man hineingehen, und in zweien jagt etwas, siehe figuren/jaeger.rs.
//! Irgendwo in der Straße lauert der Verrückte, jedes Mal an einer anderen Stelle. Danach ist die Straße eingebrochen,
//! und der Weg geht durch den Keller, während er oben hin und her läuft. In die Stadt kommt er nicht mit.

use godot::classes::{ColorRect, CpuParticles2D, INode, Node};
use godot::prelude::*;

use crate::figuren::koerper::Koerper;
use crate::figuren::verrueckter::Verrueckter;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::nebel::Nebel;
use crate::gebiete::schleife::Schleife;
use crate::gebiete::tageslauf::Tageslauf;
use crate::gebiete::tuer::Tuer;
use crate::hilfe::{hin_zu, lade_szene, lebt, mit_alpha, sanft, vorzeichen, zufall};
use crate::spiel::klang;

/// Ihn sieht man nur, er kann der Hauptperson dort nichts tun.
struct Statist {
    koerper: Gd<Koerper>,
    zeit: f32,
    /// Er haut ab.
    weg: bool,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Haeuser {
    /// Hier (x) hört man ihn zum ersten Mal, weit weg.
    #[export]
    #[init(val = 430.0)]
    pub ferne: f32,
    /// Hier (x) läuft er zwischen den Häusern hindurch, vom Haus mit dem Fenster zum nächsten.
    #[export]
    #[init(val = 935.0)]
    pub schatten_bei: f32,
    #[export]
    #[init(val = Vector2::new(1062.0, 1280.0))]
    pub schatten_weg: Vector2,
    /// Zwischen diesen Stellen (x) lauert er.
    #[export]
    #[init(val = Vector2::new(1440.0, 1690.0))]
    pub revier: Vector2,
    /// Hinter dieser Stelle (x) lässt er von ihm ab.
    #[export]
    #[init(val = 2010.0)]
    pub schluss: f32,
    /// Der Keller unter der Straße.
    #[export]
    #[init(val = Rect2::from_components(3880.0, 230.0, 780.0, 80.0))]
    pub keller: Rect2,
    /// Ab hier (x) taucht er noch einmal hinter der Hauptperson auf, und dort bleibt er stehen.
    #[export]
    #[init(val = 4880.0)]
    pub steg_bei: f32,
    #[export]
    #[init(val = 4756.0)]
    pub steg_kante: f32,
    /// Dazwischen (x) steht nichts im Vordergrund, damit man in die Grube sieht.
    #[export]
    #[init(val = Vector2::new(2000.0, 6820.0))]
    pub offen: Vector2,
    /// Von hier bis hier (x) kommt dreimal dieselbe Straße, im Nebel.
    #[export]
    #[init(val = Vector2::new(5060.0, 6812.0))]
    pub strasse: Vector2,
    /// Ein dunkles Fenster (Mitte), in dem er kurz steht, wenn die Hauptperson hier (x) vorbeikommt.
    #[export]
    #[init(val = Vector2::new(931.0, 86.0))]
    pub fenster: Vector2,
    #[export]
    #[init(val = 715.0)]
    pub fenster_bei: f32,

    /// Bis hier (x) bleibt der Boden (y) im Bild, auch wenn er oben in den Häusern ist.
    #[export]
    pub strasse_oben: Vector2,

    war_zu_hoeren: bool,
    jagd: bool,
    er: Option<Gd<Verrueckter>>,
    war_da: bool,
    schatten: Option<Statist>,
    oben: Option<Statist>,
    hinten: Option<Statist>,
    kam: [bool; 3],
    /// Das Fenster, und wie lange es noch hell ist.
    hell: Option<(Gd<ColorRect>, f32)>,
    war_hell: bool,
    /// Sekunden, seit es dort wieder dunkel ist.
    seit_fenster: f32,
    /// Und seit er hinter dem nächsten Haus verschwunden ist.
    seit_schatten: f32,
    leise: bool,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,
    #[init(node = "../Vordergrund/Vorn")]
    vorn: OnReady<Gd<Node2D>>,
    #[init(node = "../Welt/Rieseln")]
    rieseln: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "../Hintergrund/NebelStrasse")]
    nebel: OnReady<Gd<Nebel>>,
    #[init(node = "../Hintergrund/Fern")]
    fern: OnReady<Gd<Node2D>>,
    #[init(node = "../Hintergrund/Mitte")]
    mitte: OnReady<Gd<Node2D>>,
    #[init(node = "../Welt/Schleife")]
    schleife: OnReady<Gd<Schleife>>,
    #[init(node = "../Welt/Tuer")]
    tuer: OnReady<Gd<Tuer>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Haeuser {
    fn ready(&mut self) {
        let strasse = self.strasse_oben;
        self.gebiet.signals().bereit().connect_other(&*self, move |ich: &mut Self| {
            ich.gebiet.bind().kamera.clone().bind_mut().strasse = strasse;
        });
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let (hauptperson, verlassen) = {
            let gebiet = self.gebiet.bind();
            (gebiet.hauptperson.get_global_position(), gebiet.verlassen)
        };
        let mut ton = self.vorn.get_modulate();
        ton.a = 1.0
            - sanft(self.offen.x - 260.0, self.offen.x, hauptperson.x)
                * (1.0 - sanft(self.offen.y, self.offen.y + 200.0, hauptperson.x));
        self.vorn.set_modulate(ton);
        if verlassen {
            return;
        }
        if !self.war_zu_hoeren && hauptperson.x > self.ferne {
            self.war_zu_hoeren = true;
            klang::spiele("verrueckter_schrei", -25.0, 0.72, 0.0);
        }
        self.am_fenster(hauptperson, delta);
        self.hindurch(hauptperson, delta);
        self.lauern(hauptperson);
        self.ueber_ihm(hauptperson, delta);
        self.am_steg(hauptperson, delta);
        let nah = lebt(&self.er).map_or(0.0, |er| er.bind().gefahr());
        let oben = self.oben.as_ref().map_or(0.0, |s| if s.weg { 0.2 } else { 0.5 });
        let hinten = self.hinten.as_ref().map_or(0.0, |s| if s.weg { 0.2 } else { 0.7 });
        let immer = self.immer_dieselbe(hauptperson);
        // In den Häusern mit dem Jäger gilt, was im Tageslauf steht.
        let jagd = self.tageslauf.bind().hier();
        if jagd != self.jagd {
            self.jagd = jagd;
            let gebiet = self.gebiet.bind();
            // Wo man horchen muss, spielt nichts.
            let stueck = if jagd { String::new() } else { gebiet.musik.to_string() };
            klang::musik(&stueck, gebiet.musik_db, 20.0);
        }
        if !jagd {
            self.gebiet.bind_mut().spannung = nah.max(oben).max(hinten).max(immer);
        }
    }
}

#[godot_api]
impl Haeuser {
    fn statist(&mut self, ort: Vector2, z: i32) -> Statist {
        let mut koerper = Koerper::new_alloc();
        koerper.bind_mut().blattname = "verrueckter".into();
        koerper.set_position(ort);
        koerper.set_z_index(z);
        self.gebiet.get_node_as::<Node>("Welt").add_child(&koerper);
        Statist { koerper, zeit: 0.0, weg: false }
    }

    /// Eine Gestalt läuft hinter den Häusern vorbei.
    fn hindurch(&mut self, hauptperson: Vector2, delta: f32) {
        // Vom Fenster bis hinter das Haus braucht er einen Moment.
        if !self.kam[0] && self.seit_fenster > 0.8 && hauptperson.x > self.schatten_bei {
            self.kam[0] = true;
            let mut s = self.statist(Vector2::new(self.schatten_weg.x, 201.0), -7);
            s.koerper.set_modulate(Color::from_rgb(0.2, 0.24, 0.25));
            self.schatten = Some(s);
            klang::spiele("verrueckter_atem", -21.0, 0.9, 0.0);
        }
        let ziel = self.schatten_weg.y;
        if let Some(s) = &mut self.schatten
            && s.rennt(ziel, 170.0 * delta)
        {
            s.koerper.queue_free();
            self.schatten = None;
        }
        if self.kam[0] && self.schatten.is_none() {
            self.seit_schatten += delta;
        }
    }

    fn lauern(&mut self, hauptperson: Vector2) {
        // Erst wenn er am Fenster und hinter den Häusern weg ist, kann er vorn auf der Straße sein.
        let unterwegs = self.war_hell && self.seit_schatten < 0.6;
        if !self.war_da && !unterwegs && hauptperson.x > self.revier.x - 420.0 {
            self.war_da = true;
            // Er wartet dort schon und taucht nicht vor den Augen auf.
            let rand = self.gebiet.bind().kamera.get_global_position().x + 262.0;
            let ab = (self.revier.x + 40.0).max(rand).min(self.revier.y);
            let mut er = lade_szene("res://figuren/verrueckter.tscn").cast::<Verrueckter>();
            er.bind_mut().lauert = true;
            er.bind_mut().revier = self.revier;
            er.set_position(Vector2::new(zufall(ab, self.revier.y), 202.0));
            self.gebiet.get_node_as::<Node>("Figuren").add_child(&er);
            self.er = Some(er);
        }
        if let Some(mut er) = lebt(&self.er) {
            // Ist die Hauptperson an ihm vorbei, verliert er die Lust.
            let vorbei = hauptperson.x > er.get_global_position().x + 250.0 && hauptperson.x > self.revier.y;
            if vorbei || hauptperson.x > self.schluss {
                er.bind_mut().fliehen(true);
            }
        }
    }

    /// Während die Hauptperson unten durch den Keller geht, schlurft er oben über die Straße.
    fn ueber_ihm(&mut self, hauptperson: Vector2, delta: f32) {
        let unten = self.keller.contains_point(hauptperson);
        if !self.kam[1] && unten && hauptperson.x > self.keller.position.x + 370.0 {
            self.kam[1] = true;
            let s = self.statist(Vector2::new(hauptperson.x - 215.0, 200.0), -1);
            self.oben = Some(s);
            klang::spiele("verrueckter_atem", -12.0, 0.8, 0.0);
        }
        let rechts = self.keller.end().x;
        let Some(s) = &mut self.oben else {
            return;
        };
        s.zeit += delta;
        if s.weg {
            if s.rennt(self.keller.position.x - 260.0, 165.0 * delta) {
                s.koerper.queue_free();
                self.oben = None;
            }
            return;
        }
        // Er weiß, dass da unten jemand ist, aber nicht genau, wo.
        let ziel = hauptperson.x + 46.0 * (s.zeit * 0.55).sin();
        let mut ort = s.koerper.get_position();
        let weg = ziel - ort.x;
        if weg.abs() > 5.0 && s.zeit % 5.5 < 3.9 {
            ort.x = hin_zu(ort.x, ziel, 44.0 * delta).clamp(self.keller.position.x + 148.0, rechts - 60.0);
            s.koerper.set_position(ort);
            s.koerper.set_flip_h(weg < 0.0);
            s.koerper.bind_mut().zeige("schlurfen", 1.3);
        } else {
            s.koerper.bind_mut().zeige("zucken", 0.8);
        }
        if s.koerper.bind_mut().schritt().is_some() {
            klang::spiele("schritt_oben", -5.0, 1.0, 0.12);
            self.rieseln.set_position(Vector2::new(ort.x, self.keller.position.y + 2.0));
            self.rieseln.restart();
        }
        // Unter der Leiter hält er es nicht mehr aus.
        if hauptperson.x > rechts - 105.0 || hauptperson.y < self.keller.position.y - 20.0 {
            s.weg = true;
            klang::spiele("verrueckter_schrei", -7.0, 0.95, 0.0);
        }
    }

    /// Am Steg steht er noch einmal hinter der Hauptperson, aber hinüber kommt er nicht.
    fn am_steg(&mut self, hauptperson: Vector2, delta: f32) {
        if !self.kam[2] && hauptperson.x > self.steg_bei {
            self.kam[2] = true;
            let links = self.gebiet.bind().kamera.get_global_position().x - 275.0;
            let s = self.statist(Vector2::new(links.min(self.steg_kante - 90.0), 200.0), 4);
            self.hinten = Some(s);
            klang::spiele("verrueckter_schrei", -8.0, 1.0, 0.0);
        }
        let kante = self.steg_kante;
        let Some(s) = &mut self.hinten else {
            return;
        };
        if s.weg {
            if s.rennt(kante - 420.0, 175.0 * delta) {
                s.koerper.queue_free();
                self.hinten = None;
            }
        } else if s.rennt(kante, 150.0 * delta) {
            if s.zeit == 0.0 {
                klang::spiele("verrueckter_schrei", -5.0, 1.1, 0.0);
            }
            s.zeit += delta;
            s.koerper.bind_mut().zeige("zucken", 1.5);
            if s.zeit > 3.4 {
                s.weg = true;
                klang::spiele("verrueckter_lachen", -8.0, 0.95, 0.0);
            }
        }
    }
}

impl Haeuser {
    /// Oben im Haus steht er kurz am Fenster, während daneben die Schaukel quietscht. Es dauert genau anderthalb
    /// Sekunden. Danach läuft er nach hinten hinaus und auf die Straße, er ist also nie an zwei Stellen zugleich.
    fn am_fenster(&mut self, hauptperson: Vector2, delta: f32) {
        if let Some((bild, zeit)) = &mut self.hell {
            *zeit -= delta;
            if *zeit <= 0.0 {
                bild.queue_free();
                self.hell = None;
            }
            return;
        }
        if self.war_hell {
            self.seit_fenster += delta;
            return;
        }
        if !(self.fenster_bei..self.schatten_bei).contains(&hauptperson.x) {
            return;
        }
        self.war_hell = true;
        let ort = self.fenster;
        let mut teile =
            [(-6.0, -10.0, 12.0, 17.0), (-2.0, -4.0, 5.0, 5.0), (-4.0, 1.0, 9.0, 8.0)].map(|(x, y, b, h)| {
                let mut r = ColorRect::new_alloc();
                r.set_position(Vector2::new(x, y));
                r.set_size(Vector2::new(b, h));
                r.set_color(Color::from_rgb(0.1, 0.12, 0.12));
                r
            });
        let [glas, kopf, schultern] = &mut teile;
        glas.set_color(Color::from_rgb(0.86, 0.8, 0.52));
        glas.set_position(ort + Vector2::new(-6.0, -10.0));
        glas.set_z_index(-5);
        for (teil, stelle) in [(kopf, Vector2::new(4.0, 4.0)), (schultern, Vector2::new(2.0, 9.0))] {
            teil.set_position(stelle);
            glas.add_child(&*teil);
        }
        self.gebiet.get_node_as::<Node>("Welt").add_child(&*glas);
        self.hell = Some((glas.clone(), 1.5));
    }

    /// Dreimal dieselbe Straße. Es wird stiller, und hinter dem Nebel ist nichts mehr zu sehen.
    fn immer_dieselbe(&mut self, hauptperson: Vector2) -> f32 {
        let (von, bis) = (self.strasse.x, self.strasse.y);
        let dicht =
            sanft(von - 230.0, von + 70.0, hauptperson.x) * (1.0 - sanft(bis + 20.0, bis + 330.0, hauptperson.x));
        self.nebel.bind_mut().dichte = 0.97 * dicht;
        self.nebel.set_visible(dicht > 0.0);
        // Die Häuser dahinter stehen jedes Mal woanders, das würde ihn verraten.
        for schicht in [&mut *self.fern, &mut *self.mitte] {
            let ton = mit_alpha(schicht.get_modulate(), 1.0 - dicht);
            schicht.set_modulate(ton);
        }
        let raum = self.schleife.bind().raum(hauptperson.x - self.schleife.get_global_position().x);
        let auf = self.tuer.bind().auf;
        let leise = raum >= 2 && !auf;
        if leise != self.leise {
            self.leise = leise;
            klang::umgebung("haeuser_schleife", if leise { 5.0 } else { 2.5 }, if leise { -34.0 } else { 0.0 });
        }
        if auf || raum < 0 {
            return 0.0;
        }
        [0.0, 0.32, 0.65][(raum as usize).min(2)]
    }
}

impl Statist {
    /// Ein Stück weiter in diese Richtung. Ist er da?
    fn rennt(&mut self, ziel: f32, weite: f32) -> bool {
        let mut ort = self.koerper.get_position();
        let weg = ziel - ort.x;
        if weg.abs() < 1.0 {
            return true;
        }
        ort.x = hin_zu(ort.x, ziel, weite);
        self.koerper.set_position(ort);
        self.koerper.set_flip_h(vorzeichen(weg) < 0.0);
        self.koerper.bind_mut().zeige("rennen", 1.1);
        false
    }
}
