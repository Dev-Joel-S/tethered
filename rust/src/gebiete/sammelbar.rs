//! Etwas Essbares im Wald. Er bückt sich danach und nimmt es mit. Bild 0 zeigt es, Bild 1, was davon übrig bleibt.

use godot::classes::{ISprite2D, Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe;
use crate::spiel::{klang, spielstand};

const GRIFFWEITE: f32 = 15.0;
/// So lange braucht er, bis er unten ist.
const BIS_UNTEN: f32 = 0.36;

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Sammelbar {
    #[var]
    pub genommen: bool,
    gleich: Option<f32>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Sammelbar {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("sammelbar");
    }

    fn physics_process(&mut self, delta: f64) {
        if let Some(noch) = &mut self.gleich {
            *noch -= delta as f32;
            if *noch <= 0.0 {
                self.nehmen();
            }
            return;
        }
        let ort = self.base().get_global_position();
        let weg = ort - self.hauptperson.get_global_position();
        if weg.x.abs() > GRIFFWEITE || weg.y.abs() > 14.0 {
            return;
        }
        let kann = {
            let hauptperson = self.hauptperson.bind();
            hauptperson.steuerbar
                && !hauptperson.haende_voll
                && !hauptperson.geduckt
                && hauptperson.zustand == Zustand::Frei
                && self.hauptperson.is_on_floor()
        };
        if kann && Input::singleton().is_action_just_pressed("hochziehen") {
            self.hauptperson.bind_mut().greife("pfluecken", ort.x);
            self.gleich = Some(BIS_UNTEN);
        }
    }
}

impl Sammelbar {
    fn nehmen(&mut self) {
        self.genommen = true;
        spielstand::spielstand().bind_mut().zutaten += 1;
        klang::spiele("greifen", -16.0, 1.25, 0.08);
        let mut ich = self.base_mut();
        ich.set_frame(1);
        ich.set_physics_process(false);
    }
}
