//! Schlichtes Pausemenü.

use godot::classes::node::ProcessMode;
use godot::classes::{CanvasLayer, ICanvasLayer, InputEvent, Label};
use godot::prelude::*;

use crate::spiel::klang;

const HELL: Color = Color::from_rgb(0.92, 0.95, 0.97);
const MATT: Color = Color::from_rgb(0.45, 0.5, 0.55);

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Pause {
    /// 0 = Weiter, 1 = Beenden
    wahl: usize,
    #[init(node = "Mitte/Weiter")]
    weiter: OnReady<Gd<Label>>,
    #[init(node = "Mitte/Beenden")]
    beenden: OnReady<Gd<Label>>,

    base: Base<CanvasLayer>,
}

#[godot_api]
impl ICanvasLayer for Pause {
    fn ready(&mut self) {
        let mut ich = self.base_mut();
        ich.set_process_mode(ProcessMode::ALWAYS);
        ich.hide();
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if !self.base().is_visible() {
            return;
        }
        if event.is_action_pressed("pause") {
            self.schliessen();
        } else if event.is_action_pressed("auswahl_hoch") || event.is_action_pressed("auswahl_runter") {
            self.wahl = 1 - self.wahl;
            self.zeigen();
            klang::spiele("auswahl", -14.0, 1.0, 0.0);
        } else if event.is_action_pressed("bestaetigen") {
            if self.wahl == 0 {
                self.schliessen();
            } else {
                self.signals().beenden_gewaehlt().emit();
            }
        } else if event.is_action("vollbild") {
            return;
        }
        if let Some(mut fenster) = self.base().get_viewport() {
            fenster.set_input_as_handled();
        }
    }
}

#[godot_api]
impl Pause {
    #[signal]
    pub fn beenden_gewaehlt();

    #[func]
    pub fn oeffnen(&mut self) {
        self.wahl = 0;
        self.zeigen();
        self.base_mut().show();
        self.base().get_tree().set_pause(true);
    }

    #[func]
    pub fn schliessen(&mut self) {
        self.base_mut().hide();
        self.base().get_tree().set_pause(false);
    }

    fn zeigen(&mut self) {
        let wahl = self.wahl;
        self.weiter.set_modulate(if wahl == 0 { HELL } else { MATT });
        self.beenden.set_modulate(if wahl == 1 { HELL } else { MATT });
    }
}
