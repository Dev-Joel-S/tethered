//! Das alte Wasserwerk: drei Schächte, und nur in einem steht das Wasser hoch. Am ersten Rad wechselt es zwischen dem
//! ersten und dem zweiten, am zweiten zwischen dem zweiten und dem dritten. Er steigt mit dem Wasser hinauf.

use godot::classes::{Input, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::wasser::Wasser;
use crate::hilfe::{self, hin_zu, lerp, sanft};
use crate::spiel::{klang, spielstand};

/// So lange dreht er am Rad, und so lange läuft danach das Wasser.
const DREHT: f32 = 1.9;
const LAEUFT: f32 = 5.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Wasserwerk {
    #[export]
    pub schaechte: Array<NodePath>,
    /// Wie hoch das Wasser in jedem Schacht steht, wenn er voll ist, und wenn nicht (y in der Welt).
    #[export]
    pub voll: PackedFloat32Array,
    #[export]
    pub leer: PackedFloat32Array,
    /// Wo die beiden Räder hängen (Welt).
    #[export]
    pub raeder: PackedVector2Array,
    #[export]
    pub bild_rad: Option<Gd<Texture2D>>,
    #[export]
    pub bild_fuss: Option<Gd<Texture2D>>,

    /// Welcher Schacht gerade voll ist.
    #[var]
    pub welcher: i32,
    dreht: Option<usize>,
    seit: f32,
    winkel: [f32; 2],
    /// Wie voll jeder Schacht wirklich schon ist.
    stand: [f32; 3],
    rauscht: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Wasserwerk {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let gemerkt = spielstand::gemerkt(&self.to_gd().upcast()).and_then(|w| w.try_to::<i32>().ok());
        self.welcher = gemerkt.unwrap_or(0);
        self.stand = std::array::from_fn(|i| (i as i32 == self.welcher) as i32 as f32);
        self.base_mut().call_deferred("anwenden", &[]);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let er = self.hauptperson.get_global_position();
        if self.raeder.is_empty() || (er.x - self.raeder[0].x).abs() > 900.0 {
            return;
        }
        self.am_rad(er, delta);
        let mut laeuft = false;
        for i in 0..3 {
            let ziel = (i as i32 == self.welcher) as i32 as f32;
            if self.stand[i] != ziel {
                self.stand[i] = hin_zu(self.stand[i], ziel, delta / LAEUFT);
                laeuft = true;
            }
        }
        if laeuft {
            self.anwenden();
            self.rauscht -= delta;
            if self.rauscht < 0.0 {
                self.rauscht = 1.6;
                klang::spiele("schacht_laeuft", -9.0, 1.0, 0.05);
            }
        } else {
            self.rauscht = 0.0;
        }
    }

    fn draw(&mut self) {
        let (Some(rad), Some(fuss)) = (self.bild_rad.clone(), self.bild_fuss.clone()) else {
            return;
        };
        let hier = self.base().get_global_position();
        let halb = rad.get_size() / 2.0;
        for (i, ort) in self.raeder.to_vec().into_iter().enumerate() {
            let ort = ort - hier;
            let winkel = self.winkel[i.min(1)];
            let mut ich = self.base_mut();
            ich.draw_texture(&fuss, ort - Vector2::new((fuss.get_width() / 2) as f32, 12.0));
            ich.draw_set_transform_ex(ort).rotation(winkel).done();
            ich.draw_texture(&rad, -halb.floor());
            ich.draw_set_transform(Vector2::ZERO);
        }
    }
}

#[godot_api]
impl Wasserwerk {
    #[signal]
    pub fn gedreht();

    /// An welchem Rad steht er?
    fn vor(&self, er: Vector2) -> Option<usize> {
        self.raeder.as_slice().iter().position(|r| (r.x - er.x).abs() < 17.0 && er.y - r.y > 6.0 && er.y - r.y < 48.0)
    }

    fn am_rad(&mut self, er: Vector2, delta: f32) {
        if let Some(i) = self.dreht {
            self.seit += delta;
            let t = (self.seit / DREHT).min(1.0);
            self.winkel[i.min(1)] += delta * 5.2 * sanft(0.0, 0.2, t) * (1.0 - 0.8 * sanft(0.8, 1.0, t));
            self.base_mut().queue_redraw();
            if t >= 1.0 {
                self.dreht = None;
                self.hauptperson.bind_mut().freigeben();
                self.umstellen(i as i32);
            }
            return;
        }
        let kann = {
            let h = self.hauptperson.bind();
            h.steuerbar && h.zustand == Zustand::Frei && !h.haende_voll && self.hauptperson.is_on_floor()
        };
        if !kann || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        if let Some(i) = self.vor(er) {
            self.dreht = Some(i);
            self.seit = 0.0;
            let seite = hilfe::vorzeichen(self.raeder[i].x - er.x + 0.01);
            let mut h = self.hauptperson.bind_mut();
            h.fuehren();
            h.blick = seite;
            h.greife("schieben", 0.0);
            drop(h);
            klang::spiele("rad_dreht", -6.0, 1.0, 0.03);
        }
    }

    /// Das Rad `i` verbindet den Schacht `i` mit dem nächsten.
    fn umstellen(&mut self, i: i32) {
        let neu = match self.welcher {
            w if w == i => i + 1,
            w if w == i + 1 => i,
            // In den beiden, die daran hängen, ist gerade nichts, was laufen könnte.
            _ => {
                klang::spiele("rohr", -12.0, 0.8, 0.05);
                return;
            }
        };
        self.welcher = neu;
        spielstand::merke(&self.to_gd().upcast(), neu);
        self.signals().gedreht().emit();
    }

    #[func]
    fn anwenden(&mut self) {
        for (i, pfad) in self.schaechte.iter_shared().enumerate().take(3) {
            if let Some(mut w) = self.base().try_get_node_as::<Wasser>(&pfad) {
                let y = lerp(self.leer[i], self.voll[i], sanft(0.0, 1.0, self.stand[i]));
                w.bind_mut().stelle(y.round());
            }
        }
    }

    /// So hoch steht es gerade, 0 bis 1.
    #[func]
    pub fn wie_voll(&self, schacht: i32) -> f32 {
        self.stand.get(schacht as usize).copied().unwrap_or(0.0)
    }
}
