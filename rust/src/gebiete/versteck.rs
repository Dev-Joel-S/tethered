//! Hier findet ihn niemand. Entweder eine dunkle Tür, in die er mit Hochziehen zurücktritt, oder etwas Großes,
//! hinter das er sich duckt. Der Ursprung liegt unten in der Mitte.

use godot::prelude::*;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Deckung {
    #[default]
    Tuer,
    /// Er hockt dahinter, von keiner Seite zu sehen.
    Davor,
    /// Er hockt daneben, zu sehen ist er nur von seiner eigenen Seite aus.
    Daneben,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Versteck {
    #[export]
    pub deckung: Deckung,
    #[export]
    #[init(val = 24.0)]
    pub breite: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Versteck {
    fn ready(&mut self) {
        self.base_mut().add_to_group("versteck");
    }
}

#[godot_api]
impl Versteck {
    /// Steht jemand mit diesen Füßen direkt vor der Tür?
    pub fn tuer_bei(&self, fuesse: Vector2) -> bool {
        let weg = fuesse - self.base().get_global_position();
        self.deckung == Deckung::Tuer && weg.x.abs() < self.breite / 2.0 && weg.y.abs() < 8.0
    }

    /// Ist er geduckt vor jemandem verborgen, der bei `von` (x) steht?
    #[func]
    pub fn deckt(&self, fuesse: Vector2, von: f32) -> bool {
        let hier = self.base().get_global_position();
        let weg = fuesse - hier;
        if weg.y.abs() > 20.0 {
            return false;
        }
        let halb = self.breite / 2.0;
        match self.deckung {
            Deckung::Tuer => false,
            Deckung::Davor => weg.x.abs() < halb,
            Deckung::Daneben => weg.x.abs() < halb + 18.0 && weg.x * (von - hier.x) < 0.0,
        }
    }
}
