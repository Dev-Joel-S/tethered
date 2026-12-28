//! Das Tier in den verlassenen Häusern. Es sieht nicht, es hört. Schritte, Scherben, eine Dose oder ein bellender Hund
//! rufen es herbei, Schleichen und Stillstehen nicht. Vor dem Sprung duckt es sich, das ist die Warnung. Licht hält es
//! nicht aus. Es holt sich auch Hunde.
//!
//! Es läuft nicht mit der Physik, sondern auf Linien (boeden) und springt an festen Stellen (spruenge) dazwischen.
//! So kommt es überall hin und bleibt nirgends hängen.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::koerper::Koerper;
use crate::figuren::rudelhund::Rudelhund;
use crate::figuren::spielkatze::sie;
use crate::hilfe::{self, hin_zu, lerp, vorzeichen, zufall, zufallszahl};
use crate::spiel::klang;

/// Pixel pro Sekunde beim Streifen, beim Nachsehen und wenn es weiß, wo es hinwill.
const STREIFT: f32 = 33.0;
const SIEHT_NACH: f32 = 50.0;
const EILT: f32 = 92.0;
/// Was über ihm oder unter ihm ist, klingt weiter weg.
const DURCH_DIE_DECKE: f32 = 1.35;
/// So weit springt es jemanden an, und so nah muss es dafür kommen, wenn alles still ist.
const SPRUNGWEITE: f32 = 78.0;
/// So lange merkt es sich eine Stelle, an der es umsonst nachgesehen hat, und so breit ist sie.
const GEWOHNT: f32 = 25.0;
const EINE_ECKE: f32 = 70.0;
const STOESST_AN: f32 = 15.0;
/// So lange duckt es sich vorher.
const WARNUNG: f32 = 0.8;
/// So nah muss es bei der Landung sein.
const GRIFF: Vector2 = Vector2::new(15.0, 22.0);
/// Mit vollem Maul hört es so lange nichts.
const FRISST: f32 = 38.0;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Tut {
    #[default]
    Streift,
    Steht,
    /// Es hat etwas gehört. Es steht ganz still, und nur die Ohren drehen sich.
    Horcht,
    /// Es geht dorthin, wo es war.
    SiehtNach,
    /// Es ist da und tastet mit der Schnauze den Boden ab.
    Sucht,
    Duckt,
    Springt,
    /// Danebengesprungen.
    Faengt,
    Scheut,
    /// Es bringt einen Hund weg und frisst.
    Traegt,
    Frisst,
}

/// Wen will es holen?
#[derive(Clone, PartialEq)]
enum Beute {
    Er,
    Hund(Gd<Rudelhund>),
}

/// Unterwegs von einer Linie zur anderen, oder auf jemanden zu.
struct Satz {
    von: Vector2,
    nach: Vector2,
    zeit: f32,
    dauer: f32,
    hoch: f32,
    boden: usize,
    danach: Tut,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Jaeger {
    /// Worauf es läuft: von x bis x auf der Höhe y.
    #[export]
    pub boeden: PackedVector3Array,
    /// Wo es von einer Linie zur anderen kommt: x, y und x, y. Es geht in beide Richtungen.
    #[export]
    pub spruenge: PackedVector4Array,
    /// Hierher bringt es, was es gefangen hat, und hier ist es tagsüber oft.
    #[export]
    pub lager: Vector2,

    #[var]
    pub tut: Tut,
    #[var]
    pub pause: bool,
    #[var]
    pub erwischt_zahl: i32,
    #[var]
    pub geholt_zahl: i32,
    boden: usize,
    blick: f32,
    seit: f32,
    bis: f32,
    ziel: Vector2,
    /// 0 hat nichts gehört, 1 weiß genau, dass da jemand ist.
    #[var]
    pub wach: f32,
    zuletzt: Vector2,
    still: f32,
    /// Wo zuletzt etwas gelärmt hat, ohne dass jemand da war, wie oft, und wie lange es sich das noch merkt.
    gewohnt: Vector2,
    gewohnt_zahl: i32,
    gewohnt_noch: f32,
    beute: Option<Beute>,
    satz: Option<Satz>,
    /// Das Licht, vor dem es gerade zurückweicht (x).
    blendet: f32,
    satt: f32,
    ton_pause: f32,
    takt: i32,

    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Jaeger {
    fn ready(&mut self) {
        let er = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(er);
        self.blick = 1.0;
        let hier = self.ort();
        self.boden = self.boden_bei(hier).unwrap_or(0);
        self.bis = zufall(1.0, 3.0);
        self.tue(Tut::Steht);
        let mut ich = self.base_mut();
        ich.add_to_group("jaeger");
        ich.add_to_group("lauscher");
        ich.add_to_group("wurfziel");
        ich.set_physics_process_priority(6);
    }

    fn physics_process(&mut self, delta: f64) {
        if self.pause {
            return;
        }
        let delta = delta as f32;
        self.seit += delta;
        self.ton_pause -= delta;
        self.satt = (self.satt - delta).max(0.0);
        self.takt += 1;
        self.wach = (self.wach - delta * 0.055).max(0.0);
        self.still += delta;
        self.gewohnt_noch = (self.gewohnt_noch - delta).max(0.0);
        self.lauschen();
        if self.takt % 6 == 0 {
            self.hunde();
        }
        self.handeln(delta);
        let links = self.blick < 0.0;
        self.koerper.set_flip_h(links);
    }
}

#[godot_api]
impl Jaeger {
    #[constant]
    const STREIFT: i32 = Tut::Streift as i32;
    #[constant]
    const STEHT: i32 = Tut::Steht as i32;
    #[constant]
    const HORCHT: i32 = Tut::Horcht as i32;
    #[constant]
    const SIEHT_NACH: i32 = Tut::SiehtNach as i32;
    #[constant]
    const SUCHT: i32 = Tut::Sucht as i32;
    #[constant]
    const DUCKT: i32 = Tut::Duckt as i32;
    #[constant]
    const SPRINGT: i32 = Tut::Springt as i32;
    #[constant]
    const SCHEUT: i32 = Tut::Scheut as i32;
    #[constant]
    const FRISST: i32 = Tut::Frisst as i32;

    /// Es hat ihn.
    #[signal]
    pub fn erwischt(richtung: f32);

    fn ort(&self) -> Vector2 {
        self.base().get_global_position()
    }

    fn setze(&mut self, ort: Vector2) {
        self.base_mut().set_global_position(ort);
    }

    fn tue(&mut self, was: Tut) {
        self.tut = was;
        self.seit = 0.0;
    }

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    fn ton(&mut self, name: &str, laut: f32, weit: f32) {
        klang::spiele_bei(&self.to_gd().upcast(), name, laut, weit, 0.06);
    }

    /// Wie nah es ihm ist, 0 bis 1. Daraus wird, was man im Bauch spürt.
    #[func]
    pub fn gefahr(&self) -> f32 {
        if self.pause || matches!(self.tut, Tut::Frisst | Tut::Traegt) {
            return 0.0;
        }
        let weg = self.gehoert_von(self.hauptperson.get_global_position());
        let nah = (1.0 - weg / 260.0).clamp(0.0, 1.0);
        match self.tut {
            Tut::Duckt | Tut::Springt => 0.95,
            Tut::Horcht | Tut::SiehtNach | Tut::Sucht => 0.25 + 0.6 * nah,
            _ => 0.4 * nah,
        }
    }

    /// So weit weg klingt eine Stelle für seine Ohren.
    fn gehoert_von(&self, wo: Vector2) -> f32 {
        let weg = wo - self.ort();
        weg.x.abs() + (weg.y.abs() - 8.0).max(0.0) * DURCH_DIE_DECKE
    }

    // ------------------------------------------------------------ Hören

    fn taub(&self) -> bool {
        matches!(self.tut, Tut::Traegt | Tut::Frisst | Tut::Springt | Tut::Duckt)
    }

    /// Seine Schritte, seine Sprünge, seine Landungen.
    fn lauschen(&mut self) {
        let (weite, ort, da) = {
            let er = self.hauptperson.bind();
            (er.zu_hoeren(), self.hauptperson.get_global_position(), er.zustand != Zustand::Gefuehrt)
        };
        // Je öfter es ihn schon hatte, desto träger wird es.
        let weite = weite * (1.0 - 0.1 * self.erwischt_zahl.min(4) as f32);
        if weite > 0.0 && da && self.gehoert_von(ort) < weite {
            self.vernehmen(ort, 0.2 + 0.8 * (1.0 - self.gehoert_von(ort) / weite));
        }
    }

    /// Etwas hat Lärm gemacht. Auf welchem Stockwerk, muss es sich denken: dort, wo er am ehesten ist.
    #[func]
    fn hoeren(&mut self, x: f32, weite: f32) {
        let hier = self.ort();
        if (hier.x - x).abs() > weite {
            return;
        }
        let boden = self
            .boeden
            .as_slice()
            .iter()
            .filter(|b| x > b.x - 40.0 && x < b.y + 40.0)
            .min_by(|a, b| (a.z - hier.y).abs().total_cmp(&(b.z - hier.y).abs()));
        let y = boden.map_or(hier.y, |b| b.z);
        let ort = Vector2::new(x, y);
        if !self.kennt_es(ort) {
            self.vernehmen(ort, 0.55);
        }
    }

    /// Ein Geräusch an einer genauen Stelle, zum Beispiel ein Bellen.
    #[func]
    pub fn hoeren_bei(&mut self, ort: Vector2, weite: f32) {
        if self.gehoert_von(ort) < weite && !self.kennt_es(ort) {
            self.vernehmen(ort, 0.45);
        }
    }

    /// Dreimal sieht es an derselben Ecke nach. Lärmt es dort weiter und nie ist jemand da, ist es ihm egal.
    fn kennt_es(&mut self, ort: Vector2) -> bool {
        if self.taub() || self.pause {
            return true;
        }
        let dieselbe = self.gewohnt_noch > 0.0 && (ort.x - self.gewohnt.x).abs() < EINE_ECKE;
        if !dieselbe {
            (self.gewohnt, self.gewohnt_zahl) = (ort, 0);
        }
        // Was in einem Atemzug scheppert, zählt nur einmal.
        if !dieselbe || self.gewohnt_noch < GEWOHNT - 2.0 {
            self.gewohnt_zahl += 1;
            self.gewohnt_noch = GEWOHNT;
        }
        self.gewohnt_zahl > 3
    }

    fn vernehmen(&mut self, ort: Vector2, wie_laut: f32) {
        if self.taub() || self.pause {
            return;
        }
        self.wach = (self.wach + wie_laut * 0.6).min(1.0);
        self.zuletzt = ort;
        self.still = 0.0;
        match self.tut {
            Tut::Streift | Tut::Steht => {
                self.hinsehen(ort.x);
                self.tue(Tut::Horcht);
                self.bis = zufall(1.0, 1.4);
                self.ton("jaeger_klick", -11.0, 430.0);
            }
            // Beim zweiten Mal wartet es nicht mehr.
            Tut::Horcht if self.seit > 0.55 => self.nachsehen(ort),
            Tut::SiehtNach | Tut::Sucht => self.nachsehen(ort),
            _ => {}
        }
    }

    fn nachsehen(&mut self, ort: Vector2) {
        self.ziel = ort;
        if self.tut != Tut::SiehtNach {
            self.tue(Tut::SiehtNach);
        }
    }

    // ------------------------------------------------------------ Licht

    /// Reicht dort ein Licht hin, das es nicht aushält? Dann, wo es ist (x) und wie weit es reicht.
    fn licht_bei(&self, ort: Vector2, mehr: f32) -> Option<(f32, f32)> {
        let alle = self.base().get_tree().get_nodes_in_group("hell");
        alle.iter_shared().find_map(|l| {
            let l = l.try_cast::<Node2D>().ok()?;
            let weit = hilfe::zahl(&l.clone().call("haelt_ab", &[]));
            let weg = l.get_global_position() - ort;
            (weit > 0.0 && weg.x.abs() < weit + mehr && weg.y > -58.0 && weg.y < 14.0)
                .then(|| (l.get_global_position().x, weit))
        })
    }

    fn scheuen(&mut self, licht: f32) {
        self.blendet = licht;
        self.beute = None;
        if self.tut != Tut::Scheut {
            self.tue(Tut::Scheut);
            self.bis = zufall(2.6, 3.8);
            if self.ton_pause <= 0.0 {
                self.ton_pause = 2.5;
                self.ton("jaeger_faucht", -12.0, 380.0);
            }
        }
    }

    /// Ein Stein oder ein Schlag. Weh tut es ihm nicht, aber es weicht zurück.
    #[func]
    pub fn getroffen(&mut self) {
        if matches!(self.tut, Tut::Springt | Tut::Traegt | Tut::Frisst) {
            return;
        }
        let er = self.hauptperson.get_global_position().x;
        self.scheuen(er);
        self.bis = 1.6;
        self.wach = 0.7;
    }

    // ------------------------------------------------------------ Beute

    /// Bellt ein Hund oder läuft er ihm vor die Füße, ist er dran.
    fn hunde(&mut self) {
        if self.taub() || self.satt > 0.0 || self.tut == Tut::Scheut {
            return;
        }
        let hier = self.ort();
        let nah = self.base().get_tree().get_nodes_in_group("rudelhund").iter_shared().find_map(|h| {
            let h = h.try_cast::<Rudelhund>().ok()?;
            let weg = h.get_global_position() - hier;
            (!h.bind().fort && weg.x.abs() < SPRUNGWEITE && weg.y.abs() < 12.0).then_some(h)
        });
        if let Some(h) = nah
            && self.licht_bei(h.get_global_position(), 0.0).is_none()
        {
            self.ansetzen(Beute::Hund(h));
        }
    }

    fn beute_ort(&self) -> Option<Vector2> {
        match self.beute.as_ref()? {
            Beute::Er => Some(self.hauptperson.get_global_position()),
            Beute::Hund(h) => h.is_instance_valid().then(|| h.get_global_position()),
        }
    }

    fn ansetzen(&mut self, beute: Beute) {
        self.beute = Some(beute);
        if let Some(o) = self.beute_ort() {
            self.hinsehen(o.x);
        }
        self.koerper.bind_mut().spiele_neu("ducken", 1.0);
        self.ton("jaeger_atem", -7.0, 420.0);
        self.tue(Tut::Duckt);
    }

    /// Ist er hier zu holen? Nicht, wenn er in einer Tür steht, hinter etwas hockt oder ein Licht bei sich hat.
    fn holt(&self, ort: Vector2) -> bool {
        let er = self.hauptperson.bind();
        !matches!(er.zustand, Zustand::Gefuehrt | Zustand::Gestossen | Zustand::Versteckt)
            && er.steuerbar
            && !er.verborgen(self.ort().x)
            && self.licht_bei(ort, 0.0).is_none()
    }

    // ------------------------------------------------------------ Tun

    fn handeln(&mut self, delta: f32) {
        // Kommt Licht auf es zu, geht es weg, egal was gerade ist.
        if !matches!(self.tut, Tut::Springt | Tut::Traegt | Tut::Frisst | Tut::Scheut)
            && let Some((x, _)) = self.licht_bei(self.ort(), 10.0)
        {
            self.scheuen(x);
        }
        match self.tut {
            Tut::Steht => {
                self.zeige("stehen", 1.0);
                if self.seit > self.bis {
                    self.ziel = self.irgendwo();
                    self.tue(Tut::Streift);
                }
            }
            Tut::Streift if self.stoesst_an() => {
                // Leise war er, aber jetzt steht es vor ihm.
                self.ton("jaeger_klick", -9.0, 430.0);
                self.suche_hier();
            }
            Tut::Streift => {
                if self.gehe(self.ziel, STREIFT, delta) || self.seit > 24.0 {
                    self.tue(Tut::Steht);
                    self.bis = zufall(1.6, 4.5);
                }
            }
            Tut::Horcht => {
                self.hinsehen(self.zuletzt.x);
                self.zeige("horchen", 1.0);
                if self.seit > self.bis {
                    // War es nur ein einzelnes Knacken, lässt es das manchmal auf sich beruhen.
                    if self.wach > 0.22 {
                        self.nachsehen(self.zuletzt);
                    } else {
                        self.tue(Tut::Steht);
                        self.bis = zufall(0.8, 2.0);
                    }
                }
            }
            Tut::SiehtNach => self.hingehen(delta),
            Tut::Sucht => self.suchen(delta),
            Tut::Duckt => self.ducken(),
            Tut::Springt => self.fliegen(delta),
            Tut::Faengt => {
                self.zeige("schnuppern", 1.4);
                if self.seit > 1.0 {
                    self.suche_hier();
                }
            }
            Tut::Scheut => self.weichen(delta),
            Tut::Traegt => {
                if self.gehe(self.lager, 74.0, delta) || self.seit > 16.0 {
                    self.tue(Tut::Frisst);
                }
            }
            Tut::Frisst => {
                self.zeige("schnuppern", 0.7);
                if self.ton_pause <= 0.0 {
                    self.ton_pause = zufall(1.0, 2.2);
                    self.ton("schmatzen", -17.0, 300.0);
                }
                if self.seit > FRISST {
                    self.satt = 90.0;
                    self.tue(Tut::Steht);
                    self.bis = 3.0;
                }
            }
        }
    }

    fn hingehen(&mut self, delta: f32) {
        let hier = self.ort();
        let ziel = self.ziel;
        let gerade = self.still < 0.7;
        // Frisch gehört, auf seiner Höhe und nah genug: Dann springt es.
        let er = self.hauptperson.get_global_position();
        let nah = (er.x - hier.x).abs() < SPRUNGWEITE && (er.y - hier.y).abs() < 14.0;
        if gerade && nah && (self.zuletzt - er).length() < 40.0 && self.holt(er) {
            self.ansetzen(Beute::Er);
            return;
        }
        let tempo = if self.wach > 0.5 { EILT } else { SIEHT_NACH };
        if self.gehe(ziel, tempo, delta) || self.seit > 14.0 {
            self.suche_hier();
        }
    }

    fn suche_hier(&mut self) {
        self.ziel = self.ort();
        self.bis = zufall(3.4, 5.0);
        self.tue(Tut::Sucht);
    }

    fn stoesst_an(&self) -> bool {
        let hier = self.ort();
        let er = self.hauptperson.get_global_position();
        let schnauze = hier.x + self.blick * 24.0;
        let beruehrt = (er.x - schnauze).abs() < STOESST_AN || (er.x - hier.x).abs() < STOESST_AN;
        beruehrt && (er.y - hier.y).abs() < 14.0 && self.holt(er)
    }

    /// Mit der Schnauze am Boden, ein Stück hierhin und eins dorthin. Findet es ihn, dann durch Berühren.
    fn suchen(&mut self, delta: f32) {
        let hier = self.ort();
        if self.seit > 0.5 && self.stoesst_an() {
            self.ansetzen(Beute::Er);
            return;
        }
        let hin = (self.seit * 1.15).sin();
        let b = self.boeden.as_slice()[self.boden];
        let x = (self.ziel.x + 30.0 * hin).clamp(b.x, b.y);
        if (x - hier.x).abs() > 1.0 {
            self.blick = vorzeichen((self.seit * 1.15).cos());
        }
        let x = hin_zu(hier.x, x, 34.0 * delta);
        self.setze(Vector2::new(x, hier.y));
        self.zeige("schnuppern", 1.0);
        if self.ton_pause <= 0.0 {
            self.ton_pause = zufall(1.1, 1.8);
            self.ton("jaeger_wittert", -19.0, 300.0);
        }
        if self.seit > self.bis {
            self.wach = self.wach.min(0.3);
            self.tue(Tut::Steht);
            self.bis = zufall(0.6, 1.6);
        }
    }

    fn ducken(&mut self) {
        let Some(ort) = self.beute_ort() else {
            self.tue(Tut::Steht);
            return;
        };
        let hier = self.ort();
        // Bis kurz vorher dreht es sich mit. Danach steht fest, wohin es springt.
        let warnung = WARNUNG + 0.12 * self.erwischt_zahl.min(4) as f32;
        if self.seit < warnung - 0.22 {
            self.hinsehen(ort.x);
            self.ziel = ort;
        }
        if self.seit < warnung {
            return;
        }
        let b = self.boeden.as_slice()[self.boden];
        let nach = self.ziel.x.clamp(hier.x - SPRUNGWEITE - 12.0, hier.x + SPRUNGWEITE + 12.0).clamp(b.x, b.y);
        let weit = (nach - hier.x).abs();
        self.ton("schwung", -9.0, 420.0);
        self.satz = Some(Satz {
            von: hier,
            nach: Vector2::new(nach, hier.y),
            zeit: 0.0,
            dauer: 0.2 + weit / 330.0,
            hoch: 9.0 + weit * 0.09,
            boden: self.boden,
            danach: Tut::Faengt,
        });
        self.tue(Tut::Springt);
    }

    fn fliegen(&mut self, delta: f32) {
        let Some(s) = &mut self.satz else {
            self.tue(Tut::Steht);
            return;
        };
        s.zeit += delta;
        let t = (s.zeit / s.dauer).min(1.0);
        let mut ort = s.von.lerp(s.nach, t);
        // Nach oben zieht es sich erst hinauf und dann hinüber, nach unten umgekehrt.
        let steigt = s.nach.y - s.von.y;
        if steigt.abs() > 20.0 {
            let u = if steigt < 0.0 { 1.0 - (1.0 - t) * (1.0 - t) } else { t * t };
            ort.y = lerp(s.von.y, s.nach.y, u);
        }
        ort.y -= s.hoch * 4.0 * t * (1.0 - t);
        let (fertig, boden, danach) = (t >= 1.0, s.boden, s.danach);
        self.setze(ort);
        self.zeige("sprung", 0.0);
        self.koerper.set_frame(if t < 0.5 { 0 } else { 1 });
        if danach == Tut::Faengt && t > 0.35 && self.zugreifen() {
            return;
        }
        if fertig {
            self.boden = boden;
            self.satz = None;
            if danach == Tut::Faengt {
                self.beute = None;
                self.ton("landung", -13.0, 420.0);
                self.ziel = self.ort();
            }
            self.tut = danach;
            self.seit = 0.0;
        }
    }

    fn zugreifen(&mut self) -> bool {
        let hier = self.ort() + Vector2::new(self.blick * 10.0, 0.0);
        let Some(ort) = self.beute_ort() else {
            return false;
        };
        let weg = ort - hier;
        if weg.x.abs() > GRIFF.x || weg.y.abs() > GRIFF.y {
            return false;
        }
        let y = self.boeden.as_slice()[self.boden].z;
        match self.beute.clone() {
            Some(Beute::Er) if self.holt(ort) => {
                self.erwischt_zahl += 1;
                let richtung = self.blick;
                self.landen(y);
                self.tue(Tut::Faengt);
                self.beute = None;
                self.signals().erwischt().emit(richtung);
                true
            }
            Some(Beute::Hund(mut h)) if !h.bind().fort => {
                self.geholt_zahl += 1;
                h.bind_mut().geholt();
                self.ton("winseln", -7.0, 520.0);
                self.ton("raufen", -8.0, 520.0);
                self.landen(y);
                self.beute = None;
                self.ton_pause = 2.0;
                self.tue(Tut::Traegt);
                true
            }
            _ => false,
        }
    }

    fn landen(&mut self, y: f32) {
        let x = self.ort().x;
        self.satz = None;
        self.setze(Vector2::new(x, y));
    }

    /// Rückwärts, mit angelegten Ohren, und dann ganz weg.
    fn weichen(&mut self, delta: f32) {
        let hier = self.ort();
        let licht = self.licht_bei(hier, 14.0);
        if let Some((x, _)) = licht {
            self.blendet = x;
            self.seit = self.seit.min(self.bis - 0.6);
        }
        let weg = vorzeichen(hier.x - self.blendet + 0.01);
        self.blick = -weg;
        let b = self.boeden.as_slice()[self.boden];
        let x = (hier.x + weg * if licht.is_some() { 92.0 } else { 20.0 } * delta).clamp(b.x, b.y);
        let ecke = (x - hier.x).abs() < 0.01;
        self.setze(Vector2::new(x, hier.y));
        self.zeige("scheuen", 1.0);
        // Steht es mit dem Rücken zur Wand, springt es davon, auch durch das Licht.
        if (ecke && licht.is_some()) || self.seit > self.bis {
            self.wach = 0.0;
            self.ziel = self.weit_weg();
            self.tue(Tut::Streift);
            if ecke && licht.is_some() {
                self.fluechten();
            }
        }
    }

    fn fluechten(&mut self) {
        let hier = self.ort();
        let raus = self
            .ausgaenge(self.boden)
            .into_iter()
            .min_by(|a, b| (a.0.x - hier.x).abs().total_cmp(&(b.0.x - hier.x).abs()));
        if let Some((_, nach, boden)) = raus {
            self.abspringen(nach, boden, Tut::Steht);
            self.bis = 1.0;
        }
    }

    // ------------------------------------------------------------ Wege

    fn hinsehen(&mut self, x: f32) {
        let weg = x - self.ort().x;
        if weg.abs() > 4.0 {
            self.blick = weg.signum();
        }
    }

    fn boden_bei(&self, ort: Vector2) -> Option<usize> {
        let weit = |b: &Vector3| (b.x - ort.x).max(ort.x - b.y).max(0.0) + 2.0 * (b.z - ort.y).abs();
        let alle = self.boeden.as_slice();
        (0..alle.len()).min_by(|a, b| weit(&alle[*a]).total_cmp(&weit(&alle[*b])))
    }

    /// Von hier geht es dort weiter: Absprung, Landung und die neue Linie.
    fn ausgaenge(&self, boden: usize) -> Vec<(Vector2, Vector2, usize)> {
        let mut aus = Vec::new();
        for s in self.spruenge.as_slice() {
            let (a, b) = (Vector2::new(s.x, s.y), Vector2::new(s.z, s.w));
            let (Some(i), Some(j)) = (self.boden_bei(a), self.boden_bei(b)) else {
                continue;
            };
            if i == boden {
                aus.push((a, b, j));
            }
            if j == boden {
                aus.push((b, a, i));
            }
        }
        aus
    }

    /// Der erste Sprung auf dem kürzesten Weg dorthin. Nichts heißt, es ist schon auf der richtigen Linie.
    fn naechster_sprung(&self, ziel: Vector2) -> Option<(Vector2, Vector2, usize)> {
        type Schritt = (Vector2, Vector2, usize);
        let dort = self.boden_bei(ziel)?;
        if dort == self.boden {
            return None;
        }
        let n = self.boeden.len();
        let mut beste: Vec<(f32, Vector2, Option<Schritt>)> = vec![(f32::MAX, Vector2::ZERO, None); n];
        beste[self.boden] = (0.0, self.ort(), None);
        let mut offen = vec![self.boden];
        while let Some(i) = offen.pop() {
            let (kosten, wo, erster) = beste[i];
            for (ab, an, j) in self.ausgaenge(i) {
                let neu = kosten + (ab.x - wo.x).abs() + (ab - an).length() + 20.0;
                if neu < beste[j].0 {
                    beste[j] = (neu, an, erster.or(Some((ab, an, j))));
                    offen.push(j);
                }
            }
        }
        beste[dort].2
    }

    fn abspringen(&mut self, nach: Vector2, boden: usize, danach: Tut) {
        let von = self.ort();
        self.hinsehen(nach.x);
        let weit = (nach - von).length();
        self.satz = Some(Satz { von, nach, zeit: 0.0, dauer: 0.24 + weit / 260.0, hoch: 10.0, boden, danach });
        self.tue(Tut::Springt);
    }

    /// Geht zu einer Stelle, auch über mehrere Stockwerke. Wahr, wenn es da ist oder nicht weiterkommt.
    fn gehe(&mut self, ziel: Vector2, tempo: f32, delta: f32) -> bool {
        let hier = self.ort();
        let sprung = self.naechster_sprung(ziel);
        let b = self.boeden.as_slice()[self.boden];
        let x = sprung.map_or(ziel.x, |s| s.0.x).clamp(b.x, b.y);
        let weg = x - hier.x;
        if weg.abs() < 2.0 {
            let Some((_, nach, boden)) = sprung else {
                return true;
            };
            // Mitten ins Licht springt es nicht.
            if let Some((l, _)) = self.licht_bei(nach, 0.0) {
                self.scheuen(l);
                return false;
            }
            let danach = self.tut;
            self.abspringen(nach, boden, danach);
            return false;
        }
        self.blick = weg.signum();
        let neu = Vector2::new(hin_zu(hier.x, x, tempo * delta), hier.y);
        if self.tut != Tut::Traegt
            && let Some((l, _)) = self.licht_bei(neu + Vector2::new(self.blick * 14.0, 0.0), 0.0)
            && (l - neu.x) * self.blick > 0.0
        {
            self.scheuen(l);
            return false;
        }
        self.setze(neu);
        if tempo > 80.0 {
            self.zeige("eilen", tempo / 104.0);
        } else {
            self.zeige("laufen", tempo / 38.0);
        }
        false
    }

    fn irgendwo(&self) -> Vector2 {
        let alle = self.boeden.as_slice();
        let b = alle[zufallszahl(alle.len())];
        // Oft geht es dorthin, wo es zuletzt etwas gehört hat, oder in seine Nähe.
        let er = self.hauptperson.get_global_position().x;
        let mut x = zufall(b.x, b.y);
        for _ in 0..2 {
            let y = zufall(b.x, b.y);
            if (y - er).abs() < (x - er).abs() {
                x = y;
            }
        }
        Vector2::new(x, b.z)
    }

    fn weit_weg(&self) -> Vector2 {
        let hier = self.ort();
        let alle = self.boeden.as_slice();
        let b = alle.iter().max_by(|a, b| {
            let w = |b: &Vector3| ((b.x + b.y) / 2.0 - hier.x).abs() + 1.5 * (b.z - hier.y).abs();
            w(a).min(420.0).total_cmp(&w(b).min(420.0))
        });
        b.map_or(self.lager, |b| Vector2::new((b.x + b.y) / 2.0, b.z))
    }

    /// Macht die Katze Lärm, sieht es dort nach. Kommt es ihr zu nah, ist sie schneller.
    #[func]
    pub fn hinter_der_katze_her(&self) -> bool {
        self.tut == Tut::SiehtNach && sie().is_some_and(|k| (k.ort - self.zuletzt).length() < 30.0)
    }

    /// Eine Nacht ist vergangen. Es ist wieder in seinem Lager.
    #[func]
    pub fn neuer_tag(&mut self) {
        let ort = self.lager;
        self.boden = self.boden_bei(ort).unwrap_or(0);
        self.setze(ort);
        self.base_mut().reset_physics_interpolation();
        (self.beute, self.satz) = (None, None);
        (self.wach, self.satt, self.gewohnt_noch) = (0.0, 0.0, 0.0);
        self.tue(Tut::Steht);
        self.bis = zufall(3.0, 8.0);
    }
}
