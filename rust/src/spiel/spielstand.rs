//! Was über Gebiete hinweg gilt. Wird nicht gespeichert, der Abschnitt ist kurz.

use std::collections::{HashMap, HashSet};

use godot::classes::{INode, Node};
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

/// So lange dauert die Heilung in Sekunden Spielzeit, wenn er nichts weiter tut.
const HEILZEIT: f32 = 210.0;
/// Bekommt er etwas aus eigener Kraft hin, trägt das Bein gleich etwas besser.
const GESCHAFFT: f32 = 0.05;

#[derive(Clone, Copy)]
pub struct ImLand {
    /// So weit rechts war er schon (x).
    pub weit: f32,
    /// Tageszeit, siehe gebiete/tageszeit.rs. Über 1 heißt, es ist schon der nächste Tag.
    pub zeit: f32,
    /// Hat er am See gesessen? Von da an wird es von allein später.
    pub laeuft: bool,
}

/// Autoload "Spielstand".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct SpielstandKnoten {
    /// Ist der Faden der Hauptperson gerissen? Erst dann sieht sie die Fäden der anderen.
    #[var]
    pub frei: bool,
    /// 1 = frisch verletzt, 0 = vollständig geheilt.
    #[var]
    pub verletzung: f32,
    /// So oft hat er oben auf der Bank gesessen. Der Titel kommt nur beim ersten Mal.
    #[var]
    pub abende: i32,
    /// Hat er dem Vogel den Käfig aufgemacht?
    #[var]
    pub vogel_frei: bool,
    /// War die Katze schon da? Sie kommt nur einmal.
    #[var]
    pub katze_war_da: bool,
    /// Was er im Wald zum Kochen gesammelt hat.
    #[var]
    pub zutaten: i32,
    /// Wie weit er im offenen Land schon war, und wie spät es dort ist.
    pub im_land: Option<ImLand>,
    /// Wo er war, als eine Störung kam (x). Beim nächsten Mal kommt sie genau dort wieder.
    pub stoerungen_bei: HashMap<String, f32>,
    /// Welche es an diesem Abend schon gab.
    pub stoerungen_heute: HashSet<String>,
    /// Was er schon hinbekommen hat. Jedes zählt nur einmal.
    geschafft: HashSet<String>,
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
        self.vogel_frei = false;
        self.katze_war_da = false;
        self.zutaten = 0;
        self.im_land = None;
        self.stoerungen_bei.clear();
        self.stoerungen_heute.clear();
        self.geschafft.clear();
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

/// Auf einmal, zum Beispiel durch etwas Warmes im Bauch.
pub fn staerken(wieviel: f32) {
    let mut stand = spielstand();
    let mut stand = stand.bind_mut();
    stand.verletzung = (stand.verletzung - wieviel).max(0.0);
}

/// Er hat hier etwas bewirkt.
pub fn geschafft(was: &Gd<Node>) {
    let gebiet = was.get_owner().map_or(String::new(), |g| g.get_name().to_string());
    let wo = format!("{gebiet}/{}", was.get_name());
    let mut stand = spielstand();
    let mut stand = stand.bind_mut();
    if stand.geschafft.insert(wo) {
        stand.verletzung = (stand.verletzung - GESCHAFFT).max(0.0);
    }
}
