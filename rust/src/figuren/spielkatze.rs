//! Die Katze, wenn jemand sie spielt. Läuft, springt, duckt sich, miaut, stupst Loses an und springt der Hauptperson
//! auf die Schulter. So kommt sie überall mit hin, auch Leitern hinauf. Nichts kann ihr etwas tun, und nirgends muss
//! sie etwas tun. Verliert sie ihn aus den Augen, kommt sie von allein nach.

use std::cell::Cell;

use godot::classes::{CharacterBody2D, CollisionShape2D, ICharacterBody2D, Input, Node, Node2D, RectangleShape2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::koerper::Koerper;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::losen::Losen;
use crate::gebiete::treppe::{self, Treppe};
use crate::gebiete::wurfding::{Wurfding, laerm};
use crate::hilfe::{self, hin_zu, sanft, vorzeichen, zufallszahl};
use crate::kamera::Kamera;
use crate::spiel::klang;

const TEMPO: f32 = 128.0;
const SCHLEICHEN: f32 = 0.4;
const BESCHLEUNIGUNG: f32 = 760.0;
const BREMSE: f32 = 900.0;
const LUFTKONTROLLE: f32 = 0.75;
const SPRUNG: f32 = 248.0;
const FALLEN_MAX: f32 = 340.0;
const NACHSICHT: f32 = 0.1;
const VORLAUF: f32 = 0.12;
/// Fehlt ihr oben nur so viel, krallt sie sich noch hinauf.
const KRALLEN: f32 = 13.0;
/// So nah muss sie ihm sein, um auf die Schulter zu springen.
const NAH: f32 = 24.0;
/// So weit hört man sie.
const MIAU_WEITE: f32 = 220.0;
/// So lange darf sie aus dem Bild sein, bevor sie nachkommt.
const AUS_DEN_AUGEN: f32 = 0.6;
/// So nah am Bildrand ist Schluss, solange sie vorausläuft.
const RAND: f32 = 10.0;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Lage {
    /// Gehört dem Spieler.
    #[default]
    Frei,
    /// Liegt über seiner Schulter.
    Getragen,
    /// Ist im Sprung auf seine Schulter.
    Springt,
    /// Läuft von selbst ins Bild.
    Kommt,
    /// Läuft davon und ist dann weg.
    Geht,
}

/// Wo sie gerade ist, für alles, was auf sie achtet.
#[derive(Clone, Copy)]
pub struct Sie {
    pub ort: Vector2,
    pub tempo: Vector2,
    pub am_boden: bool,
}

thread_local! {
    static SIE: Cell<Option<Sie>> = const { Cell::new(None) };
}

/// Gibt es gerade eine gespielte Katze, die auf eigenen Beinen unterwegs ist?
pub fn sie() -> Option<Sie> {
    SIE.get()
}

/// Wie weit ist es zur Hauptperson oder zur Katze? Wer näher ist, zählt.
pub fn naeherer(hier: Vector2, er: Vector2) -> Vector2 {
    match sie() {
        Some(s) if s.ort.distance_squared_to(hier) < er.distance_squared_to(hier) => s.ort,
        _ => er,
    }
}

#[derive(GodotClass)]
#[class(init, base = CharacterBody2D)]
pub struct Spielkatze {
    #[var]
    pub lage: Lage,
    #[var]
    #[init(val = 1.0)]
    pub blick: f32,
    /// Weiter nach rechts kommt sie hier nicht (x), zum Beispiel an der Klippe.
    #[var]
    #[init(val = f32::INFINITY)]
    pub schluss: f32,
    /// Sie soll nicht nachkommen, auch wenn er weg ist.
    #[var]
    pub bleibt: bool,

    #[var]
    #[init(node = "Koerper")]
    pub koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,
    #[init(val = OnReady::manual())]
    gebiet: OnReady<Gd<Gebiet>>,
    treppe: Option<Gd<Treppe>>,
    #[init(val = OnReady::new(hilfe::schwerkraft))]
    schwerkraft: OnReady<f32>,

    /// Wohin sie von selbst läuft.
    richtung: f32,
    zeit: f32,
    von: Vector2,
    luftzeit: f32,
    sprungwunsch: f32,
    war_am_boden: bool,
    /// So lange läuft gerade eine Bewegung, die nichts unterbricht.
    beschaeftigt: f32,
    ruht: f32,
    weg_seit: f32,
    klemmt: f32,
    /// So lange klingt das Glöckchen noch nicht wieder.
    glocke: f32,

    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Spielkatze {
    fn ready(&mut self) {
        let ich = self.to_gd().upcast::<Node>();
        self.hauptperson.init(hilfe::finde_hauptperson(&ich).expect("Die Hauptperson fehlt im Gebiet."));
        self.gebiet.init(ich.get_node_as::<Gebiet>("../.."));
        self.treppe = ich.get_tree().get_first_node_in_group("treppe").and_then(|t| t.try_cast().ok());
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(10.0, 9.0));
        self.base().get_node_as::<CollisionShape2D>("Form").set_shape(&kasten);
        self.koerper.bind_mut().zeige("sitzen", 1.0);
        // Nach der Hauptperson, damit sie auf der Schulter nicht nachhängt.
        self.base_mut().set_physics_process_priority(15);
    }

    fn exit_tree(&mut self) {
        SIE.set(None);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.glocke -= delta;
        self.beschaeftigt -= delta;
        match self.lage {
            Lage::Frei => self.spielen(delta),
            Lage::Getragen => self.mitreiten(),
            Lage::Springt => self.fliegen(delta),
            Lage::Kommt | Lage::Geht => self.von_selbst(delta),
        }
        let links = self.blick < 0.0;
        self.koerper.set_flip_h(links);
        let da = matches!(self.lage, Lage::Frei | Lage::Kommt | Lage::Geht);
        SIE.set(da.then(|| Sie {
            ort: self.base().get_global_position(),
            tempo: self.base().get_velocity(),
            am_boden: self.base().is_on_floor(),
        }));
    }
}

#[godot_api]
impl Spielkatze {
    #[constant]
    const FREI: i32 = Lage::Frei as i32;
    #[constant]
    const GETRAGEN: i32 = Lage::Getragen as i32;
    #[constant]
    const SPRINGT: i32 = Lage::Springt as i32;
    #[constant]
    const KOMMT: i32 = Lage::Kommt as i32;
    #[constant]
    const GEHT: i32 = Lage::Geht as i32;

    #[signal]
    pub fn miaut();

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    fn einmal(&mut self, bewegung: &str, dauer: f32) {
        self.koerper.bind_mut().spiele_neu(bewegung, 1.0);
        self.beschaeftigt = dauer;
        self.ruht = 0.0;
    }

    fn klingeln(&mut self, laut: f32) {
        if self.glocke < 0.0 {
            self.glocke = 1.6;
            klang::spiele("gloeckchen", laut, 1.05, 0.06);
        }
    }

    // ------------------------------------------------------------ Laufen, Springen

    fn spielen(&mut self, delta: f32) {
        let input = Input::singleton();
        let x = input.get_axis("katze_links", "katze_rechts");
        let x = if x.abs() < 0.2 { 0.0 } else { (x * 1.2).clamp(-1.0, 1.0) };
        if input.is_action_just_pressed("katze_springen") {
            self.sprungwunsch = VORLAUF;
        }
        if input.is_action_just_pressed("katze_machen") && self.beschaeftigt <= 0.0 {
            self.machen();
            if self.lage != Lage::Frei {
                return;
            }
        }
        let duckt = input.is_action_pressed("katze_ducken");
        let hoch = input.is_action_pressed("katze_springen");
        // Er geht, also geht sie mit.
        let x = if self.gebiet.bind().verlassen && self.hauptperson.bind().automatik != 0.0 {
            self.hauptperson.bind().automatik
        } else {
            self.am_rand(x)
        };
        self.bewegen(x, duckt, hoch, delta);
        self.bild_waehlen(x, duckt, delta);
        self.nachkommen(delta);
    }

    /// Vorauslaufen geht, aus dem Bild laufen nicht. Fällt sie zurück, ist der Rand offen.
    fn am_rand(&self, x: f32) -> f32 {
        let ort = self.base().get_global_position();
        let (von, bis) = self.bildrand();
        let gebiet = self.gebiet.bind();
        let links = von.max(gebiet.links) + RAND;
        let rechts = bis.min(gebiet.breite).min(self.schluss + RAND) - RAND;
        if (x < 0.0 && ort.x < links) || (x > 0.0 && ort.x > rechts) { 0.0 } else { x }
    }

    fn bewegen(&mut self, x: f32, duckt: bool, hoch: bool, delta: f32) {
        self.auf_die_treppe();
        let am_boden = self.base().is_on_floor();
        self.luftzeit = if am_boden { 0.0 } else { self.luftzeit + delta };
        self.sprungwunsch -= delta;
        let ort = self.base().get_global_position();
        let mut v = self.base().get_velocity();

        // Wasser und Wind halten auch sie auf, den Wind spürt sie so weit unten weniger.
        let nass = self.im_wasser(ort);
        let wind = crate::gebiete::wind::wind().boe_bei(ort.x) * 0.45;
        let mut ziel = x * TEMPO * if duckt && am_boden { SCHLEICHEN } else { 1.0 } * if nass { 0.6 } else { 1.0 };
        if ziel > 0.0 {
            ziel *= 1.0 - wind;
        }
        let kraft = if ziel.abs() > 1.0 { BESCHLEUNIGUNG } else { BREMSE } * if am_boden { 1.0 } else { LUFTKONTROLLE };
        v.x = hin_zu(v.x, ziel, kraft * delta);
        v.y = (v.y + *self.schwerkraft * if v.y > 0.0 { 1.25 } else { 1.0 } * delta).min(FALLEN_MAX);
        if self.sprungwunsch > 0.0 && self.luftzeit < NACHSICHT {
            self.sprungwunsch = 0.0;
            self.luftzeit = NACHSICHT;
            v.y = -SPRUNG;
            klang::spiele("sprung", -22.0, 1.7, 0.08);
            self.klingeln(-23.0);
        } else if v.y < -60.0 && !hoch && self.lage == Lage::Frei {
            v.y += *self.schwerkraft * 1.1 * delta;
        }
        let fall = v.y;
        self.base_mut().set_velocity(v);
        self.base_mut().move_and_slide();

        // Reicht der Sprung fast, zieht sie sich an der Kante hoch.
        if self.base().is_on_wall() && !self.base().is_on_floor() && x != 0.0 && v.y > -90.0 && self.oben_frei(x) {
            let mut v = self.base().get_velocity();
            v.y = -140.0;
            self.base_mut().set_velocity(v);
        }
        let steht = self.base().is_on_floor();
        if steht && !self.war_am_boden && fall > 120.0 {
            klang::spiele("landung", -24.0, 1.7, 0.08);
        }
        self.war_am_boden = steht;
        if x.abs() > 0.1 {
            self.blick = x.signum();
        }
        self.im_gebiet_bleiben();
    }

    fn im_gebiet_bleiben(&mut self) {
        if self.lage != Lage::Frei {
            return;
        }
        let mut ort = self.base().get_global_position();
        let (links, rechts) = (self.gebiet.bind().links + 6.0, self.gebiet.bind().breite - 6.0);
        let x = ort.x.clamp(links, rechts).min(self.schluss);
        if x != ort.x && !self.gebiet.bind().verlassen {
            ort.x = x;
            self.base_mut().set_global_position(ort);
        }
    }

    fn oben_frei(&self, x: f32) -> bool {
        let hier = self.base().get_global_position();
        let maske = self.base().get_collision_mask();
        let strahl = |hoch: f32| {
            let von = hier + Vector2::new(0.0, -hoch);
            hilfe::strahl(self.base().get_world_2d(), von, von + Vector2::new(x.signum() * 11.0, 0.0), maske, None)
        };
        strahl(3.0).is_some() && strahl(KRALLEN).is_none()
    }

    fn im_wasser(&self, ort: Vector2) -> bool {
        let gruppe = self.base().get_tree().get_nodes_in_group("wasser");
        gruppe.iter_shared().any(|w| w.try_cast::<crate::gebiete::wasser::Wasser>().is_ok_and(|w| w.bind().drin(ort)))
    }

    /// Auf der Treppe steht nur, wer von oben auf die Stufen kommt. Vorbeilaufen geht wie bei ihm.
    fn auf_die_treppe(&mut self) {
        let Some(t) = hilfe::lebt(&self.treppe) else {
            return;
        };
        let ort = self.base().get_global_position();
        let drauf = self.base().get_collision_mask_value(treppe::EBENE);
        let traegt = t.bind().offen
            && t.bind().stand(ort.x).is_some_and(|boden| {
                if drauf {
                    ort.y < boden + 6.0
                } else {
                    ort.y <= boden + 0.5 && boden < t.get_global_position().y - 3.0
                }
            });
        if traegt != drauf {
            self.base_mut().set_collision_mask_value(treppe::EBENE, traegt);
        }
    }

    fn bild_waehlen(&mut self, x: f32, duckt: bool, delta: f32) {
        let v = self.base().get_velocity();
        let gegen_wand = self.base().is_on_wall() && v.x.abs() < 14.0;
        let tempo = if gegen_wand { 0.0 } else { v.x.abs() };
        let am_boden = self.base().is_on_floor();
        if self.beschaeftigt > 0.0 && am_boden && tempo < 20.0 {
            return;
        }
        if x != 0.0 || duckt || !am_boden {
            self.ruht = 0.0;
        } else {
            self.ruht += delta;
        }
        if !am_boden && self.luftzeit > 0.06 {
            if v.y > 90.0 {
                self.zeige("fallen", 1.0);
            } else {
                self.zeige("springen", 0.0);
                self.koerper.set_frame(if v.y < 0.0 { 0 } else { 1 });
            }
        } else if duckt {
            let er = self.hauptperson.get_global_position() - self.base().get_global_position();
            let an_ihm = er.x.abs() < 15.0 && er.y.abs() < 8.0 && self.hauptperson.get_velocity().x.abs() < 20.0;
            match (tempo > 6.0, an_ihm) {
                (_, true) => self.zeige("schmiegen", (tempo / 30.0).max(0.6)),
                (true, _) => self.zeige("schleichen", tempo / 52.0),
                _ => self.zeige("kauern", 1.0),
            }
        } else if tempo > 7.0 {
            if tempo > 60.0 {
                self.klingeln(-25.0);
            }
            self.zeige("laufen", (tempo / 100.0).clamp(0.4, 1.35));
        } else if self.ruht < 1.2 {
            self.zeige("stehen", 1.0);
        } else {
            let takt = (self.ruht - 1.2) % 16.0;
            self.zeige(
                match takt {
                    t if t < 4.0 => "sitzen",
                    t if t < 5.4 => "blinzeln",
                    t if t < 8.5 => "zurueckblicken",
                    t if t < 11.0 => "sitzen",
                    _ => "putzen",
                },
                1.0,
            );
        }
    }

    // ------------------------------------------------------------ Miauen, Stupsen, Schulter

    fn machen(&mut self) {
        let ort = self.base().get_global_position();
        if self.beissen(ort) {
            self.einmal("stupsen", 0.36);
            return;
        }
        if self.base().is_on_floor() && self.stupsen(ort) {
            return;
        }
        let er = self.hauptperson.get_global_position() - ort;
        if er.x.abs() < NAH && (-30.0..34.0).contains(&er.y) && self.kann_tragen() {
            self.auf_die_schulter();
            return;
        }
        if self.base().get_velocity().x.abs() < 20.0 && self.base().is_on_floor() {
            self.einmal("miauen", 0.62);
        }
        self.rufen();
    }

    /// Hat ihn gerade ein Loser und sie ist nah genug, beißt sie ihn durch.
    fn beissen(&self, ort: Vector2) -> bool {
        let losen = self.base().get_tree().get_first_node_in_group("losen");
        losen.and_then(|l| l.try_cast::<Losen>().ok()).is_some_and(|mut l| l.bind_mut().beissen(ort))
    }

    fn rufen(&mut self) {
        let laut = ["miau1", "miau1", "miau2"][zufallszahl(3)];
        klang::spiele(laut, -15.0, 1.0, 0.07);
        let ich = self.to_gd().upcast::<Node>();
        let x = self.base().get_global_position().x;
        laerm(&ich, x, MIAU_WEITE);
        self.signals().miaut().emit();
    }

    /// Liegt etwas Loses vor ihr, gibt sie ihm einen Hieb.
    fn stupsen(&mut self, ort: Vector2) -> bool {
        let baum = self.base().get_tree();
        let vor_ihr = |ding: &Gd<Node2D>| {
            let weg = ding.get_global_position() - ort;
            (weg.x * self.blick > -5.0 && weg.x.abs() < 19.0 && weg.y.abs() < 14.0).then_some(weg.x)
        };
        for ding in baum.get_nodes_in_group("wurfding").iter_shared() {
            if let Ok(mut ding) = ding.try_cast::<Wurfding>()
                && ding.bind().liegt()
                && vor_ihr(&ding.clone().upcast()).is_some()
            {
                ding.bind_mut().anstossen(Vector2::new(self.blick * 96.0, -72.0));
                self.einmal("stupsen", 0.36);
                return true;
            }
        }
        for ding in baum.get_nodes_in_group("schlagziel").iter_shared() {
            if let Ok(mut ding) = ding.try_cast::<Node2D>()
                && vor_ihr(&ding).is_some()
            {
                ding.call("umstossen", &[self.blick.to_variant(), 0.55.to_variant()]);
                let ich = self.to_gd().upcast::<Node>();
                laerm(&ich, ort.x, MIAU_WEITE);
                self.einmal("stupsen", 0.36);
                return true;
            }
        }
        false
    }

    /// Umgestoßen wird er sie nicht tragen, und wenn er fällt, auch nicht.
    fn kann_tragen(&self) -> bool {
        self.hauptperson.is_visible_in_tree() && self.hauptperson.bind().zustand != Zustand::Gestossen && !self.bleibt
    }

    pub fn auf_die_schulter(&mut self) {
        self.lage = Lage::Springt;
        self.zeit = 0.0;
        self.von = self.base().get_global_position();
        self.blick = vorzeichen(self.schulter().x - self.von.x + 0.01);
        self.zeige("springen", 0.0);
        self.klingeln(-23.0);
        klang::spiele("sprung", -22.0, 1.7, 0.08);
    }

    /// Dort liegt sie (Weltkoordinaten, der untere Rand ihres Bildes).
    fn schulter(&self) -> Vector2 {
        let er = self.hauptperson.bind();
        let kopf = er.koerper.get_position() + er.koerper.bind().kopf();
        self.hauptperson.get_global_position() + kopf + Vector2::new(-4.0 * er.blick, 20.0)
    }

    fn fliegen(&mut self, delta: f32) {
        let ziel = self.schulter();
        let weit = self.von.distance_to(ziel);
        self.zeit += delta / (weit / 260.0).clamp(0.22, 0.8);
        let t = self.zeit.min(1.0);
        let hoch = 8.0 + weit * 0.12;
        let ort = self.von.lerp(ziel, t) + Vector2::new(0.0, -4.0 * hoch * t * (1.0 - t));
        self.base_mut().set_global_position(ort);
        self.koerper.set_frame(if t < 0.6 { 0 } else { 1 });
        if t >= 1.0 {
            self.lage = Lage::Getragen;
            self.zeige("getragen", 1.0);
            klang::spiele("schritt_gras", -22.0, 1.3, 0.1);
        }
    }

    fn mitreiten(&mut self) {
        let ort = self.schulter();
        let (blick, zustand) = (self.hauptperson.bind().blick, self.hauptperson.bind().zustand);
        self.blick = blick;
        let (z, ton) = (self.hauptperson.get_z_index(), self.hauptperson.bind().koerper.get_modulate());
        let mut ich = self.base_mut();
        ich.set_global_position(ort);
        ich.set_z_index(z + 1);
        ich.set_modulate(ton);
        drop(ich);
        self.zeige("getragen", 1.0);
        let input = Input::singleton();
        if input.is_action_just_pressed("katze_machen") && !self.beissen(ort) {
            self.rufen();
        }
        let springt = input.is_action_just_pressed("katze_springen");
        if zustand == Zustand::Gestossen {
            // Er stürzt, sie landet auf den Füßen.
            self.absteigen(Vector2::new(blick * 60.0, -110.0));
        } else if springt || input.is_action_just_pressed("katze_ducken") {
            let x = input.get_axis("katze_links", "katze_rechts");
            let x = if x.abs() < 0.2 { blick } else { x.signum() };
            self.absteigen(if springt { Vector2::new(x * 80.0, -170.0) } else { Vector2::new(x * 34.0, -20.0) });
        }
    }

    /// Runter von der Schulter. Ist neben ihm kein Platz, bleibt sie oben.
    #[func]
    pub fn absteigen(&mut self, schwung: Vector2) {
        if self.lage != Lage::Getragen && self.lage != Lage::Springt {
            return;
        }
        let er = self.hauptperson.get_global_position();
        let geduckt = self.hauptperson.bind().geduckt;
        let ort = er + Vector2::new(0.0, if geduckt { -5.0 } else { -16.0 });
        let mut ich = self.base_mut();
        ich.set_modulate(Color::WHITE);
        ich.set_z_index(11);
        ich.set_global_position(ort);
        ich.set_velocity(schwung);
        drop(ich);
        if schwung.x != 0.0 {
            self.blick = schwung.x.signum();
        }
        self.lage = Lage::Frei;
        self.war_am_boden = false;
        self.luftzeit = NACHSICHT;
        self.sprungwunsch = 0.0;
    }

    // ------------------------------------------------------------ Kommen und Gehen

    /// Linker und rechter Rand des Bildes in der Welt.
    fn bildrand(&self) -> (f32, f32) {
        let kamera = self.gebiet.bind().kamera.clone();
        let halb = halbes_bild(&kamera).x;
        let mitte = kamera.get_screen_center_position().x;
        (mitte - halb, mitte + halb)
    }

    fn im_bild(&self) -> bool {
        let kamera = self.gebiet.bind().kamera.clone();
        let weg = self.base().get_global_position() - kamera.get_screen_center_position();
        let halb = halbes_bild(&kamera);
        weg.x.abs() < halb.x + 8.0 && weg.y > -halb.y - 40.0 && weg.y < halb.y + 14.0
    }

    /// Ist sie zu lange nicht zu sehen oder irgendwo eingeklemmt, kommt sie nach.
    fn nachkommen(&mut self, delta: f32) {
        self.weg_seit = if self.im_bild() { 0.0 } else { self.weg_seit + delta };
        let hier = self.base().get_global_transform();
        let fest = |weg: Vector2| self.base().clone().test_move(hier, weg);
        let klemmt = fest(Vector2::new(0.0, -1.0)) && fest(Vector2::new(1.0, 0.0)) && fest(Vector2::new(-1.0, 0.0));
        self.klemmt = if klemmt { self.klemmt + delta } else { 0.0 };
        let muss = self.weg_seit > AUS_DEN_AUGEN || self.klemmt > 0.4;
        if !muss || self.gebiet.bind().verlassen || !self.kann_tragen() {
            return;
        }
        (self.weg_seit, self.klemmt) = (0.0, 0.0);
        if !self.hereinlaufen() {
            self.auf_die_schulter();
        }
    }

    /// Läuft vom Bildrand zu ihm. Geht nur, wenn dort auf seiner Höhe Boden ist und nichts im Weg steht.
    #[func]
    pub fn hereinlaufen(&mut self) -> bool {
        let er = self.hauptperson.get_global_position();
        let (links, rechts) = self.bildrand();
        let hier = self.base().get_global_position();
        let (von, bis) = (self.gebiet.bind().links, self.gebiet.bind().breite);
        let mut seiten = [links - 14.0, rechts + 14.0];
        if (hier.x - rechts).abs() < (hier.x - links).abs() {
            seiten.reverse();
        }
        for x in seiten {
            if x < von - 20.0 || x > bis + 20.0 || x > self.schluss {
                continue;
            }
            let welt = self.base().get_world_2d();
            let Some(boden) = hilfe::boden_unter(welt.clone(), Vector2::new(x, er.y - 40.0), 80.0) else {
                continue;
            };
            let ort = Vector2::new(x, boden);
            let frei = |hoch: f32| {
                let hoch = Vector2::new(0.0, hoch);
                hilfe::strahl(welt.clone(), ort + hoch, er + hoch, 1, None).is_none()
            };
            // Liegt unterwegs ein Loch, wäre sie gleich wieder weg.
            let boden_da = (1..8).all(|i| {
                let p = ort.lerp(er, i as f32 / 8.0);
                hilfe::boden_unter(welt.clone(), p - Vector2::new(0.0, 14.0), 40.0).is_some()
            });
            if frei(-6.0) && frei(-14.0) && boden_da {
                let mut ich = self.base_mut();
                ich.set_global_position(ort - Vector2::new(0.0, 0.5));
                ich.set_velocity(Vector2::ZERO);
                drop(ich);
                self.lage = Lage::Kommt;
                self.zeit = 0.0;
                self.richtung = vorzeichen(er.x - x);
                self.klingeln(-20.0);
                return true;
            }
        }
        false
    }

    /// Sie läuft davon, danach gibt es sie nicht mehr. Richtung 0: zum näheren Rand.
    #[func]
    pub fn weglaufen(&mut self, richtung: f32) {
        self.absteigen(Vector2::new(richtung * 60.0, -90.0));
        let (links, rechts) = self.bildrand();
        let x = self.base().get_global_position().x;
        self.richtung = if richtung != 0.0 { richtung } else { vorzeichen(x - (links + rechts) / 2.0 + 0.01) };
        self.lage = Lage::Geht;
        self.zeit = 0.0;
        self.klingeln(-20.0);
    }

    fn von_selbst(&mut self, delta: f32) {
        self.zeit += delta;
        let vorher = self.base().get_global_position().x;
        // Hindernisse nimmt sie im Sprung.
        if self.base().is_on_wall() && self.base().is_on_floor() {
            self.sprungwunsch = VORLAUF;
        }
        self.bewegen(self.richtung, false, true, delta);
        self.bild_waehlen(self.richtung, false, delta);
        let ort = self.base().get_global_position();
        let (links, rechts) = self.bildrand();
        if self.lage == Lage::Geht {
            let draussen = ort.x < links - 18.0 || ort.x > rechts + 18.0 || ort.y > 1200.0;
            // Kommt sie nirgends mehr weiter, ist sie eben gleich weg.
            if draussen || self.zeit > 6.0 {
                self.base_mut().queue_free();
            }
            return;
        }
        let drin = ort.x > links + 34.0 && ort.x < rechts - 34.0;
        let da = (ort.x - self.hauptperson.get_global_position().x).abs() < 20.0;
        if drin || da {
            self.lage = Lage::Frei;
        } else if self.zeit > 2.5 || (self.zeit > 0.5 && (ort.x - vorher).abs() < 0.05) {
            self.auf_die_schulter();
        }
    }
}

fn halbes_bild(kamera: &Gd<Kamera>) -> Vector2 {
    kamera.get_viewport_rect().size / 2.0 / kamera.get_zoom()
}

/// Wie stark sie das Gras unter sich drückt.
pub fn druck() -> (f32, f32) {
    sie().map_or((0.0, 0.0), |s| {
        (s.ort.x, if s.am_boden { 0.35 + 0.35 * sanft(5.0, 60.0, s.tempo.x.abs()) } else { 0.1 })
    })
}
