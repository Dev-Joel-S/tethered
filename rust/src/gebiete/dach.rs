//! Ein Dach, ein Steg oder Bretter über einem Loch: etwas Festes entlang einer Linie, auf dem man läuft und unter dem
//! man steht. Das Bild dazu hängt extra in der Szene. Der Ursprung liegt am Boden.

use godot::classes::{CollisionShape2D, ConvexPolygonShape2D, IStaticBody2D, StaticBody2D};
use godot::prelude::*;

use crate::gebiete::boden::PFOTEN;

/// Wen hält es auf?
#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Fuer {
    #[default]
    Menschen,
    /// Auch Hunde laufen darüber.
    Alle,
    /// Hier kommen nur die Hunde nicht weiter.
    Hunde,
}

#[derive(GodotClass)]
#[class(init, base = StaticBody2D)]
pub struct Dach {
    /// Immer zwei Punkte sind ein Stück, vom Ursprung aus.
    #[export]
    pub linie: PackedVector2Array,
    #[export]
    #[init(val = 7.0)]
    pub dicke: f32,
    #[export]
    pub fuer: Fuer,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Dach {
    fn ready(&mut self) {
        let punkte = self.linie.to_vec();
        let ebenen = match self.fuer {
            Fuer::Menschen => 1,
            Fuer::Alle => 1 | PFOTEN,
            Fuer::Hunde => PFOTEN,
        };
        let tief = Vector2::new(0.0, self.dicke);
        let mut formen: Vec<[Vector2; 4]> =
            punkte.chunks_exact(2).map(|p| [p[0], p[1], p[1] + tief, p[0] + tief]).collect();
        // Wo ein Dach höher ist als das nächste, steht dazwischen eine Wand.
        for i in (1..punkte.len().saturating_sub(1)).step_by(2) {
            let (vorher, nachher) = (punkte[i], punkte[i + 1]);
            if (vorher.y - nachher.y).abs() > self.dicke {
                let x = if nachher.y < vorher.y { nachher.x } else { vorher.x - 4.0 };
                let (o, u) = (vorher.y.min(nachher.y), vorher.y.max(nachher.y) + 2.0);
                formen.push([
                    Vector2::new(x, o),
                    Vector2::new(x + 4.0, o),
                    Vector2::new(x + 4.0, u),
                    Vector2::new(x, u),
                ]);
            }
        }
        let mut ich = self.base_mut();
        ich.set_collision_layer(ebenen);
        ich.set_collision_mask(0);
        for ecken in formen {
            let mut form = ConvexPolygonShape2D::new_gd();
            form.set_points(&PackedVector2Array::from(ecken));
            let mut f = CollisionShape2D::new_alloc();
            f.set_shape(&form);
            ich.add_child(&f);
        }
    }
}
