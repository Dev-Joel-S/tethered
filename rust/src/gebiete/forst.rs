//! Der Wald zwischen dem Fuß der Klippe und dem Viertel. Es regnet, und zum Ende hin hört es auf.

use godot::classes::{ColorRect, INode, Node, ShaderMaterial};
use godot::prelude::*;

use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::lagernacht::Lagernacht;
use crate::hilfe::sanft;
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Forst {
    /// Zwischen diesen Stellen (x) hört der Regen auf.
    #[export]
    #[init(val = Vector2::new(2700.0, 3400.0))]
    pub trocken: Vector2,
    #[export]
    #[init(val = 0.2)]
    pub regen_menge: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Regen/Flaeche")]
    regen: OnReady<Gd<ColorRect>>,
    hell: bool,
    #[init(val = 1.0)]
    nass: f32,

    base: Base<Node>,
}

#[godot_api]
impl INode for Forst {
    fn process(&mut self, _delta: f64) {
        let mitte = self.gebiet.bind().kamera.get_screen_center_position().x;
        // Wird es am Lager Nacht, hört der Regen auf.
        let nacht = self.gebiet.try_get_node_as::<Lagernacht>("Lagernacht").map_or(0.0, |n| n.bind().dunkel);
        self.nass = self.nass.min(1.0 - sanft(0.05, 0.6, nacht));
        let staerke = (1.0 - sanft(self.trocken.x, self.trocken.y, mitte)) * self.nass;
        self.regen.set_visible(staerke > 0.0);
        let hell = staerke < if self.hell { 0.5 } else { 0.25 };
        if hell != self.hell {
            self.hell = hell;
            klang::umgebung(
                if hell { "wald_schleife" } else { "waldregen_schleife" },
                5.0,
                if hell { -5.0 } else { -4.0 },
            );
        }
        if let Some(mut m) = self.regen.get_material().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            m.set_shader_parameter("staerke", &(staerke * self.regen_menge).to_variant());
            m.set_shader_parameter("schraeg", &(-0.16).to_variant());
            m.set_shader_parameter("kamera", &mitte.to_variant());
        }
    }
}
