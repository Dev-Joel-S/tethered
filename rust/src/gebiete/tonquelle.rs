//! Dauerton an einer Stelle der Welt. Wird leiser, je weiter das Bild davon weg ist.

use godot::classes::{AudioStreamPlayer2D, IAudioStreamPlayer2D};
use godot::prelude::*;

use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = AudioStreamPlayer2D)]
pub struct Tonquelle {
    /// Name in assets/sounds/, mit "_schleife" am Ende.
    #[export]
    pub tonname: GString,

    base: Base<AudioStreamPlayer2D>,
}

#[godot_api]
impl IAudioStreamPlayer2D for Tonquelle {
    fn ready(&mut self) {
        let ton = klang::hole(&self.tonname.to_string());
        let mut ich = self.base_mut();
        ich.set_bus("Umgebung");
        ich.set_stream(ton.as_ref());
        ich.add_to_group("tonquelle");
        ich.play();
    }
}

#[godot_api]
impl Tonquelle {
    /// Beim Beenden: aus und Datei loslassen.
    #[func]
    fn still(&mut self) {
        let mut ich = self.base_mut();
        ich.stop();
        ich.set_stream(Gd::null_arg());
    }
}
