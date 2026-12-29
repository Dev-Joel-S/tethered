//! Hohle Schilfrohre am Geländer der Pfahlhütte. Bläst man hinein, klingt jedes anders, und die Frösche auf den
//! Seerosen antworten. Erst rufen sie zwei Töne, dann drei, dann vier. Macht man es nach, rufen sie weiter. Klingt es
//! falsch, sind sie eine Weile still. Am Ende rufen alle durcheinander und dann im Wechsel.
//!
//! Frösche einer Pfütze rufen von selbst abwechselnd, damit jeder zu hören ist (Aihara u. a. 2014).

use godot::classes::{INode2D, Input, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu, wurf, zufall, zufallszahl};
use crate::spiel::{klang, spielstand};

/// Fünf Töne, vom längsten Rohr zum kürzesten.
const TOENE: [f32; 5] = [1.0, 1.125, 1.25, 1.5, 1.6667];
const RUNDEN: [usize; 4] = [2, 3, 4, 5];
const ABSTAND: f32 = 14.0;
/// Zwischen zwei Rufen.
const PAUSE: f32 = 0.62;
/// So lange muss man am Rand zur Seite drücken, um wegzugehen.
const WEGGEHEN: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Lage {
    /// Er ist nicht da.
    #[default]
    Allein,
    Vorsagen,
    Nachmachen,
    /// Falsch. Sie warten, ob noch etwas kommt.
    Still,
    /// Alle vier Runden geschafft.
    Chor,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Rohrspiel {
    #[export]
    pub rohr: Option<Gd<Texture2D>>,
    #[export]
    pub frosch: Option<Gd<Texture2D>>,
    /// Wo die fünf Frösche sitzen, vom tiefsten zum höchsten.
    #[export]
    pub plaetze: PackedVector2Array,

    lage: Lage,
    seit: f32,
    #[var]
    pub runde: i32,
    lied: Vec<usize>,
    /// Wie viele Töne davon schon dran waren.
    stelle: usize,
    #[var]
    pub wahl: i32,
    pfiff: [f32; 5],
    ruft: [f32; 5],
    zur_seite: f32,
    naechster: f32,
    dabei: bool,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Rohrspiel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("rohrspiel");
        self.naechster = 3.0;
        self.wahl = 2;
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.runde = RUNDEN.len() as i32;
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        for w in self.pfiff.iter_mut().chain(&mut self.ruft) {
            *w = hin_zu(*w, 0.0, delta * 2.4);
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if weg.x.abs() > 520.0 {
            return;
        }
        if !self.dabei {
            self.von_allein(delta);
            let er = self.hauptperson.bind();
            let kann = er.steuerbar && er.zustand == Zustand::Frei && !er.haende_voll && self.hauptperson.is_on_floor();
            drop(er);
            let da = weg.x.abs() < 38.0 && weg.y.abs() < 14.0;
            if kann && da && Input::singleton().is_action_just_pressed("hochziehen") {
                self.anfangen();
            }
        } else {
            self.spielen(delta);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let (Some(rohr), Some(frosch)) = (self.rohr.clone(), self.frosch.clone()) else {
            return;
        };
        let groesse = Vector2::new((rohr.get_width() / 5) as f32, rohr.get_height() as f32);
        for i in 0..5 {
            let gewaehlt = self.dabei && self.wahl == i as i32;
            let hoch = if gewaehlt { 3.0 } else { 0.0 } + (self.pfiff[i] * 2.0).round();
            let x = (i as f32 - 2.0) * ABSTAND - (groesse.x / 2.0).floor();
            let ziel = Rect2::new(Vector2::new(x, -26.0 - hoch), groesse);
            let aus = Rect2::new(Vector2::new(i as f32 * groesse.x, 0.0), groesse);
            let ton = if gewaehlt { Color::from_rgb(1.12, 1.12, 1.06) } else { Color::WHITE };
            self.base_mut().draw_texture_rect_region_ex(&rohr, ziel, aus).modulate(ton).done();
        }
        let groesse = Vector2::new((frosch.get_width() / 4) as f32, frosch.get_height() as f32);
        for i in 0..self.plaetze.len().min(5) {
            let bild = (self.ruft[i] * 3.0).ceil().min(3.0);
            let ort = self.plaetze[i] - Vector2::new((groesse.x / 2.0).floor(), groesse.y);
            let aus = Rect2::new(Vector2::new(bild * groesse.x, 0.0), groesse);
            self.base_mut().draw_texture_rect_region(&frosch, Rect2::new(ort, groesse), aus);
        }
    }
}

#[godot_api]
impl Rohrspiel {
    #[signal]
    pub fn geschafft();

    /// Ist niemand da, ruft ab und zu einer. Und ab und zu antwortet ein anderer.
    fn von_allein(&mut self, delta: f32) {
        self.naechster -= delta;
        if self.naechster < 0.0 {
            let viele = self.runde as usize >= RUNDEN.len();
            self.naechster = if viele { zufall(0.5, 1.6) } else { zufall(2.4, 6.5) };
            self.rufen(zufallszahl(5), -20.0);
        }
    }

    fn rufen(&mut self, wer: usize, db: f32) {
        self.ruft[wer] = 1.0;
        klang::spiele("frosch_ruf", db, TOENE[wer], 0.0);
    }

    fn blasen(&mut self, was: usize) {
        self.pfiff[was] = 1.0;
        klang::spiele("schilfrohr", -9.0, TOENE[was], 0.0);
        let mut er = self.hauptperson.bind_mut();
        er.koerper.bind_mut().spiele_neu("blasen", 1.0);
    }

    fn anfangen(&mut self) {
        self.dabei = true;
        self.zur_seite = 0.0;
        let hier = self.base().get_global_position();
        {
            let mut er = self.hauptperson.bind_mut();
            er.fuehren();
            er.blick = 1.0;
            er.koerper.bind_mut().zeige("lehnen", 1.0);
        }
        self.hauptperson.set_global_position(hier + Vector2::new(-34.0, 0.0));
        if self.runde as usize >= RUNDEN.len() {
            self.lage = Lage::Chor;
            self.seit = 99.0;
        } else {
            self.vorsagen();
        }
    }

    fn vorsagen(&mut self) {
        let lang = RUNDEN[self.runde as usize];
        if self.lied.len() != lang {
            self.lied = self.neues_lied(lang);
        }
        self.lage = Lage::Vorsagen;
        self.stelle = 0;
        self.seit = -0.5;
    }

    /// Nie dreimal derselbe Ton hintereinander und keine großen Sprünge am Anfang.
    fn neues_lied(&self, lang: usize) -> Vec<usize> {
        let mut lied: Vec<usize> = vec![1 + zufallszahl(3)];
        while lied.len() < lang {
            let letzter = lied[lied.len() - 1] as i32;
            let weit = if lang < 4 { 1 } else { 2 };
            let schritt = if wurf() < 0.5 { -1 } else { 1 } * (1 + zufallszahl(weit) as i32);
            let neu = letzter + schritt;
            if (0..5).contains(&neu) {
                lied.push(neu as usize);
            }
        }
        lied
    }

    fn spielen(&mut self, delta: f32) {
        self.waehlen(delta);
        if !self.dabei {
            return;
        }
        match self.lage {
            Lage::Vorsagen => {
                if self.seit > PAUSE * self.stelle as f32 {
                    if self.stelle < self.lied.len() {
                        let wer = self.lied[self.stelle];
                        self.stelle += 1;
                        self.rufen(wer, -7.0);
                    } else {
                        self.lage = Lage::Nachmachen;
                        self.stelle = 0;
                    }
                }
            }
            Lage::Still => {
                if self.seit > 2.4 {
                    self.vorsagen();
                }
            }
            Lage::Chor => self.im_chor(delta),
            Lage::Nachmachen | Lage::Allein => {}
        }
    }

    /// Alle rufen, erst durcheinander, dann schön der Reihe nach.
    fn im_chor(&mut self, delta: f32) {
        if self.seit > 11.0 {
            return;
        }
        let vorher = self.seit - delta;
        let takt = PAUSE * 0.52;
        if (vorher / takt).floor() != (self.seit / takt).floor() {
            let n = (self.seit / takt) as usize;
            let wer = if self.seit < 3.5 { zufallszahl(5) } else { [0, 2, 4, 3, 1, 2, 3, 1][n % 8] };
            self.rufen(wer, -10.0);
        }
    }

    fn waehlen(&mut self, delta: f32) {
        let input = Input::singleton();
        let seite = input.is_action_just_pressed("rechts") as i32 - input.is_action_just_pressed("links") as i32;
        let gedrueckt = input.get_axis("links", "rechts");
        let am_rand = (self.wahl == 0 && gedrueckt < -0.5) || (self.wahl == 4 && gedrueckt > 0.5);
        self.zur_seite = if am_rand && seite == 0 { self.zur_seite + delta } else { 0.0 };
        if self.zur_seite > WEGGEHEN || input.is_action_just_pressed("ducken") {
            self.aufhoeren();
            return;
        }
        if seite != 0 {
            self.wahl = (self.wahl + seite).clamp(0, 4);
        }
        let blaest = input.is_action_just_pressed("springen") || input.is_action_just_pressed("hochziehen");
        if !blaest || self.lage == Lage::Vorsagen {
            return;
        }
        let was = self.wahl as usize;
        self.blasen(was);
        if self.lage != Lage::Nachmachen {
            return;
        }
        if self.lied[self.stelle] != was {
            // Plumps. Alle sind still.
            self.lage = Lage::Still;
            self.seit = 0.0;
            klang::spiele("platsch", -20.0, 1.7, 0.1);
            return;
        }
        self.stelle += 1;
        if self.stelle == self.lied.len() {
            self.runde += 1;
            self.lied.clear();
            self.seit = 0.0;
            if self.runde as usize >= RUNDEN.len() {
                self.lage = Lage::Chor;
                spielstand::merke(&self.to_gd().upcast(), true);
                self.signals().geschafft().emit();
            } else {
                self.vorsagen();
                self.seit = -1.1;
            }
        }
    }

    fn aufhoeren(&mut self) {
        self.dabei = false;
        self.lage = Lage::Allein;
        self.lied.clear();
        self.hauptperson.bind_mut().freigeben();
    }

    // ------------------------------------------------------------ Für die Prüfungen

    /// Welches Rohr jetzt dran ist, -1 heißt keins.
    #[func]
    fn dran(&self) -> i32 {
        if self.lage == Lage::Nachmachen { self.lied[self.stelle] as i32 } else { -1 }
    }

    #[func]
    fn ist_dabei(&self) -> bool {
        self.dabei
    }

    #[func]
    fn im_wechsel(&self) -> bool {
        self.lage == Lage::Chor
    }
}
