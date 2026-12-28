//! Eine dünne, unberührte Schicht Staub. Wo jemand auftritt, bleibt ein Abdruck, und der bleibt für immer.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::spielkatze;
use crate::hilfe;

/// Abstand zwischen zwei Abdrücken und wie breit einer ist.
const SCHRITT: f32 = 9.0;
const SOHLE: f32 = 4.0;
/// Der Verrückte macht längere Schritte und tritt breiter auf.
const SCHRITT_ER: f32 = 12.0;
const SOHLE_ER: f32 = 5.0;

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
    /// So viele der letzten davon sind verwischt, der allerletzte am stärksten.
    #[export]
    pub verwischt: i32,
    /// Die Abdrücke, die schon da sind, haben seine Sohlen.
    #[export]
    pub vom_verrueckten: bool,

    eigene: Vec<Vector2>,
    /// Die Pfoten der Katze, wenn jemand sie spielt.
    pfoten: Vec<Vector2>,
    /// Kommt der Verrückte durch, bleibt auch von ihm etwas zurück.
    seine: Vec<Vector2>,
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
        for er in self.base().get_tree().get_nodes_in_group("verrueckter").iter_shared() {
            if let Ok(er) = er.try_cast::<Node2D>() {
                self.auftreten(er.get_global_position().round(), true);
            }
        }
        if let Some(sie) = spielkatze::sie().filter(|s| s.am_boden)
            && let Some(y) = self.staub_bei(sie.ort)
            && self.pfoten.last().is_none_or(|p| (p.x - sie.ort.x).abs() >= 5.0 || (p.y - y).abs() > 2.0)
        {
            self.pfoten.push(Vector2::new(sie.ort.x.round(), y));
            self.base_mut().queue_redraw();
        }
        if !self.hauptperson.is_on_floor() || self.hauptperson.bind().zustand != Zustand::Frei {
            return;
        }
        let ort = self.hauptperson.get_global_position().round();
        self.auftreten(ort, false);
    }

    fn draw(&mut self) {
        let (staub, abdruck) = (self.staub, self.abdruck);
        let mut ziele: Vec<(Rect2, Color)> = Vec::new();
        for f in self.flaechen.as_slice() {
            ziele.push((Rect2::from_components(f.x, f.z - 1.0, f.y - f.x, 3.0), staub));
        }
        let mut treten = |ort: &Vector2, sohle: f32| {
            let von = ort.x - (sohle / 2.0).floor();
            ziele.push((Rect2::from_components(von, ort.y - 1.0, sohle, 2.0), abdruck));
            // Am Rand türmt sich ein bisschen auf.
            ziele.push((Rect2::from_components(von - 1.0, ort.y - 2.0, 1.0, 1.0), staub));
        };
        let fremde = self.fremde.as_slice();
        let sauber = fremde.len().saturating_sub(self.verwischt.max(0) as usize);
        let sohle = if self.vom_verrueckten { SOHLE_ER } else { SOHLE };
        fremde[..sauber].iter().for_each(|o| treten(o, sohle));
        self.seine.iter().for_each(|o| treten(o, SOHLE_ER));
        for (nr, ort) in fremde[sauber..].iter().enumerate() {
            // Hier ist jemand rückwärts noch einmal hineingetreten: breiter, blasser und ohne scharfen Rand.
            let wie = (nr + 1) as f32 / (fremde.len() - sauber) as f32;
            let breit = sohle + 1.0 + (wie * 2.0).round();
            let von = ort.x - (sohle / 2.0).floor() - (wie * 2.0).round();
            let blass = abdruck.lerp(staub, 0.25 + 0.2 * wie as f64);
            ziele.push((Rect2::from_components(von, ort.y - 1.0, breit, 2.0), blass));
            ziele.push((Rect2::from_components(von + 2.0, ort.y, 2.0, 1.0), abdruck));
        }
        for ort in &self.eigene {
            let von = ort.x - SOHLE / 2.0;
            ziele.push((Rect2::from_components(von, ort.y - 1.0, SOHLE, 2.0), abdruck));
            ziele.push((Rect2::from_components(von - 1.0, ort.y - 2.0, 1.0, 1.0), staub));
        }
        for p in &self.pfoten {
            ziele.push((Rect2::from_components(p.x, p.y - 1.0, 2.0, 1.0), abdruck));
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

    fn auftreten(&mut self, ort: Vector2, er: bool) {
        let Some(y) = self.staub_bei(ort) else {
            return;
        };
        let (spur, schritt) = if er { (&mut self.seine, SCHRITT_ER) } else { (&mut self.eigene, SCHRITT) };
        if spur.last().is_none_or(|e| (e.x - ort.x).abs() >= schritt || (e.y - y).abs() > 2.0) {
            spur.push(Vector2::new(ort.x, y));
            self.base_mut().queue_redraw();
        }
    }

    /// Was der Verrückte hinterlassen hat, seit die Hauptperson hier ist.
    #[func]
    fn seine(&self) -> PackedVector2Array {
        PackedVector2Array::from(self.seine.as_slice())
    }

    #[func]
    fn pfoten(&self) -> i32 {
        self.pfoten.len() as i32
    }

    #[func]
    fn anzahl(&self) -> i32 {
        self.eigene.len() as i32
    }
}
