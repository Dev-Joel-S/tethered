//! Krähe oder Taube. Sitzt, pickt und fliegt auf, wenn die Hauptperson zu nah kommt.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::figuren::spielkatze::naeherer;
use crate::hilfe::{self, hin_zu, vorzeichen, zufall, zufallszahl};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Vogel {
    #[export]
    #[init(val = "kraehe".into())]
    pub blattname: GString,
    #[export]
    #[init(val = 62.0)]
    pub scheu: f32,
    #[export]
    #[init(val = true)]
    pub pickt: bool,
    #[export]
    pub spiegeln: bool,
    #[export]
    pub ruft: bool,
    #[export]
    #[init(val = 95.0)]
    pub flugtempo: f32,

    #[var]
    pub fliegt: bool,
    /// Kommt nach einer Weile zurück, wenn es gerade niemand sieht.
    #[export]
    pub kehrt_wieder: bool,
    platz: Vector2,
    weg_seit: f32,

    tempo: Vector2,
    zeit: f32,
    #[init(val = 2.0)]
    bis: f32,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Vogel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let (blattname, spiegeln) = (self.blattname.clone(), self.spiegeln);
        self.koerper.bind_mut().set_blattname(blattname);
        self.koerper.set_flip_h(spiegeln);
        self.koerper.set_frame(zufallszahl(3) as i32);
        self.bis = zufall(0.5, 3.0);
        self.platz = self.base().get_position();
        self.base_mut().add_to_group("vogel");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        if self.fliegt {
            self.tempo.y = hin_zu(self.tempo.y, -self.flugtempo, 150.0 * delta);
            let seitlich = vorzeichen(self.tempo.x) * self.flugtempo * 1.25;
            self.tempo.x = hin_zu(self.tempo.x, seitlich, 120.0 * delta);
            let weg = self.tempo * delta;
            self.base_mut().translate(weg);
            if self.zeit > 5.0 {
                if self.kehrt_wieder {
                    self.wiederkommen(delta);
                } else {
                    self.base_mut().queue_free();
                }
            }
            return;
        }
        if self.zeit > self.bis {
            self.zeit = 0.0;
            self.bis = zufall(1.4, 4.0);
            let sitzt = self.koerper.bind().bewegung() == "sitzen";
            self.koerper.bind_mut().zeige(if self.pickt && sitzt { "picken" } else { "sitzen" }, 1.0);
        }
        let hier = self.base().get_global_position();
        let weg = naeherer(hier, self.hauptperson.get_global_position()) - hier;
        if weg.x.abs() < self.scheu && weg.y.abs() < 90.0 {
            self.auffliegen(-vorzeichen(weg.x));
        }
    }
}

#[godot_api]
impl Vogel {
    #[signal]
    pub fn aufgeflogen();

    fn wiederkommen(&mut self, delta: f32) {
        self.base_mut().hide();
        self.weg_seit += delta;
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        let gesehen = kamera.is_some_and(|k| (k.get_screen_center_position().x - self.platz.x).abs() < 270.0);
        if self.weg_seit > 45.0 && !gesehen {
            self.neuer_tag();
        }
    }

    /// Sitzt wieder da, als wäre nichts gewesen.
    #[func]
    pub fn neuer_tag(&mut self) {
        if !self.kehrt_wieder {
            return;
        }
        (self.fliegt, self.weg_seit, self.zeit) = (false, 0.0, 0.0);
        let platz = self.platz;
        let mut ich = self.base_mut();
        ich.set_position(platz);
        ich.reset_physics_interpolation();
        ich.show();
        drop(ich);
        self.koerper.bind_mut().zeige("sitzen", 1.0);
    }

    #[func]
    pub fn auffliegen(&mut self, richtung: f32) {
        if self.fliegt {
            return;
        }
        self.fliegt = true;
        self.zeit = 0.0;
        let richtung = if richtung == 0.0 { 1.0 } else { richtung };
        self.tempo = Vector2::new(richtung * 30.0, -46.0);
        self.koerper.set_flip_h(richtung < 0.0);
        self.koerper.bind_mut().zeige("fliegen", 1.0);
        let hoehe = if self.blattname == "kraehe" { 1.0 } else { 1.4 };
        klang::spiele("fluegel", -7.0, hoehe, 0.1);
        if self.ruft {
            let ruf = if self.blattname == "reiher" { "reiher" } else { "kraehe" };
            klang::spiele(ruf, -9.0, 1.0, 0.06);
        }
        self.signals().aufgeflogen().emit();
    }
}
