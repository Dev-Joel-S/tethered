//! Ein kleiner Vogel. Bilder: sitzt, schaut sich um, duckt sich, Flügel oben, Flügel unten.

use godot::classes::{ISprite2D, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, wurf, zufall};
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Kaefigvogel {
    /// Ist nur da, wenn die Hauptperson ihm den Käfig aufgemacht hat.
    #[export]
    pub nur_frei: bool,
    /// Kommt ihm jemand zu nah, fliegt er dorthin, von seinem Platz aus gesehen.
    #[export]
    pub zuflucht: Vector2,

    heim: Vector2,
    ziel: Vector2,
    von: Vector2,
    flug: f32,
    fliegt: bool,
    /// Läuft gerade der Ausflug bis an die offene Tür und zurück?
    ausflug: f32,
    warten: f32,
    #[init(val = 3.0)]
    ruf: f32,
    huepft: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Kaefigvogel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.heim = self.base().get_position();
        self.ziel = self.heim;
        self.base_mut().set_hframes(5);
        if self.nur_frei && !spielstand::spielstand().bind().vogel_frei {
            self.base_mut().queue_free();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.fliegt {
            self.fliegen(delta);
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if self.zuflucht != Vector2::ZERO && self.ziel == self.heim && weg.x.abs() < 42.0 {
            self.von = self.heim;
            self.ziel = self.heim + self.zuflucht;
            self.flug = 0.0;
            self.fliegt = true;
            klang::spiele("fluegel", -17.0, 1.7, 0.05);
            return;
        }
        self.warten -= delta;
        self.huepft = (self.huepft - delta).max(0.0);
        if self.warten <= 0.0 {
            self.warten = zufall(0.5, 2.1);
            let bild = [0, 0, 1, 1, 2][hilfe::zufallszahl(5)];
            self.base_mut().set_frame(bild);
            if wurf() < 0.3 {
                self.huepft = 0.14;
            }
        }
        let mut ort = self.ziel;
        if self.ausflug > 0.0 {
            // Bis an die Öffnung, dort bleibt er sitzen und schaut hinaus. Dann hüpft er zurück.
            self.ausflug -= delta;
            let t = 4.2 - self.ausflug;
            ort.x += (hilfe::sanft(0.5, 0.75, t) - hilfe::sanft(3.6, 3.85, t)) * 6.0;
        }
        ort.y -= if self.huepft > 0.0 { 2.0 } else { 0.0 };
        self.base_mut().set_position(ort);
        self.ruf -= delta;
        if self.ruf <= 0.0 {
            self.ruf = zufall(4.0, 9.0);
            let hier = self.to_gd().upcast();
            klang::spiele_bei(&hier, "vogel", -17.0, 260.0, 0.06);
        }
    }
}

#[godot_api]
impl Kaefigvogel {
    /// Der Käfig geht auf.
    pub fn bemerkt_die_tuer(&mut self) {
        self.ausflug = 4.2;
        self.ruf = 1.1;
    }

    fn fliegen(&mut self, delta: f32) {
        self.flug = (self.flug + delta / 1.5).min(1.0);
        let t = self.flug;
        let mut ort = self.von.lerp(self.ziel, t * t * (3.0 - 2.0 * t));
        ort.y -= (t * std::f32::consts::PI).sin() * 12.0;
        let bild = if (t * 19.0).fract() < 0.5 { 3 } else { 4 };
        let links = self.ziel.x < self.von.x;
        let fertig = t >= 1.0;
        let mut ich = self.base_mut();
        ich.set_position(ort);
        ich.set_flip_h(links);
        ich.set_frame(if fertig { 0 } else { bild });
        drop(ich);
        self.fliegt = !fertig;
    }
}
