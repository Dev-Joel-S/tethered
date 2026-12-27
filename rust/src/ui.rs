//! Sprechblasen, Antworten, Pause und das Ende.

pub mod antworten;
pub mod ende;
pub mod pause;
pub mod sprechblase;

use godot::classes::{Font, ThemeDb};
use godot::prelude::*;

pub const SCHRIFTGROESSE: i32 = 10;

/// Die Schrift aus ui/thema.tres.
pub fn schrift() -> Gd<Font> {
    ThemeDb::singleton()
        .get_project_theme()
        .and_then(|t| t.get_default_font())
        .expect("ui/thema.tres hat keine Schrift.")
}

pub fn textbreite(schrift: &Gd<Font>, text: &str, groesse: i32) -> f32 {
    schrift.get_string_size_ex(text).font_size(groesse).done().x
}
