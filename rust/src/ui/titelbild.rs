//! Was hinter dem Menü am Anfang zu sehen ist: der Wald im Nebel, der Titel, und er steht da und wartet.

use godot::classes::{CanvasLayer, ICanvasLayer, Sprite2D};
use godot::prelude::*;

use crate::faden::Faden;
use crate::figuren::koerper::Koerper;
use crate::hilfe::lade_szene;
use crate::spiel::klang;
use crate::ui::schriftzug;

const OBEN: f32 = 46.0;
const HELL: Color = Color::from_rgb(0.92, 0.94, 0.93);

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Titelbild {
    zeit: f32,
    #[init(node = "Titel")]
    titel: OnReady<Gd<Node2D>>,
    #[init(node = "Er")]
    er: OnReady<Gd<Koerper>>,

    base: Base<CanvasLayer>,
}

#[godot_api]
impl ICanvasLayer for Titelbild {
    fn ready(&mut self) {
        klang::umgebung("wind_schleife", 3.0, -10.0);
        klang::musik("", 0.0, 0.0);
        schriftzug::baue(&self.titel, OBEN, HELL, None);
        // Von hinten, er schaut in den Wald.
        self.er.stop();
        self.er.set_animation("hinsetzen");
        self.er.set_frame(0);
        let mut f = lade_szene("res://faden/faden.tscn").cast::<Faden>();
        {
            let mut faden = f.bind_mut();
            faden.set_laenge(250.0);
            faden.spannung = 0.12;
            faden.verblassen_ab = 0.8;
        }
        let kopf = self.er.bind().kopf_bei("hinsetzen", 0, false);
        f.set_position(kopf);
        self.er.add_child(&f);
    }

    /// Die Bäume ziehen ganz langsam vorbei, die nahen etwas schneller.
    fn physics_process(&mut self, delta: f64) {
        self.zeit += delta as f32;
        for (name, tempo) in [("Fern", 1.2), ("Mitte", 2.4)] {
            let mut baeume = self.base().get_node_as::<Sprite2D>(name);
            let breit = baeume.get_texture().map_or(1.0, |t| t.get_width() as f32);
            let mut teil = baeume.get_region_rect();
            teil.position.x = (self.zeit * tempo).rem_euclid(breit);
            baeume.set_region_rect(teil);
        }
    }
}
