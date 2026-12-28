//! Holt die Katze ins Gebiet, sobald jemand sie spielt, und schickt sie wieder weg, wenn er aufhört. Jedes Gebiet hat
//! so einen Knoten, siehe gebiet.rs. Ist in der Nähe schon eine Katze unterwegs, die von allein läuft, übernimmt der
//! Spieler genau diese. Es gibt immer nur eine.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::Zustand;
use crate::figuren::katze::Katze;
use crate::figuren::spielkatze::{Lage, Spielkatze};
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{self, lade_szene};
use crate::spiel::eingabe;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Begleitung {
    /// Solange das aus ist, kommt sie nicht dazu.
    #[var]
    #[init(val = true)]
    pub darf: bool,
    /// Weiter nach rechts kommt sie nicht (x).
    #[var]
    #[init(val = f32::INFINITY)]
    pub schluss: f32,

    /// So lange gibt es das Gebiet schon.
    zeit: f32,
    katze: Option<Gd<Spielkatze>>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Begleitung {
    fn physics_process(&mut self, delta: f64) {
        self.zeit += delta as f32;
        let katze = self.katze();
        let soll = self.darf && eingabe::zu_zweit();
        match katze {
            None if soll && !self.gebiet.bind().verlassen => self.holen(),
            Some(katze) if !soll && katze.bind().lage != Lage::Geht => self.verabschieden(katze),
            Some(mut katze) => katze.bind_mut().schluss = self.schluss,
            None => {}
        }
        // Zu zweit ist auch sie wichtig, das Bild rückt ein kleines Stück zu ihr.
        let dabei = self.katze().filter(|k| k.bind().lage == Lage::Frei);
        self.gebiet.bind().kamera.clone().bind_mut().begleiter = dabei.map(|k| k.upcast());
    }
}

#[godot_api]
impl Begleitung {
    #[func]
    pub fn katze(&self) -> Option<Gd<Spielkatze>> {
        hilfe::lebt(&self.katze).filter(|k| !k.is_queued_for_deletion())
    }

    fn holen(&mut self) {
        let figuren = self.gebiet.get_node_as::<Node>("Figuren");
        let hauptperson = self.gebiet.bind().hauptperson.clone();
        let mut katze = lade_szene("res://figuren/spielkatze.tscn").cast::<Spielkatze>();
        let mut platz = None;
        // Von selbst läuft jetzt keine mehr.
        for k in figuren.get_children().iter_shared() {
            if let Ok(mut alte) = k.try_cast::<Katze>()
                && alte.is_visible()
            {
                platz = alte.bind_mut().abgeben();
            }
        }
        let er = hauptperson.get_global_position();
        let blick = hauptperson.bind().blick;
        let neben = er + Vector2::new(-24.0 * blick, -1.0);
        let anfang = self.zeit < 0.5;
        katze.set_position(platz.unwrap_or(neben));
        figuren.clone().add_child(&katze);
        katze.bind_mut().schluss = self.schluss;
        katze.bind_mut().blick = blick;
        self.katze = Some(katze.clone());
        if platz.is_some() {
            return;
        }
        let welt = hauptperson.get_world_2d();
        let boden = hilfe::boden_unter(welt.clone(), neben - Vector2::new(0.0, 8.0), 14.0).is_some();
        let hoch = Vector2::new(0.0, -8.0);
        let frei = hilfe::strahl(welt, er + hoch, neben + hoch, 1, None).is_none();
        let sitzt = hauptperson.bind().zustand == Zustand::Gefuehrt;
        if anfang && boden && frei && !sitzt {
            return;
        }
        if !katze.bind_mut().hereinlaufen() {
            katze.set_global_position(er + Vector2::new(-250.0 * blick, -60.0));
            katze.bind_mut().auf_die_schulter();
        }
    }

    /// Sie läuft dorthin davon, wo er noch nicht war. Führt hier sonst eine Katze, wartet sie weiter vorn wieder.
    fn verabschieden(&mut self, mut katze: Gd<Spielkatze>) {
        katze.bind_mut().weglaufen(0.0);
        let figuren = self.gebiet.get_node_as::<Node>("Figuren");
        let kamera = self.gebiet.bind().kamera.get_screen_center_position().x;
        for k in figuren.get_children().iter_shared() {
            if let Ok(mut alte) = k.try_cast::<Katze>() {
                alte.bind_mut().zurueck(kamera + 270.0);
            }
        }
    }
}
