//! Sicherungskasten am Mast. Trifft ihn etwas, brennt er durch, und das Kabel darunter ist tot.

use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::gebiete::licht::Licht;
use crate::gebiete::takt::Takt;
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Sicherung {
    /// Alle Knoten vom Typ Takt, die daran hängen.
    #[export]
    pub kabel: Array<NodePath>,
    #[var]
    pub durch: bool,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Sicherung {
    fn ready(&mut self) {
        self.base_mut().add_to_group("wurfziel");
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            // Das Kabel hängt später im Baum und ist erst nach diesem Bild so weit.
            self.base_mut().call_deferred("ausbrennen", &[]);
        }
    }

    /// Schlägt das Kabel aus, leuchtet auch der Kasten.
    fn process(&mut self, _delta: f64) {
        if self.durch {
            return;
        }
        let an = self.haengt_dran().iter().any(|k| k.bind().gefaehrlich() || k.bind().bis_dahin() < 0.5);
        for k in self.base().get_children().iter_shared() {
            if let Ok(mut l) = k.try_cast::<Licht>() {
                l.set_visible(an);
            }
        }
    }
}

#[godot_api]
impl Sicherung {
    fn haengt_dran(&self) -> Vec<Gd<Takt>> {
        self.kabel.iter_shared().filter_map(|p| self.base().try_get_node_as::<Takt>(&p)).collect()
    }

    #[func]
    pub fn getroffen(&mut self) {
        if self.durch {
            return;
        }
        spielstand::geschafft(&self.to_gd().upcast());
        spielstand::merke(&self.to_gd().upcast(), true);
        klang::spiele("funken", -3.0, 0.8, 0.0);
        klang::spiele("glas", -10.0, 1.0, 0.0);
        self.ausbrennen();
    }

    #[func]
    fn ausbrennen(&mut self) {
        self.durch = true;
        self.base_mut().set_frame(1);
        for mut k in self.haengt_dran() {
            k.bind_mut().abschalten();
        }
        for mut k in self.base().get_children().iter_shared() {
            if let Ok(mut l) = k.clone().try_cast::<Licht>() {
                l.queue_free();
            } else {
                k.queue_free();
            }
        }
    }
}
