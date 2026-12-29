//! Versuche aus der Psychologie, aber niemand hat sie aufgebaut: Sie stehen auf der Straße und im Viertel herum, und er
//! kann mitmachen oder es lassen. Woher sie kommen, steht in LESESTOFF.md.

pub mod automat;
pub mod raten;
pub mod rauch;
pub mod schlange;

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::spiel::spielstand;
use crate::ui::gedanken;

/// Er steht frei da, hat nichts in der Hand und könnte zugreifen.
fn hat_frei(er: &Gd<Hauptperson>) -> bool {
    let h = er.bind();
    h.steuerbar && !h.haende_voll && !h.auswahl_offen && h.zustand == Zustand::Frei && er.is_on_floor()
}

/// Denkt das einmal, dann nie wieder.
fn denke_einmal(wer: &Gd<Node>, was: &str, text: &str) -> bool {
    let name = format!("gedacht/{was}");
    if spielstand::spielstand().bind().welt.contains_key(name.as_str()) {
        return false;
    }
    spielstand::spielstand().bind_mut().welt.set(name.as_str(), true);
    gedanken::denke(wer, &text.into());
    true
}
