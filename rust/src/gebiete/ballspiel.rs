//! Das Kind mit dem Ball. Einmal rollt er ihm weg, und es kommt nur bis zu einer bestimmten Stelle hinterher.
//! Danach spielt es weiter wie vorher, nur ohne Ball. Bringt die Hauptperson ihn zurück, schaut es kurz hin.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::npc::Npc;
use crate::gebiete::ball::Ball;
use crate::gebiete::katzenbesuch::Katzenbesuch;
use crate::hilfe::{sanft, vorzeichen};
use crate::spiel::{dialog, klang};

/// Bilder der Bewegung „werfen“, in denen der Ball die Hand verlässt und wieder ankommt.
const WURF: f32 = 4.0;
const FANG: f32 = 9.4;
const WURFHOEHE: f32 = 34.0;
const RENNEN: f32 = 72.0;
const GEHEN: f32 = 26.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Phase {
    #[default]
    MitBall,
    Verfehlt,
    Rennt,
    Steht,
    GibtAuf,
    Zurueck,
    OhneBall,
    Schaut,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Ballspiel {
    /// Kommt die Hauptperson so weit, fliegt der Ball beim nächsten Wurf daneben (x).
    #[export]
    #[init(val = 2100.0)]
    pub ab: f32,
    /// Hier spielt das Kind.
    #[export]
    #[init(val = 2240.0)]
    pub platz: f32,
    /// Bis hier geht der Faden mit, dahinter wird er straff.
    #[export]
    #[init(val = 2264.0)]
    pub faden_bis: f32,
    /// Weiter kommt es nicht.
    #[export]
    #[init(val = 2302.0)]
    pub grenze: f32,
    /// Dort bleibt der Ball liegen.
    #[export]
    #[init(val = 2782.0)]
    pub fundort: f32,

    phase: Phase,
    zeit: f32,
    /// Diesen Ball hat es sich schon angeschaut.
    gesehen: bool,

    #[init(node = "../Figuren/Ballkind")]
    kind: OnReady<Gd<Npc>>,
    #[init(node = "../Figuren/Ball")]
    ball: OnReady<Gd<Ball>>,
    #[init(node = "../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,
    #[init(node = "../Katzenbesuch")]
    katzenbesuch: OnReady<Gd<Katzenbesuch>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Ballspiel {
    fn ready(&mut self) {
        self.kind.bind_mut().gefuehrt = true;
        self.kind.bind_mut().fuehre("werfen", 1.0);
    }

    fn physics_process(&mut self, delta: f64) {
        if self.kind.bind().haelt_inne() {
            return;
        }
        let delta = delta as f32;
        self.zeit += delta;
        match self.phase {
            Phase::MitBall => self.werfen(),
            // Es schaut noch nach oben, da springt der Ball schon weiter.
            Phase::Verfehlt => {
                if self.zeit > 0.5 {
                    self.weiter(Phase::Rennt, "rennen");
                }
            }
            Phase::Rennt => {
                self.gehe(RENNEN * delta);
                if self.x() >= self.grenze {
                    self.weiter(Phase::Steht, "strecken");
                    klang::spiele_bei(&self.kind.clone().upcast(), "faden_dehnen", -15.0, 420.0, 0.0);
                }
            }
            Phase::Steht => {
                // Der Ruck zieht es ein paar Punkte zurück, der Arm bleibt vorn.
                if self.zeit < 0.16 {
                    self.gehe(-24.0 * delta);
                }
                if self.zeit > 2.2 {
                    self.weiter(Phase::GibtAuf, "stehen");
                }
            }
            Phase::GibtAuf => {
                if self.zeit > 1.1 {
                    self.weiter(Phase::Zurueck, "laufen");
                    self.kind.bind().koerper.clone().set_flip_h(true);
                }
            }
            Phase::Zurueck => {
                self.gehe(-GEHEN * delta);
                if self.x() <= self.platz {
                    self.weiter(Phase::OhneBall, "werfen");
                    self.kind.bind().koerper.clone().set_flip_h(false);
                }
            }
            Phase::OhneBall => self.ball_bemerken(),
            Phase::Schaut => self.anschauen(),
        }
        let x = self.x();
        let straff = match self.phase {
            Phase::Rennt | Phase::Steht => sanft(self.faden_bis - 20.0, self.grenze - 20.0, x),
            _ => 0.0,
        };
        let mut kind = self.kind.bind_mut();
        kind.straff = straff;
        kind.faden.bind_mut().halten_bei(self.faden_bis);
    }
}

#[godot_api]
impl Ballspiel {
    /// Der Ball ist weg, und das Kind spielt wieder.
    #[func]
    fn spielt_ohne_ball(&self) -> bool {
        self.phase == Phase::OhneBall
    }

    #[func]
    fn schaut_hin(&self) -> bool {
        self.phase == Phase::Schaut
    }

    #[func]
    fn streckt_den_arm(&self) -> bool {
        self.phase == Phase::Steht
    }

    fn weiter(&mut self, phase: Phase, bewegung: &str) {
        self.phase = phase;
        self.zeit = 0.0;
        self.kind.bind_mut().fuehre(bewegung, 1.0);
    }

    fn x(&self) -> f32 {
        self.kind.get_global_position().x
    }

    fn gehe(&mut self, weite: f32) {
        let ort = self.kind.get_global_position();
        self.kind.set_global_position(ort + Vector2::new(weite, 0.0));
    }

    /// Der Ball folgt der Hand, dazwischen fliegt er einen Bogen.
    fn werfen(&mut self) {
        let (t, hand, los, an) = {
            let kind = self.kind.bind();
            let koerper = &kind.koerper;
            let t = koerper.get_frame() as f32 + koerper.get_frame_progress();
            let k = koerper.bind();
            (t, k.hand(), k.hand_bei("werfen", WURF as i32, false), k.hand_bei("werfen", FANG as i32, false))
        };
        let fuss = self.kind.get_global_position();
        let fliegt = (WURF..FANG).contains(&t);
        let ort = if fliegt {
            let p = (t - WURF) / (FANG - WURF);
            los.lerp(an, p) - Vector2::new(0.0, WURFHOEHE * 4.0 * p * (1.0 - p))
        } else {
            hand
        };
        self.ball.set_global_position(fuss + ort + Vector2::new(1.0, -3.0));
        let hat_zeit = (!dialog::im_gespraech() || dialog::pausiert()) && !self.katzenbesuch.bind().bei_ihm();
        if fliegt && t < WURF + 0.6 && hat_zeit && self.hauptperson.get_global_position().x > self.ab {
            let ziel = self.fundort;
            self.ball.bind_mut().los(Vector2::new(74.0, -190.0), ziel);
            self.phase = Phase::Verfehlt;
            self.zeit = 0.0;
        }
    }

    fn ball_bemerken(&mut self) {
        let weg = self.ball.get_global_position() - self.kind.get_global_position();
        if self.ball.bind().getragen() || weg.x.abs() > 60.0 {
            self.gesehen = false;
        } else if !self.gesehen && self.ball.bind().ruht() && weg.x.abs() < 40.0 && weg.y.abs() < 20.0 {
            self.gesehen = true;
            self.weiter(Phase::Schaut, "stehen");
        }
    }

    fn anschauen(&mut self) {
        let zum_ball = vorzeichen(self.ball.get_global_position().x - self.x());
        let mut koerper = self.kind.bind().koerper.clone();
        if self.zeit < 0.4 {
            return;
        }
        if self.zeit < 2.9 {
            koerper.set_flip_h(zum_ball < 0.0);
            self.kind.bind_mut().fuehre("schauen", 1.0);
        } else if self.zeit < 3.5 {
            koerper.set_flip_h(false);
            self.kind.bind_mut().fuehre("stehen", 1.0);
        } else {
            self.weiter(Phase::OhneBall, "werfen");
        }
    }
}
