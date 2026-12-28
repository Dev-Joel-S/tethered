//! Eine Stelle im Wald, an der ihn etwas aufhält. Zu sehen ist nichts, nur in den Kronen über ihm rauscht es, und Laub
//! fällt. Stemmt er sich eine Weile dagegen, kommt er mit einem Ruck frei.

use godot::classes::Input;
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, zufall};
use crate::kamera::Kamera;
use crate::spiel::bild::raste;
use crate::spiel::klang;

struct Laubblatt {
    ort: Vector2,
    v: f32,
    takt: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Zerren {
    /// So viele Sekunden muss er dagegen anlaufen.
    #[export]
    #[init(val = 1.1)]
    pub halt: f32,
    #[export]
    #[init(val = Color::from_rgb(0.42, 0.45, 0.4))]
    pub laubfarbe: Color,

    druck: f32,
    zieht: bool,
    vorbei: bool,
    knarrt: f32,
    laub: Vec<Laubblatt>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Zerren {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.laub_faellt(delta);
        if self.vorbei {
            return;
        }
        let x = self.base().to_local(self.hauptperson.get_global_position()).x;
        let frei = self.hauptperson.bind().zustand == Zustand::Frei && self.hauptperson.bind().steuerbar;
        if !self.zieht {
            if frei && (0.0..30.0).contains(&x) && self.hauptperson.is_on_floor() {
                self.zieht = true;
                klang::spiele("ast_knarren", -13.0, 0.8, 0.05);
                self.rauschen(9);
            }
            return;
        }
        if x < -34.0 {
            // Er ist zurückgegangen, dann lässt es nach. Beim nächsten Mal ist es wieder da.
            self.zieht = false;
            self.hauptperson.bind_mut().gebremst = 1.0;
            return;
        }
        let rechts = Input::singleton().get_axis("links", "rechts") > 0.2;
        // Vorwärts kommt er kaum noch, zurück geht es leicht.
        let weit = (x / 26.0).clamp(0.0, 1.0);
        self.hauptperson.bind_mut().gebremst = if rechts { 0.3 * (1.0 - weit) } else { 1.0 };
        if !rechts || !frei {
            self.druck = (self.druck - delta * 0.5).max(0.0);
            return;
        }
        self.druck += delta;
        self.knarrt -= delta;
        if self.knarrt < 0.0 {
            self.knarrt = zufall(0.3, 0.5);
            klang::spiele("ast_knarren", -17.0 + 5.0 * self.druck / self.halt, 0.9 + 0.3 * self.druck, 0.06);
            self.rauschen(3);
        }
        if self.druck > self.halt {
            self.losreissen();
        }
    }

    fn draw(&mut self) {
        let farbe = self.laubfarbe;
        let blaetter: Vec<Vector2> = self.laub.iter().map(|b| b.ort).collect();
        for ort in blaetter {
            self.base_mut().draw_rect(Rect2::new(raste(ort), Vector2::new(2.0, 1.0)), farbe);
        }
    }
}

#[godot_api]
impl Zerren {
    fn losreissen(&mut self) {
        self.vorbei = true;
        let mut hauptperson = self.hauptperson.clone();
        hauptperson.bind_mut().gebremst = 1.0;
        hauptperson.set_velocity(Vector2::new(96.0, -40.0));
        klang::spiele("holz_splittern", -14.0, 1.4, 0.05);
        klang::spiele("fluegel", -20.0, 0.6, 0.0);
        self.rauschen(22);
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        if let Some(mut kamera) = kamera.and_then(|k| k.try_cast::<Kamera>().ok()) {
            kamera.bind_mut().wackeln(1.6, 0.25);
        }
    }

    /// Laub löst sich über ihm, dort oben, wo man nichts mehr sieht.
    fn rauschen(&mut self, wie_viele: usize) {
        let x = self.base().to_local(self.hauptperson.get_global_position()).x;
        for _ in 0..wie_viele {
            self.laub.push(Laubblatt {
                ort: Vector2::new(x + zufall(-34.0, 34.0), zufall(-215.0, -165.0)),
                v: zufall(26.0, 52.0),
                takt: zufall(0.0, 6.0),
            });
        }
    }

    fn laub_faellt(&mut self, delta: f32) {
        if self.laub.is_empty() {
            return;
        }
        for b in &mut self.laub {
            b.takt += delta * 3.4;
            b.ort += Vector2::new(b.takt.sin() * 16.0, b.v) * delta;
        }
        self.laub.retain(|b| b.ort.y < 2.0);
        self.base_mut().queue_redraw();
    }
}
