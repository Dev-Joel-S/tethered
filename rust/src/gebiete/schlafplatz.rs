//! Ein Schlafplatz: etwas Weiches unter einem Dach und eine Tür, die zugeht. Mit E legt er sich hin, und es ist der
//! nächste Morgen. Der Ursprung ist die Stelle am Boden, an der er liegt. Was dann passiert, steht in tageslauf.rs.

use godot::classes::tween::TransitionType;
use godot::classes::{Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::moebel::Wohnung;
use crate::hilfe;
use crate::spiel::klang;

/// Zu verdeckt sie ihn, offen läuft er an ihr vorbei.
const VORN: i32 = 12;
const HINTEN: i32 = -3;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schlafplatz {
    /// So weit daneben kann er sich noch hinlegen.
    #[export]
    #[init(val = 34.0)]
    pub breite: f32,
    /// So hoch liegt er.
    #[export]
    #[init(val = 6.0)]
    pub polster: f32,
    /// Wo die Tür hängt, wenn sie offen und wenn sie zu ist (x, vom Ursprung aus).
    #[export]
    pub tuer_offen: f32,
    #[export]
    pub tuer_zu: f32,

    /// Er steht in einem Haus. Solange das zu ist, kommt er nicht heran.
    #[export]
    pub im_haus: bool,

    #[init(node = "Tuer")]
    tuer: OnReady<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schlafplatz {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("schlafplatz");
        self.stelle_tuer(false);
    }

    fn physics_process(&mut self, _delta: f64) {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if weg.x.abs() > self.breite || weg.y.abs() > 12.0 {
            return;
        }
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar
                && !er.haende_voll
                && !er.geduckt
                && er.zustand == Zustand::Frei
                && self.hauptperson.is_on_floor()
        };
        if kann && Input::singleton().is_action_just_pressed("hochziehen") && (!self.im_haus || self.haus_offen()) {
            let ich = self.to_gd();
            self.signals().gewaehlt().emit(&ich);
        }
    }
}

#[godot_api]
impl Schlafplatz {
    fn haus_offen(&self) -> bool {
        let haus = self.base().get_tree().get_first_node_in_group("wohnung");
        haus.and_then(|w| w.try_cast::<Wohnung>().ok()).is_some_and(|w| w.bind().ganz_offen())
    }

    /// Er will sich hier hinlegen.
    #[signal]
    pub fn gewaehlt(platz: Gd<Schlafplatz>);

    /// Dort liegt er.
    pub fn bett(&self) -> Vector2 {
        self.base().get_global_position() - Vector2::new(0.0, self.polster)
    }

    /// Statt einer Tür liegt hier nur eine Decke am Fußende, die er hochzieht.
    fn ist_decke(&self) -> bool {
        self.tuer.get_texture().is_some_and(|t| t.get_height() < 16)
    }

    fn hinten(&self) -> i32 {
        if self.ist_decke() { 0 } else { HINTEN }
    }

    pub fn stelle_tuer(&mut self, zu: bool) {
        let x = if zu { self.tuer_zu } else { self.tuer_offen };
        let mut ort = self.tuer.get_position();
        ort.x = x;
        self.tuer.set_position(ort);
        let hinten = self.hinten();
        self.tuer.set_z_index(if zu { VORN } else { hinten });
    }

    pub fn schiebe_tuer(&mut self, zu: bool, dauer: f64) {
        let x = if zu { self.tuer_zu } else { self.tuer_offen };
        let tuer = self.tuer.clone();
        let hinten = self.hinten();
        let mut t = self.base_mut().create_tween();
        self.tuer.set_z_index(VORN);
        t.tween_property(&tuer, "position:x", &x.to_variant(), dauer).set_trans(TransitionType::SINE);
        if !zu {
            t.tween_property(&tuer, "z_index", &hinten.to_variant(), 0.0);
        }
        // Eine Decke macht kein Geräusch wie eine Tür.
        if self.ist_decke() {
            klang::spiele("schilfrohr", -24.0, 0.7, 0.1);
        } else {
            klang::spiele(if zu { "tuer_zu" } else { "tuer_auf" }, -10.0, 0.85, 0.0);
        }
    }
}
