//! Der Automat an der Wand gibt alle paar Sekunden eine Kugel heraus, egal was man tut. Davor steht einer, der einmal
//! geklopft, sich umgedreht und aufgestampft hat, und da kam eine. Seitdem macht er das. Skinner hat das 1948 an Tauben
//! beschrieben, Ono 1987 an Studenten, von denen es allerdings nur wenigen so ging. Er kann es selbst versuchen.

use godot::classes::{ISprite2D, Input, Sprite2D, Texture2D};
use godot::prelude::*;

use super::{denke_einmal, hat_frei};
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::npc::Npc;
use crate::hilfe::{self, hin_zu};
use crate::spiel::klang;

/// So oft kommt etwas, immer genau so oft.
const TAKT: f32 = 14.0;
/// Fällt gleich danach etwas heraus, hält er es für seine Schuld.
const GLEICH: f32 = 2.2;
const NAH: f32 = 20.0;
/// Bis hierher rollt sie, von der Wand aus gesehen.
const ROLLT: f32 = 13.0;
/// Wo der Mann steht.
const PLATZ: f32 = 17.0;

/// Was der Mann gerade tut. Die ersten vier gehören zusammen, und nur so hilft es.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Tick {
    Klopft,
    DrehtSich,
    Stampft,
    #[default]
    Wartet,
    Holt,
    BuecktSich,
}

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Automat {
    /// Was herausfällt.
    #[export]
    pub kugel: Option<Gd<Texture2D>>,

    zeit: f32,
    #[init(val = 6.0)]
    bis: f32,
    /// Bild vom Automaten, während er etwas herausgibt.
    lauf: f32,
    /// Die Kugel: Ort von hier aus, Tempo, und wie lange sie schon da ist.
    liegt: Option<(Vector2, Vector2, f32)>,
    mann: Option<Gd<Npc>>,
    tick: Tick,
    seit: f32,
    /// Zuletzt davorgehauen, und so oft umsonst.
    #[init(val = 99.0)]
    gehauen: f32,
    #[var]
    pub umsonst: i32,
    #[var]
    pub getroffen: i32,
    /// So oft kam etwas, so oft hat es der Mann bekommen, und so oft er.
    #[var]
    pub gegeben: i32,
    #[var]
    pub geholt: i32,
    #[var]
    pub genommen: i32,
    still: f32,
    wackelt: f32,
    heim: Vector2,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Automat {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.heim = self.base().get_position();
        self.mann = self.base().get_children().iter_shared().find_map(|k| k.try_cast::<Npc>().ok());
        if let Some(mann) = &mut self.mann {
            let mut m = mann.bind_mut();
            m.gefuehrt = true;
            m.fuehre("stehen", 1.0);
        }
        self.schaue(true);
        self.base_mut().add_to_group("automat");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.gehauen += delta;
        self.bis -= delta;
        if self.bis < 0.0 {
            self.bis += TAKT;
            self.geben();
        }
        if self.lauf > 0.0 {
            let bilder = self.base().get_hframes() as f32;
            self.lauf += 9.0 * delta;
            if self.lauf >= bilder {
                self.lauf = 0.0;
            }
            let bild = self.lauf as i32;
            self.base_mut().set_frame(bild);
        }
        self.wackelt = (self.wackelt - delta).max(0.0);
        let rueck = (self.zeit * 70.0).sin().round() * (self.wackelt > 0.0) as i32 as f32;
        let versatz = self.base().get_offset();
        self.base_mut().set_offset(Vector2::new(-6.0 + rueck, versatz.y));
        self.kugel_faellt(delta);
        self.er_probiert(delta);
        if !self.mann.as_ref().is_some_and(|m| m.bind().haelt_inne()) {
            self.mann_tut(delta);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        if let (Some((ort, ..)), Some(kugel)) = (self.liegt, self.kugel.clone()) {
            let ort = Vector2::new(ort.x.round() - 1.0, ort.y.round() - 3.0);
            self.base_mut().draw_texture(&kugel, ort);
        }
    }
}

#[godot_api]
impl Automat {
    /// Alles darunter steht auf dem Pflaster, der Automat hängt an der Wand.
    fn boden(&self) -> f32 {
        200.0 - self.heim.y
    }

    fn weg_zu_ihm(&self) -> Vector2 {
        self.hauptperson.get_global_position() - self.base().get_global_position()
    }

    fn geben(&mut self) {
        self.gegeben += 1;
        self.lauf = 0.01;
        self.liegt = Some((Vector2::new(1.0, 2.0), Vector2::new(ROLLT, 0.0), 0.0));
        klang::spiele_bei(&self.to_gd().upcast(), "automat", -19.0, 260.0, 0.02);
        let da = self.weg_zu_ihm();
        if da.x.abs() > 60.0 || da.y.abs() > 60.0 {
            return;
        }
        let ich = self.to_gd().upcast();
        if self.gehauen < GLEICH {
            self.getroffen += 1;
            self.umsonst = 0;
            denke_einmal(&ich, "automat_hauen", "gehauen … und da kommt was");
        } else if self.still > 5.0 && self.getroffen > 0 {
            denke_einmal(&ich, "automat_nichts", "hab doch … gar nichts gemacht");
        }
    }

    fn kugel_faellt(&mut self, delta: f32) {
        let boden = self.boden();
        if let Some((ort, v, seit)) = &mut self.liegt {
            *seit += delta;
            v.y += 420.0 * delta;
            *ort += *v * delta;
            if ort.y > boden {
                ort.y = boden;
                v.y = if v.y > 40.0 { -v.y * 0.3 } else { 0.0 };
                v.x = hin_zu(v.x, 0.0, 30.0 * delta);
            }
        }
    }

    /// Mit E haut er dagegen. Es ändert nichts, aber manchmal sieht es so aus. Liegt eine Kugel da, nimmt er sie.
    fn er_probiert(&mut self, delta: f32) {
        let da = self.weg_zu_ihm();
        let nah = da.x.abs() < NAH && (da.y - self.boden()).abs() < 14.0;
        let ruhig = self.hauptperson.get_velocity().length() < 4.0;
        self.still = if ruhig && da.x.abs() < 60.0 && self.gehauen > 5.0 { self.still + delta } else { 0.0 };
        if !nah
            || self.gehauen < 0.5
            || !Input::singleton().is_action_just_pressed("hochziehen")
            || !hat_frei(&self.hauptperson)
        {
            return;
        }
        let wo = self.base().get_global_position().x;
        if let Some((ort, _, seit)) = self.liegt
            && seit > 0.3
            && (da.x - ort.x).abs() < 15.0
        {
            self.liegt = None;
            self.genommen += 1;
            self.gehauen = 0.4;
            self.hauptperson.bind_mut().greife("greifen", wo + ort.x);
            klang::spiele("greifen", -18.0, 1.3, 0.08);
            return;
        }
        if self.gehauen < 30.0 {
            self.umsonst += 1;
        }
        self.gehauen = 0.0;
        self.wackelt = 0.22;
        self.hauptperson.bind_mut().greife("greifen", wo);
        klang::spiele("blech", -21.0, 0.8, 0.08);
        if self.umsonst >= 4 && self.getroffen > 0 {
            denke_einmal(&self.to_gd().upcast(), "automat_noch_mal", "eben … ging das doch");
        }
    }

    fn schaue(&mut self, links: bool) {
        if let Some(mann) = &self.mann {
            mann.bind().koerper.clone().set_flip_h(links);
        }
    }

    fn fange_an(&mut self, was: Tick) {
        self.tick = was;
        self.seit = 0.0;
        let Some(mut mann) = self.mann.clone() else {
            return;
        };
        let bild = match was {
            Tick::Klopft => "klopfen",
            Tick::Stampft => "stampfen",
            Tick::BuecktSich => "buecken",
            Tick::DrehtSich | Tick::Wartet => {
                mann.bind_mut().fuehre("stehen", 1.0);
                return;
            }
            Tick::Holt => {
                mann.bind_mut().fuehre("laufen", 0.8);
                return;
            }
        };
        mann.bind().koerper.clone().bind_mut().spiele_neu(bild, 1.0);
    }

    fn mann_tut(&mut self, delta: f32) {
        let Some(mut mann) = self.mann.clone() else {
            return;
        };
        let vorher = self.seit;
        self.seit += delta;
        let um = |wann: f32| vorher < wann && self.seit >= wann;
        let hier = self.to_gd().upcast::<Node2D>();
        let futter = self.liegt.filter(|l| l.2 > 1.1).map(|l| l.0.x);
        let mut ort = mann.get_position();
        ort.y = self.boden();
        match self.tick {
            Tick::Klopft => {
                if um(0.24) || um(0.46) {
                    klang::spiele_bei(&hier, "schritt_holz", -25.0, 220.0, 0.06);
                    self.wackelt = 0.08;
                }
                if self.seit > 1.2 {
                    self.fange_an(Tick::DrehtSich);
                }
            }
            Tick::DrehtSich => {
                self.schaue(!(0.15..0.6).contains(&self.seit));
                if self.seit > 1.0 {
                    self.fange_an(Tick::Stampft);
                }
            }
            Tick::Stampft => {
                if um(0.3) {
                    klang::spiele_bei(&hier, "schritt_stein", -20.0, 220.0, 0.06);
                }
                if self.seit > 1.0 {
                    self.fange_an(Tick::Wartet);
                }
            }
            Tick::Wartet => {
                if futter.is_some() {
                    self.fange_an(Tick::Holt);
                } else if (ort.x - PLATZ).abs() > 1.0 {
                    let links = ort.x > PLATZ;
                    self.schaue(links);
                    mann.bind_mut().fuehre("laufen", 0.8);
                    ort.x = hin_zu(ort.x, PLATZ, 22.0 * delta);
                    self.seit = 0.0;
                } else {
                    self.schaue(true);
                    mann.bind_mut().fuehre("stehen", 1.0);
                    if self.seit > 2.4 {
                        self.fange_an(Tick::Klopft);
                    }
                }
            }
            Tick::Holt => match futter {
                Some(x) => {
                    let ziel = x + 6.0;
                    self.schaue(ort.x >= ziel);
                    ort.x = hin_zu(ort.x, ziel, 22.0 * delta);
                    if ort.x == ziel {
                        self.schaue(true);
                        self.fange_an(Tick::BuecktSich);
                    }
                }
                // Weg ist sie. Er fängt eben noch einmal an.
                None => self.fange_an(Tick::Wartet),
            },
            Tick::BuecktSich => {
                if um(0.5) && self.liegt.take().is_some() {
                    self.geholt += 1;
                    klang::spiele_bei(&hier, "greifen", -27.0, 200.0, 0.1);
                    if self.still > 3.0 {
                        denke_einmal(&self.to_gd().upcast(), "automat_glaubt", "der glaubt … das kommt davon");
                    }
                }
                if self.seit > 1.4 {
                    self.fange_an(Tick::Wartet);
                }
            }
        }
        mann.set_position(ort);
    }
}
