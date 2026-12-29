//! Sprechblasen, Antworten, Gedanken, das Menü und der Titel.

pub mod antworten;
pub mod ende;
pub mod gedanken;
pub mod menue;
pub mod quellen;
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

/// Je Zeile die Wörter und wo sie anfangen.
pub type Zeilen = Vec<Vec<(f32, String)>>;

/// Bricht Text um. `|` ist ein neuer Absatz, und jeder endet mit einer leeren Zeile. ~~~ zählt so breit wie Buchstaben.
pub fn umbrechen(text: &str, breit: f32) -> Zeilen {
    let schrift = schrift();
    let luecke = textbreite(&schrift, "a a", SCHRIFTGROESSE) - textbreite(&schrift, "aa", SCHRIFTGROESSE);
    let mut zeilen = Vec::new();
    for absatz in text.split('|') {
        let (mut zeile, mut x) = (Vec::new(), 0.0);
        for wort in absatz.split_whitespace() {
            let weit = textbreite(&schrift, &wort.replace('~', "n"), SCHRIFTGROESSE);
            if x + weit > breit && x > 0.0 {
                zeilen.push(std::mem::take(&mut zeile));
                x = 0.0;
            }
            zeile.push((x, wort.to_string()));
            x += weit + luecke;
        }
        zeilen.push(zeile);
        zeilen.push(Vec::new());
    }
    zeilen
}
