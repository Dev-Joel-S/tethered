//! Vollbild und Lautstärke. Steht in einer eigenen Datei und gilt auch beim nächsten Start.

use std::sync::Mutex;

use godot::classes::display_server::WindowMode;
use godot::classes::{AudioServer, ConfigFile, DisplayServer};
use godot::global::{Error, linear_to_db};
use godot::prelude::*;

const DATEI: &str = "user://einstellungen.cfg";
const TEIL: &str = "spiel";
/// So laut geht es höchstens.
pub const VOLL: i32 = 10;

#[derive(Clone, Copy)]
pub struct Werte {
    pub vollbild: bool,
    /// Alles zusammen, 0 bis 10.
    pub laut: i32,
    pub musik: i32,
}

static WERTE: Mutex<Werte> = Mutex::new(Werte { vollbild: false, laut: VOLL, musik: VOLL });

pub fn werte() -> Werte {
    *WERTE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Beim Start: lesen, was zuletzt eingestellt war, und das Fenster passend öffnen.
pub fn laden() {
    let mut datei = ConfigFile::new_gd();
    let mut w = werte();
    if datei.load(DATEI) == Error::OK {
        let zahl = |name: &str| {
            let wert = datei.get_value_ex(TEIL, name).default(&VOLL.to_variant()).done();
            wert.try_to::<i32>().unwrap_or(VOLL).clamp(0, VOLL)
        };
        (w.laut, w.musik) = (zahl("laut"), zahl("musik"));
        w.vollbild = datei.get_value_ex(TEIL, "vollbild").default(&false.to_variant()).done().booleanize();
    }
    setzen(w);
    toene(w);
    fenster(w);
}

pub fn aendern(wie: impl FnOnce(&mut Werte)) {
    let vorher = werte();
    let mut w = vorher;
    wie(&mut w);
    setzen(w);
    toene(w);
    if w.vollbild != vorher.vollbild {
        fenster(w);
    }
    let mut datei = ConfigFile::new_gd();
    datei.set_value(TEIL, "vollbild", &w.vollbild.to_variant());
    datei.set_value(TEIL, "laut", &w.laut.to_variant());
    datei.set_value(TEIL, "musik", &w.musik.to_variant());
    datei.save(DATEI);
}

fn setzen(w: Werte) {
    *WERTE.lock().unwrap_or_else(|e| e.into_inner()) = w;
}

fn toene(w: Werte) {
    let mut server = AudioServer::singleton();
    for (bus, wert) in [("Master", w.laut), ("Musik", w.musik)] {
        let bus = server.get_bus_index(bus);
        if bus >= 0 {
            // Im Quadrat, so klingen die Stufen gleich weit auseinander.
            let anteil = (wert as f64 / VOLL as f64).powi(2);
            server.set_bus_mute(bus, wert == 0);
            server.set_bus_volume_db(bus, linear_to_db(anteil.max(0.0001)) as f32);
        }
    }
}

/// Das Fenster startet dreifach, auf kleinen Bildschirmen entsprechend kleiner.
fn fenster(w: Werte) {
    let mut schirm = DisplayServer::singleton();
    if schirm.get_name() == "headless" {
        return;
    }
    if w.vollbild {
        schirm.window_set_mode(WindowMode::FULLSCREEN);
        return;
    }
    schirm.window_set_mode(WindowMode::WINDOWED);
    let platz = schirm.screen_get_usable_rect();
    let grund = Vector2i::new(480, 270);
    let stufe = (platz.size.x / grund.x).min((platz.size.y - 30) / grund.y).clamp(1, 3);
    schirm.window_set_size(grund * stufe);
    schirm.window_set_position(platz.position + (platz.size - grund * stufe) / 2);
}
