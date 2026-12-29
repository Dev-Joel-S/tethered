//! Eine Ente auf dem flachen Wasser. Sie paddelt hin und her und putzt sich, und davon gibt es Wellen. Mehr weiß sie
//! nicht über den Stein neben ihr.

use godot::prelude::*;

use crate::figuren::brocken::Brocken;
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::gebiete::wasser::Wasser;
use crate::hilfe::{self, hin_zu, vorzeichen, zufall};
use crate::spiel::klang;

const TEMPO: f32 = 13.0;
/// So nah muss er sein, damit ihre Wellen zählen.
const GESEHEN: f32 = 340.0;
const SCHEU: f32 = 58.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Ente {
    /// Zwischen diesen Stellen (x) schwimmt sie.
    #[export]
    pub wo: Vector2,

    #[var]
    pub fliegt: bool,
    #[init(val = 1.0)]
    blick: f32,
    tempo: Vector2,
    seit: f32,
    #[init(val = 4.0)]
    putzt_in: f32,
    putzt: f32,
    letzter_ring: f32,
    platz: Vector2,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Ente {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.koerper.bind_mut().set_blattname("ente".into());
        self.koerper.bind_mut().zeige("schwimmen", 1.0);
        self.platz = self.base().get_position();
        self.putzt_in = zufall(1.5, 6.0);
        self.base_mut().add_to_group("ente");
        self.base_mut().add_to_group("vogel");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        if self.fliegt {
            self.tempo.y = hin_zu(self.tempo.y, -74.0, 120.0 * delta);
            let weg = self.tempo * delta;
            self.base_mut().translate(weg);
            if self.seit > 6.0 {
                self.base_mut().hide();
                self.base_mut().set_physics_process(false);
            }
            return;
        }
        self.schwimmen(delta);
        let hier = self.base().get_global_position();
        let weg = self.hauptperson.get_global_position() - hier;
        if weg.x.abs() < SCHEU && weg.y.abs() < 60.0 {
            self.auffliegen(-vorzeichen(weg.x));
            return;
        }
        // Erst wenn das Maul schon offen ist, merkt sie es.
        let alle = self.base().get_tree().get_nodes_in_group("brocken");
        let nah = alle
            .iter_shared()
            .filter_map(|b| b.try_cast::<Brocken>().ok())
            .find(|b| (b.get_global_position().x - hier.x).abs() < 84.0 && b.bind().was_es_tut() == "Reisst");
        if let Some(b) = nah
            && self.seit > 0.4
        {
            self.auffliegen(vorzeichen(hier.x - b.get_global_position().x));
        }
    }
}

#[godot_api]
impl Ente {
    fn schwimmen(&mut self, delta: f32) {
        let x = self.base().get_global_position().x;
        self.putzt_in -= delta;
        self.putzt = (self.putzt - delta).max(0.0);
        if self.putzt_in < 0.0 {
            (self.putzt_in, self.putzt) = (zufall(4.0, 8.0), 1.5);
        }
        if (x < self.wo.x && self.blick < 0.0) || (x > self.wo.y && self.blick > 0.0) {
            self.blick = -self.blick;
        }
        let blick = self.blick;
        self.koerper.set_flip_h(blick < 0.0);
        let putzt = self.putzt > 0.0;
        if putzt {
            // Sie schüttelt sich, das macht die größten Wellen.
            let wackelt = ((self.putzt * 26.0).sin() * 1.2).round();
            self.koerper.set_position(Vector2::new(wackelt, 0.0));
            if (self.putzt * 5.0) as i32 != ((self.putzt + delta) * 5.0) as i32 {
                self.welle(x, 1.0);
                klang::spiele_bei(&self.to_gd().upcast(), "waten", -22.0, 300.0, 0.2);
            }
        } else {
            self.koerper.set_position(Vector2::ZERO);
            self.base_mut().translate(Vector2::new(blick * TEMPO * delta, 0.0));
            if (x - self.letzter_ring).abs() > 9.0 {
                self.letzter_ring = x;
                self.welle(x, 0.16);
            }
        }
    }

    fn welle(&self, x: f32, staerke: f32) {
        // Was sie bei den Tieren anrichtet, soll er sehen können. Ist er weit weg, passiert es noch nicht.
        if (self.hauptperson.get_global_position().x - x).abs() > GESEHEN {
            return;
        }
        for w in self.base().get_tree().get_nodes_in_group("wasser").iter_shared() {
            if let Ok(mut w) = w.try_cast::<Wasser>() {
                w.bind_mut().kraeuseln(x, staerke);
            }
        }
    }

    #[func]
    pub fn auffliegen(&mut self, richtung: f32) {
        if self.fliegt {
            return;
        }
        (self.fliegt, self.seit) = (true, 0.0);
        self.tempo = Vector2::new(richtung * 96.0, -30.0);
        self.koerper.set_position(Vector2::ZERO);
        self.koerper.set_flip_h(richtung < 0.0);
        self.koerper.bind_mut().zeige("fliegen", 1.0);
        let ich = self.to_gd().upcast();
        klang::spiele_bei(&ich, "fluegel", -8.0, 420.0, 0.1);
        klang::spiele_bei(&ich, "ente", -9.0, 420.0, 0.08);
    }

    /// Am nächsten Tag schwimmt sie wieder da.
    #[func]
    pub fn neuer_tag(&mut self) {
        self.fliegt = false;
        self.seit = 0.0;
        let platz = self.platz;
        let mut ich = self.base_mut();
        ich.set_position(platz);
        ich.reset_physics_interpolation();
        ich.set_physics_process(true);
        ich.show();
        drop(ich);
        self.koerper.bind_mut().zeige("schwimmen", 1.0);
    }
}
