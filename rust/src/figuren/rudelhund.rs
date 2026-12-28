//! Ein Hund aus dem Rudel. Er hat Hunger, Angst und wird müde, und das entscheidet, was er tut: schlafen, streunen,
//! fressen, Krähen jagen, jemanden wittern. Bevor er losrennt, steht er erst da und schaut und knurrt dann. Klettern
//! kann er nicht. Alles, was er von der Welt weiß, bekommt er vom Rudel, siehe rudel.rs.

use godot::classes::{CharacterBody2D, CollisionShape2D, ICharacterBody2D, RectangleShape2D};
use godot::prelude::*;

use crate::figuren::koerper::Koerper;
use crate::figuren::spielkatze::Sie;
use crate::gebiete::boden::PFOTEN;
use crate::hilfe::{self, hin_zu, vorzeichen, wurf, zufall, zufallszahl};
use crate::spiel::klang;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Art {
    /// Geht zuerst. Weicht er zurück, weichen alle.
    #[default]
    Gross,
    /// Läuft am schnellsten.
    Schnell,
    /// Bleibt, wo er ist, und bellt früh.
    Alt,
    /// Neugierig und feige.
    Jung,
}

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Tun {
    #[default]
    Steht,
    Liegt,
    Streunt,
    Frisst,
    Streitet,
    JagtKraehe,
    /// Hat etwas bemerkt und schaut.
    Schaut,
    Droht,
    Jagt,
    /// Geht dorthin, wo er etwas gehört oder zuletzt gesehen hat, und schnüffelt.
    Sucht,
    /// Er kommt nicht hin und bellt.
    Verbellt,
    Flieht,
    /// Etwas kommt vom Himmel. Er macht sich klein.
    Kauert,
    JagtKatze,
}

/// Was ein Hund von den anderen sieht.
#[derive(Clone, Copy)]
pub struct Anderer {
    pub ort: Vector2,
    pub tun: Tun,
}

/// Was gerade los ist.
pub struct Lage {
    /// Wo die Hauptperson steht. Nichts, wenn sie gerade nicht zu holen ist.
    pub er: Option<Vector2>,
    pub geduckt: bool,
    /// Er hält einen Stock vor sich, in diese Richtung (1 rechts, -1 links).
    pub stock: Option<f32>,
    /// Fackeln: wo sie sind und wie weit sie reichen.
    pub feuer: Vec<(Vector2, f32)>,
    /// Unter Brettern oder sonst wo, wo kein Hund hinpasst.
    pub drunter: bool,
    /// Hört man seine Schritte?
    pub laut: bool,
    /// Vor welchen Hunden ist er versteckt? In der Reihenfolge des Rudels.
    pub verborgen: Vec<bool>,
    pub revier: (f32, f32),
    pub sicht: f32,
    pub rudel: Vec<Anderer>,
    /// Futter, das irgendwo liegt.
    pub futter: Vec<Vector2>,
    /// Hier liegt immer etwas zu fressen.
    pub fressplatz: f32,
    /// Hier schlafen sie, und hierher verkriechen sie sich.
    pub lager: Vec<f32>,
    pub kraehen: Vec<Vector2>,
    /// Gleich kommen die Losen, oder sie sind schon da.
    pub verkriechen: bool,
    pub katze: Option<Sie>,
    pub katze_ruft: bool,
}

/// So viel höher ist er sicher.
pub const HOCH: f32 = 29.0;
/// So lange knurrt er mindestens, bevor er losrennt.
pub const KNURRT: f32 = 2.4;
/// Ist er so satt, ist ihm alles egal.
pub const SATT: f32 = 0.25;
const TRAB: f32 = 42.0;
/// So hoch springt er über etwas hinweg.
const HOPST: f32 = 24.0;
const HUNGER_NACH: f32 = 520.0;
const MUEDE_NACH: f32 = 150.0;
/// So weit über die Grenze geht er noch im Eifer.
const DRUEBER: f32 = 12.0;

#[derive(GodotClass)]
#[class(init, base = CharacterBody2D)]
pub struct Rudelhund {
    #[export]
    pub art: Art,
    #[export]
    #[init(val = "hund_gross".into())]
    pub blattname: GString,
    #[export]
    #[init(val = 0.5)]
    #[var]
    pub hunger: f32,
    #[var]
    pub angst: f32,
    #[export]
    #[init(val = 0.2)]
    #[var]
    pub muede: f32,
    #[export]
    pub spiegeln: bool,
    /// Liegt er am Anfang?
    #[export]
    pub liegt: bool,

    #[var]
    pub tun: Tun,
    /// Wie sehr er ihn bemerkt hat, ab 1 meint er es ernst.
    #[var]
    pub gewahr: f32,
    /// Der Jäger hat ihn geholt.
    #[var]
    pub fort: bool,
    /// Um ihn geht es dem Hund gerade.
    pub nummer: usize,
    #[var]
    #[init(val = 1.0)]
    pub blick: f32,
    seit: f32,
    bis: f32,
    /// Wohin er will (x), je nachdem was er tut.
    ziel: f32,
    schreck: f32,
    zuletzt: f32,
    /// So lange interessiert ihn niemand, an den er nicht herankommt.
    langweilt: f32,
    #[var]
    pub streit_pause: f32,
    bell_pause: f32,
    ton_pause: f32,
    blockiert: f32,
    /// Der Alte geht immer wieder hierher zurück.
    zuhause: f32,
    /// Steht sie schon auf seiner anderen Seite?
    herum: bool,
    /// So lange gibt es für ihn nur die Katze.
    katze_noch: f32,
    pub frisst_bei: Option<f32>,

    #[var]
    #[init(node = "Koerper")]
    pub koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::new(hilfe::schwerkraft))]
    schwerkraft: OnReady<f32>,

    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Rudelhund {
    fn ready(&mut self) {
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(14.0, 12.0));
        self.base().get_node_as::<CollisionShape2D>("Form").set_shape(&kasten);
        let blatt = self.blattname.clone();
        self.koerper.bind_mut().set_blattname(blatt);
        self.blick = if self.spiegeln { -1.0 } else { 1.0 };
        self.zuhause = self.ort().x;
        self.streit_pause = zufall(6.0, 14.0);
        self.bis = zufall(1.0, 5.0);
        if self.liegt {
            self.tun = Tun::Liegt;
            self.bis = 40.0;
        }
        self.base_mut().add_to_group("rudelhund");
        self.base_mut().add_to_group("wurfziel");
    }
}

#[godot_api]
impl Rudelhund {
    #[func]
    pub fn satt(&self) -> bool {
        self.hunger < SATT
    }

    pub fn rang(&self) -> i32 {
        match self.art {
            Art::Gross => 4,
            Art::Schnell => 3,
            Art::Alt => 2,
            Art::Jung => 1,
        }
    }

    fn rennt(&self) -> f32 {
        match self.art {
            Art::Gross => 80.0,
            Art::Schnell => 94.0,
            Art::Alt => 54.0,
            Art::Jung => 76.0,
        }
    }

    fn ort(&self) -> Vector2 {
        self.base().get_global_position()
    }

    pub fn tue(&mut self, was: Tun) {
        if self.tun != was {
            self.tun = was;
            self.seit = 0.0;
            self.frisst_bei = None;
        }
    }

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    fn ton(&mut self, name: &str, laut: f32, weit: f32) {
        klang::spiele_bei(&self.to_gd().upcast(), name, laut, weit, 0.08);
    }

    #[func]
    pub fn bellt(&mut self) {
        if self.bell_pause > 0.0 {
            return;
        }
        self.bell_pause = zufall(0.55, 1.5);
        let (name, laut) = match self.art {
            Art::Gross => ("bellen_tief", -8.0),
            Art::Alt => ("bellen_tief", -11.0),
            Art::Schnell => ("bellen_hell", -11.0),
            Art::Jung => ("bellen_jung", -15.0),
        };
        self.ton(name, laut, 620.0);
        self.koerper.bind_mut().spiele_neu("bellen", 1.0);
        // Das hört auch, wer in den Häusern wohnt.
        let hier = self.ort();
        self.base().get_tree().call_group("jaeger", "hoeren_bei", &[hier.to_variant(), 330.0.to_variant()]);
    }

    /// Etwas hat ihn erschreckt.
    pub fn erschrecken(&mut self, wie_sehr: f32, von: f32) {
        self.angst = (self.angst + wie_sehr).min(1.2);
        self.schreck = von;
        if self.angst > 0.6 && self.tun != Tun::Flieht {
            self.ton("winseln", -12.0, 420.0);
            self.tue(Tun::Flieht);
            self.gewahr = 0.0;
        } else if matches!(self.tun, Tun::Droht | Tun::Jagt | Tun::Verbellt) {
            // Er zuckt zurück und fängt noch einmal von vorn an.
            self.seit = 0.0;
            self.tue(Tun::Droht);
            self.seit = -0.6;
        } else if self.tun == Tun::Liegt {
            self.tue(Tun::Steht);
        }
    }

    /// Ein Stein hat ihn getroffen. Den Großen beeindruckt erst der dritte.
    #[func]
    pub fn getroffen(&mut self) {
        let wie_sehr = match self.art {
            Art::Gross => 0.32,
            Art::Schnell => 0.5,
            Art::Alt => 0.45,
            Art::Jung => 1.0,
        };
        let von = self.ort().x + self.blick * 30.0;
        self.ton("winseln", -10.0, 420.0);
        self.erschrecken(wie_sehr, von);
    }

    pub fn streiten(&mut self, dauer: f32) {
        self.tue(Tun::Streitet);
        self.bis = dauer;
        self.streit_pause = zufall(14.0, 32.0);
    }

    /// Er hat den Streit verloren und macht sich danach davon.
    pub fn unterlegen(&mut self, von: f32) {
        self.angst = 0.62;
        self.schreck = von;
    }

    /// Dort hat etwas geklappert.
    pub fn horcht(&mut self, x: f32) {
        let ganz_nah = (x - self.ort().x).abs() < 30.0;
        if ganz_nah {
            self.erschrecken(if self.art == Art::Jung { 0.7 } else { 0.12 }, x);
        }
        if matches!(self.tun, Tun::Jagt | Tun::Flieht | Tun::Kauert | Tun::Streitet | Tun::JagtKatze) {
            return;
        }
        if self.tun == Tun::Frisst && self.hunger > 0.4 {
            return;
        }
        self.ziel = x;
        self.bis = zufall(2.6, 4.2);
        self.tue(Tun::Sucht);
        self.seit = -0.35;
        self.gewahr = self.gewahr.min(0.4);
    }

    /// Ein anderer schlägt an.
    pub fn alarm(&mut self, x: f32) {
        if matches!(self.tun, Tun::Flieht | Tun::Kauert | Tun::Jagt | Tun::Droht | Tun::JagtKatze) || self.satt() {
            return;
        }
        if matches!(self.tun, Tun::Sucht) && (self.ziel - x).abs() < 60.0 {
            return;
        }
        self.ziel = x;
        self.bis = zufall(2.0, 3.6);
        self.tue(Tun::Sucht);
        self.seit = -zufall(0.3, 0.9);
    }

    /// Der Jäger hat ihn. Bis morgen ist er nicht mehr da.
    pub fn geholt(&mut self) {
        self.fort = true;
        self.gewahr = 0.0;
        self.tue(Tun::Liegt);
        let mut ich = self.base_mut();
        ich.hide();
        ich.set_velocity(Vector2::ZERO);
        // Weit weg, damit ihn niemand mehr mitzählt.
        ich.set_global_position(Vector2::new(0.0, -2000.0));
    }

    /// Am nächsten Morgen: woanders, ausgeruht, und irgendwas haben sie nachts schon gefunden.
    pub fn neuer_tag(&mut self, x: f32, hunger: f32) {
        let y = {
            let von = Vector2::new(x, 150.0);
            let unten = von + Vector2::new(0.0, 120.0);
            hilfe::strahl(self.base().get_world_2d(), von, unten, PFOTEN, None).map_or(200.0, |t| t.ort.y)
        };
        let mut ich = self.base_mut();
        ich.set_global_position(Vector2::new(x, y - 0.5));
        ich.set_velocity(Vector2::ZERO);
        ich.reset_physics_interpolation();
        drop(ich);
        self.fort = false;
        self.base_mut().show();
        (self.hunger, self.angst, self.gewahr) = (hunger, 0.0, 0.0);
        self.muede = zufall(0.1, 0.8);
        (self.langweilt, self.katze_noch) = (0.0, 0.0);
        self.tue(if self.muede > 0.55 || self.art == Art::Alt { Tun::Liegt } else { Tun::Steht });
        self.bis = zufall(4.0, 14.0);
    }

    // ------------------------------------------------------------ Ein Bild

    pub fn schritt(&mut self, delta: f32, l: &Lage) {
        if self.fort {
            return;
        }
        self.seit += delta;
        self.hunger = (self.hunger + delta / HUNGER_NACH).min(1.0);
        self.angst = (self.angst - delta * 0.05).max(0.0);
        let ruht = matches!(self.tun, Tun::Liegt | Tun::Kauert);
        self.muede = (self.muede + delta / if ruht { -45.0 } else { MUEDE_NACH }).clamp(0.0, 1.0);
        for t in [
            &mut self.streit_pause,
            &mut self.bell_pause,
            &mut self.ton_pause,
            &mut self.langweilt,
            &mut self.katze_noch,
        ] {
            *t -= delta;
        }
        // Vor Feuer weicht jeder aus.
        let hier = self.ort();
        let brennt = l.feuer.iter().find(|(o, weit)| (o.x - hier.x).abs() < *weit && (o.y - hier.y).abs() < 60.0);
        if let Some((o, _)) = brennt
            && !matches!(self.tun, Tun::Flieht | Tun::Kauert)
        {
            self.erschrecken(0.75, o.x);
        }
        self.wahrnehmen(delta, l);
        self.entscheiden(l);
        self.handeln(delta, l);
        let links = self.blick < 0.0;
        self.koerper.set_flip_h(links);
    }

    /// Sieht er ihn gerade?
    fn sieht(&self, l: &Lage) -> bool {
        let Some(er) = l.er else {
            return false;
        };
        if self.tun == Tun::Liegt || l.verborgen.get(self.nummer).copied().unwrap_or(false) {
            return false;
        }
        let hier = self.ort();
        let weg = er - hier;
        let mut weit = l.sicht;
        if l.geduckt {
            weit *= 0.5;
        }
        if weg.x * self.blick < 0.0 {
            weit *= 0.4;
        }
        if weg.y < -HOCH {
            weit *= 0.8;
        }
        if weg.x.abs() > weit || weg.y.abs() > 130.0 {
            return false;
        }
        let kopf = er + Vector2::new(0.0, if l.geduckt { -11.0 } else { -24.0 });
        hilfe::strahl(self.base().get_world_2d(), hier + Vector2::new(self.blick * 6.0, -13.0), kopf, 1, None).is_none()
    }

    fn wahrnehmen(&mut self, delta: f32, l: &Lage) {
        let Some(er) = l.er else {
            self.gewahr = (self.gewahr - delta * 0.6).max(0.0);
            return;
        };
        let weg = er - self.ort();
        let oben = weg.y < -HOCH;
        let hoert = l.laut && weg.x.abs() < if self.tun == Tun::Liegt { 34.0 } else { 54.0 } && weg.y.abs() < 40.0;
        if self.sieht(l) {
            let nah = 1.0 - (weg.x.abs() / l.sicht).min(1.0);
            let wach = if self.art == Art::Alt { 1.5 } else { 1.0 };
            self.gewahr += delta * wach * (0.22 + 0.8 * nah) * if l.geduckt { 0.65 } else { 1.0 };
            self.zuletzt = er.x;
        } else if hoert {
            self.gewahr += delta * 0.55;
            self.zuletzt = er.x;
        } else {
            self.gewahr -= delta * if self.tun == Tun::Jagt { 1.3 } else { 0.4 };
        }
        // Satt schaut er nur. Auch wer unerreichbar da oben oder unter den Brettern sitzt, wird irgendwann langweilig.
        let hoechstens = if self.satt() || ((oben || l.drunter) && self.langweilt > 0.0) { 0.7 } else { 1.3 };
        self.gewahr = self.gewahr.clamp(0.0, hoechstens);
    }

    fn im_revier(x: f32, l: &Lage) -> bool {
        x > l.revier.0 - DRUEBER && x < l.revier.1 + DRUEBER
    }

    /// Was ist gerade am wichtigsten?
    fn entscheiden(&mut self, l: &Lage) {
        if l.verkriechen {
            if self.tun != Tun::Kauert {
                self.ziel = self.naechstes(&l.lager);
                self.tue(Tun::Kauert);
                self.gewahr = 0.0;
            }
            return;
        }
        if self.tun == Tun::Kauert {
            self.tue(Tun::Steht);
            self.bis = zufall(1.5, 4.0);
        }
        if self.tun == Tun::Flieht {
            if self.angst < 0.3 && self.seit > 2.5 {
                self.tue(Tun::Steht);
                self.bis = zufall(1.0, 2.5);
            }
            return;
        }
        if self.tun == Tun::Streitet {
            return;
        }
        // Futter geht vor.
        if self.hunger > 0.12
            && self.tun != Tun::Frisst
            && let Some(f) = l
                .futter
                .iter()
                .filter(|f| (f.x - self.ort().x).abs() < 250.0 && (f.y - self.ort().y).abs() < 12.0)
                .map(|f| f.x)
                .min_by(|a, b| self.weit(*a).total_cmp(&self.weit(*b)))
            && Self::im_revier(f, l)
        {
            self.ziel = f;
            self.tue(Tun::Frisst);
            return;
        }
        if self.tun == Tun::Frisst {
            return;
        }
        if let Some(k) = l.katze {
            let weg = k.ort - self.ort();
            let nah = weg.x.abs() < 105.0 && weg.y.abs() < 40.0;
            if (nah || (l.katze_ruft && weg.x.abs() < 230.0)) && Self::im_revier(k.ort.x, l) && self.art != Art::Alt {
                self.katze_noch = self.katze_noch.max(if l.katze_ruft { 4.5 } else { 1.6 });
            }
            if self.katze_noch > 0.0 && Self::im_revier(k.ort.x, l) {
                self.tue(Tun::JagtKatze);
                return;
            }
        }
        if self.tun == Tun::JagtKatze {
            self.tue(Tun::Steht);
            self.bis = zufall(1.0, 2.0);
        }
        self.wegen_ihm(l);
    }

    fn weit(&self, x: f32) -> f32 {
        (x - self.ort().x).abs()
    }

    fn naechstes(&self, wo: &[f32]) -> f32 {
        wo.iter().copied().min_by(|a, b| self.weit(*a).total_cmp(&self.weit(*b))).unwrap_or(self.ort().x)
    }

    /// Jemand ist hier, der nicht hierher gehört.
    fn wegen_ihm(&mut self, l: &Lage) {
        let er = l.er.unwrap_or(Vector2::new(self.zuletzt, self.ort().y));
        let drin = Self::im_revier(er.x, l) && l.er.is_some();
        let oben = er.y < self.ort().y - HOCH;
        let andere_jagen = l.rudel.iter().enumerate().any(|(i, a)| {
            i != self.nummer && matches!(a.tun, Tun::Jagt | Tun::Droht) && (a.ort.x - self.ort().x).abs() < 320.0
        });
        // Steht er mit dem Stock vor ihm, traut er sich nicht heran.
        let gehalten = l.stock.is_some_and(|blick| (self.ort().x - er.x) * blick > 0.0) && self.weit(er.x) < 74.0;
        match self.tun {
            Tun::Jagt if gehalten => {
                self.tue(Tun::Droht);
                self.herum = true;
            }
            Tun::Droht if gehalten && self.gewahr > 0.2 => self.seit = self.seit.min(KNURRT * 0.5),
            Tun::Jagt => {
                if oben || !drin || l.drunter || self.blockiert > 0.5 {
                    self.tue(Tun::Verbellt);
                    self.bis = zufall(4.5, 6.5);
                } else if self.gewahr <= 0.15 {
                    self.verloren();
                }
            }
            Tun::Droht => {
                if self.gewahr <= 0.2 {
                    self.verloren();
                } else if oben || !drin || l.drunter {
                    self.tue(Tun::Verbellt);
                    self.bis = zufall(4.0, 6.0);
                } else if self.seit > KNURRT && self.art != Art::Alt && (self.herum || self.art != Art::Schnell) {
                    if self.art == Art::Jung && !andere_jagen {
                        self.tue(Tun::Verbellt);
                        self.bis = zufall(2.0, 4.0);
                    } else {
                        self.tue(Tun::Jagt);
                        self.blockiert = 0.0;
                        self.bellt();
                    }
                }
            }
            Tun::Verbellt => {
                if self.seit > self.bis || self.gewahr <= 0.1 {
                    self.langweilt = 9.0;
                    self.gewahr = self.gewahr.min(0.3);
                    // Er gibt auf und trottet davon.
                    let weg = if self.weit(l.revier.0) < 260.0 || (wurf() < 0.5 && self.weit(l.revier.1) > 260.0) {
                        1.0
                    } else {
                        -1.0
                    };
                    self.ziel = self.ort().x + weg * zufall(170.0, 300.0);
                    self.tue(Tun::Streunt);
                } else if drin
                    && !oben
                    && !l.drunter
                    && self.gewahr >= 1.0
                    && self.seit > 0.8
                    && self.art != Art::Alt
                    && self.blockiert <= 0.0
                {
                    let traut = self.art != Art::Jung || andere_jagen;
                    if traut {
                        self.tue(Tun::Droht);
                    }
                }
            }
            _ => {
                if self.gewahr >= 1.0 && drin && !self.satt() {
                    self.tue(if self.art == Art::Alt || oben || l.drunter { Tun::Verbellt } else { Tun::Droht });
                    // Nur wenn schon ein anderer vor ihm steht, sonst knurrt auch sie von vorn.
                    self.herum = !andere_jagen;
                    self.ziel = (er.x + vorzeichen(er.x - self.ort().x + 0.01) * 78.0).clamp(l.revier.0, l.revier.1);
                    self.bis = zufall(4.0, 6.0);
                    self.ton_pause = 0.0;
                } else if self.gewahr > 0.3 && self.langweilt <= 0.0 && !matches!(self.tun, Tun::Schaut | Tun::Sucht) {
                    self.tue(Tun::Schaut);
                } else if self.tun == Tun::Schaut && self.gewahr < 0.12 {
                    self.tue(Tun::Steht);
                    self.bis = zufall(0.5, 1.5);
                }
            }
        }
    }

    fn verloren(&mut self) {
        self.ziel = self.zuletzt;
        self.bis = zufall(3.0, 4.5);
        self.tue(Tun::Sucht);
    }

    // ------------------------------------------------------------ Tun

    fn handeln(&mut self, delta: f32, l: &Lage) {
        let hier = self.ort();
        match self.tun {
            Tun::Steht => {
                self.stehen(delta);
                self.zeige("stehen", 1.0);
                if self.seit > self.bis {
                    self.vorhaben(l);
                }
            }
            Tun::Liegt => {
                self.stehen(delta);
                let schlaeft = self.gewahr < 0.2;
                let jetzt = self.koerper.bind().bewegung().to_string();
                match (schlaeft, jetzt.as_str()) {
                    (true, _) => self.zeige("liegen", 0.8),
                    (false, "heben") if self.koerper.is_playing() => {}
                    (false, "heben" | "wach") => self.zeige("wach", 1.0),
                    (false, _) => self.koerper.bind_mut().spiele_neu("heben", 1.0),
                }
                let ausgeschlafen = self.muede <= 0.02 && (self.art != Art::Alt || self.hunger > 0.85);
                if self.gewahr > 0.55 || (self.seit > self.bis && ausgeschlafen) {
                    self.tue(Tun::Steht);
                    self.bis = zufall(0.6, 2.0);
                }
            }
            Tun::Streunt => {
                let da = self.lauf(self.ziel, TRAB, delta, l);
                if da || self.seit > 9.0 || self.blockiert > 0.4 {
                    self.tue(Tun::Steht);
                    self.bis = zufall(0.8, 3.4);
                }
            }
            Tun::Frisst => self.fressen(delta, l),
            Tun::Streitet => {
                self.stehen(delta);
                self.zeige("streiten", 1.0);
                if self.seit > self.bis {
                    if self.angst > 0.5 {
                        self.ton("winseln", -15.0, 360.0);
                        self.tue(Tun::Flieht);
                    } else {
                        self.tue(Tun::Steht);
                        self.bis = zufall(0.4, 1.2);
                    }
                }
            }
            Tun::JagtKraehe => {
                let nah = l.kraehen.iter().map(|k| k.x).min_by(|a, b| self.weit(*a).total_cmp(&self.weit(*b)));
                match nah.filter(|k| self.weit(*k) < 260.0 && self.seit < 5.0) {
                    Some(k) => {
                        let tempo = if self.weit(k) > 130.0 { TRAB * 0.7 } else { self.rennt() };
                        self.lauf(k, tempo, delta, l);
                    }
                    None => {
                        self.stehen(delta);
                        if self.weit(self.ziel) < 70.0 {
                            self.bellt();
                        }
                        self.tue(Tun::Steht);
                        self.bis = zufall(1.4, 3.0);
                    }
                }
            }
            Tun::Schaut => {
                self.stehen(delta);
                self.hinsehen(self.zuletzt);
                self.zeige("wittern", 1.0);
            }
            Tun::Droht => {
                // Die Schnelle läuft erst an ihm vorbei und steht dann auf der anderen Seite.
                if self.art == Art::Schnell && !self.herum {
                    let ziel = self.ziel;
                    if self.lauf(ziel, self.rennt() * 0.9, delta, l) || self.seit > 2.2 || self.blockiert > 0.3 {
                        self.herum = true;
                        self.seit = 0.0;
                    }
                    return;
                }
                self.hinsehen(self.zuletzt);
                if self.ton_pause <= 0.0 {
                    self.ton_pause = 1.3;
                    self.ton("knurren", -9.0, 460.0);
                }
                // Vor dem Stock weicht er zurück.
                if l.stock.is_some_and(|blick| (hier.x - self.zuletzt) * blick > 0.0) && self.weit(self.zuletzt) < 48.0
                {
                    let weg = vorzeichen(hier.x - self.zuletzt);
                    self.lauf(hier.x + weg * 40.0, 58.0, delta, l);
                    self.blick = -weg;
                    self.zeige("knurren", 1.0);
                    return;
                }
                // Langsam kommt er dabei näher.
                if self.seit > 0.5 && self.weit(self.zuletzt) > 90.0 {
                    self.lauf(self.zuletzt, 22.0, delta, l);
                    self.zeige("pirschen", 0.8);
                } else {
                    self.stehen(delta);
                    self.zeige("knurren", 1.0);
                }
            }
            Tun::Jagt => {
                let ziel = l.er.map_or(self.zuletzt, |e| if self.gewahr > 0.4 { e.x } else { self.zuletzt });
                if self.weit(ziel) < 40.0 && self.base().is_on_floor() && self.seit > 0.3 {
                    self.absprung(-118.0);
                }
                self.lauf(ziel, self.rennt(), delta, l);
            }
            Tun::Sucht => {
                if self.seit < 0.0 {
                    self.stehen(delta);
                    self.hinsehen(self.ziel);
                    self.zeige("wittern", 1.0);
                    return;
                }
                let ziel = self.ziel.clamp(l.revier.0, l.revier.1);
                if self.lauf(ziel, TRAB * 1.35, delta, l) || self.blockiert > 0.4 {
                    self.zeige(if self.koerper.bind().bewegung() == "fressen" { "fressen" } else { "stehen" }, 0.45);
                    if self.bis > 0.0 {
                        self.zeige("fressen", 0.45);
                    }
                    self.bis -= delta;
                    if self.bis <= 0.0 {
                        self.tue(Tun::Steht);
                        self.bis = zufall(0.8, 2.0);
                    }
                } else if self.seit > 8.0 {
                    self.tue(Tun::Steht);
                    self.bis = 1.0;
                }
            }
            Tun::Verbellt => {
                let er = l.er.map_or(self.zuletzt, |e| e.x);
                let unten = er.clamp(l.revier.0, l.revier.1);
                let naeher = if self.art == Art::Alt { false } else { self.weit(unten) > 34.0 };
                if naeher && self.blockiert <= 0.4 {
                    self.lauf(unten, self.rennt() * 0.8, delta, l);
                } else {
                    self.stehen(delta);
                    self.hinsehen(er);
                    self.bellt();
                    if !self.koerper.is_playing() {
                        self.zeige("wittern", 1.0);
                    }
                }
            }
            Tun::Flieht => {
                let weg = vorzeichen(hier.x - self.schreck + 0.01);
                let weit = (hier.x + weg * 190.0).clamp(l.revier.0 + 8.0, l.revier.1 - 8.0);
                // In der Ecke bleibt nur, klein zu werden.
                if (weit - hier.x).abs() < 6.0 || self.blockiert > 0.4 {
                    self.stehen(delta);
                    self.zeige("ducken", 1.0);
                } else {
                    let tempo = if self.angst > 0.45 { self.rennt() } else { 60.0 };
                    self.lauf(weit, tempo, delta, l);
                    if self.angst <= 0.45 {
                        self.zeige("kriechen", 1.0);
                    }
                }
            }
            Tun::Kauert => {
                let platz = self.ziel + (self.nummer as f32 - 2.0) * 9.0;
                if self.seit < zufall(0.4, 0.8) {
                    self.stehen(delta);
                    self.zeige("wittern", 1.0);
                } else if self.lauf(platz, 88.0, delta, l) || self.seit > 14.0 {
                    self.zeige("ducken", 1.0);
                    if wurf() < delta * 0.05 {
                        self.ton("winseln", -24.0, 260.0);
                    }
                }
            }
            Tun::JagtKatze => {
                let Some(k) = l.katze else {
                    self.katze_noch = 0.0;
                    self.stehen(delta);
                    return;
                };
                let weg = k.ort - hier;
                if weg.y < -HOCH || weg.x.abs() < 26.0 {
                    // Mit Krallen will er dann doch nichts zu tun haben.
                    self.stehen(delta);
                    self.hinsehen(k.ort.x);
                    self.bellt();
                    if !self.koerper.is_playing() {
                        self.zeige("knurren", 1.0);
                    }
                } else {
                    self.lauf(k.ort.x, self.rennt(), delta, l);
                }
            }
        }
    }

    /// Nichts los. Was liegt an?
    fn vorhaben(&mut self, l: &Lage) {
        let hier = self.ort().x;
        if self.art == Art::Alt && self.hunger < 0.85 {
            // Er legt sich einfach wieder hin.
            if self.weit(self.zuhause) > 20.0 {
                self.ziel = self.zuhause;
                self.tue(Tun::Streunt);
                return;
            }
            self.tue(Tun::Liegt);
            self.bis = 40.0;
            return;
        }
        if self.muede > 0.75 {
            self.ziel = self.naechstes(&l.lager) + zufall(-26.0, 26.0);
            if self.weit(self.ziel) < 34.0 {
                self.tue(Tun::Liegt);
                self.bis = zufall(12.0, 30.0);
            } else {
                self.tue(Tun::Streunt);
            }
            return;
        }
        let kraehe = l.kraehen.iter().any(|k| self.weit(k.x) < 230.0);
        if kraehe && wurf() < 0.3 {
            self.ziel = hier;
            self.tue(Tun::JagtKraehe);
        } else if self.hunger > 0.5 && (self.art == Art::Alt || wurf() < 0.6) {
            self.ziel = l.fressplatz + zufall(-20.0, 20.0);
            self.tue(Tun::Frisst);
        } else if self.art == Art::Jung && wurf() < 0.5 {
            // Die Jungen laufen gern jemandem hinterher.
            let i = zufallszahl(l.rudel.len());
            self.ziel = (l.rudel[i].ort.x + zufall(-24.0, 24.0)).clamp(l.revier.0, l.revier.1);
            self.tue(Tun::Streunt);
        } else {
            self.ziel = (hier + zufall(-330.0, 330.0)).clamp(l.revier.0 + 10.0, l.revier.1 - 10.0);
            self.tue(Tun::Streunt);
        }
    }

    fn fressen(&mut self, delta: f32, l: &Lage) {
        // Liegt dort etwas, das ihm jemand hingeworfen hat? Sonst ist es der Fressplatz.
        let geworfen = l.futter.iter().map(|f| f.x).find(|f| (f - self.ziel).abs() < 40.0);
        let am_platz = (self.ziel - l.fressplatz).abs() < 30.0;
        if geworfen.is_none() && !am_platz {
            self.tue(Tun::Steht);
            self.bis = zufall(0.8, 2.0);
            return;
        }
        if let Some(f) = geworfen {
            self.ziel = f;
        }
        let tempo = if geworfen.is_some() { self.rennt() } else { TRAB };
        let seite = if self.nummer.is_multiple_of(2) { -9.0 } else { 9.0 };
        if !self.lauf(self.ziel + seite, tempo, delta, l) && self.blockiert < 0.5 {
            return;
        }
        self.hinsehen(self.ziel);
        self.zeige("fressen", 1.0);
        self.frisst_bei = Some(self.ziel);
        if self.ton_pause <= 0.0 {
            self.ton_pause = zufall(0.7, 1.6);
            self.ton("schmatzen", -19.0, 260.0);
        }
        // Vom Abfall wird man langsamer satt, und nie ganz.
        let (bis, schnell) = if geworfen.is_some() { (0.0, 9.0) } else { (0.3, 36.0) };
        self.hunger = (self.hunger - delta / schnell).max(bis);
        if self.hunger <= bis {
            self.tue(Tun::Steht);
            self.bis = zufall(1.0, 3.0);
        }
    }

    // ------------------------------------------------------------ Laufen

    fn hinsehen(&mut self, x: f32) {
        let weg = x - self.ort().x;
        if weg.abs() > 3.0 {
            self.blick = weg.signum();
        }
    }

    fn absprung(&mut self, hoch: f32) {
        let mut v = self.base().get_velocity();
        if v.y > hoch {
            v.y = hoch;
            self.base_mut().set_velocity(v);
        }
    }

    fn stehen(&mut self, delta: f32) {
        self.bewege(0.0, delta);
        self.blockiert = (self.blockiert - delta).max(0.0);
    }

    fn bewege(&mut self, ziel: f32, delta: f32) {
        let mut v = self.base().get_velocity();
        let kraft = if self.base().is_on_floor() { 420.0 } else { 520.0 };
        v.x = hin_zu(v.x, ziel, kraft * delta);
        v.y = (v.y + *self.schwerkraft * delta).min(330.0);
        self.base_mut().set_velocity(v);
        self.base_mut().move_and_slide();
    }

    /// Läuft hin und springt über Kisten und Löcher. Wahr, wenn er da ist.
    fn lauf(&mut self, ziel: f32, tempo: f32, delta: f32, l: &Lage) -> bool {
        let ziel = ziel.clamp(l.revier.0 - DRUEBER, l.revier.1 + DRUEBER);
        let hier = self.ort();
        let weg = ziel - hier.x;
        let am_boden = self.base().is_on_floor();
        if weg.abs() < 4.0 && am_boden {
            self.stehen(delta);
            return true;
        }
        let d = weg.signum();
        self.blick = d;
        let welt = self.base().get_world_2d();
        if am_boden {
            let strahl = |von: Vector2, nach: Vector2| {
                hilfe::strahl(welt.clone(), hier + von, hier + nach, PFOTEN, None).is_some()
            };
            let vor_ihm = strahl(Vector2::new(0.0, -5.0), Vector2::new(d * (11.0 + tempo * 0.06), -5.0));
            let loch =
                !strahl(Vector2::new(d * (9.0 + tempo * 0.03), -4.0), Vector2::new(d * (9.0 + tempo * 0.03), 14.0));
            if vor_ihm {
                let zu_hoch = strahl(Vector2::new(0.0, -HOPST), Vector2::new(d * 22.0, -HOPST));
                if hier.y > 210.0 && self.tun != Tun::Jagt {
                    // Aus dem Graben kommt er mit einem großen Satz.
                    self.absprung(-212.0);
                } else if zu_hoch {
                    self.blockiert += delta;
                } else {
                    self.absprung(-182.0);
                }
            } else if loch && weg.abs() < 40.0 && self.tun != Tun::Jagt {
                // Was er will, ist da unten. Er bleibt am Rand stehen.
                self.blockiert += delta;
                self.bewege(0.0, delta);
                self.zeige("wittern", 1.0);
                return false;
            } else if loch && weg.abs() >= 40.0 {
                self.absprung(-165.0);
            } else {
                self.blockiert = (self.blockiert - delta).max(0.0);
            }
        }
        // Im Sprung braucht er Schwung, sonst landet er im Loch.
        let tempo = if am_boden { tempo } else { tempo.max(86.0) };
        self.bewege(d * tempo.min(weg.abs() * 9.0 + 12.0), delta);
        let v = self.base().get_velocity();
        if !self.base().is_on_floor() {
            self.zeige("springen", 0.0);
            self.koerper.set_frame(if v.y < 0.0 { 0 } else { 1 });
        } else if v.x.abs() > 64.0 {
            self.zeige("rennen", (v.x.abs() / 100.0).clamp(0.6, 1.25));
        } else if v.x.abs() > 5.0 {
            self.zeige("laufen", (v.x.abs() / 42.0).clamp(0.4, 1.5));
        } else {
            self.zeige("stehen", 1.0);
        }
        false
    }
}
