//! Zwei Kinder werfen sich einen Ball zu. Stellt er sich dazwischen, bekommt er ihn auch, genau zweimal. Danach nicht mehr,
//! an keinem Abend. Läuft er mit dem Ball weg, werfen sie ohne ihn weiter.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::npc::Npc;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe::{self, hin_zu};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

/// So oft werfen sie ihm den Ball zu.
const FUER_IHN: i32 = 2;
/// In diesem Bild von „zuwerfen“ verlässt der Ball die Hand.
const LOS: i32 = 4;
const FLUG: f32 = 0.78;
const GEHEN: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wer {
    Links,
    Rechts,
    Er,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Haelt(Wer),
    Wirft(Wer, Wer),
    Fliegt(Wer, Vector2),
    /// Er hat ihn, oder er liegt irgendwo.
    BeiIhm,
    Holt(Wer),
    Zurueck(Wer),
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Zuwerfen {
    #[init(val = Phase::Haelt(Wer::Links))]
    phase: Phase,
    zeit: f32,
    /// So oft hatte er ihn heute Abend schon.
    #[var]
    bekommen: i32,
    /// Der Ball ist weg. Sie spielen trotzdem.
    #[var]
    ohne_ball: bool,
    /// So lange steht er schon dazwischen, und wie oft flog der Ball seitdem an ihm vorbei.
    steht: f32,
    vorbei: i32,
    gedacht: bool,
    /// Wer zuletzt geworfen hat.
    #[init(val = Wer::Rechts)]
    zuletzt: Wer,
    plaetze: [f32; 2],

    #[init(node = "../KindZopf")]
    links: OnReady<Gd<Npc>>,
    #[init(node = "../KindMuetze")]
    rechts: OnReady<Gd<Npc>>,
    #[init(node = "../Wurfball")]
    ball: OnReady<Gd<Wurfding>>,
    #[init(node = "../Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Zuwerfen {
    fn ready(&mut self) {
        self.plaetze = [self.links.get_global_position().x, self.rechts.get_global_position().x];
        for mut k in [self.links.clone(), self.rechts.clone()] {
            k.bind_mut().gefuehrt = true;
            k.bind_mut().fuehre("stehen", 1.0);
        }
        self.ball.bind_mut().gib_ab();
        self.bekommen = (1..=FUER_IHN).filter(|n| spielstand::war_heute(&format!("zugeworfen/{n}"))).count() as i32;
        self.in_die_hand(Wer::Links);
    }

    fn physics_process(&mut self, delta: f64) {
        if self.links.bind().haelt_inne() || self.rechts.bind().haelt_inne() {
            return;
        }
        let delta = delta as f32;
        self.zeit += delta;
        self.dazwischen(delta);
        match self.phase {
            Phase::Haelt(wer) => {
                self.in_die_hand(wer);
                if let Some(holt) = self.liegt_da() {
                    self.weiter(Phase::Holt(holt));
                } else if self.zeit > 0.95 {
                    let zu = if self.ist_dran() { Wer::Er } else { anderes(wer) };
                    self.zuletzt = wer;
                    self.kind(wer).bind().koerper.clone().bind_mut().spiele_neu("zuwerfen", 1.0);
                    self.weiter(Phase::Wirft(wer, zu));
                }
            }
            Phase::Wirft(wer, zu) => {
                self.in_die_hand(wer);
                if self.kind(wer).bind().koerper.get_frame() >= LOS {
                    self.kind(anderes(wer)).bind_mut().fuehre("bereit", 1.0);
                    let von = self.ball.get_global_position();
                    self.weiter(Phase::Fliegt(zu, von));
                }
            }
            Phase::Fliegt(zu, von) => self.fliegen(zu, von),
            Phase::BeiIhm => self.bei_ihm(),
            Phase::Holt(wer) => {
                let ziel = self.ball.get_global_position().x;
                if !self.ball.bind().liegt() {
                    self.weiter(Phase::BeiIhm);
                } else if self.gehe(wer, ziel, delta) {
                    self.ball.bind_mut().gib_ab();
                    self.ohne_ball = false;
                    self.kind(wer).bind().koerper.clone().bind_mut().spiele_neu("fangen", 1.0);
                    self.weiter(Phase::Zurueck(wer));
                }
            }
            Phase::Zurueck(wer) => {
                self.in_die_hand(wer);
                let platz = self.plaetze[(wer == Wer::Rechts) as usize];
                if self.zeit > 0.4 && self.gehe(wer, platz, delta) {
                    self.umdrehen(wer, wer == Wer::Rechts);
                    self.haelt(wer);
                }
            }
        }
    }
}

#[godot_api]
impl Zuwerfen {
    /// Er steht zwischen ihnen und hat die Hände frei.
    #[func]
    fn steht_dazwischen(&self) -> bool {
        self.steht > 0.0
    }

    #[func]
    fn er_hat_ihn(&self) -> bool {
        self.phase == Phase::BeiIhm && self.ball.bind().getragen()
    }

    fn weiter(&mut self, phase: Phase) {
        self.phase = phase;
        self.zeit = 0.0;
    }

    fn haelt(&mut self, wer: Wer) {
        self.kind(wer).bind_mut().fuehre("stehen", 1.0);
        self.weiter(Phase::Haelt(wer));
    }

    fn kind(&self, wer: Wer) -> Gd<Npc> {
        if wer == Wer::Rechts { self.rechts.clone() } else { self.links.clone() }
    }

    fn umdrehen(&mut self, wer: Wer, nach_links: bool) {
        self.kind(wer).bind().koerper.clone().set_flip_h(nach_links);
    }

    fn mitte(&self) -> f32 {
        (self.plaetze[0] + self.plaetze[1]) / 2.0
    }

    fn dazwischen(&mut self, delta: f32) {
        let x = self.hauptperson.get_global_position().x;
        let da = {
            let er = self.hauptperson.bind();
            x > self.plaetze[0] + 14.0
                && x < self.plaetze[1] - 14.0
                && er.zustand == Zustand::Frei
                && !er.haende_voll
                && self.hauptperson.get_velocity().length() < 6.0
        };
        self.steht = if da { self.steht + delta } else { 0.0 };
        if !da && (x - self.mitte()).abs() > 70.0 {
            self.vorbei = 0;
        }
    }

    fn ist_dran(&self) -> bool {
        !self.ohne_ball && self.bekommen < FUER_IHN && self.steht > 0.6
    }

    fn in_die_hand(&mut self, wer: Wer) {
        if self.ohne_ball {
            return;
        }
        let ort = self.hand(wer);
        self.ball.set_global_position(ort);
    }

    fn hand(&self, wer: Wer) -> Vector2 {
        let kind = self.kind(wer);
        let k = kind.bind();
        let hand = k.koerper.get_position() + k.koerper.bind().hand();
        kind.get_global_position() + hand + Vector2::new(0.0, -3.0)
    }

    fn fliegen(&mut self, zu: Wer, von: Vector2) {
        let p = (self.zeit / FLUG).min(1.0);
        let an = match zu {
            Wer::Er => self.hauptperson.get_global_position() + Vector2::new(0.0, -17.0),
            _ => self.hand(zu),
        };
        // Steht jemand dazwischen, geht der Ball über ihn weg.
        let hoch = if zu != Wer::Er && self.steht > 0.0 { 46.0 } else { 22.0 };
        if !self.ohne_ball {
            self.ball.set_global_position(von.lerp(an, p) - Vector2::new(0.0, hoch * 4.0 * p * (1.0 - p)));
        }
        if zu != Wer::Er && p > 0.82 && self.kind(zu).bind().koerper.bind().bewegung() != "fangen" {
            self.kind(zu).bind().koerper.clone().bind_mut().spiele_neu("fangen", 1.0);
        }
        if p < 1.0 {
            return;
        }
        if zu != Wer::Er {
            if !self.ohne_ball {
                klang::spiele_bei(&self.ball.clone().upcast(), "greifen", -24.0, 300.0, 0.1);
            }
            self.vorbeigeflogen();
            return self.haelt(zu);
        }
        self.weiter(Phase::BeiIhm);
        let frei = {
            let er = self.hauptperson.bind();
            er.zustand == Zustand::Frei && !er.haende_voll
        };
        if frei {
            self.bekommen += 1;
            spielstand::heute(&format!("zugeworfen/{}", self.bekommen));
            self.ball.bind_mut().nimm();
            self.hauptperson.bind_mut().zugreifen();
        } else {
            self.ball.bind_mut().anstossen(Vector2::new(0.0, -20.0));
        }
    }

    /// Zweimal hat er ihn bekommen, und jetzt steht er nur noch da.
    fn vorbeigeflogen(&mut self) {
        if self.bekommen < FUER_IHN || self.steht <= 0.0 || self.gedacht {
            return;
        }
        self.vorbei += 1;
        if self.vorbei < 3 {
            return;
        }
        self.gedacht = true;
        let was = if spielstand::spielstand().bind().abende == 0 {
            "zweimal … und jetzt. nicht mehr"
        } else {
            "zweimal … immer. zweimal"
        };
        gedanken::denke(&self.to_gd().upcast(), &was.into());
    }

    fn bei_ihm(&mut self) {
        let (getragen, fliegt, liegt, geworfen) = {
            let b = self.ball.bind();
            (b.getragen(), b.fliegt(), b.liegt(), b.geworfen())
        };
        let ball = self.ball.get_global_position();
        let weit = (ball.x - self.mitte()).abs();
        if getragen {
            if weit > 110.0 {
                self.ohne_ball_weiter();
            }
        } else if fliegt && geworfen {
            // Er wirft zurück. Wer in der Richtung steht, fängt.
            let zu = if self.ball.bind().tempo().x > 0.0 { Wer::Rechts } else { Wer::Links };
            let platz = self.plaetze[(zu == Wer::Rechts) as usize];
            let drauf_zu = (platz - ball.x) * self.ball.bind().tempo().x > 0.0;
            if drauf_zu && weit < 60.0 {
                self.ball.bind_mut().gib_ab();
                self.kind(zu).bind_mut().fuehre("bereit", 1.0);
                self.weiter(Phase::Fliegt(zu, ball));
            } else if weit > 110.0 {
                self.ohne_ball_weiter();
            }
        } else if liegt {
            match self.liegt_da() {
                Some(wer) if self.zeit > 1.0 => self.weiter(Phase::Holt(wer)),
                Some(_) => {}
                None => self.ohne_ball_weiter(),
            }
        } else if !fliegt {
            // Jemand anders hat ihn.
            self.ohne_ball_weiter();
        }
        if getragen || fliegt {
            self.zeit = self.zeit.min(0.2);
        }
    }

    fn ohne_ball_weiter(&mut self) {
        self.ohne_ball = true;
        let wer = anderes(self.zuletzt);
        self.haelt(wer);
    }

    /// Liegt der Ball so nah, dass eins der beiden ihn holt?
    fn liegt_da(&self) -> Option<Wer> {
        let ort = self.ball.get_global_position();
        let nah = self.ball.bind().liegt() && (ort.x - self.mitte()).abs() < 80.0 && (ort.y - 200.0).abs() < 20.0;
        nah.then(|| if ort.x > self.mitte() { Wer::Rechts } else { Wer::Links })
    }

    /// Geht ein Stück auf `ziel` zu. Wahr, wenn es da ist.
    fn gehe(&mut self, wer: Wer, ziel: f32, delta: f32) -> bool {
        let mut kind = self.kind(wer);
        let ort = kind.get_global_position();
        let x = hin_zu(ort.x, ziel, GEHEN * delta);
        if x != ort.x {
            self.umdrehen(wer, x < ort.x);
            kind.bind_mut().fuehre("laufen", 0.9);
        }
        kind.set_global_position(Vector2::new(x, ort.y));
        (x - ziel).abs() < 1.0
    }
}

fn anderes(wer: Wer) -> Wer {
    if wer == Wer::Links { Wer::Rechts } else { Wer::Links }
}

/// Der Blumentopf auf dem Fensterbrett. Kommt er darunter vorbei, fällt er, an jedem Abend an derselben Stelle. Wer das
/// schon kennt, hält die Hände hin.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Blumentopf {
    #[export]
    #[init(val = 36.0)]
    pub naehe: f32,
    #[export]
    #[init(val = 200.0)]
    pub boden: f32,
    /// Das hat er dann in der Hand.
    #[export]
    pub topf: Option<Gd<godot::classes::Texture2D>>,
    #[export]
    pub scherben: Option<Gd<godot::classes::Texture2D>>,

    /// Seit wann er wackelt.
    wackelt: Option<f32>,
    tempo: f32,
    #[var]
    pub zerbrochen: bool,
    #[var]
    pub gefangen: bool,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<godot::classes::Sprite2D>,
}

/// So lange wackelt er, bevor er fällt.
const WACKELN: f32 = 1.5;

#[godot_api]
impl godot::classes::ISprite2D for Blumentopf {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        if spielstand::war_heute("topf_gefangen") {
            self.gefangen = true;
            self.base_mut().hide();
        } else if spielstand::war_heute("topf_zerbrochen") {
            let ort = self.base().get_global_position();
            let boden = self.boden;
            self.base_mut().set_global_position(Vector2::new(ort.x, boden));
            self.scherben_zeigen();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        if self.zerbrochen || self.gefangen {
            return;
        }
        let delta = delta as f32;
        let hier = self.base().get_global_position();
        let er = self.hauptperson.get_global_position();
        let Some(seit) = self.wackelt else {
            if (er.x - hier.x).abs() < self.naehe && (er.y - self.boden).abs() < 12.0 {
                self.wackelt = Some(0.0);
                klang::spiele_bei(&self.to_gd().upcast(), "knarren_brett", -22.0, 220.0, 0.05);
            }
            return;
        };
        let seit = seit + delta;
        self.wackelt = Some(seit);
        if seit < WACKELN {
            let schwung = (seit * 13.0).sin() * 0.16 * (seit / WACKELN);
            self.base_mut().set_rotation(schwung);
            return;
        }
        if self.auffangen(er - hier) {
            return;
        }
        self.tempo += 560.0 * delta;
        let y = (hier.y + self.tempo * delta).min(self.boden);
        let drehung = self.base().get_rotation() + 2.4 * delta;
        self.base_mut().set_rotation(drehung);
        self.base_mut().set_global_position(Vector2::new(hier.x, y));
        if y >= self.boden {
            self.zerbrechen();
        }
    }
}

#[godot_api]
impl Blumentopf {
    /// Er muss darunter stehen und die Hände frei haben. Zugreifen darf er auch schon, während der Topf noch wackelt.
    fn auffangen(&mut self, weg: Vector2) -> bool {
        let bereit = {
            let er = self.hauptperson.bind();
            er.steuerbar && er.zustand == Zustand::Frei && !er.haende_voll && !er.auswahl_offen
        };
        let steht = self.hauptperson.get_velocity().x.abs() < 6.0;
        if !bereit || !steht || weg.x.abs() > 11.0 || weg.y > 26.0 {
            return false;
        }
        self.gefangen = true;
        spielstand::heute("topf_gefangen");
        let mut topf = Wurfding::new_alloc();
        {
            let mut t = topf.bind_mut();
            t.textur = self.topf.clone();
            t.ton = "scherben".into();
        }
        topf.set_z_index(9);
        let ort = self.base().get_global_position();
        if let Some(mut eltern) = self.hauptperson.get_parent() {
            eltern.add_child(&topf);
        }
        topf.set_global_position(ort);
        topf.bind_mut().nimm();
        self.hauptperson.bind_mut().zugreifen();
        self.base_mut().hide();
        let was = if spielstand::spielstand().bind().abende > 0 { "wusst ich … doch" } else { "hab dich" };
        gedanken::denke(&self.to_gd().upcast(), &was.into());
        true
    }

    fn zerbrechen(&mut self) {
        spielstand::heute("topf_zerbrochen");
        klang::spiele_bei(&self.to_gd().upcast(), "scherben", -9.0, 380.0, 0.06);
        self.scherben_zeigen();
    }

    fn scherben_zeigen(&mut self) {
        self.zerbrochen = true;
        if let Some(bild) = self.scherben.clone() {
            let unten = Vector2::new(-(bild.get_width() as f32) / 2.0, -(bild.get_height() as f32)).round();
            let mut ich = self.base_mut();
            ich.set_texture(&bild);
            ich.set_offset(unten);
            ich.set_rotation(0.0);
            ich.set_z_index(1);
        }
    }
}
