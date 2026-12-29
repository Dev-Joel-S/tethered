//! Sprechblasen, Antworten, Gedanken, das Menü und der Titel.

pub mod antworten;
pub mod ende;
pub mod gedanken;
pub mod menue;
pub mod schriftzug;
pub mod sprechblase;
pub mod titelbild;

use godot::classes::{Font, Theme};
use godot::prelude::*;

pub const SCHRIFTGROESSE: i32 = 10;

/// Die Schrift aus ui/thema.tres. Das Thema steht nicht in den Projekteinstellungen, denn dort bräuchte
/// Godot die Schrift schon, bevor es sie beim ersten Öffnen importiert hat.
pub fn schrift() -> Gd<Font> {
    load::<Theme>("res://ui/thema.tres").get_default_font().expect("ui/thema.tres hat keine Schrift.")
}

pub fn textbreite(schrift: &Gd<Font>, text: &str, groesse: i32) -> f32 {
    schrift.get_string_size_ex(text).font_size(groesse).done().x
}
