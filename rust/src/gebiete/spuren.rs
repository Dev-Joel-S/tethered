//! Eine dünne, unberührte Schicht Staub. Wo die Hauptperson auftritt, bleibt ein Abdruck, und der bleibt für immer.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe;

/// Abstand zwischen zwei Abdrücken und wie breit einer ist.
const SCHRITT: f32 = 9.0;
const SOHLE: f32 = 4.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Spuren {
    /// Wo Staub liegt: x von, x bis, y des Bodens.
    #[export]
    pub flaechen: PackedVector3Array,
    #[export]
    #[init(val = Color::from_rgb(0.78, 0.8, 0.74))]
    pub staub: Color,
    #[export]
    #[init(val = Color::from_rgb(0.5, 0.53, 0.52))]
    pub abdruck: Color,
    /// Abdrücke, die schon da sind (x und y).
    #[export]
    pub fremde: PackedVector2Array,

    eigene: Vec<Vector2>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Spuren {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
    }

    fn physics_process(&mut self, _delta: f64) {
        if !self.hauptperson.is_on_floor() || self.hauptperson.bind().zustand != Zustand::Frei {
            return;
        }
        let ort = self.hauptperson.get_global_position().round();
        let Some(y) = self.staub_bei(ort) else {
            return;
        };
        if self.eigene.last().is_none_or(|e| (e.x - ort.x).abs() >= SCHRITT || (e.y - y).abs() > 2.0) {
            self.eigene.push(Vector2::new(ort.x, y));
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let (staub, abdruck) = (self.staub, self.abdruck);
        let mut ziele: Vec<(Rect2, Color)> = Vec::new();
        for f in self.flaechen.as_slice() {
            ziele.push((Rect2::from_components(f.x, f.z - 1.0, f.y - f.x, 3.0), staub));
        }
        for ort in self.fremde.as_slice().iter().chain(&self.eigene) {
            let von = ort.x - SOHLE / 2.0;
            ziele.push((Rect2::from_components(von, ort.y - 1.0, SOHLE, 2.0), abdruck));
            // Am Rand türmt sich ein bisschen auf.
            ziele.push((Rect2::from_components(von - 1.0, ort.y - 2.0, 1.0, 1.0), staub));
        }
        for (flaeche, farbe) in ziele {
            self.base_mut().draw_rect(flaeche, farbe);
        }
    }
}

#[godot_api]
impl Spuren {
    fn staub_bei(&self, ort: Vector2) -> Option<f32> {
        let treffer =
            self.flaechen.as_slice().iter().find(|f| (f.x..f.y).contains(&ort.x) && (f.z - ort.y).abs() < 3.0);
        treffer.map(|f| f.z)
    }

    #[func]
    fn anzahl(&self) -> i32 {
        self.eigene.len() as i32
    }
}
