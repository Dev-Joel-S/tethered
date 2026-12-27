//! Verlassene Häuser. Leere Fenster, offene Türen, eine Schaukel, die nicht zur Ruhe kommt.
//! Irgendwo hier taucht der Verrückte auf, jedes Mal an einer anderen Stelle.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::verrueckter::Verrueckter;
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{lade_szene, lebt, zufall, zufallszahl};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Woher {
    #[default]
    Tuer,
    VonHinten,
    VonVorn,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Haeuser {
    /// Offene Türen, aus denen er kommen kann.
    #[export]
    #[init(val = array![1358.0, 1790.0, 1967.0])]
    pub tueren: Array<f64>,
    /// Zwischen diesen Stellen fällt er den Helden an, wenn er vom Bildrand kommt.
    #[export]
    #[init(val = 760.0)]
    pub frueh: f32,
    #[export]
    #[init(val = 1750.0)]
    pub spaet: f32,

    woher: Woher,
    tuer: f32,
    ausloeser: f32,
    verzug: f32,
    war_da: bool,
    er: Option<Gd<Verrueckter>>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Haeuser {
    fn ready(&mut self) {
        self.woher = [Woher::Tuer, Woher::VonHinten, Woher::VonVorn][zufallszahl(3)];
        if self.woher == Woher::Tuer && !self.tueren.is_empty() {
            self.tuer = self.tueren.at(zufallszahl(self.tueren.len())) as f32;
            self.ausloeser = self.tuer - zufall(50.0, 120.0);
        } else {
            self.ausloeser = zufall(self.frueh, self.spaet);
            self.verzug = zufall(0.0, 2.5);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let (x, breite, verlassen) = {
            let gebiet = self.gebiet.bind();
            (gebiet.held.get_global_position().x, gebiet.breite, gebiet.verlassen)
        };
        // Am Ende der Straße lässt er von ihm ab, in die Stadt kommt er nicht mit.
        if x > breite - 200.0
            && let Some(mut er) = lebt(&self.er)
        {
            er.bind_mut().fliehen(true);
        }
        if self.war_da || verlassen || x < self.ausloeser {
            return;
        }
        self.verzug -= delta as f32;
        if self.verzug <= 0.0 {
            self.war_da = true;
            self.auftauchen();
        }
    }
}

#[godot_api]
impl Haeuser {
    fn auftauchen(&mut self) {
        let mitte = self.gebiet.bind().kamera.get_global_position().x;
        let x = match self.woher {
            Woher::Tuer => self.tuer,
            Woher::VonHinten => mitte - 268.0,
            Woher::VonVorn => mitte + 268.0,
        };
        let mut er = lade_szene("res://figuren/verrueckter.tscn").cast::<Verrueckter>();
        er.bind_mut().aus_tuer = self.woher == Woher::Tuer;
        er.set_position(Vector2::new(x, 200.0));
        self.gebiet.get_node_as::<Node>("Figuren").add_child(&er);
        self.er = Some(er);
    }
}
