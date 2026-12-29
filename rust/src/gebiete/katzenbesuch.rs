//! Nach dem Gespräch mit der Nachbarin kommt die Katze die Straße entlang, von hinten, und geht zur Hauptperson.
//! Sie streicht ihr um die Beine, setzt sich und putzt sich. Mehr passiert nicht. Sie führt nirgendwohin, und wer
//! weitergehen will, lässt sie einfach sitzen. Das alles gibt es nur einmal.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::katze::Katze;
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{hin_zu, lade_szene, vorzeichen};
use crate::spiel::{dialog, eingabe, klang, spielstand};

/// So nah kommt sie an die Beine heran, und so weit streicht sie daran vorbei.
const NAH: f32 = 12.0;
/// Wer schneller ist, geht. Wer langsamer ist, steht.
const GEHT: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Phase {
    /// Sie ist noch nicht da.
    #[default]
    Weg,
    /// Gleich kommt sie, sobald es passt.
    Bald,
    Kommt,
    /// Er geht weiter, sie läuft ein Stück mit.
    Nebenher,
    Schmiegt,
    Sitzt,
    Vorbei,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Katzenbesuch {
    /// Auf diesem Stück Straße (x) kann sie auftauchen.
    #[export]
    #[init(val = Vector2::new(-900.0, 2600.0))]
    pub strasse: Vector2,
    #[export]
    #[init(val = 200.0)]
    pub boden: f32,
    /// So viele Sekunden läuft sie höchstens nebenher.
    #[export]
    #[init(val = 3.5)]
    pub begleitet: f32,
    /// Sekunden Ruhe nach dem Gespräch, bevor sie auftaucht.
    #[export]
    #[init(val = 3.0)]
    pub pause: f32,

    phase: Phase,
    zeit: f32,
    /// Wie oft sie noch an den Beinen vorbeistreicht, und auf welche Seite sie gerade will.
    runden: i32,
    seite: f32,
    katze: Option<Gd<Katze>>,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Katzenbesuch {
    fn physics_process(&mut self, delta: f64) {
        if matches!(self.phase, Phase::Weg | Phase::Vorbei) {
            return;
        }
        let delta = delta as f32;
        self.zeit += delta;
        if self.phase == Phase::Bald {
            if eingabe::zu_zweit() {
                self.phase = Phase::Vorbei;
            } else if self.zeit > self.pause && self.passt() {
                self.auftauchen();
            }
            return;
        }
        let Some(mut katze) = self.katze.clone().filter(|k| k.is_instance_valid() && k.is_visible()) else {
            self.phase = Phase::Vorbei;
            return;
        };
        let er = self.hauptperson.get_global_position();
        let tempo = self.hauptperson.get_velocity().x;
        let unten = (er.y - self.boden).abs() < 40.0;
        let mut ort = katze.get_global_position();
        let weg = er.x - ort.x;
        match self.phase {
            Phase::Kommt => {
                // Das letzte Stück lässt sie sich Zeit.
                let schnell = if weg.abs() < 46.0 && tempo.abs() < GEHT {
                    46.0
                } else {
                    (tempo * vorzeichen(weg) + 80.0).clamp(100.0, 210.0)
                };
                ort.x = hin_zu(ort.x, er.x - vorzeichen(weg) * NAH, schnell * delta);
                laeuft(&katze, "kommen", schnell / 100.0, weg);
                if !unten || !(self.strasse.x..self.strasse.y + 120.0).contains(&er.x) {
                    self.weiter(Phase::Sitzt);
                } else if (er.x - ort.x).abs() <= NAH + 1.0 {
                    let steht = tempo.abs() < GEHT;
                    self.weiter(if steht { Phase::Schmiegt } else { Phase::Nebenher });
                }
            }
            Phase::Nebenher => {
                let hinter = er.x - vorzeichen(tempo) * (NAH + 4.0);
                let alt = ort.x;
                ort.x = hin_zu(ort.x, hinter, (tempo.abs() + 30.0) * delta);
                if tempo.abs() < GEHT {
                    self.weiter(Phase::Schmiegt);
                } else {
                    if (ort.x - alt).abs() > 0.05 {
                        laeuft(&katze, "kommen", tempo.abs() / 90.0, tempo);
                    }
                    if self.zeit > self.begleitet || !unten || !self.auf_der_strasse(ort.x) {
                        self.weiter(Phase::Sitzt);
                    }
                }
            }
            Phase::Schmiegt => {
                let ziel = er.x + self.seite * NAH;
                ort.x = hin_zu(ort.x, ziel, 15.0 * delta);
                laeuft(&katze, "schmiegen", 1.0, ziel - ort.x);
                // Einmal vor den Beinen vorbei, einmal dahinter.
                katze.set_z_index(if self.seite > 0.0 { 11 } else { 9 });
                if tempo.abs() > GEHT || !unten {
                    self.weiter(Phase::Sitzt);
                } else if (ort.x - ziel).abs() < 0.5 {
                    self.runden -= 1;
                    self.seite = -self.seite;
                    if self.runden <= 0 {
                        self.weiter(Phase::Sitzt);
                    }
                }
            }
            Phase::Sitzt => {
                self.sitzen(&katze, weg);
                let gebeugt = self.hauptperson.bind().geduckt && weg.abs() < 24.0 && unten;
                if gebeugt && self.zeit > 1.6 {
                    self.weiter(Phase::Schmiegt);
                    self.runden = 1;
                }
                let bild = self.gebiet.bind().kamera.get_global_position();
                if (bild.x - ort.x).abs() > 300.0 || bild.y < self.boden - 260.0 {
                    katze.queue_free();
                    self.katze = None;
                    self.phase = Phase::Vorbei;
                    return;
                }
            }
            Phase::Weg | Phase::Bald | Phase::Vorbei => {}
        }
        katze.set_global_position(ort);
    }
}

#[godot_api]
impl Katzenbesuch {
    #[func]
    pub fn beginnen(&mut self) {
        if self.phase == Phase::Weg && !eingabe::zu_zweit() && !spielstand::spielstand().bind().katze_war_da {
            self.weiter(Phase::Bald);
        }
    }

    /// Ist sie gerade unterwegs zu ihm oder bei ihm? Sitzt sie, darf anderes passieren.
    #[func]
    pub fn bei_ihm(&self) -> bool {
        matches!(self.phase, Phase::Bald | Phase::Kommt | Phase::Nebenher | Phase::Schmiegt)
    }

    #[func]
    pub fn sitzt(&self) -> bool {
        self.phase == Phase::Sitzt
    }

    fn weiter(&mut self, phase: Phase) {
        self.phase = phase;
        self.zeit = 0.0;
        if phase == Phase::Schmiegt {
            self.runden = 2;
            let hier = self.katze.as_ref().map_or(0.0, |k| k.get_global_position().x);
            self.seite = vorzeichen(self.hauptperson.get_global_position().x - hier);
        }
    }

    fn auf_der_strasse(&self, x: f32) -> bool {
        (self.strasse.x..=self.strasse.y).contains(&x)
    }

    /// Er steht oder geht unten auf der Straße und redet mit niemandem.
    fn passt(&self) -> bool {
        let er = self.hauptperson.bind();
        let ort = self.hauptperson.get_global_position();
        er.steuerbar
            && er.zustand == Zustand::Frei
            && !dialog::im_gespraech()
            && (ort.y - self.boden).abs() < 6.0
            && self.auf_der_strasse(ort.x)
    }

    /// Sie kommt von dort, wo er nicht hinschaut.
    fn auftauchen(&mut self) {
        let hinten = -self.hauptperson.bind().blick;
        let mitte = self.gebiet.bind().kamera.get_global_position().x;
        let mut x = mitte + hinten * 262.0;
        if !self.auf_der_strasse(x) {
            x = mitte - hinten * 262.0;
        }
        let mut katze = lade_szene("res://figuren/katze.tscn").cast::<Katze>();
        katze.set_position(Vector2::new(x, self.boden));
        self.gebiet.get_node_as::<Node>("Figuren").add_child(&katze);
        self.katze = Some(katze);
        spielstand::spielstand().bind_mut().katze_war_da = true;
        klang::spiele("katzenglocke", -20.0, 1.0, 0.05);
        self.weiter(Phase::Kommt);
    }

    /// Schaut zu ihm hin, blinzelt ihn an und putzt sich dann.
    fn sitzen(&mut self, katze: &Gd<Katze>, weg: f32) {
        let mut koerper = katze.bind().koerper.clone();
        if self.zeit < 0.1 && weg.abs() > 2.0 {
            koerper.set_flip_h(weg < 0.0);
        }
        let takt = self.zeit % 11.0;
        let bild = match takt {
            t if t < 1.8 => "sitzen",
            t if t < 3.4 => "blinzeln",
            t if t < 5.0 => "sitzen",
            t if t < 8.0 => "putzen",
            _ => "sitzen",
        };
        koerper.bind_mut().zeige(bild, 1.0);
    }
}

fn laeuft(katze: &Gd<Katze>, bewegung: &str, tempo: f32, richtung: f32) {
    let mut koerper = katze.bind().koerper.clone();
    if richtung.abs() > 0.5 {
        koerper.set_flip_h(richtung < 0.0);
    }
    koerper.bind_mut().zeige(bewegung, tempo);
}
