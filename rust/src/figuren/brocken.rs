//! Ein großes, stilles Tier im Sumpf. Es liegt im flachen Wasser, und auf seinem Rücken wächst Moos, deshalb hält man es
//! für einen Stein. Es sieht schlecht. Für das Tier gibt es nur Wellen: Wer durchs Wasser rennt, den findet es, wer
//! stillsteht, den gibt es für das Tier nicht, auch wenn er direkt vor seinem Maul steht.
//!
//! Jedes Lebewesen hat seine eigene Welt aus dem, was es spürt (Uexküll 1934). Krokodile finden im Dunkeln einen
//! einzelnen Tropfen, weil ihre Haut am Maul die Wellen spürt (Soares 2002).
//!
//! Man kann sich daraufstellen. Dann trägt es einen mit, wohin es gerade will. Das alte will nur ans andere Ufer.

use godot::classes::{AnimatableBody2D, CollisionShape2D, RectangleShape2D, ShaderMaterial};
use godot::prelude::*;

use crate::figuren::ausweichen::Ausweichen;
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::koerper::Koerper;
use crate::gebiete::boden::Boden;
use crate::hilfe::{self, hin_zu, vorzeichen, zufall};
use crate::spiel::klang;

/// So weit spürt es Wellen.
const SPUERT: f32 = 250.0;
/// Ab hier macht es ein Auge auf, ab hier steht es auf.
const WACH: f32 = 0.32;
const STEHT_AUF: f32 = 1.0;
/// So schnell beruhigt es sich wieder.
const BERUHIGT: f32 = 0.085;
const TEMPO: f32 = 27.0;
/// Von so nah bis so weit vor seiner Brust reicht das Maul.
const MAUL: (f32, f32) = (18.0, 66.0);
/// So hoch liegt sein Rücken über den Füßen, wenn es liegt und wenn es steht.
const RUECKEN_LIEGT: f32 = 29.0;
const RUECKEN_STEHT: f32 = 51.0;
const RUECKEN_HALB: f32 = 36.0;
/// Das alte: So lange muss er stillstehen, bis es losgeht.
const GEDULD: f32 = 1.7;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tut {
    #[default]
    Liegt,
    /// Nur das Auge ist offen.
    Schaut,
    Erhebt,
    Horcht,
    Geht,
    Reisst,
    Schnappt,
    Weicht,
    Heim,
    LegtSich,
    /// Es hat den Kopf gehoben und schaut dahin, wo die ganz alten sind.
    Staunt,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Brocken {
    /// Zwischen diesen Stellen (x, Weltkoordinaten) ist sein Wasser.
    #[export]
    pub wo: Vector2,
    /// Das alte tut niemandem etwas. Es trägt ihn ans andere Ende von `wo`.
    #[export]
    pub traegt: bool,
    #[export]
    pub spiegeln: bool,
    /// Kommt das alte mit ihm vorbei, weicht es aus: 1 nach vorn, -1 nach hinten, 0 gar nicht. Siehe ausweichen.rs.
    #[export]
    pub spur: i32,
    /// Es ist schwarz. Bis dahin spürt es nichts.
    #[var]
    pub pause: bool,
    /// Das alte bleibt stehen, auch wenn er oben sitzt.
    #[var]
    pub haelt: bool,
    /// Auf dem See läuft das Stück. Dann macht es keinen Laut, und in der leeren Stelle rührt es sich nicht.
    pub see_still: bool,
    pub see_leer: bool,
    /// So lange schaut es noch.
    staunt: f32,

    tut: Tut,
    seit: f32,
    unruhe: f32,
    /// Wo die letzte Welle herkam, und vor wie langer Zeit.
    welle: f32,
    welle_seit: f32,
    /// So hoch ist der Rücken gerade.
    hoch: f32,
    #[init(val = 1.0)]
    blick: f32,
    lager: f32,
    /// So lange steht er schon still auf seinem Rücken.
    reitet: f32,
    gebissen: bool,
    pub(super) platz: Ausweichen,
    ton_pause: f32,
    takt: i32,
    boden: Option<Gd<Boden>>,
    ruecken: Option<Gd<AnimatableBody2D>>,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Brocken {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(RUECKEN_HALB * 2.0, 6.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 3.0));
        form.set_one_way_collision(true);
        let mut ruecken = AnimatableBody2D::new_alloc();
        ruecken.set_collision_layer(1);
        ruecken.set_collision_mask(0);
        ruecken.add_child(&form);
        // Eigenständig, sonst nimmt die Physik die Bewegung des Tiers nicht mit.
        ruecken.set_as_top_level(true);
        let ort = self.base().get_global_position() + Vector2::new(-4.0, -RUECKEN_LIEGT);
        self.base_mut().add_child(&ruecken);
        ruecken.set_global_position(ort);
        self.ruecken = Some(ruecken);
        self.hoch = RUECKEN_LIEGT;
        self.blick = if self.spiegeln { -1.0 } else { 1.0 };
        self.lager = self.base().get_global_position().x;
        self.welle_seit = 99.0;
        let mut ich = self.base_mut();
        ich.add_to_group("spuert_wellen");
        ich.add_to_group("brocken");
        ich.add_to_group("jagt");
        drop(ich);
        self.koerper.bind_mut().set_blattname("brocken".into());
        self.koerper.bind_mut().zeige("liegen", zufall(0.8, 1.2));
        self.boden = self
            .base()
            .get_tree()
            .get_nodes_in_group("boden")
            .iter_shared()
            .filter_map(|b| b.try_cast::<Boden>().ok())
            .find(|b| b.bind().hoehe_bei(self.lager).is_some());
    }

    fn physics_process(&mut self, delta: f64) {
        if self.pause {
            return;
        }
        let delta = delta as f32;
        self.seit += delta;
        self.welle_seit += delta;
        self.ton_pause -= delta;
        self.takt += 1;
        if self.welle_seit > 1.4 {
            self.unruhe = (self.unruhe - BERUHIGT * delta).max(0.0);
        }
        if self.traegt {
            self.tragen(delta);
        } else if self.platz_machen(delta) {
            self.staunt = (self.staunt - delta).max(0.0);
        } else if self.staunt > 0.0 {
            self.staunen(delta);
        } else {
            self.jagen(delta);
        }
        self.aufstellen(delta);
        let links = self.blick < 0.0;
        self.koerper.set_flip_h(links);
    }
}

#[godot_api]
impl Brocken {
    #[signal]
    pub fn erwischt(richtung: f32);
    /// Das alte ist drüben angekommen.
    #[signal]
    pub fn angekommen();

    fn tue(&mut self, was: Tut) {
        self.tut = was;
        self.seit = 0.0;
        let (bild, tempo) = match was {
            Tut::Liegt => ("liegen", 1.0),
            Tut::Schaut => ("blinzeln", 1.0),
            Tut::Erhebt => ("heben", 1.0),
            Tut::Horcht => ("horchen", 1.0),
            Tut::Heim if self.traegt => ("waten", 1.0),
            Tut::Geht | Tut::Heim => ("gehen", 1.0),
            Tut::Reisst => ("aufreissen", 0.8),
            Tut::Schnappt => ("schnappen", 1.0),
            Tut::Weicht => ("weichen", 1.0),
            Tut::Staunt => ("schauen", 1.0),
            Tut::LegtSich => {
                self.koerper.bind_mut().rueckwaerts("heben");
                return;
            }
        };
        self.koerper.bind_mut().spiele_neu(bild, tempo);
    }

    fn ton(&self, name: &str, db: f32, weite: f32) {
        let ich = self.to_gd().upcast::<Node2D>();
        // Solange auf dem See das Stück läuft, paddelt es leiser.
        let db = if self.see_still { db - 12.0 } else { db };
        klang::spiele_bei(&ich, name, db, weite, 0.08);
    }

    /// Eine Welle kommt an.
    #[func]
    pub fn welle(&mut self, x: f32, staerke: f32) {
        if self.pause
            || self.see_leer
            || self.staunt > 0.0
            || self.platz.laeuft()
            || !(self.wo.x..self.wo.y).contains(&x)
        {
            return;
        }
        let weg = (x - self.x()).abs();
        if weg > SPUERT {
            return;
        }
        let nah = 1.0 - 0.75 * weg / SPUERT;
        let kommt = staerke * nah * 0.115;
        // Kleine Kräusel gehen unter.
        if staerke > 0.1 {
            (self.welle, self.welle_seit) = (x, 0.0);
        }
        self.unruhe = (self.unruhe + kommt).min(1.6);
    }

    fn x(&self) -> f32 {
        self.base().get_global_position().x
    }

    /// 0, wenn es schläft, 1, kurz bevor es zuschnappt.
    #[func]
    pub fn gefahr(&self) -> f32 {
        if self.traegt || self.pause || self.staunt > 0.0 || self.platz.laeuft() {
            return 0.0;
        }
        let weg = (self.hauptperson.get_global_position().x - self.x()).abs();
        let nah = (1.0 - (weg - 90.0) / 220.0).clamp(0.0, 1.0);
        nah * match self.tut {
            Tut::Liegt | Tut::LegtSich | Tut::Heim | Tut::Staunt => 0.0,
            Tut::Schaut => 0.35,
            Tut::Erhebt | Tut::Horcht => 0.55,
            Tut::Geht => 0.7,
            Tut::Weicht => 0.3,
            Tut::Reisst | Tut::Schnappt => 1.0,
        }
    }

    #[func]
    pub fn wie_unruhig(&self) -> f32 {
        self.unruhe
    }

    /// Weicht es gerade aus? Leer heißt nein.
    #[func]
    pub fn weicht_aus(&self) -> GString {
        if self.platz.laeuft() { self.platz.wie().as_str().into() } else { GString::new() }
    }

    pub(super) fn schaut_nach(&self) -> f32 {
        self.blick
    }

    pub(super) fn schaue_nach(&mut self, richtung: f32) {
        self.blick = richtung;
    }

    /// Es liegt am Grund, wo man es nicht sieht.
    pub(super) fn liegt_unten(&self) -> bool {
        matches!(self.tut, Tut::Liegt | Tut::Schaut) && self.staunt <= 0.0
    }

    pub(super) fn koerper_zeigt(&mut self, bild: &str) {
        self.koerper.bind_mut().spiele_neu(bild, 1.0);
    }

    pub(super) fn koerper_malt(&mut self, material: &Gd<ShaderMaterial>) {
        self.koerper.set_material(material);
    }

    pub(super) fn koerper_nackt(&mut self) {
        self.koerper.set_material(Gd::null_arg());
    }

    pub(super) fn koerper_tiefer(&mut self, y: f32) {
        self.koerper.set_position(Vector2::new(0.0, y));
    }

    /// Es liegt wieder da und hat alles vergessen.
    pub(super) fn beruhigt(&mut self) {
        (self.unruhe, self.welle_seit, self.staunt) = (0.0, 99.0, 0.0);
        self.hoch = RUECKEN_LIEGT;
        self.fest(true);
        self.tue(Tut::Liegt);
    }

    #[func]
    pub fn was_es_tut(&self) -> GString {
        format!("{:?}", self.tut).as_str().into()
    }

    // ------------------------------------------------------------ Die wilden

    fn jagen(&mut self, delta: f32) {
        if self.takt % 8 == 0
            && !matches!(self.tut, Tut::Liegt | Tut::Schaut | Tut::Weicht)
            && let Some(x) = self.licht()
        {
            self.blick = -vorzeichen(x - self.x());
            self.ton("brocken_schnaubt", -10.0, 420.0);
            self.tue(Tut::Weicht);
        }
        match self.tut {
            Tut::Liegt => {
                if self.auf_dem_ruecken() {
                    self.unruhe += 0.34 * delta;
                    if self.welle_seit > 3.0 {
                        self.welle = self.x() + 90.0 * self.blick;
                    }
                }
                if self.unruhe > WACH {
                    self.ton("brocken_atmet", -13.0, 330.0);
                    self.tue(Tut::Schaut);
                }
            }
            Tut::Schaut => {
                if self.auf_dem_ruecken() {
                    self.unruhe += 0.34 * delta;
                }
                if self.unruhe > STEHT_AUF {
                    self.ton("brocken_hebt", -6.0, 460.0);
                    self.aufscheuchen();
                    self.tue(Tut::Erhebt);
                } else if self.unruhe < WACH * 0.4 && self.seit > 2.0 {
                    self.tue(Tut::Liegt);
                }
            }
            Tut::Erhebt => {
                if self.seit > 1.1 {
                    self.tue(Tut::Horcht);
                }
            }
            Tut::Horcht => self.horchen(delta),
            Tut::Geht => self.hingehen(delta),
            Tut::Reisst => {
                if self.seit > 0.72 {
                    self.gebissen = false;
                    self.ton("brocken_schnappt", -3.0, 520.0);
                    self.tue(Tut::Schnappt);
                }
            }
            Tut::Schnappt => {
                if self.seit > 0.09 && !self.gebissen {
                    self.gebissen = true;
                    if self.vor_dem_maul() {
                        let richtung = self.blick;
                        self.signals().erwischt().emit(richtung);
                    }
                }
                if self.seit > 0.9 {
                    // Daneben. Es muss erst wieder spüren, wo etwas ist.
                    self.unruhe = self.unruhe.min(0.75);
                    self.welle_seit = self.welle_seit.max(1.0);
                    self.tue(Tut::Horcht);
                }
            }
            Tut::Weicht => {
                self.gehen(self.blick, 0.9, delta);
                if self.seit > 2.6 {
                    self.tue(Tut::Horcht);
                }
            }
            Tut::Heim => {
                let weg = self.lager - self.x();
                if self.unruhe > 0.5 && self.welle_seit < 1.0 {
                    self.tue(Tut::Horcht);
                } else if weg.abs() < 3.0 {
                    self.tue(Tut::LegtSich);
                } else {
                    self.blick = weg.signum();
                    self.gehen(weg.signum(), 0.7, delta);
                }
            }
            Tut::LegtSich | Tut::Staunt => {
                if self.seit > 1.2 {
                    self.unruhe = 0.0;
                    self.tue(Tut::Liegt);
                }
            }
        }
    }

    /// Es steht auf und schaut. So lange ist ihm alles andere egal.
    #[func]
    pub fn aufschauen(&mut self, dauer: f32) {
        if self.traegt {
            return;
        }
        self.staunt = dauer;
        if self.woanders_auftauchen() {
            return;
        }
        self.fest(false);
        if matches!(self.tut, Tut::Liegt | Tut::Schaut | Tut::LegtSich) {
            self.ton("brocken_hebt", -14.0, 460.0);
            self.tue(Tut::Erhebt);
        } else {
            self.tue(Tut::Staunt);
        }
    }

    fn staunen(&mut self, delta: f32) {
        self.staunt -= delta;
        if self.tut == Tut::Erhebt && self.seit > 1.1 {
            self.tue(Tut::Staunt);
        }
        if self.staunt <= 0.0 {
            (self.unruhe, self.welle_seit) = (0.0, 99.0);
            self.fest(true);
            self.tue(Tut::Heim);
        }
    }

    /// Solange es nur schaut, steht es weiter hinten und niemandem im Weg.
    pub(super) fn fest(&mut self, an: bool) {
        self.base_mut().set_z_index(if an { 8 } else { 5 });
        if let Some(r) = &mut self.ruecken {
            r.set_collision_layer(an as u32);
        }
    }

    /// Das Kinn liegt auf dem Wasser. Kommt nichts mehr, geht es zurück.
    fn horchen(&mut self, _delta: f32) {
        if self.zuschnappen() {
            return;
        }
        let weg = self.welle - self.x();
        if self.welle_seit < 0.6 && self.seit > 0.5 && !self.unter_ihm(self.welle) {
            self.blick = vorzeichen(weg);
            self.tue(Tut::Geht);
        } else if self.seit > 4.5 && self.welle_seit > 3.5 {
            self.tue(Tut::Heim);
        }
    }

    fn unter_ihm(&self, x: f32) -> bool {
        (x - self.x()).abs() < 26.0
    }

    /// Es geht dorthin, wo die letzte Welle war. Ob da noch jemand ist, weiß es nicht.
    fn hingehen(&mut self, delta: f32) {
        if self.zuschnappen() {
            return;
        }
        let weg = self.welle - self.x();
        if weg.abs() < 46.0 || self.seit > 14.0 {
            self.tue(Tut::Horcht);
            return;
        }
        self.blick = weg.signum();
        if !self.gehen(self.blick, 1.0, delta) {
            self.tue(Tut::Horcht);
        }
    }

    /// Bewegt sich dicht vor seinem Maul das Wasser, reißt es das Maul auf. Ob das er ist, eine Ente oder ein Stein,
    /// den jemand geworfen hat, weiß es nicht.
    fn zuschnappen(&mut self) -> bool {
        let vorn = (self.welle - self.x()) * self.blick;
        if self.welle_seit > 0.35 || vorn < MAUL.0 || vorn > MAUL.1 - 6.0 {
            return false;
        }
        self.ton("brocken_grollt", -4.0, 520.0);
        self.tue(Tut::Reisst);
        true
    }

    fn vor_dem_maul(&self) -> bool {
        let er = self.hauptperson.get_global_position();
        let hier = self.base().get_global_position();
        let vorn = (er.x - hier.x) * self.blick;
        let nass = self.im_wasser(er);
        nass && !self.auf_dem_ruecken() && vorn > MAUL.0 && vorn < MAUL.1 && (er.y - hier.y).abs() < 34.0
    }

    fn im_wasser(&self, ort: Vector2) -> bool {
        let alle = self.base().get_tree().get_nodes_in_group("wasser");
        alle.iter_shared().any(|w| w.try_cast::<crate::gebiete::wasser::Wasser>().is_ok_and(|w| w.bind().drin(ort)))
    }

    /// Vögel, die auf dem Stein saßen oder daneben standen.
    fn aufscheuchen(&self) {
        let hier = self.x();
        for v in self.base().get_tree().get_nodes_in_group("vogel").iter_shared() {
            if let Ok(mut v) = v.try_cast::<crate::figuren::vogel::Vogel>()
                && (v.get_global_position().x - hier).abs() < 90.0
            {
                let weg = v.get_global_position().x - hier;
                v.bind_mut().auffliegen(vorzeichen(weg));
            }
        }
    }

    /// Reicht ein Feuer bis hierher? Dann, wo es ist (x).
    fn licht(&self) -> Option<f32> {
        let hier = self.base().get_global_position();
        self.base().get_tree().get_nodes_in_group("hell").iter_shared().find_map(|l| {
            let l = l.try_cast::<Node2D>().ok()?;
            let weit = hilfe::zahl(&l.clone().call("haelt_ab", &[]));
            let weg = l.get_global_position() - hier;
            (weit > 0.0 && weg.x.abs() < weit + 30.0 && weg.y.abs() < 90.0).then(|| l.get_global_position().x)
        })
    }

    // ------------------------------------------------------------ Das alte

    fn tragen(&mut self, delta: f32) {
        let er = self.hauptperson.get_global_position();
        let drauf = self.auf_dem_ruecken();
        let still = self.hauptperson.get_velocity().x.abs() < 40.0 && self.hauptperson.bind().zustand == Zustand::Frei;
        let will = self.hauptperson.bind().eingabe_x();
        self.reitet = if drauf && still && will.abs() < 0.1 { self.reitet + delta } else { 0.0 };
        let mitte = (self.wo.x + self.wo.y) / 2.0;
        if drauf && self.tut == Tut::Heim {
            let bild = (!self.haelt).then(|| self.koerper.get_frame());
            self.hauptperson.bind_mut().mitfahren(bild);
        }
        match self.tut {
            Tut::Liegt | Tut::Schaut => {
                if drauf && self.tut == Tut::Liegt {
                    self.ton("brocken_atmet", -14.0, 330.0);
                    self.tue(Tut::Schaut);
                }
                if self.reitet > GEDULD {
                    // Es dreht sich zu dem Ufer, an dem es nicht ist.
                    self.blick = if self.x() < mitte { 1.0 } else { -1.0 };
                    self.lager = if self.blick > 0.0 { self.wo.y } else { self.wo.x };
                    self.ton("brocken_hebt", -8.0, 460.0);
                    self.tue(Tut::Erhebt);
                } else if !drauf && self.er_schwimmt() && (er.x - self.x()).abs() > 12.0 {
                    // Er ist hineingefallen. Es schiebt sich unter ihn.
                    self.gehen(vorzeichen(er.x - self.x()), 1.7, delta);
                }
            }
            Tut::Erhebt => {
                if self.seit > 1.1 {
                    self.tue(Tut::Heim);
                }
            }
            Tut::Heim => {
                let weg = self.lager - self.x();
                if !drauf {
                    self.tue(Tut::LegtSich);
                } else if self.haelt {
                    self.koerper.bind_mut().zeige("schauen", 1.0);
                } else if self.reitet <= 0.0 {
                    // Zappelt er, bleibt es stehen und wartet.
                    self.tue(Tut::Horcht);
                } else if weg.abs() < 3.0 || !self.gehen(weg.signum(), 1.25, delta) {
                    self.tue(Tut::LegtSich);
                    self.signals().angekommen().emit();
                } else {
                    self.koerper.bind_mut().zeige("waten", 1.0);
                }
            }
            Tut::Horcht => {
                if !drauf && self.seit > 0.8 {
                    self.tue(Tut::LegtSich);
                } else if self.reitet > GEDULD * 0.6 {
                    self.tue(Tut::Heim);
                }
            }
            _ => {
                if self.seit > 1.2 {
                    self.reitet = 0.0;
                    self.tue(if drauf { Tut::Schaut } else { Tut::Liegt });
                    if drauf {
                        self.reitet = -4.0;
                    }
                }
            }
        }
    }

    /// Es trägt ihn gerade.
    #[func]
    pub fn unterwegs(&self) -> bool {
        self.traegt && self.tut == Tut::Heim && self.auf_dem_ruecken()
    }

    fn er_schwimmt(&self) -> bool {
        let x = self.hauptperson.get_global_position().x;
        self.hauptperson.bind().zustand == Zustand::Schwimmt && (self.wo.x..self.wo.y).contains(&x)
    }

    /// Steht er gerade auf dem Rücken?
    #[func]
    pub fn auf_dem_ruecken(&self) -> bool {
        let er = self.hauptperson.get_global_position();
        let hier = self.base().get_global_position();
        self.hauptperson.is_on_floor()
            && (er.x - hier.x + 4.0).abs() < RUECKEN_HALB + 4.0
            && (er.y - (hier.y - self.hoch)).abs() < 5.0
    }

    // ------------------------------------------------------------ Bewegen

    /// Einen Schritt weit. Falsch, wenn dort sein Wasser aufhört.
    fn gehen(&mut self, richtung: f32, wie: f32, delta: f32) -> bool {
        let mut ort = self.base().get_global_position();
        let x = ort.x + richtung * TEMPO * wie * delta;
        if (x < self.wo.x && richtung < 0.0) || (x > self.wo.y && richtung > 0.0) {
            return false;
        }
        ort.x = x;
        if let Some(y) = self.boden.as_ref().and_then(|b| b.bind().hoehe_bei(x)) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
        if self.ton_pause <= 0.0 {
            self.ton_pause = 0.66;
            self.ton("brocken_schritt", -12.0, 360.0);
        }
        true
    }

    /// Der Rücken hebt sich mit ihm.
    fn aufstellen(&mut self, delta: f32) {
        let ziel = match self.tut {
            Tut::Liegt | Tut::Schaut | Tut::LegtSich => RUECKEN_LIEGT,
            _ => RUECKEN_STEHT,
        };
        self.hoch = hin_zu(self.hoch, ziel, 24.0 * delta);
        let ort = self.base().get_global_position() + Vector2::new(-4.0 * self.blick, -self.hoch);
        if let Some(r) = &mut self.ruecken {
            r.set_global_position(ort);
        }
    }

    /// Eine Nacht ist vergangen, es liegt wieder da wie ein Stein.
    #[func]
    pub fn neuer_tag(&mut self) {
        self.ausweichen_fertig();
        if !self.traegt {
            let mut ort = self.base().get_global_position();
            ort.x = self.lager;
            if let Some(y) = self.boden.as_ref().and_then(|b| b.bind().hoehe_bei(ort.x)) {
                ort.y = y;
            }
            self.base_mut().set_global_position(ort);
        }
        self.base_mut().reset_physics_interpolation();
        (self.unruhe, self.welle_seit, self.reitet) = (0.0, 99.0, 0.0);
        (self.staunt, self.haelt) = (0.0, false);
        self.fest(true);
        self.hoch = RUECKEN_LIEGT;
        self.tue(Tut::Liegt);
    }
}
