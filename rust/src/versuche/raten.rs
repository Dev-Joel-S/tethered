//! Der Ratekasten in der offenen Bude. Links oder rechts, und der Kasten hat schon vorher geraten. Shannon hat 1953 so eine
//! Maschine gebaut: Sie merkt sich nur, was man nach gewonnenen und verlorenen Runden tut, und das reicht ihr meistens.
//! Bleibt die Klappe später offen, sieht er vorher, was sie rät. Dann nimmt er einfach immer das andere. Frei ist das auch
//! nicht.

use godot::classes::{CanvasLayer, INode2D, ISprite2D, Input, Node2D, Sprite2D};
use godot::prelude::*;

use super::{denke_einmal, hat_frei};
use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, hin_zu, lebt, sanft, vorzeichen, wurf};
use crate::spiel::{klang, spielstand};
use crate::traeume::tafel::{Tafel, Vorrat, weiss};

/// So viele Lampen hat jede Reihe.
const LAMPEN: i32 = 12;
/// Nach zwei Runden klemmt die Klappe und bleibt offen.
const KLEMMT: i32 = 2;

/// Was der Kasten über ihn weiß. Es gibt acht Lagen: hat er zuletzt gewonnen, hat er davor gewonnen, und hat er beim letzten
/// Mal gewechselt? Zu jeder merkt er sich, was danach kam und ob es zweimal dasselbe war.
#[derive(Default)]
struct Gedaechtnis {
    /// Wechselt er in dieser Lage, und war es zweimal hintereinander so?
    fach: [(bool, bool); 8],
    gewonnen: [bool; 2],
    gewechselt: bool,
    letzte: Option<bool>,
}

impl Gedaechtnis {
    fn lage(&self) -> usize {
        self.gewonnen[0] as usize | (self.gewechselt as usize) << 1 | (self.gewonnen[1] as usize) << 2
    }

    /// Wahr heißt rechts.
    fn rate(&self) -> bool {
        let (wechselt, sicher) = self.fach[self.lage()];
        match self.letzte {
            Some(letzte) if sicher => letzte != wechselt,
            _ => wurf() < 0.5,
        }
    }

    fn merke(&mut self, wahl: bool, er_gewinnt: bool) {
        if let Some(letzte) = self.letzte {
            let gewechselt = wahl != letzte;
            let lage = self.lage();
            let fach = &mut self.fach[lage];
            *fach = (gewechselt, fach.0 == gewechselt);
            self.gewechselt = gewechselt;
        }
        self.gewonnen = [er_gewinnt, self.gewonnen[0]];
        self.letzte = Some(wahl);
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Lage {
    /// Er hat schon geraten, die Klappe ist zu.
    #[default]
    Wartet,
    /// Gedrückt, und jetzt sieht man es.
    Zeigt,
    /// Eine Reihe ist voll.
    Voll,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Ratespiel {
    wissen: Gedaechtnis,
    rat: bool,
    wahl: bool,
    lage: Lage,
    seit: f32,
    /// Lampen des Kastens und seine.
    #[var]
    pub seine: i32,
    #[var]
    pub meine: i32,
    /// So viele Runden sind vorbei, und wie viele davon an ihn gingen.
    #[var]
    pub runden: i32,
    #[var]
    pub gewonnen: i32,
    /// Seit wann die Klappe nicht mehr zugeht: So viele Runden waren es da noch nicht.
    klappe: f32,
    #[init(val = [0.0; 2])]
    knopf: [f32; 2],
    /// Der Streifen Papier: was er gedrückt hat.
    streifen: Vec<bool>,
    zug: f32,
    da: f32,
    zu: bool,
    zeit: f32,
    vorrat: Vorrat,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Ratespiel {
    fn ready(&mut self) {
        self.rat = self.wissen.rate();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        self.da = hin_zu(self.da, !self.zu as i32 as f32, delta / 0.4);
        if self.zu && self.da == 0.0 {
            self.signals().verlassen().emit();
            return;
        }
        for k in &mut self.knopf {
            *k = (*k - delta).max(0.0);
        }
        self.zug = hin_zu(self.zug, 0.0, 40.0 * delta);
        let offen = self.klemmt() || self.lage != Lage::Wartet;
        self.klappe = hin_zu(self.klappe, offen as i32 as f32, delta / 0.14);
        let i = Input::singleton();
        match self.lage {
            Lage::Wartet => {
                let rechts = i.is_action_just_pressed("rechts");
                if !self.zu && self.zeit > 0.5 && self.seit > 0.25 && (rechts || i.is_action_just_pressed("links")) {
                    self.druecken(rechts);
                }
            }
            Lage::Zeigt => {
                if self.seit > 0.85 {
                    self.weiter(if self.seine.max(self.meine) >= LAMPEN { Lage::Voll } else { Lage::Wartet });
                }
            }
            Lage::Voll => {
                if self.seit > 2.4 {
                    self.runden += 1;
                    self.gewonnen += (self.meine >= LAMPEN) as i32;
                    let er = self.meine >= LAMPEN;
                    self.seine = 0;
                    self.meine = 0;
                    self.weiter(Lage::Wartet);
                    self.signals().runde_vorbei().emit(er);
                    if self.runden == KLEMMT {
                        klang::spiele("blech", -14.0, 1.4, 0.0);
                    }
                }
            }
        }
        let weg = ["ducken", "hochziehen", "springen"].iter().any(|t| i.is_action_just_pressed(*t));
        if weg && self.zeit > 0.5 && !self.zu {
            self.zu = true;
            klang::spiele("schalter", -15.0, 0.8, 0.0);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let auf = sanft(0.0, 1.0, self.da);
        let mut vorrat = std::mem::take(&mut self.vorrat);
        let mut t = Tafel { auf: self.to_gd().upcast(), vorrat: &mut vorrat };
        let an = weiss(auf);
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(0.03, 0.03, 0.04, auf));
        t.bild("grafik/versuche/raten", Vector2::ZERO, an);
        // Zum Schluss blinkt die volle Reihe.
        let blinkt = self.lage == Lage::Voll && (self.seit * 5.0).fract() > 0.5;
        for (reihe, viele) in [self.seine, self.meine].into_iter().enumerate() {
            for i in 0..LAMPEN {
                let hell = i < viele && !(blinkt && viele >= LAMPEN);
                let art = if hell { reihe as i32 + 1 } else { 0 };
                let ort = Vector2::new(134.0 + i as f32 * 21.0, 57.0 + reihe as f32 * 30.0);
                t.stueck("grafik/versuche/raten_lampe", 3, art, ort, false, an);
                if hell {
                    let farbe = [Color::from_rgb(1.0, 0.86, 0.5), Color::from_rgb(0.56, 0.92, 0.85)][reihe];
                    t.schein(ort - Vector2::new(0.0, 7.0), 13.0, Color { a: 0.32 * auf, ..farbe });
                }
            }
        }
        for (i, x) in [134.0, 346.0].into_iter().enumerate() {
            let tief = (self.knopf[i] > 0.0) as i32;
            t.stueck("grafik/versuche/raten_knopf", 2, tief, Vector2::new(x, 167.0), i == 1, an);
        }
        t.stueck("grafik/versuche/raten_pfeil", 1, 0, Vector2::new(240.0, 170.0), self.rat, an);
        let hoch = (46.0 * self.klappe).round();
        t.oben_weg("grafik/versuche/raten_klappe", Vector2::new(208.0, 122.0), hoch, an);
        // Der Streifen merkt sich, was er gedrückt hat.
        let papier = Color::from_rgba(0.84, 0.81, 0.69, auf);
        t.kasten(124.0, 221.0, 232.0, 20.0, papier);
        for (k, rechts) in self.streifen.iter().rev().enumerate() {
            let x = 340.0 - k as f32 * 12.0 + self.zug;
            if x < 128.0 {
                break;
            }
            let y = if *rechts { 234.0 } else { 226.0 };
            t.kasten(x, y, 4.0, 3.0, Color::from_rgba(0.1, 0.11, 0.12, auf));
        }
        self.vorrat = vorrat;
    }
}

#[godot_api]
impl Ratespiel {
    #[signal]
    pub fn verlassen();
    /// Eine Reihe war voll. Wahr, wenn es seine war.
    #[signal]
    pub fn runde_vorbei(er: bool);

    /// Man sieht vorher, was er rät. Wahr heißt rechts.
    #[func]
    pub fn klemmt(&self) -> bool {
        self.runden >= KLEMMT
    }

    #[func]
    fn raet_rechts(&self) -> bool {
        self.rat
    }

    #[func]
    fn wartet(&self) -> bool {
        self.lage == Lage::Wartet && self.seit > 0.3 && self.zeit > 0.5
    }

    fn weiter(&mut self, lage: Lage) {
        self.lage = lage;
        self.seit = 0.0;
        if lage == Lage::Wartet {
            // Er rät, bevor man die Hand hebt. Man hört es klacken.
            self.rat = self.wissen.rate();
            klang::spiele("uhr", -18.0, 0.6, 0.05);
        }
        if lage == Lage::Voll {
            let hoch = if self.meine >= LAMPEN { 1.25 } else { 0.8 };
            klang::spiele("gloeckchen", -15.0, hoch, 0.0);
        }
    }

    fn druecken(&mut self, rechts: bool) {
        self.wahl = rechts;
        self.knopf[rechts as usize] = 0.28;
        self.streifen.push(rechts);
        self.zug = 12.0;
        let er_gewinnt = rechts != self.rat;
        self.wissen.merke(rechts, er_gewinnt);
        if er_gewinnt {
            self.meine += 1;
        } else {
            self.seine += 1;
        }
        klang::spiele("schalter", -14.0, 1.0, 0.03);
        klang::spiele("lampe_an", -22.0, if er_gewinnt { 1.3 } else { 0.9 }, 0.0);
        self.lage = Lage::Zeigt;
        self.seit = 0.0;
    }
}

/// So steht er in der Bude.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Ratekasten {
    geht_hin: bool,
    takt: f32,
    ebene: Option<Gd<CanvasLayer>>,
    #[var]
    pub spiel: Option<Gd<Ratespiel>>,
    danach: Option<&'static str>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Ratekasten {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("ratekasten");
    }

    fn physics_process(&mut self, delta: f64) {
        self.takt += delta as f32;
        let an = (self.takt * 1.3).fract() < 0.6;
        self.base_mut().set_frame(an as i32);
        if self.geht_hin {
            self.hingehen(delta as f32);
            return;
        }
        if lebt(&self.spiel).is_some() || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if weg.x.abs() < 18.0 && weg.y.abs() < 12.0 && hat_frei(&self.hauptperson) {
            self.hauptperson.bind_mut().fuehren();
            self.geht_hin = true;
        }
    }
}

#[godot_api]
impl Ratekasten {
    fn hingehen(&mut self, delta: f32) {
        let ziel = self.base().get_global_position().x;
        let mut ort = self.hauptperson.get_global_position();
        let mut koerper = self.hauptperson.bind().koerper.clone();
        if (ziel - ort.x).abs() > 0.5 {
            self.hauptperson.bind_mut().blick = vorzeichen(ziel - ort.x);
            koerper.bind_mut().zeige("laufen", 0.6);
            ort.x = hin_zu(ort.x, ziel, 44.0 * delta);
            self.hauptperson.set_global_position(ort);
            return;
        }
        self.geht_hin = false;
        koerper.stop();
        koerper.set_animation("hinsetzen");
        koerper.set_frame(0);
        let mut ebene = CanvasLayer::new_alloc();
        ebene.set_layer(50);
        let mut spiel = Ratespiel::new_alloc();
        spiel.bind_mut().runden = self.runden();
        spiel.signals().verlassen().connect_other(&*self, Self::zumachen);
        spiel.signals().runde_vorbei().connect_other(&*self, Self::runde_vorbei);
        ebene.add_child(&spiel);
        self.base_mut().add_child(&ebene);
        self.ebene = Some(ebene);
        self.spiel = Some(spiel);
        klang::spiele("schalter", -12.0, 1.0, 0.0);
    }

    fn runden(&self) -> i32 {
        let ich = self.to_gd().upcast();
        spielstand::gemerkt(&ich).and_then(|r| r.try_to::<i32>().ok()).unwrap_or(0)
    }

    fn runde_vorbei(&mut self, er: bool) {
        let klemmte = self.runden() >= KLEMMT;
        let ich = self.to_gd().upcast();
        spielstand::merke(&ich, (self.runden() + 1).min(KLEMMT + 1));
        self.danach = Some(match (klemmte, er) {
            (true, true) => "immer das andere … also wieder. was der sagt",
            (true, false) => "der sagts vorher … und ich machs",
            (false, true) => "diesmal … ich. glaub ich",
            (false, false) => "der weiß das … bevor ichs weiß",
        });
        if er {
            spielstand::geschafft(&ich);
        }
    }

    fn zumachen(&mut self) {
        if let Some(mut ebene) = self.ebene.take() {
            ebene.queue_free();
        }
        self.spiel = None;
        self.hauptperson.bind_mut().freigeben();
        if let Some(was) = self.danach.take() {
            let ich = self.to_gd().upcast();
            // Hat er das schon einmal gedacht, denkt er es nicht noch mal.
            denke_einmal(&ich, was, was);
        }
    }
}
