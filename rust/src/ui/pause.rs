//! Schlichtes Pausemenü. Hier kommt auch die zweite Person dazu: Sie meldet sich mit einem Druck auf ihrem Gerät und
//! spielt von da an die Katze.

use godot::classes::node::ProcessMode;
use godot::classes::{CanvasLayer, ICanvasLayer, InputEvent, Label, VBoxContainer};
use godot::prelude::*;

use crate::spiel::{eingabe, klang};

const HELL: Color = Color::from_rgb(0.92, 0.95, 0.97);
const MATT: Color = Color::from_rgb(0.45, 0.5, 0.55);

const ZEILEN: usize = 4;

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Pause {
    /// 0 = Weiter, 1 = Zu zweit oder Allein, 2 = Von vorn, 3 = Beenden
    wahl: usize,
    /// Gerade wird gefragt, wer die Katze spielt.
    #[var]
    pub fragt: bool,
    #[init(node = "Mitte")]
    mitte: OnReady<Gd<VBoxContainer>>,
    #[init(node = "Mitte/ZuZweit")]
    zu_zweit: OnReady<Gd<Label>>,
    #[init(node = "Frage")]
    frage: OnReady<Gd<VBoxContainer>>,
    #[init(node = "Frage/Paar")]
    paar: OnReady<Gd<Label>>,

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
        if !self.base().is_visible() || event.is_action("vollbild") {
            return;
        }
        if let Some(mut fenster) = self.base().get_viewport() {
            fenster.set_input_as_handled();
        }
        if self.fragt {
            if event.is_action_pressed("pause") {
                self.fragen(false);
            } else if eingabe::eingabe().bind_mut().melden(event) {
                klang::spiele("gewaehlt", -12.0, 1.0, 0.0);
                self.schliessen();
            }
        } else if event.is_action_pressed("pause") {
            self.schliessen();
        } else if event.is_action_pressed("menue_hoch") {
            self.blaettern(ZEILEN - 1);
        } else if event.is_action_pressed("menue_runter") {
            self.blaettern(1);
        } else if event.is_action_pressed("menue_ok") {
            match self.wahl {
                0 => self.schliessen(),
                1 if eingabe::zu_zweit() => {
                    eingabe::eingabe().bind_mut().allein();
                    self.schliessen();
                }
                1 => self.fragen(true),
                2 => {
                    self.schliessen();
                    self.signals().von_vorn_gewaehlt().emit();
                }
                _ => self.signals().beenden_gewaehlt().emit(),
            }
        }
    }
}

#[godot_api]
impl Pause {
    #[signal]
    pub fn beenden_gewaehlt();
    #[signal]
    pub fn von_vorn_gewaehlt();

    #[func]
    pub fn oeffnen(&mut self) {
        self.wahl = 0;
        self.fragen(false);
        self.base_mut().show();
        self.base().get_tree().set_pause(true);
    }

    #[func]
    pub fn schliessen(&mut self) {
        self.base_mut().hide();
        self.base().get_tree().set_pause(false);
    }

    fn fragen(&mut self, an: bool) {
        self.fragt = an;
        self.mitte.set_visible(!an);
        self.frage.set_visible(an);
        let paar = eingabe::eingabe().bind().paar_da();
        self.paar.set_visible(paar);
        self.zeigen();
    }

    fn blaettern(&mut self, weiter: usize) {
        self.wahl = (self.wahl + weiter) % ZEILEN;
        self.zeigen();
        klang::spiele("auswahl", -14.0, 1.0, 0.0);
    }

    fn zeigen(&mut self) {
        self.zu_zweit.set_text(if eingabe::zu_zweit() { "Allein" } else { "Zu zweit" });
        for (i, k) in self.mitte.get_children().iter_shared().enumerate() {
            if let Ok(mut zeile) = k.try_cast::<Label>() {
                zeile.set_modulate(if i == self.wahl { HELL } else { MATT });
            }
        }
    }
}
