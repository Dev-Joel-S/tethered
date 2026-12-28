//! Liegt da. Hebt den Kopf, wenn jemand vorbeikommt, und legt ihn wieder ab.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::figuren::spielkatze::naeherer;
use crate::hilfe;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Hund {
    #[export]
    #[init(val = 90.0)]
    pub naehe: f32,
    #[export]
    pub spiegeln: bool,

    wach: bool,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Hund {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let spiegeln = self.spiegeln;
        self.koerper.bind_mut().zeige("liegen", 1.0);
        self.koerper.set_flip_h(spiegeln);
    }

    fn physics_process(&mut self, _delta: f64) {
        let hier = self.base().get_global_position();
        let weg = (naeherer(hier, self.hauptperson.get_global_position()).x - hier.x).abs();
        if !self.wach && weg < self.naehe {
            self.wach = true;
            self.koerper.bind_mut().spiele_neu("heben", 1.0);
        } else if self.wach && weg > self.naehe + 40.0 {
            self.wach = false;
            self.koerper.bind_mut().zeige("liegen", 1.0);
        } else if self.wach && !self.koerper.is_playing() {
            self.koerper.bind_mut().zeige("wach", 1.0);
        }
    }
}
