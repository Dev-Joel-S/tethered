//! Eine Stelle, an der jeder Schritt anders klingt: Dielen, Scherben, Pfützen. Manche davon hört man weit.
//! Wer geduckt darüber geht, ist fast nicht zu hören. Der Ursprung ist die Mitte am Boden.

use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Tritt {
    #[export]
    #[init(val = 60.0)]
    pub breite: f32,
    #[export]
    #[init(val = "schritt_holz".into())]
    pub ton: GString,
    /// So weit hört man einen Schritt, der hier aufkommt. 0 heißt, nicht weiter als sonst.
    #[export]
    pub weite: f32,
    /// Liegt etwas auf etwas anderem, zählt das mit der höheren Zahl.
    #[export]
    pub lage: i32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Tritt {
    fn ready(&mut self) {
        self.base_mut().add_to_group("tritt");
    }
}

/// Worauf jemand mit diesen Füßen tritt.
pub fn unter(knoten: &Gd<Node>, fuesse: Vector2) -> Option<Gd<Tritt>> {
    let alle = knoten.get_tree().get_nodes_in_group("tritt");
    alle.iter_shared()
        .filter_map(|t| t.try_cast::<Tritt>().ok())
        .filter(|t| {
            let weg = fuesse - t.get_global_position();
            weg.x.abs() < t.bind().breite / 2.0 && weg.y.abs() < 9.0
        })
        .max_by_key(|t| t.bind().lage)
}
