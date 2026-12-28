//! Ein großer Spiegel auf der Straße. Beim ersten Mal ist alles, wie es sein soll.

use std::collections::VecDeque;

use godot::classes::{CanvasItem, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::abbild::Abbild;
use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe;

/// So viele Bilder hängt das Spiegelbild hinterher, wenn es sich verspätet.
const VERZUG: usize = 32;
const TON: Color = Color::from_rgba(0.6, 0.72, 0.76, 0.85);
/// Der Spiegel steht ein Stück hinter ihm, alles darin ist etwas kleiner.
const MASS: f32 = 0.92;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Spiegelbild {
    #[default]
    Richtig,
    Verspaetet,
    /// Geht er weiter, bleibt es stehen und schaut ihm nach.
    Bleibt,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Spiegel {
    #[export]
    pub art: Spiegelbild,
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// Die Glasfläche, vom Fuß des Spiegels aus.
    #[export]
    #[init(val = Rect2::from_components(-13.0, -47.0, 26.0, 41.0))]
    pub glas: Rect2,

    /// Steht das Bild noch da, obwohl er weitergegangen ist?
    #[var]
    pub steht: bool,
    blickt_links: bool,
    seit: f32,
    zeit: f32,
    verlauf: VecDeque<Abbild>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Spiegel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        if let Some(textur) = self.textur.clone() {
            let mut bild = Sprite2D::new_alloc();
            bild.set_texture(&textur);
            bild.set_centered(false);
            bild.set_offset(Vector2::new(-(textur.get_width() as f32) / 2.0, -(textur.get_height() as f32)));
            bild.set_draw_behind_parent(true);
            self.base_mut().add_child(&bild);
        }
        self.base_mut().set_physics_process_priority(30);
    }

    fn physics_process(&mut self, delta: f64) {
        self.zeit += delta as f32;
        let weg = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        if weg.abs() > 320.0 {
            self.verlauf.clear();
            return;
        }
        let koerper = self.hauptperson.bind().koerper.clone();
        self.verlauf.extend(Abbild::von(&koerper));
        while self.verlauf.len() > VERZUG {
            self.verlauf.pop_front();
        }
        if self.art == Spiegelbild::Bleibt {
            if !self.steht && weg.abs() < 4.0 {
                self.steht = true;
                self.blickt_links = koerper.is_flipped_h();
            }
            // Erst nach einem Moment dreht es sich nach ihm um.
            let links = weg < 0.0;
            self.seit = if links != self.blickt_links && weg.abs() > 12.0 { self.seit + delta as f32 } else { 0.0 };
            if self.seit > 0.7 {
                self.blickt_links = links;
            }
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let hier = self.base().get_global_position();
        let glas = self.glas;
        let boden = glas.end().y + 1.0;
        let bild = if self.steht {
            let koerper = self.hauptperson.bind().koerper.clone();
            let bilder = koerper.get_sprite_frames();
            let nr = (self.zeit * 4.0) as i32;
            bilder.and_then(|b| Abbild::aus(&b, "stehen", nr, koerper.get_offset().y)).map(|mut a| {
                a.links = self.blickt_links;
                a.fuss = hier;
                a
            })
        } else if self.art == Spiegelbild::Verspaetet {
            self.verlauf.front().cloned()
        } else {
            self.verlauf.back().cloned()
        };
        let Some(bild) = bild else {
            return;
        };
        let fuss = Vector2::new((bild.fuss.x - hier.x) * 0.9, boden + (bild.fuss.y - hier.y).min(0.0));
        let mut auf: Gd<CanvasItem> = self.to_gd().upcast();
        bild.zeichne(&mut auf, fuss, MASS, glas, TON);
    }
}
