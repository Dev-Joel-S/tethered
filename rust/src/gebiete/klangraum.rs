//! Eine Stelle, an der es anders klingt als im Rest des Gebiets: ein Zimmer, ein Keller, ein Rohr.

use godot::classes::{INode2D, Node2D};
use godot::prelude::*;

use crate::spiel::klang::Raum;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Klangraum {
    /// Vom Ursprung aus.
    #[export]
    pub bereich: Rect2,
    #[export]
    #[init(val = Raum::Innen)]
    pub raum: Raum,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Klangraum {
    fn ready(&mut self) {
        self.base_mut().add_to_group("klangraum");
    }
}

/// In welchem Raum jemand steht. Nichts heißt, es klingt wie überall im Gebiet.
pub fn bei(wer: &Gd<Node2D>) -> Option<Raum> {
    let ort = wer.get_global_position() - Vector2::new(0.0, 10.0);
    wer.get_tree().get_nodes_in_group("klangraum").iter_shared().find_map(|k| {
        let k = k.try_cast::<Klangraum>().ok()?;
        let da = k.bind().bereich.contains_point(ort - k.get_global_position());
        da.then(|| k.bind().raum)
    })
}
