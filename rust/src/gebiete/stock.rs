//! Ein Stock. Mit E hebt er ihn auf und hält ihn vor sich, das hält Hunde auf Abstand, aber nur auf dieser Seite. Noch
//! einmal E, und er schlägt zu, dabei bricht der Stock meistens. An einem Feuer wird er zur Fackel. Vor der weichen alle
//! Tiere aus, solange sie brennt. Wasser löscht sie. Geduckt legt er ihn hin.

use godot::classes::{Input, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::rudelhund::Rudelhund;
use crate::gebiete::licht::Licht;
use crate::gebiete::tonquelle::Tonquelle;
use crate::hilfe::{self, hin_zu, lade_szene, lerp, sanft, wurf};
use crate::spiel::klang;

const GREIFWEITE: f32 = 15.0;
/// So lange brennt sie.
const BRENNT: f32 = 90.0;
/// So weit reicht ihr Licht. Näher kommt kein Tier.
pub const SCHEIN: f32 = 64.0;
/// So weit reicht der Stock.
const REICHT: f32 = 38.0;
const SCHLAG: f32 = 0.34;
/// So oft bricht er beim Schlagen.
const BRICHT: f32 = 0.55;
/// Auf der Leiter und an Kanten steckt er am Rücken.
const AM_RUECKEN: i32 = -1;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Wo {
    #[default]
    Liegt,
    Getragen,
    Faellt,
    /// Zerbrochen oder verbrannt. Am nächsten Tag liegt hier wieder einer.
    Weg,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Stock {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// Vier Bilder nebeneinander.
    #[export]
    pub flamme: Option<Gd<Texture2D>>,

    wo: Wo,
    /// So viele Sekunden brennt er noch.
    #[var]
    pub brennt: f32,
    /// Bricht beim nächsten Schlag: -1 würfelt, 0 nie, 1 immer. Nur für Prüfungen.
    #[var]
    #[init(val = -1.0)]
    pub bricht: f32,
    schlag: f32,
    getroffen: bool,
    fall: f32,
    zeit: f32,
    daheim: Vector2,
    bild: Option<Gd<Sprite2D>>,
    feuer: Option<Gd<Sprite2D>>,
    licht: Option<Gd<Licht>>,
    knistern: Option<Gd<Tonquelle>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Stock {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Der Stock braucht eine Textur.");
        let mut bild = Sprite2D::new_alloc();
        bild.set_texture(&textur);
        // Er hält ihn am hinteren Ende.
        bild.set_centered(false);
        bild.set_offset(Vector2::new(-5.0, -(textur.get_height() as f32 / 2.0).floor()));
        let mut feuer = Sprite2D::new_alloc();
        if let Some(f) = &self.flamme {
            feuer.set_texture(f);
            feuer.set_hframes(4);
            feuer.set_centered(false);
            feuer.set_offset(Vector2::new(-(f.get_width() as f32 / 8.0).floor(), -(f.get_height() as f32) + 2.0));
        }
        feuer.hide();
        self.daheim = self.base().get_global_position();
        let mut ich = self.base_mut();
        ich.add_to_group("stock");
        ich.add_to_group("hell");
        ich.add_to_group("waerme");
        ich.add_child(&bild);
        ich.add_child(&feuer);
        ich.set_physics_process_priority(20);
        drop(ich);
        (self.bild, self.feuer) = (Some(bild), Some(feuer));
        self.hinlegen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        match self.wo {
            Wo::Liegt => self.liegen(),
            Wo::Getragen => self.tragen(delta),
            Wo::Faellt => self.fallen(delta),
            Wo::Weg => {}
        }
        self.brennen(delta);
    }
}

#[godot_api]
impl Stock {
    #[func]
    pub fn getragen(&self) -> bool {
        self.wo == Wo::Getragen
    }

    #[func]
    pub fn liegt(&self) -> bool {
        self.wo == Wo::Liegt
    }

    /// Bis zu dieser Weite hält sein Licht die Tiere fern. 0 heißt, er brennt nicht.
    #[func]
    pub fn haelt_ab(&self) -> f32 {
        if self.brennt > 0.0 { SCHEIN } else { 0.0 }
    }

    /// Eine Fackel wärmt ein wenig, siehe gebiete/kaelte.rs.
    #[func]
    fn wie_warm(&self) -> f32 {
        if self.brennt > 0.0 { 0.34 } else { 0.0 }
    }

    #[func]
    pub fn ist_weg(&self) -> bool {
        self.wo == Wo::Weg
    }

    fn drueckt(&self) -> bool {
        let er = self.hauptperson.bind();
        er.steuerbar
            && er.zustand == Zustand::Frei
            && !er.auswahl_offen
            && self.hauptperson.is_on_floor()
            && Input::singleton().is_action_just_pressed("hochziehen")
    }

    fn drehe(&mut self, winkel: f32, links: bool) {
        let Some(b) = &mut self.bild else {
            return;
        };
        b.set_rotation(if links { std::f32::consts::PI - winkel } else { winkel });
        b.set_flip_v(links);
        let spitze = b.get_texture().map_or(20.0, |t| t.get_width() as f32) - 6.0;
        let ende = Vector2::from_angle(b.get_rotation()) * spitze;
        if let Some(f) = &mut self.feuer {
            f.set_position(ende);
        }
        if let Some(l) = &mut self.licht {
            l.set_position(ende);
        }
    }

    fn hinlegen(&mut self) {
        self.drehe(0.0, false);
        self.base_mut().set_z_index(5);
    }

    fn liegen(&mut self) {
        if !self.drueckt() || self.hauptperson.bind().haende_voll {
            return;
        }
        let weg = self.base().get_global_position() + Vector2::new(7.0, 0.0) - self.hauptperson.get_global_position();
        if weg.x.abs() < GREIFWEITE && weg.y.abs() < 14.0 {
            self.wo = Wo::Getragen;
            let mut er = self.hauptperson.bind_mut();
            er.haende_voll = true;
            er.haelt_stock = true;
            klang::spiele("greifen", -12.0, 1.2, 0.08);
        }
    }

    fn tragen(&mut self, delta: f32) {
        let (hand, blick, geduckt, zustand, voll) = {
            let er = self.hauptperson.bind();
            let hand = er.koerper.get_position() + er.koerper.bind().hand();
            (hand, er.blick, er.geduckt, er.zustand, er.haende_voll)
        };
        let ort = self.hauptperson.get_global_position();
        if matches!(zustand, Zustand::Gestossen | Zustand::Gefuehrt) || !voll {
            self.base_mut().set_global_position(ort + hand);
            self.loslassen();
            return;
        }
        let frei = zustand == Zustand::Frei;
        if !frei && self.brennt <= 0.0 {
            self.base_mut().set_global_position(ort + Vector2::new(-blick * 5.0, -9.0));
            self.base_mut().set_z_index(10 + AM_RUECKEN);
            self.drehe(-1.35, blick < 0.0);
            return;
        }
        self.base_mut().set_z_index(11);
        self.base_mut().set_global_position(ort + hand);
        self.schlag = (self.schlag - delta).max(0.0);
        let winkel = if self.schlag > 0.0 {
            // Ausholen, dann nach unten durch.
            let t = 1.0 - self.schlag / SCHLAG;
            if t < 0.35 { lerp(-0.5, -2.1, t / 0.35) } else { lerp(-2.1, 0.55, sanft(0.35, 0.7, t)) }
        } else {
            let ruhig = if geduckt { -0.12 } else { -0.42 };
            ruhig + 0.03 * (self.zeit * 5.0).sin()
        };
        self.drehe(winkel, blick < 0.0);
        if self.schlag > 0.0 && self.schlag < SCHLAG * 0.45 && !self.getroffen {
            self.treffen(blick);
        }
        if self.schlag <= 0.0 && self.drueckt() {
            if self.brennt <= 0.0 && self.am_feuer() {
                self.anzuenden();
            } else if geduckt {
                self.loslassen();
            } else {
                self.schlag = SCHLAG;
                self.getroffen = false;
                klang::spiele("schwung", -9.0, 0.95, 0.06);
            }
        }
    }

    fn am_feuer(&self) -> bool {
        let hier = self.hauptperson.get_global_position();
        self.base().get_tree().get_nodes_in_group("feuer").iter_shared().any(|f| {
            f.try_cast::<Node2D>().is_ok_and(|f| {
                let weg = f.get_global_position() - hier;
                let an = !f.has_method("feuer_an") || f.clone().call("feuer_an", &[]).booleanize();
                an && f.is_visible_in_tree() && weg.x.abs() < 36.0 && weg.y > -46.0 && weg.y < 12.0
            })
        })
    }

    #[func]
    pub fn anzuenden(&mut self) {
        self.brennt = BRENNT;
        klang::spiele("feuer_an", -8.0, 1.25, 0.04);
        if self.licht.is_none() {
            let mut licht = lade_szene("res://gebiete/licht.tscn").cast::<Licht>();
            licht.bind_mut().flackern = 0.35;
            licht.set_scale(Vector2::new(1.5, 1.25));
            self.base_mut().add_child(&licht);
            self.licht = Some(licht);
            let mut ton = Tonquelle::new_alloc();
            ton.bind_mut().tonname = "feuer_schleife".into();
            ton.set_volume_db(-9.0);
            ton.set_pitch_scale(1.3);
            self.base_mut().add_child(&ton);
            self.knistern = Some(ton);
        }
    }

    /// Nass geworden.
    #[func]
    pub fn ausgehen(&mut self) {
        if self.brennt > 0.0 {
            self.brennt = 0.0;
            klang::spiele("zischen", -9.0, 1.0, 0.05);
            self.erloschen();
        }
    }

    fn erloschen(&mut self) {
        if let Some(mut l) = self.licht.take() {
            l.queue_free();
        }
        if let Some(mut t) = self.knistern.take() {
            t.queue_free();
        }
        if let Some(f) = &mut self.feuer {
            f.hide();
        }
    }

    fn brennen(&mut self, delta: f32) {
        if self.brennt <= 0.0 {
            return;
        }
        self.brennt -= delta;
        let spitze =
            self.base().get_global_position() + self.feuer.as_ref().map_or(Vector2::ZERO, |f| f.get_position());
        let nass = self.base().get_tree().get_nodes_in_group("nass").iter_shared().any(|n| {
            let breite = hilfe::zahl(&n.get_meta("breite"));
            let hoehe = hilfe::zahl(&n.get_meta("hoehe"));
            n.try_cast::<Node2D>().is_ok_and(|n| {
                let weg = spitze - n.get_global_position();
                weg.x.abs() < breite / 2.0 && weg.y < 2.0 && weg.y > -hoehe
            })
        });
        if nass {
            self.ausgehen();
            return;
        }
        if self.brennt <= 0.0 {
            // Heruntergebrannt. Übrig ist nichts, was sich zu halten lohnt.
            self.erloschen();
            klang::spiele("zischen", -18.0, 0.8, 0.0);
            self.zerfallen();
            return;
        }
        // Am Ende wird sie klein.
        let kraft = sanft(0.0, 12.0, self.brennt) * 0.6 + 0.4;
        if let Some(f) = &mut self.feuer {
            f.show();
            f.set_frame((self.zeit * 11.0) as i32 % 4);
            f.set_scale(Vector2::new(1.0, if kraft < 0.7 { 0.7 } else { 1.0 }));
        }
        if let Some(l) = &mut self.licht {
            l.bind_mut().farbe = Color::from_rgba(0.94, 0.82, 0.48, 0.52 * kraft);
        }
    }

    fn treffen(&mut self, blick: f32) {
        self.getroffen = true;
        let er = self.hauptperson.get_global_position();
        let feuer = self.brennt > 0.0;
        let baum = self.base().get_tree();
        let vor_ihm = |n: &Gd<Node2D>| {
            let weg = n.get_global_position() - er;
            weg.x * blick > -6.0 && weg.x * blick < REICHT && weg.y.abs() < 20.0
        };
        let mut wen = false;
        for h in baum.get_nodes_in_group("rudelhund").iter_shared() {
            if let Ok(mut h) = h.try_cast::<Rudelhund>()
                && vor_ihm(&h.clone().upcast())
            {
                h.bind_mut().erschrecken(if feuer { 1.1 } else { 0.85 }, er.x);
                wen = true;
            }
        }
        let mut bricht = false;
        for j in baum.get_nodes_in_group("jaeger").iter_shared() {
            if let Ok(mut j) = j.try_cast::<Node2D>()
                && vor_ihm(&j)
            {
                j.call("getroffen", &[]);
                (wen, bricht) = (true, true);
            }
        }
        if !wen {
            return;
        }
        klang::spiele("stoss", -9.0, 1.5, 0.05);
        let wuerfelt = if self.bricht < 0.0 { wurf() < BRICHT } else { self.bricht > 0.0 };
        if bricht || wuerfelt {
            klang::spiele("ast_bruch", -6.0, 1.4, 0.05);
            self.erloschen();
            self.brennt = 0.0;
            self.zerfallen();
        }
    }

    fn haende_frei(&mut self) {
        let mut er = self.hauptperson.clone();
        er.bind_mut().haelt_stock = false;
        // Erst nach diesem Bild, sonst hebt derselbe Druck gleich das nächste Ding auf.
        er.set_deferred("haende_voll", &false.to_variant());
    }

    fn zerfallen(&mut self) {
        if self.wo == Wo::Getragen {
            self.haende_frei();
        }
        self.wo = Wo::Weg;
        self.base_mut().hide();
    }

    fn loslassen(&mut self) {
        self.haende_frei();
        self.wo = Wo::Faellt;
        self.fall = 0.0;
        self.hinlegen();
        let ort = self.base().get_global_position();
        self.base_mut().set_global_position(ort - Vector2::new(7.0, 0.0));
    }

    fn fallen(&mut self, delta: f32) {
        self.fall = (self.fall + 560.0 * delta).min(330.0);
        let hier = self.base().get_global_position();
        let unten = hier.y + self.fall * delta;
        let halt = hilfe::boden_unter(self.base().get_world_2d(), hier + Vector2::new(7.0, -4.0), 400.0);
        match halt {
            Some(y) if unten >= y - 1.0 => {
                self.base_mut().set_global_position(Vector2::new(hier.x, y - 1.0));
                self.wo = Wo::Liegt;
                klang::spiele("stein", -20.0, 1.5, 0.1);
            }
            _ => {
                let y = hin_zu(hier.y, hier.y + 40.0, self.fall * delta);
                self.base_mut().set_global_position(Vector2::new(hier.x, y));
                if y > 900.0 {
                    self.zerfallen();
                }
            }
        }
    }

    /// Über Nacht liegt wieder einer da. Holz gibt es hier genug.
    #[func]
    pub fn neuer_tag(&mut self) {
        if self.wo == Wo::Getragen {
            self.haende_frei();
        }
        self.brennt = 0.0;
        self.erloschen();
        self.wo = Wo::Liegt;
        let daheim = self.daheim;
        self.base_mut().set_global_position(daheim);
        self.base_mut().show();
        self.hinlegen();
    }
}
