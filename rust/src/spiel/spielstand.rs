//! Was über Gebiete hinweg gilt. Wird nicht gespeichert, der Abschnitt ist kurz.

use std::collections::HashMap;

use godot::classes::{INode, Node};
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

/// So lange dauert die Heilung in Sekunden Spielzeit.
const HEILZEIT: f32 = 180.0;

/// Autoload "Spielstand".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct SpielstandKnoten {
    /// Ist der Faden des Helden gerissen? Erst dann sieht er die Fäden der anderen.
    #[var]
    pub frei: bool,
    /// 1 = frisch verletzt, 0 = vollständig geheilt.
    #[var]
    pub verletzung: f32,
    /// So oft hat er oben auf der Bank gesessen. Der Titel kommt nur beim ersten Mal.
    #[var]
    pub abende: i32,
    /// Zuletzt gesagte Sätze, damit sich niemand direkt wiederholt.
    pub letzte_saetze: HashMap<String, String>,

    base: Base<Node>,
}

#[godot_api]
impl INode for SpielstandKnoten {}

#[godot_api]
impl SpielstandKnoten {
    #[func]
    pub fn neu_beginnen(&mut self) {
        self.frei = false;
        self.verletzung = 0.0;
        self.abende = 0;
        self.letzte_saetze.clear();
    }

    #[func]
    pub fn verletzen(&mut self) {
        self.verletzung = 1.0;
    }
}

pub fn spielstand() -> Gd<SpielstandKnoten> {
    get_autoload_by_name("Spielstand")
}

pub fn frei() -> bool {
    spielstand().bind().frei
}

pub fn verletzung() -> f32 {
    spielstand().bind().verletzung
}

pub fn heilen(delta: f32) {
    let mut stand = spielstand();
    let mut stand = stand.bind_mut();
    stand.verletzung = (stand.verletzung - delta / HEILZEIT).max(0.0);
}
