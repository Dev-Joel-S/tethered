//! Tritte im Schnee. Jeder Schritt bleibt liegen, bis es ihn zuschneit. So sieht er, wo er schon war.

use godot::classes::{INode2D, Node2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::ziege::Ziege;
use crate::hilfe::{self, mit_alpha, sanft};

/// So viele Schritte bleiben höchstens zu sehen.
const HOECHSTENS: usize = 420;

struct Tritt {
    ort: Vector2,
    breit: f32,
    alter: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schneespuren {
    /// Hier liegt Schnee: von, bis (x).
    #[export]
    pub wo: PackedVector2Array,
    /// Nach so vielen Sekunden sind sie zugeschneit.
    #[export]
    #[init(val = 150.0)]
    pub dauer: f32,

    tritte: Vec<Tritt>,
    letzter: Vector2,
    ziegen: Vec<(Gd<Ziege>, f32)>,
    takt: i32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schneespuren {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let alle = self.base().get_tree().get_nodes_in_group("ziege");
        self.ziegen = alle.iter_shared().filter_map(|z| z.try_cast::<Ziege>().ok()).map(|z| (z, 0.0)).collect();
    }

    fn physics_process(&mut self, delta: f64) {
        self.takt += 1;
        for t in &mut self.tritte {
            t.alter += delta as f32;
        }
        let dauer = self.dauer;
        self.tritte.retain(|t| t.alter < dauer);
        let ort = self.hauptperson.get_global_position().round();
        let (zustand, rutscht) = {
            let er = self.hauptperson.bind();
            (er.zustand, er.rutscht)
        };
        let weit = if rutscht { 3.0 } else { 9.0 };
        if self.hauptperson.is_on_floor()
            && zustand == Zustand::Frei
            && (ort - self.letzter).length() >= weit
            && self.schnee(ort.x)
        {
            self.letzter = ort;
            self.auftreten(ort, if rutscht { 5.0 } else { 4.0 });
        }
        if self.takt % 3 == 0 {
            for i in 0..self.ziegen.len() {
                let hier = self.ziegen[i].0.get_global_position().round();
                if (hier.x - self.ziegen[i].1).abs() > 7.0 && (hier.x - ort.x).abs() < 420.0 {
                    self.ziegen[i].1 = hier.x;
                    let liegt = hilfe::boden_unter(self.base().get_world_2d(), hier - Vector2::new(0.0, 5.0), 9.0);
                    if liegt.is_some() && self.schnee(hier.x) {
                        self.auftreten(hier, 2.0);
                    }
                }
            }
        }
        if self.takt % 20 == 0 {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let x = self.hauptperson.get_global_position().x;
        let mut ziele = Vec::new();
        for t in self.tritte.iter().filter(|t| (t.ort.x - x).abs() < 420.0) {
            let a = 1.0 - sanft(0.6, 1.0, t.alter / self.dauer);
            let von = (t.ort.x - t.breit / 2.0).floor();
            let dunkel = mit_alpha(Color::from_rgb(0.44, 0.62, 0.8), 0.85 * a);
            let hell = mit_alpha(Color::from_rgb(1.0, 1.0, 1.0), 0.8 * a);
            ziele.push((Rect2::from_components(von, t.ort.y, t.breit, 2.0), dunkel));
            ziele.push((Rect2::from_components(von - 1.0, t.ort.y - 1.0, 1.0, 1.0), hell));
        }
        for (r, f) in ziele {
            self.base_mut().draw_rect(r, f);
        }
    }
}

#[godot_api]
impl Schneespuren {
    fn schnee(&self, x: f32) -> bool {
        self.wo.as_slice().iter().any(|w| x > w.x && x < w.y)
    }

    fn auftreten(&mut self, ort: Vector2, breit: f32) {
        if self.tritte.len() >= HOECHSTENS {
            self.tritte.remove(0);
        }
        self.tritte.push(Tritt { ort, breit, alter: 0.0 });
        self.base_mut().queue_redraw();
    }

    #[func]
    fn anzahl(&self) -> i32 {
        self.tritte.len() as i32
    }

    /// Liegen hier (x) schon Tritte, die älter sind als so viele Sekunden?
    #[func]
    pub fn alte_bei(&self, x: f32, alter: f32) -> bool {
        self.tritte.iter().any(|t| t.breit == 4.0 && t.alter > alter && (t.ort.x - x).abs() < 30.0)
    }
}
