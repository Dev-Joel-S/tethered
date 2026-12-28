//! Das verfallene Viertel. Alles sieht aus, als wären die Leute mitten in etwas verschwunden.
//! Am Rand reißt der Nebel auf, und in der Ferne steht die Stadt.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::vogel::Vogel;
use crate::gebiete::ebene::Ebene;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::nebel::Nebel;
use crate::hilfe::sanft;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Verfall {
    /// Zwischen diesen Stellen (x) reißt der Nebel auf und schließt sich wieder.
    #[export]
    #[init(val = Vector2::new(2830.0, 2960.0))]
    pub aussicht_auf: Vector2,
    #[export]
    #[init(val = Vector2::new(3300.0, 3470.0))]
    pub aussicht_zu: Vector2,
    /// Bis hierher (x) bleibt der Boden (y) im Bild, damit er von den Dächern aus die Hunde sieht.
    #[export]
    pub strasse: Vector2,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Figuren/Kraehe")]
    kraehe: OnReady<Gd<Vogel>>,
    #[init(node = "../Hintergrund/Lichter")]
    lichter: OnReady<Gd<Ebene>>,
    #[init(node = "../Hintergrund/Fern")]
    fern: OnReady<Gd<Ebene>>,
    #[init(node = "../Hintergrund/Mitte")]
    mitte: OnReady<Gd<Ebene>>,
    #[init(node = "../Hintergrund/NebelFern")]
    nebel_fern: OnReady<Gd<Nebel>>,
    #[init(node = "../Hintergrund/NebelMitte")]
    nebel_mitte: OnReady<Gd<Nebel>>,
    dichte: Vector2,
    geschaut: bool,

    base: Base<Node>,
}

#[godot_api]
impl INode for Verfall {
    fn ready(&mut self) {
        self.dichte = Vector2::new(self.nebel_fern.bind().dichte, self.nebel_mitte.bind().dichte);
        self.gebiet.signals().bereit().connect_other(&*self, |ich: &mut Self| {
            let mut kamera = ich.gebiet.bind().kamera.clone();
            kamera.bind_mut().strasse = ich.strasse;
        });
        self.gebiet.signals().bereit().connect_other(&*self, Self::aussicht);
        self.kraehe.signals().aufgeflogen().connect_other(&*self, |ich: &mut Self| {
            let mut kamera = ich.gebiet.bind().kamera.clone();
            kamera.bind_mut().schaue_zurueck(2.4);
        });
    }

    fn physics_process(&mut self, _delta: f64) {
        if self.kraehe.is_instance_valid() && !self.kraehe.bind().fliegt {
            let gebiet = self.gebiet.bind();
            let ort = self.kraehe.get_global_position();
            let weg = ort.x - gebiet.hauptperson.get_global_position().x;
            if weg < 260.0 && weg > 0.0 {
                let mut kamera = gebiet.kamera.clone();
                kamera.bind_mut().schaue_auf(ort + Vector2::new(0.0, -34.0), 0.4, 1.8);
            }
        }
        self.aussicht();
    }
}

#[godot_api]
impl Verfall {
    fn aussicht(&mut self) {
        let (hauptperson, mut kamera) = {
            let gebiet = self.gebiet.bind();
            (gebiet.hauptperson.get_global_position(), gebiet.kamera.clone())
        };
        let (auf, zu) = (self.aussicht_auf, self.aussicht_zu);
        let a = sanft(auf.x, auf.y, hauptperson.x) * (1.0 - sanft(zu.x, zu.y, hauptperson.x));
        deckung(&mut self.lichter, a);
        deckung(&mut self.fern, 1.0 - 0.55 * a);
        deckung(&mut self.mitte, 1.0 - 0.9 * a);
        self.nebel_fern.bind_mut().dichte = self.dichte.x * (1.0 - 0.6 * a);
        self.nebel_mitte.bind_mut().dichte = self.dichte.y * (1.0 - 0.7 * a);
        // Einmal geht der Blick mit hinaus.
        if !self.geschaut && hauptperson.x > auf.y - 30.0 {
            self.geschaut = true;
            kamera.bind_mut().schaue_auf(hauptperson + Vector2::new(190.0, -78.0), 0.55, 2.6);
        } else if self.geschaut && hauptperson.x > zu.x - 60.0 {
            kamera.bind_mut().schaue_zurueck(2.2);
        }
    }
}

fn deckung(ebene: &mut Gd<Ebene>, a: f32) {
    let mut ton = ebene.get_modulate();
    ton.a = a;
    ebene.set_modulate(ton);
}
