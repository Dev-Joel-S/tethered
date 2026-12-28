//! Ein Stück Straße, das mehrmals hintereinander kommt. Was er in einer Straße tut, ist in der nächsten schon passiert:
//! Die Dose liegt, wo er sie hingeworfen hat, und der Käfig ist offen, wenn er ihn aufgemacht hat.
//!
//! Zwei gleiche Stellen sind immer weiter auseinander, als das Bild breit ist.

use godot::classes::{Input, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::kaefigvogel::Kaefigvogel;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe;
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schleife {
    /// Eine Straße ist so lang.
    #[export]
    #[init(val = 560.0)]
    pub laenge: f32,
    #[export]
    #[init(val = 3)]
    pub anzahl: i32,
    /// Hier (von hier aus) beginnt die erste, mitten im Torhaus.
    #[export]
    #[init(val = 55.0)]
    pub anfang: f32,
    #[export]
    pub dose: NodePath,
    /// Ecke des Käfigs in der ersten Straße.
    #[export]
    pub kaefig: Vector2,
    #[export]
    pub kaefigbild: Option<Gd<Texture2D>>,
    #[export]
    pub vogelbild: Option<Gd<Texture2D>>,

    /// In welcher Straße er den Käfig aufgemacht hat. -1 heißt, der Käfig ist zu.
    #[var]
    #[init(val = -1)]
    pub offen_seit: i32,
    ding: Option<Gd<Wurfding>>,
    kaefige: Vec<(Gd<Sprite2D>, Gd<Kaefigvogel>)>,
    dosen: Vec<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schleife {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().set_physics_process_priority(25);
        let (Some(kaefigbild), Some(vogelbild)) = (self.kaefigbild.clone(), self.vogelbild.clone()) else {
            return;
        };
        for i in 0..self.anzahl {
            let ort = self.kaefig + Vector2::new(i as f32 * self.laenge, 0.0);
            let mut vogel = Kaefigvogel::new_alloc();
            vogel.set_texture(&vogelbild);
            vogel.set_position(ort + Vector2::new(11.0, 25.0));
            self.base_mut().add_child(&vogel);
            let mut bild = Sprite2D::new_alloc();
            bild.set_texture(&kaefigbild);
            bild.set_hframes(2);
            bild.set_centered(false);
            bild.set_position(ort);
            self.base_mut().add_child(&bild);
            self.kaefige.push((bild, vogel));
        }
        self.ding = self.base().try_get_node_as::<Wurfding>(&self.dose);
        if let Some(textur) = self.ding.as_ref().and_then(|d| d.bind().textur.clone()) {
            for _ in 0..self.anzahl {
                let mut bild = Sprite2D::new_alloc();
                bild.set_texture(&textur);
                bild.set_z_index(8);
                self.base_mut().add_child(&bild);
                self.dosen.push(bild);
            }
        }
    }

    fn physics_process(&mut self, _delta: f64) {
        self.dose_nachziehen();
        let griff = {
            let hauptperson = self.hauptperson.bind();
            hauptperson.steuerbar
                && hauptperson.zustand == Zustand::Frei
                && !hauptperson.haende_voll
                && Input::singleton().is_action_just_pressed("hochziehen")
        };
        if griff && self.offen_seit < 0 {
            let ort = self.hauptperson.get_global_position() - self.base().get_global_position();
            let raum = self.raum(ort.x);
            let weg = ort.x - (self.kaefig.x + 11.0 + raum as f32 * self.laenge);
            if weg.abs() < 13.0 && ort.y.abs() < 24.0 && (0..self.anzahl).contains(&raum) {
                self.aufmachen(raum);
            }
        }
    }
}

#[godot_api]
impl Schleife {
    /// Die wievielte Straße ist das? -1 ist davor.
    #[func]
    pub fn raum(&self, x: f32) -> i32 {
        ((x - self.anfang) / self.laenge).floor() as i32
    }

    /// Sitzt in dieser Straße ein Vogel im Käfig?
    #[func]
    pub fn vogel_da(&self, raum: i32) -> bool {
        self.offen_seit < 0 || raum < self.offen_seit + 2
    }

    fn aufmachen(&mut self, raum: i32) {
        self.offen_seit = raum;
        spielstand::spielstand().bind_mut().vogel_frei = true;
        klang::spiele("klappe", -15.0, 1.5, 0.0);
        for (i, (bild, vogel)) in self.kaefige.iter_mut().enumerate() {
            bild.set_frame(1);
            if i as i32 == raum {
                vogel.bind_mut().bemerkt_die_tuer();
            }
        }
        for i in 0..self.anzahl {
            let da = self.vogel_da(i);
            let vogel = &mut self.kaefige[i as usize].1;
            vogel.set_visible(da);
            vogel.set_physics_process(da);
        }
    }

    /// Die Dose gibt es nur einmal. In den anderen Straßen liegt ihr Bild an derselben Stelle.
    fn dose_nachziehen(&mut self) {
        let Some(mut dose) = hilfe::lebt(&self.ding) else {
            return;
        };
        let hier = self.base().get_global_position();
        let mut ort = dose.get_global_position();
        let raum = self.raum(ort.x - hier.x);
        let drin = (0..self.anzahl).contains(&raum) && !dose.bind().getragen();
        let mut echt = raum;
        if drin && !dose.bind().fliegt() {
            let hauptperson = self.raum(self.hauptperson.get_global_position().x - hier.x).clamp(0, self.anzahl - 1);
            ort.x += (hauptperson - raum) as f32 * self.laenge;
            dose.set_global_position(ort);
            echt = hauptperson;
        }
        let drehung = dose.bind().drehung();
        for (i, bild) in self.dosen.iter_mut().enumerate() {
            let i = i as i32;
            bild.set_visible(drin && i != echt);
            bild.set_global_position(ort + Vector2::new((i - echt) as f32 * self.laenge, 0.0));
            bild.set_rotation(drehung);
        }
    }
}
