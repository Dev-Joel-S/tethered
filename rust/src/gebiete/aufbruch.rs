//! Der Morgen, an dem es anfängt. Er geht hinten aus dem Haus und der Katze nach, an Gärten vorbei bis in den Wald.
//! Alles ist hell, die Leute hört man nur, und keinem fällt etwas auf.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::gebiete::gebiet::Gebiet;
use crate::spiel::klang::{self, Raum};

/// Hier hört das Pflaster auf (x).
const WIESE: f32 = 815.0;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Aufbruch {
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    draussen: bool,

    base: Base<Node>,
}

#[godot_api]
impl INode for Aufbruch {
    fn ready(&mut self) {
        self.gebiet.signals().bereit().connect_other(&*self, |ich: &mut Self| {
            let mut gebiet = ich.gebiet.bind_mut();
            gebiet.tageszeit(0.88, Vector3::new(388.0, 44.0, 10.0));
            gebiet.lichtfleck(Vector2::new(388.0, 44.0));
            klang::spiele("tuer_zu", -14.0, 1.0, 0.0);
        });
    }

    fn physics_process(&mut self, _delta: f64) {
        let mut hauptperson = self.gebiet.bind().hauptperson.clone();
        let draussen = hauptperson.get_global_position().x > WIESE;
        if draussen != self.draussen {
            self.draussen = draussen;
            hauptperson.bind_mut().schritt_ton = if draussen { "schritt_gras" } else { "schritt_stein" }.into();
            klang::umgebung(if draussen { "land_schleife" } else { "aufbruch_schleife" }, 6.0, -1.0);
            self.gebiet.bind_mut().raum = if draussen { Raum::Draussen } else { Raum::Strasse };
        }
    }
}
