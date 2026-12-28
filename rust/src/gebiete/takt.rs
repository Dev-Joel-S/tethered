//! Etwas, das im Takt gefährlich wird: ein loses Kabel, das in eine Pfütze schlägt, oder Dampf aus einem Rohr.
//! Vorher kündigt es sich an. Der Ursprung ist das Ende des Kabels oder das Loch im Rohr.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, zufall};
use crate::spiel::klang;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Art {
    #[default]
    Strom,
    Dampf,
}

/// So lange vorher knistert oder zischt es schon.
const ANKUENDIGUNG: f32 = 1.1;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Takt {
    #[export]
    pub art: Art,
    /// Wo es weh tut, vom Ursprung aus.
    #[export]
    #[init(val = Rect2::from_components(-40.0, 40.0, 80.0, 20.0))]
    pub bereich: Rect2,
    #[export]
    #[init(val = 0.7)]
    pub an: f32,
    #[export]
    #[init(val = 4.0)]
    pub aus: f32,
    #[export]
    pub versatz: f32,

    #[var]
    pub tot: bool,
    zeit: f32,
    gnade: f32,
    war_an: bool,
    war_gleich: bool,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Takt {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.zeit = self.versatz;
        self.base_mut().add_to_group("takt");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.tot {
            return;
        }
        self.zeit += delta;
        let an = self.gefaehrlich();
        let gleich = !an && self.bis_dahin() < ANKUENDIGUNG;
        let ich = self.to_gd().upcast();
        if gleich && !self.war_gleich {
            klang::spiele_bei(&ich, self.ton(false), -19.0, 330.0, 0.05);
        }
        if an && !self.war_an {
            klang::spiele_bei(&ich, self.ton(true), -8.0, 360.0, 0.06);
        }
        (self.war_an, self.war_gleich) = (an, gleich);
        self.gnade = if self.hauptperson.bind().zustand == Zustand::Frei { self.gnade - delta } else { 0.9 };
        if an && self.gnade <= 0.0 && self.trifft() {
            // Es wirft ihn dorthin zurück, wo er hergekommen ist.
            let blick = self.hauptperson.bind().blick;
            self.hauptperson.bind_mut().stossen(-blick, 120.0);
        }
        if an || gleich || self.zeit % 1.0 < 0.1 {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        if self.tot {
            return;
        }
        let an = self.gefaehrlich();
        let gleich = self.bis_dahin() < ANKUENDIGUNG;
        match self.art {
            Art::Strom => self.funken(an, gleich),
            Art::Dampf => self.dampf(an, gleich),
        }
    }
}

#[godot_api]
impl Takt {
    fn ton(&self, an: bool) -> &'static str {
        match (self.art, an) {
            (Art::Strom, true) => "funken",
            (Art::Strom, false) => "knistern",
            (Art::Dampf, true) => "dampf",
            (Art::Dampf, false) => "rohr",
        }
    }

    fn stelle(&self) -> f32 {
        self.zeit.rem_euclid(self.aus + self.an)
    }

    /// Ist es gerade an?
    #[func]
    pub fn gefaehrlich(&self) -> bool {
        !self.tot && self.stelle() >= self.aus
    }

    /// Sekunden, bis es das nächste Mal angeht. Während es an ist, zählt das nächste Mal danach.
    #[func]
    pub fn bis_dahin(&self) -> f32 {
        if self.tot {
            return 999.0;
        }
        let rest = self.aus - self.stelle();
        if rest > 0.0 { rest } else { rest + self.aus + self.an }
    }

    /// Von wo bis wo (x in der Welt).
    #[func]
    pub fn von_bis(&self) -> Vector2 {
        let x = self.base().get_global_position().x + self.bereich.position.x;
        Vector2::new(x, x + self.bereich.size.x)
    }

    #[func]
    pub fn abschalten(&mut self) {
        self.tot = true;
        self.base_mut().queue_redraw();
    }

    fn trifft(&self) -> bool {
        let fuesse = self.base().to_local(self.hauptperson.get_global_position());
        let hoch = if self.hauptperson.bind().geduckt { 16.0 } else { 28.0 };
        let koerper = Rect2::new(fuesse - Vector2::new(4.0, hoch), Vector2::new(8.0, hoch));
        self.bereich.intersects(koerper)
    }

    fn funken(&mut self, an: bool, gleich: bool) {
        let (hell, matt) = (Color::from_rgb(0.86, 0.95, 1.0), Color::from_rgba(0.55, 0.75, 0.95, 0.75));
        let unten = self.bereich.end().y - 1.0;
        let mitte = self.bereich.center().x;
        if an {
            for nr in 0..3 {
                let mut p = Vector2::ZERO;
                let ziel = Vector2::new(mitte + zufall(-0.35, 0.35) * self.bereich.size.x, unten);
                for i in 1..=6 {
                    let t = i as f32 / 6.0;
                    let q = Vector2::ZERO.lerp(ziel, t) + Vector2::new(zufall(-5.0, 5.0) * (1.0 - t), 0.0);
                    self.base_mut()
                        .draw_line_ex(p.round(), q.round(), if nr == 0 { hell } else { matt })
                        .width(1.0)
                        .done();
                    p = q;
                }
            }
            for _ in 0..16 {
                let x = self.bereich.position.x + zufall(0.0, 1.0) * self.bereich.size.x;
                let kasten = Rect2::from_components(
                    x.round(),
                    (unten - zufall(0.0, 7.0)).round(),
                    1.0,
                    zufall(1.0, 3.0).round(),
                );
                self.base_mut().draw_rect(kasten, hell);
            }
        } else if gleich {
            for _ in 0..4 {
                let o = Vector2::new(zufall(-5.0, 5.0), zufall(-2.0, 9.0)).round();
                self.base_mut().draw_rect(Rect2::new(o, Vector2::ONE), hell);
            }
        }
    }

    fn dampf(&mut self, an: bool, gleich: bool) {
        let lang = self.bereich.end().y;
        let n = if an {
            26
        } else if gleich {
            5
        } else {
            0
        };
        for _ in 0..n {
            let t = if an { zufall(0.0, 1.0) } else { zufall(0.0, 0.18) };
            let halb = 2.0 + t * self.bereich.size.x * 0.5;
            let ort = Vector2::new(zufall(-halb, halb), t * lang).round();
            let gross = (1.0 + zufall(1.0, 4.0) * (0.4 + t)).round();
            let farbe = Color::from_rgba(0.82, 0.86, 0.86, zufall(0.18, 0.5) * (1.1 - 0.6 * t));
            self.base_mut()
                .draw_rect(Rect2::new(ort - Vector2::splat((gross / 2.0).floor()), Vector2::splat(gross)), farbe);
        }
    }
}
