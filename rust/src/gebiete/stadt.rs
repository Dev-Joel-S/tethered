//! Seine Stadt. Alle gehen ihrem Tag nach. Nach dem Gespräch mit der Nachbarin endet der Abschnitt.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::npc::Npc;
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{Weg, warte};
use crate::spiel::{dialog, klang};

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Stadt {
    /// Abstand der Glockenschläge in Sekunden.
    #[export]
    #[init(val = 24.0)]
    pub glocke_alle: f32,
    /// Wer das letzte Gespräch führt.
    #[export]
    #[init(val = "nachbarin".into())]
    pub letztes_gespraech: GString,

    #[init(val = 9.0)]
    bis_glocke: f32,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Stadt {
    fn ready(&mut self) {
        dialog::dialog().signals().beendet().connect_other(&*self, Self::nach_gespraech);
    }

    fn physics_process(&mut self, delta: f64) {
        self.bis_glocke -= delta as f32;
        if self.bis_glocke <= 0.0 {
            self.bis_glocke = self.glocke_alle;
            // Mit dem Schlag geht ein Zug durch alle Fäden zugleich. Niemand schaut auf.
            klang::spiele("stadt_glocke", -13.0, 1.0, 0.0);
            for mut b in bewohner(&self.to_gd().upcast()) {
                b.bind_mut().ruck(0.7);
            }
        }
    }
}

#[godot_api]
impl Stadt {
    fn nach_gespraech(&mut self, welches: GString) {
        if welches != self.letztes_gespraech || self.gebiet.bind().verlassen {
            return;
        }
        self.gebiet.bind_mut().verlassen = true;
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::schluss(ich).await;
        });
    }

    async fn schluss(ich: Gd<Self>) -> Result<(), Weg> {
        let gebiet = ich.bind().gebiet.clone();
        let (mut held, mut kamera) = (gebiet.bind().held.clone(), gebiet.bind().kamera.clone());
        warte(&ich, 1.3).await?;
        held.bind_mut().steuerbar = false;
        warte(&ich, 0.8).await?;
        // Der Blick folgt den Fäden nach oben, bis nichts mehr da ist.
        let oben = kamera.get_global_position() + Vector2::new(0.0, -250.0);
        kamera.bind_mut().schaue_auf(oben, 1.0, 7.0);
        klang::umgebung("", 7.0, 0.0);
        warte(&ich, 6.2).await?;
        gebiet.signals().weiter().emit("ende", Color::from_rgb(0.03, 0.035, 0.045), 2.2, 1.6);
        Ok(())
    }
}

/// Alle, die in der Stadt leben.
pub fn bewohner(knoten: &Gd<Node>) -> Vec<Gd<Npc>> {
    let gruppe = knoten.get_tree().get_nodes_in_group("bewohner");
    gruppe.iter_shared().filter_map(|b| b.try_cast::<Npc>().ok()).collect()
}
