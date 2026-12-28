//! Drei kleine Aussetzer in der Stadt. Jeder kommt einmal am Abend, niemand reagiert darauf. Fängt derselbe Abend
//! von vorn an, kommen sie an genau denselben Stellen noch einmal.
//!
//! Fenster:     Alle dunklen Fenster gehen im selben Moment an und bleiben an.
//! Stillstand:  Alle halten mitten in der Bewegung inne. Tiere, Laub und die Hauptperson nicht.
//! Takt:        Alle Passanten gehen eine Weile im selben Schritt.

use std::collections::VecDeque;

use godot::classes::{INode, Node, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::npc;
use crate::gebiete::stadt::bewohner;
use crate::hilfe::{gibt_es, warte, zufall};
use crate::spiel::{dialog, klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Stoerungen {
    /// Die Fenster gehen an, wenn er so weit von seinem Anfang weg ist, egal auf welcher Seite.
    #[export]
    #[init(val = Vector2::new(340.0, 470.0))]
    pub fenster_ab: Vector2,
    /// Die beiden anderen brauchen Leute. Zwischen diesen Stellen (x) fängt die Hauptperson sie ein.
    #[export]
    #[init(val = Vector2::new(770.0, 940.0))]
    pub stillstand_ab: Vector2,
    #[export]
    #[init(val = Vector2::new(1230.0, 1330.0))]
    pub takt_ab: Vector2,
    /// Ab hier kommt der Takt auch, wenn gerade kaum jemand im Bild geht.
    #[export]
    #[init(val = 1560.0)]
    pub takt_spaetestens: f32,
    /// Mindestabstand zwischen zwei Störungen in Sekunden.
    #[export]
    #[init(val = 5.0)]
    pub abstand: f32,

    #[export]
    #[init(val = 1.5)]
    pub stillstand_dauer: f32,
    #[export]
    #[init(val = 7.0)]
    pub takt_dauer: f32,
    #[export]
    #[init(val = "stadt_schleife".into())]
    pub umgebungston: GString,

    /// Was noch kommt, und ab welcher Stelle.
    offen: VecDeque<(&'static str, f32)>,
    /// Es ist wieder derselbe Abend. Jetzt zählt nur noch, ob er an der Stelle vorbeikommt, egal von welcher Seite.
    wieder: bool,
    /// Wo er zuletzt war (x).
    zuletzt: Option<f32>,
    ruhe: f32,
    still: f32,
    /// Wo die Hauptperson angefangen hat (x).
    anfang: Option<f32>,
    takt: f32,
    #[init(val = -1)]
    letztes_bild: i32,
    lichter: Vec<Gd<Sprite2D>>,
    #[init(node = "../Welt")]
    welt: OnReady<Gd<Node2D>>,
    #[init(node = "../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Stoerungen {
    fn ready(&mut self) {
        let stelle = |bereich: Vector2| zufall(bereich.x, bereich.y);
        self.offen = VecDeque::from([
            ("fenster", stelle(self.fenster_ab)),
            ("stillstand", stelle(self.stillstand_ab)),
            ("takt", stelle(self.takt_ab)),
        ]);
        self.lichter_anlegen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.ruhe = (self.ruhe - delta).max(0.0);
        // Solange alle stehen, hört man auch keine Schritte.
        self.still = (self.still - delta).max(0.0);
        if self.takt > 0.0 && self.still <= 0.0 {
            self.takt -= delta;
            self.schritte();
        }
        let hauptperson = self.hauptperson.get_global_position().x;
        if self.wieder {
            self.vorbeikommen(hauptperson);
            return;
        }
        let anfang = *self.anfang.get_or_insert(hauptperson);
        let Some((welche, ab)) = self.offen.front().copied() else {
            return;
        };
        if self.ruhe > 0.0 || dialog::im_gespraech() {
            return;
        }
        let x = if welche == "fenster" { (hauptperson - anfang).abs() } else { hauptperson };
        if x < ab || (welche == "takt" && x < self.takt_spaetestens && self.gehende_im_bild() < 2) {
            return;
        }
        self.offen.pop_front();
        self.ruhe = self.abstand;
        self.merken(welche, hauptperson);
        self.ausloesen(welche.into());
    }
}

#[godot_api]
impl Stoerungen {
    #[signal]
    fn passiert(welche: GString);

    /// Zu jedem Haus mit einem Bild "<name>_an.png" kommt eine unsichtbare Ebene mit hellen Fenstern.
    fn lichter_anlegen(&mut self) {
        for k in self.welt.get_children().iter_shared() {
            let Ok(mut haus) = k.try_cast::<Sprite2D>() else {
                continue;
            };
            let Some(textur) = haus.get_texture() else {
                continue;
            };
            let pfad = format!("{}_an.png", textur.get_path().get_basename());
            if !gibt_es(&pfad) {
                continue;
            }
            let mut an = Sprite2D::new_alloc();
            an.set_texture(&load::<Texture2D>(&pfad));
            an.set_centered(haus.is_centered());
            an.set_offset(haus.get_offset());
            an.set_flip_h(haus.is_flipped_h());
            an.set_visible(false);
            haus.add_child(&an);
            self.lichter.push(an);
        }
    }

    /// Es kommt nichts mehr, zum Beispiel nach einem Testsprung hinter alle Stellen.
    pub fn ueberspringen(&mut self) {
        self.offen.clear();
    }

    /// Derselbe Abend noch einmal. Was es heute schon gab, kommt nicht doppelt, und die Fenster sind dann noch an.
    pub fn wiederholen(&mut self) {
        self.wieder = true;
        let start = self.hauptperson.get_position().x;
        let stand = spielstand::spielstand();
        let stand = stand.bind();
        for (welche, ab) in &mut self.offen {
            // Nur nach einem Testsprung fehlt die Stelle.
            let sonst = if *welche == "fenster" { start + *ab } else { *ab };
            *ab = stand.stoerungen_bei.get(*welche).copied().unwrap_or(sonst);
        }
        self.offen.retain(|(welche, _)| !stand.stoerungen_heute.contains(*welche));
        let hell = stand.stoerungen_heute.contains("fenster");
        for l in &mut self.lichter {
            l.set_visible(hell);
        }
    }

    fn vorbeikommen(&mut self, x: f32) {
        // Während eines Gesprächs bleibt die Stelle hinter ihm offen, bis es vorbei ist.
        if dialog::im_gespraech() {
            return;
        }
        let vorher = self.zuletzt.replace(x).unwrap_or(x);
        let da = self.offen.iter().position(|(_, ort)| (vorher - ort) * (x - ort) <= 0.0 && vorher != x);
        let Some((welche, _)) = da.and_then(|nr| self.offen.remove(nr)) else {
            return;
        };
        self.merken(welche, x);
        self.ausloesen(welche.into());
    }

    fn merken(&self, welche: &str, x: f32) {
        let mut stand = spielstand::spielstand();
        let mut stand = stand.bind_mut();
        stand.stoerungen_heute.insert(welche.into());
        // Es bleibt für immer die Stelle vom ersten Abend.
        stand.stoerungen_bei.entry(welche.into()).or_insert(x);
    }

    /// Wo eine Störung noch aussteht (x), sonst unendlich.
    #[func]
    fn stelle(&self, welche: GString) -> f32 {
        let welche = welche.to_string();
        self.offen.iter().find(|(w, _)| *w == welche).map_or(f32::INFINITY, |(_, ort)| *ort)
    }

    #[func]
    pub fn ausloesen(&mut self, welche: GString) {
        let alle = bewohner(&self.to_gd().upcast());
        match welche.to_string().as_str() {
            "fenster" => {
                for l in &mut self.lichter {
                    l.set_visible(true);
                }
            }
            "stillstand" => {
                let dauer = self.stillstand_dauer;
                self.still = dauer;
                for mut b in alle {
                    b.bind_mut().stillstehen(dauer);
                }
                // Mit ihnen hält auch das Stimmengewirr den Atem an.
                let ton = self.umgebungston.to_string();
                klang::umgebung(&ton, 0.12, -16.0);
                klang::musik_haelt_an(dauer);
                let ich = self.to_gd();
                godot::task::spawn(async move {
                    if warte(&ich, dauer as f64).await.is_ok() {
                        klang::umgebung(&ton, 0.25, 0.0);
                    }
                });
            }
            "takt" => {
                self.takt = self.takt_dauer;
                for mut b in alle {
                    b.bind_mut().im_takt(self.takt_dauer);
                }
            }
            _ => godot_error!("Unbekannte Störung: {welche}"),
        }
        self.signals().passiert().emit(&welche);
    }

    fn gehende_im_bild(&self) -> usize {
        let ich: Gd<Node> = self.to_gd().upcast();
        let Some(kamera) = ich.get_viewport().and_then(|v| v.get_camera_2d()) else {
            return 0;
        };
        let mitte = kamera.get_global_position().x;
        let geht = |b: &Gd<npc::Npc>| b.bind().unterwegs() && (b.get_global_position().x - mitte).abs() < 225.0;
        bewohner(&ich).iter().filter(|b| geht(b)).count()
    }

    /// Sonst hört man die Schritte der anderen nie. Jetzt fallen sie zusammen.
    fn schritte(&mut self) {
        let bild = npc::taktbild();
        if bild != self.letztes_bild && (bild == 3 || bild == 7) && self.gehende_im_bild() > 0 {
            klang::spiele("schritt_stein", -17.0, 0.9, 0.0);
        }
        self.letztes_bild = bild;
    }
}
