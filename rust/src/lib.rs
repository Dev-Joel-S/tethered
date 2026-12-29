//! Tethered. Der ganze Spielcode, Godot lädt ihn über `bin/tethered.gdextension`.

mod cutscenes;
mod daten;
mod faden;
mod figuren;
mod gebiete;
mod hilfe;
mod kamera;
mod spiel;
mod traeume;
mod ui;
mod versuche;

use godot::init::{InitLevel, InitStage};
use godot::prelude::*;

struct Tethered;

#[gdextension(entry_symbol = tethered_start)]
unsafe impl ExtensionLibrary for Tethered {
    fn min_level() -> InitLevel {
        InitLevel::Core
    }

    fn on_stage_init(stage: InitStage) {
        if stage == InitStage::Core {
            spiel::eingabe::linker_joycon();
        }
    }

    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::Scene {
            figuren::blatt::Blatt::vergessen();
        }
    }
}
