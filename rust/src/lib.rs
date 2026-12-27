//! Tethered. Der ganze Spielcode, Godot lädt ihn über `bin/tethered.gdextension`.

mod cutscenes;
mod daten;
mod faden;
mod figuren;
mod gebiete;
mod hilfe;
mod kamera;
mod spiel;
mod ui;

use godot::init::InitStage;
use godot::prelude::*;

struct Tethered;

#[gdextension(entry_symbol = tethered_start)]
unsafe impl ExtensionLibrary for Tethered {
    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::Scene {
            figuren::blatt::Blatt::vergessen();
        }
    }
}
