//! Eine Familie Murmeltiere vor ihrem Bau. Kommt er näher, pfeift eins, und alle sind weg. Wartet er ruhig, kommen sie
//! wieder, jedes Mal ein bisschen früher und ein bisschen näher. Fällt der Schatten des großen Vogels auf den Hang,
//! pfeifen sie auch, noch bevor er etwas davon merkt.

use godot::classes::Node2D;
use godot::prelude::*;

use crate::figuren::grosser_vogel::GrosserVogel;
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, zufall};
use crate::spiel::{klang, spielstand};

/// Näher lassen sie ihn beim ersten Mal nicht, und nach vielen ruhigen Malen kaum noch.
const SCHEU: f32 = 120.0;
const ZAHM: f32 = 34.0;

struct Tier {
    koerper: Gd<Koerper>,
    weg: bool,
    /// So lange noch, bis es wieder herausschaut.
    pause: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Murmeltiere {
    /// Wo sie sitzen, vom Ursprung aus.
    #[export]
    pub plaetze: PackedVector2Array,

    #[var]
    #[init(val = SCHEU)]
    pub scheu: f32,
    tiere: Vec<Tier>,
    ruhig: f32,
    vogel: Option<Gd<GrosserVogel>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Murmeltiere {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        for (i, ort) in self.plaetze.to_vec().into_iter().enumerate() {
            let mut k = Koerper::new_alloc();
            k.bind_mut().set_blattname("murmeltier".into());
            k.set_position(ort);
            k.set_flip_h(i % 2 == 1);
            self.base_mut().add_child(&k);
            k.bind_mut().zeige("stehen", zufall(0.7, 1.1));
            self.tiere.push(Tier { koerper: k, weg: false, pause: 0.0 });
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.vogel.is_none() {
            let v = self.base().get_tree().get_first_node_in_group("grosser_vogel");
            self.vogel = v.and_then(|v| v.try_cast().ok());
        }
        let hier = self.base().get_global_position();
        let er = self.hauptperson.get_global_position();
        if (er.x - hier.x).abs() > 520.0 {
            return;
        }
        let leise = {
            let h = self.hauptperson.bind();
            if h.geduckt { 0.5 } else { 1.0 }
        } * if self.hauptperson.get_velocity().length() > 90.0 { 1.4 } else { 1.0 };
        let steht = self.hauptperson.get_velocity().length() < 8.0;
        let schatten = self.vogel.as_ref().is_some_and(|v| v.bind().sucht());
        let scheu = self.scheu * leise;
        let mut pfeift = None;
        for t in &mut self.tiere {
            let weg = (t.koerper.get_global_position() - er).length();
            let erschrickt = schatten || weg < scheu;
            if t.weg {
                t.pause = if erschrickt && !steht { zufall(1.2, 3.4) } else { t.pause - delta };
                if t.pause < 0.0 && !schatten && (weg > scheu * 0.6 || steht) {
                    t.weg = false;
                    t.koerper.bind_mut().zeige("stehen", zufall(0.7, 1.1));
                    t.koerper.show();
                }
            } else if erschrickt && (!steht || schatten) {
                t.weg = true;
                t.pause = zufall(1.6, 4.2);
                t.koerper.bind_mut().spiele_neu("weg", 1.0);
                pfeift = Some(t.koerper.clone());
            }
        }
        let oben = self.tiere.iter().filter(|t| !t.weg).count();
        // Sitzt er ruhig in ihrer Nähe, gewöhnen sie sich an ihn.
        if steht && oben > 0 && (er - hier).length() < 170.0 {
            self.ruhig += delta;
            self.scheu = (self.scheu - 9.0 * delta).max(ZAHM);
            if self.ruhig > 7.0 && self.ruhig - delta <= 7.0 {
                spielstand::geschafft(&self.to_gd().upcast());
            }
        }
        if let Some(k) = pfeift {
            klang::spiele_bei(&k.upcast(), "murmeltier", -12.0, 520.0, 0.08);
        }
    }
}

#[godot_api]
impl Murmeltiere {
    #[func]
    fn wie_viele_da(&self) -> i32 {
        self.tiere.iter().filter(|t| !t.weg).count() as i32
    }
}
