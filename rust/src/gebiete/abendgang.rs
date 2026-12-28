//! Der alte Mann vom Brunnen geht jeden Abend die Treppe hoch und dreht immer auf derselben Stufe um.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::held::Held;
use crate::figuren::npc::Npc;
use crate::gebiete::ballspiel::Ballspiel;
use crate::gebiete::treppe::Treppe;
use crate::hilfe::sanft;
use crate::spiel::klang;

const TEMPO: f32 = 17.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Phase {
    /// Sitzt noch am Brunnen, der Knoten tut nichts.
    #[default]
    Brunnen,
    Wartet,
    Oeffnet,
    Hoch,
    Haelt,
    Runter,
    Unten,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Abendgang {
    /// Auf dieser Stufe dreht er um, von unten gezählt.
    #[export]
    #[init(val = 17)]
    pub stufe: i32,
    /// So viele Stufen davor bleibt der Faden zurück.
    #[export]
    #[init(val = 4)]
    pub faden_stufen: i32,
    /// Hier wartet er, bis der Held ihn sehen kann (x).
    #[export]
    #[init(val = 2400.0)]
    pub platz: f32,
    /// Ab hier geht er in jedem Fall los, auch wenn das Kind noch beschäftigt ist.
    #[export]
    #[init(val = 2330.0)]
    pub spaetestens: f32,

    /// Die Totale läuft, ab jetzt macht er kein Geräusch mehr.
    #[var]
    pub leise: bool,

    phase: Phase,
    zeit: f32,

    #[init(node = "../Figuren/AlterMann")]
    mann: OnReady<Gd<Npc>>,
    #[init(node = "../Figuren/Held")]
    held: OnReady<Gd<Held>>,
    #[init(node = "../Welt/Treppe")]
    treppe: OnReady<Gd<Treppe>>,
    #[init(node = "../Ballspiel")]
    ballspiel: OnReady<Gd<Ballspiel>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Abendgang {
    fn physics_process(&mut self, delta: f64) {
        if self.phase == Phase::Brunnen || self.mann.bind().haelt_inne() {
            return;
        }
        let delta = delta as f32;
        self.zeit += delta;
        let umkehr = self.treppe.bind().stufe_x(self.stufe);
        let x = self.mann.get_global_position().x;
        match self.phase {
            Phase::Brunnen => {}
            Phase::Wartet => {
                let held = self.held.get_global_position().x;
                let sichtbar = held > self.platz - 230.0;
                if (sichtbar && self.ballspiel.bind().vorbei()) || held > self.spaetestens {
                    self.weiter(Phase::Oeffnet, "stehen");
                }
            }
            Phase::Oeffnet => {
                if self.zeit > 0.9 {
                    self.treppe.bind_mut().oeffnen();
                }
                if self.zeit > 1.8 {
                    self.weiter(Phase::Hoch, "laufen");
                }
            }
            Phase::Hoch => {
                self.gehe(TEMPO * delta);
                if x >= umkehr {
                    self.weiter(Phase::Haelt, "stehen");
                    if !self.leise {
                        klang::spiele_bei(&self.mann.clone().upcast(), "faden_dehnen", -18.0, 300.0, 0.0);
                    }
                }
            }
            Phase::Haelt => {
                if self.zeit > 3.0 {
                    self.weiter(Phase::Runter, "laufen");
                    self.schaue_links(true);
                }
            }
            Phase::Runter => {
                self.gehe(-TEMPO * delta);
                if x <= self.platz {
                    self.weiter(Phase::Unten, "stehen");
                }
            }
            Phase::Unten => {
                if self.zeit > 1.6 {
                    self.schaue_links(false);
                }
                if self.zeit > 5.5 {
                    self.weiter(Phase::Hoch, "laufen");
                }
            }
        }
        let faden_bis = self.treppe.bind().stufe_x(self.stufe - self.faden_stufen);
        let straff =
            if matches!(self.phase, Phase::Hoch | Phase::Haelt) { sanft(faden_bis - 8.0, umkehr, x) } else { 0.0 };
        let mut mann = self.mann.bind_mut();
        mann.straff = straff;
        mann.faden.bind_mut().halten_bei(faden_bis);
    }
}

#[godot_api]
impl Abendgang {
    /// Er hat den Brunnen verlassen und steht am Fuß der Treppe.
    #[func]
    pub fn beginnen(&mut self) {
        if self.phase != Phase::Brunnen {
            return;
        }
        let ort = Vector2::new(self.platz, self.treppe.get_global_position().y);
        self.mann.set_global_position(ort);
        {
            let mut mann = self.mann.bind_mut();
            mann.gefuehrt = true;
            mann.gespraech = GString::new();
        }
        self.schaue_links(false);
        self.weiter(Phase::Wartet, "stehen");
    }

    fn weiter(&mut self, phase: Phase, bewegung: &str) {
        self.phase = phase;
        self.zeit = 0.0;
        // Er nimmt Stufe für Stufe, langsamer als auf der Straße.
        self.mann.bind_mut().fuehre(bewegung, if bewegung == "laufen" { 0.55 } else { 1.0 });
    }

    fn schaue_links(&mut self, links: bool) {
        self.mann.bind().koerper.clone().set_flip_h(links);
    }

    fn gehe(&mut self, weite: f32) {
        let x = self.mann.get_global_position().x + weite;
        let treppe = self.treppe.bind();
        let y = treppe.stand(x).unwrap_or(self.treppe.get_global_position().y);
        drop(treppe);
        self.mann.set_global_position(Vector2::new(x, y));
    }
}
