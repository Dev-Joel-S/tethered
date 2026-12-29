//! Der Ratekasten in der offenen Bude. Links oder rechts, und der Kasten hat schon vorher geraten. Shannon hat 1953 so eine
//! Maschine gebaut: Sie merkt sich nur, was man nach gewonnenen und verlorenen Runden tut, und das reicht ihr meistens.
//! Bleibt die Klappe später offen, sieht er vorher, was sie rät. Dann nimmt er einfach immer das andere und gewinnt. Danach
//! schiebt der Kasten einen Zettel heraus, der schon die ganze Zeit darin lag, und darauf steht genau, was er gedrückt hat.
//! Drückt er einmal nicht das andere, verliert er die Lampe, und an der Stelle stimmt der Zettel nicht.

use godot::classes::{CanvasLayer, INode2D, ISprite2D, Input, Node2D, Sprite2D};
use godot::prelude::*;

use super::{denke_einmal, hat_frei};
use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, hin_zu, lebt, sanft, vorzeichen, wurf};
use crate::spiel::{klang, spielstand};
use crate::traeume::tafel::{Tafel, Vorrat, weiss};

/// So viele Lampen hat jede Reihe.
const LAMPEN: i32 = 12;
const GELB: Color = Color::from_rgb(1.0, 0.86, 0.5);
const GRUEN: Color = Color::from_rgb(0.56, 0.92, 0.85);
/// Nach zwei Runden klemmt die Klappe und bleibt offen.
const KLEMMT: i32 = 2;

/// So viele Drücke dauert eine Runde höchstens.
const LAENGSTE: usize = 2 * LAMPEN as usize - 1;
/// So lange dreht sich der Pfeil noch, während die Klappe schon zufällt.
const STELLT: f32 = 0.32;

/// Worauf der Kasten achtet, wenn er nach ähnlichen Stellen sucht.
#[derive(Clone, Copy, PartialEq)]
enum Merkmal {
    /// Links oder rechts.
    Seite,
    /// Ob er gewechselt hat, und ob er damit durchkam.
    WechselUndGlueck,
    /// Nur, ob er gewechselt hat.
    Wechsel,
}

use Merkmal::{Seite, Wechsel, WechselUndGlueck};

/// Jede Gewohnheit sucht in allem, was er gedrückt hat, nach den letzten so vielen Drücken und schaut, was danach kam.
const GEWOHNHEITEN: [(Merkmal, usize); 10] = [
    (Seite, 0),
    (Seite, 1),
    (Seite, 2),
    (Seite, 3),
    (Seite, 4),
    (WechselUndGlueck, 1),
    (WechselUndGlueck, 2),
    (WechselUndGlueck, 3),
    (Wechsel, 1),
    (Wechsel, 2),
];
/// Dazu kommen zwei, die fast jeder hat: Man wechselt zu oft, und nach Pech eher als nach Glück.
const STIMMEN: usize = GEWOHNHEITEN.len() + 2;

/// Was der Kasten über ihn weiß. Er sieht nur, was gedrückt wurde, und schummelt nicht. Wer zuletzt richtig lag, zählt mehr.
#[derive(Default)]
struct Gedaechtnis {
    /// Was er gedrückt hat (wahr heißt rechts), und ob er damit gewonnen hat.
    alles: Vec<(bool, bool)>,
    meinung: [f32; STIMMEN],
    gut: [f32; STIMMEN],
}

impl Gedaechtnis {
    fn gewechselt(&self, i: usize) -> bool {
        i > 0 && self.alles[i].0 != self.alles[i - 1].0
    }

    fn gleich(&self, merkmal: Merkmal, a: usize, b: usize) -> bool {
        match merkmal {
            Seite => self.alles[a].0 == self.alles[b].0,
            Wechsel => self.gewechselt(a) == self.gewechselt(b),
            WechselUndGlueck => self.gewechselt(a) == self.gewechselt(b) && self.alles[a].1 == self.alles[b].1,
        }
    }

    /// Positiv heißt rechts.
    fn frage(&self, merkmal: Merkmal, tief: usize) -> f32 {
        let n = self.alles.len();
        let mut summe = 0.0;
        for i in (tief + (merkmal != Seite) as usize).max(1)..n {
            if (1..=tief).all(|j| self.gleich(merkmal, i - j, n - j)) {
                let rechts = match merkmal {
                    Seite => self.alles[i].0,
                    _ => self.gewechselt(i) != self.alles[n - 1].0,
                };
                summe += 0.93_f32.powi((n - 1 - i) as i32) * if rechts { 1.0 } else { -1.0 };
            }
        }
        summe / (1.0 + summe.abs())
    }

    /// Wahr heißt rechts.
    fn rate(&mut self) -> bool {
        for (k, (merkmal, tief)) in GEWOHNHEITEN.into_iter().enumerate() {
            self.meinung[k] = self.frage(merkmal, tief);
        }
        if let Some(&(rechts, glueck)) = self.alles.last() {
            let seite = if rechts { 0.35 } else { -0.35 };
            self.meinung[STIMMEN - 2] = -seite;
            self.meinung[STIMMEN - 1] = if glueck { seite } else { -seite };
        }
        let summe: f32 = self.meinung.iter().zip(&self.gut).map(|(m, g)| m * g.exp()).sum();
        if summe.abs() > 0.001 { summe > 0.0 } else { wurf() < 0.5 }
    }

    fn merke(&mut self, rechts: bool, glueck: bool) {
        for (gut, meinung) in self.gut.iter_mut().zip(&self.meinung) {
            *gut = 0.9 * *gut + 0.9 * meinung * if rechts { 1.0 } else { -1.0 };
        }
        if self.alles.len() >= 120 {
            self.alles.remove(0);
        }
        self.alles.push((rechts, glueck));
    }
}

/// Was auf dem Zettel steht, der schon im Kasten liegt: hin und her, aber nie vier Mal dasselbe.
fn zettel() -> Vec<bool> {
    let mut z: Vec<bool> = Vec::new();
    while z.len() < LAENGSTE {
        let neu = wurf() < 0.5;
        if z.len() < 3 || z[z.len() - 3..].iter().any(|v| *v != neu) {
            z.push(neu);
        }
    }
    z
}

/// Ein kleiner Pfeil auf Papier.
fn zeichen(t: &mut Tafel, x: f32, y: f32, rechts: bool, farbe: Color) {
    for i in 0..4 {
        let i = i as f32;
        let spalte = if rechts { i } else { 3.0 - i };
        t.kasten(x + spalte, y + i, 1.0, 7.0 - 2.0 * i, farbe);
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Lage {
    /// Er hat schon geraten, die Klappe ist zu.
    #[default]
    Wartet,
    /// Gedrückt, und jetzt sieht man es.
    Zeigt,
    /// Eine Reihe ist voll.
    Voll,
    /// Der Zettel kommt heraus.
    Zettel,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Ratespiel {
    wissen: Gedaechtnis,
    rat: bool,
    wahl: bool,
    lage: Lage,
    seit: f32,
    /// Lampen des Kastens und seine.
    #[var]
    pub seine: i32,
    #[var]
    pub meine: i32,
    /// So viele Runden sind vorbei, und wie viele davon an ihn gingen.
    #[var]
    pub runden: i32,
    #[var]
    pub gewonnen: i32,
    /// Seit wann die Klappe nicht mehr zugeht: So viele Runden waren es da noch nicht.
    klappe: f32,
    #[init(val = [0.0; 2])]
    knopf: [f32; 2],
    /// Der Streifen Papier: was er gedrückt hat.
    streifen: Vec<bool>,
    /// Was er in dieser Runde drücken soll. Nur, wenn die Klappe klemmt.
    zettel: Vec<bool>,
    /// An so vielen Stellen hat er etwas anderes gedrückt, als zuletzt auf dem Zettel stand.
    #[var]
    pub eigene: i32,
    /// So viele Stellen sind schon verglichen.
    verglichen: usize,
    zug: f32,
    da: f32,
    zu: bool,
    zeit: f32,
    vorrat: Vorrat,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Ratespiel {
    fn ready(&mut self) {
        self.klappe = 1.0;
        self.neue_runde();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        self.da = hin_zu(self.da, !self.zu as i32 as f32, delta / 0.4);
        if self.zu && self.da == 0.0 {
            self.signals().verlassen().emit();
            return;
        }
        for k in &mut self.knopf {
            *k = (*k - delta).max(0.0);
        }
        self.zug = hin_zu(self.zug, 0.0, 40.0 * delta);
        let offen = self.klemmt() || self.lage != Lage::Wartet || self.zeit < 0.7;
        let klappte = self.klappe;
        self.klappe = hin_zu(self.klappe, offen as i32 as f32, delta / if offen { 0.12 } else { STELLT });
        if klappte > 0.0 && self.klappe == 0.0 {
            // Jetzt steht es fest, und er hat noch nichts gedrückt.
            klang::spiele("uhr", -13.0, 0.6, 0.05);
        }
        let i = Input::singleton();
        match self.lage {
            Lage::Wartet => {
                let rechts = i.is_action_just_pressed("rechts");
                if !self.zu && self.bereit() && (rechts || i.is_action_just_pressed("links")) {
                    self.druecken(rechts);
                }
            }
            Lage::Zeigt => {
                if self.seit > 0.85 {
                    self.weiter(if self.seine.max(self.meine) >= LAMPEN { Lage::Voll } else { Lage::Wartet });
                }
            }
            Lage::Voll => {
                if self.seit > 2.4 {
                    let klemmte = self.klemmt();
                    self.runden += 1;
                    self.gewonnen += (self.meine >= LAMPEN) as i32;
                    let er = self.meine >= LAMPEN;
                    let eigene = self.streifen.iter().zip(&self.zettel).filter(|(a, b)| a != b).count() as i32;
                    self.eigene = eigene;
                    self.signals().runde_vorbei().emit(er, eigene);
                    if klemmte {
                        self.weiter(Lage::Zettel);
                        klang::spiele("schalter", -13.0, 0.7, 0.0);
                    } else {
                        self.neue_runde();
                    }
                    if self.runden == KLEMMT {
                        klang::spiele("blech", -14.0, 1.4, 0.0);
                    }
                }
            }
            Lage::Zettel => {
                // Von links nach rechts, eine Stelle nach der anderen.
                let bis = ((self.seit - 1.3).max(0.0) / 0.13) as usize;
                if bis > self.verglichen && self.verglichen < self.streifen.len() {
                    let gleich = self.streifen[self.verglichen] == self.zettel[self.verglichen];
                    self.verglichen += 1;
                    klang::spiele("uhr", -15.0, if gleich { 0.9 } else { 1.6 }, 0.0);
                }
                if self.seit > 4.4 + 0.13 * self.streifen.len() as f32 {
                    self.neue_runde();
                }
            }
        }
        let weg = ["ducken", "hochziehen", "springen"].iter().any(|t| i.is_action_just_pressed(*t));
        if weg && self.zeit > 0.5 && !self.zu {
            self.zu = true;
            klang::spiele("schalter", -15.0, 0.8, 0.0);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let auf = sanft(0.0, 1.0, self.da);
        let mut vorrat = std::mem::take(&mut self.vorrat);
        let mut t = Tafel { auf: self.to_gd().upcast(), vorrat: &mut vorrat };
        let an = weiss(auf);
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(0.03, 0.03, 0.04, auf));
        t.bild("grafik/versuche/raten", Vector2::ZERO, an);
        // Zum Schluss blinkt die volle Reihe.
        let blinkt = self.lage == Lage::Voll && (self.seit * 5.0).fract() > 0.5;
        for (reihe, viele) in [self.seine, self.meine].into_iter().enumerate() {
            for i in 0..LAMPEN {
                let hell = i < viele && !(blinkt && viele >= LAMPEN);
                let art = if hell { reihe as i32 + 1 } else { 0 };
                let ort = Vector2::new(134.0 + i as f32 * 21.0, 57.0 + reihe as f32 * 30.0);
                t.stueck("grafik/versuche/raten_lampe", 3, art, ort, false, an);
                if hell {
                    let farbe = [GELB, GRUEN][reihe];
                    t.schein(ort - Vector2::new(0.0, 7.0), 13.0, Color { a: 0.32 * auf, ..farbe });
                }
            }
        }
        for (i, x) in [134.0, 346.0].into_iter().enumerate() {
            let tief = (self.knopf[i] > 0.0) as i32;
            t.stueck("grafik/versuche/raten_knopf", 2, tief, Vector2::new(x, 167.0), i == 1, an);
        }
        // Solange die Klappe fällt, dreht sich der Pfeil noch. Wo er stehen bleibt, sieht man nicht mehr.
        let dreht = self.lage == Lage::Wartet && !self.klemmt() && self.klappe > 0.0;
        let pfeil = if dreht { (self.zeit * 13.0) as i32 % 2 == 0 } else { self.rat };
        if self.lage != Lage::Zettel {
            t.stueck("grafik/versuche/raten_pfeil", 1, 0, Vector2::new(240.0, 170.0), pfeil, an);
        }
        if self.lage == Lage::Zeigt {
            // Gelb: Er hat es gewusst. Grün: Hat er nicht.
            let farbe = if self.wahl == self.rat { GELB } else { GRUEN };
            let hell = 0.55 * auf * (1.0 - sanft(0.4, 0.85, self.seit));
            let x = if self.wahl { 346.0 } else { 134.0 };
            t.schein(Vector2::new(x, 146.0), 46.0, Color { a: hell, ..farbe });
            if self.wahl == self.rat {
                t.schein(Vector2::new(240.0, 146.0), 40.0, Color { a: hell, ..farbe });
            }
        }
        let hoch = (46.0 * self.klappe).round();
        t.oben_weg("grafik/versuche/raten_klappe", Vector2::new(208.0, 122.0), hoch, an);
        // Der Streifen merkt sich, was er gedrückt hat.
        let papier = Color::from_rgba(0.84, 0.81, 0.69, auf);
        let tinte = Color::from_rgba(0.1, 0.11, 0.12, auf);
        t.kasten(124.0, 221.0, 232.0, 20.0, papier);
        // Der Zettel schaut die ganze Runde schon ein Stück heraus.
        let raus = if self.lage == Lage::Zettel { sanft(0.2, 1.0, self.seit) } else { 0.0 };
        let oben = (211.0 - 24.0 * raus).round();
        if self.klemmt() && !self.zettel.is_empty() {
            t.kasten(124.0, oben, 232.0, (215.0 - oben).min(20.0), papier);
        }
        let viele = self.streifen.len();
        for i in 0..self.verglichen {
            let x = 340.0 - (viele - 1 - i) as f32 * 12.0;
            if x < 128.0 {
                continue;
            }
            let farbe = if self.streifen[i] == self.zettel[i] {
                Color::from_rgb(0.88, 0.76, 0.34)
            } else {
                Color::from_rgb(0.36, 0.72, 0.66)
            };
            t.kasten(x - 3.0, 187.0, 10.0, 54.0, Color { a: auf, ..farbe });
        }
        if raus > 0.4 {
            for (i, rechts) in self.zettel.iter().take(viele).enumerate() {
                let x = 340.0 - (viele - 1 - i) as f32 * 12.0;
                if x >= 128.0 {
                    zeichen(&mut t, x, oben + 6.0, *rechts, tinte);
                }
            }
        }
        for (k, rechts) in self.streifen.iter().rev().enumerate() {
            let x = 340.0 - k as f32 * 12.0 + self.zug;
            if x < 128.0 {
                break;
            }
            zeichen(&mut t, x, 227.0, *rechts, tinte);
        }
        self.vorrat = vorrat;
    }
}

#[godot_api]
impl Ratespiel {
    #[signal]
    pub fn verlassen();
    /// Eine Reihe war voll. Wahr, wenn es seine war, und an wie vielen Stellen der Zettel nicht stimmt.
    #[signal]
    pub fn runde_vorbei(er: bool, eigene: i32);

    /// Man sieht vorher, was er rät. Wahr heißt rechts.
    #[func]
    pub fn klemmt(&self) -> bool {
        self.runden >= KLEMMT
    }

    #[func]
    fn raet_rechts(&self) -> bool {
        self.rat
    }

    #[func]
    fn wartet(&self) -> bool {
        self.lage == Lage::Wartet && self.bereit()
    }

    /// Erst wenn er geraten hat, zählt ein Knopf.
    fn bereit(&self) -> bool {
        self.zeit > 0.8 && if self.klemmt() { self.seit > 0.3 } else { self.klappe == 0.0 }
    }

    fn neue_runde(&mut self) {
        self.seine = 0;
        self.meine = 0;
        self.verglichen = 0;
        if self.klemmt() {
            self.streifen.clear();
            self.zettel = zettel();
        }
        self.weiter(Lage::Wartet);
    }

    fn weiter(&mut self, lage: Lage) {
        self.lage = lage;
        self.seit = 0.0;
        if lage == Lage::Wartet {
            // Er rät, bevor man die Hand hebt. Klemmt die Klappe, zeigt er das Gegenteil von dem, was auf dem Zettel steht.
            self.rat = if self.klemmt() { !self.zettel[self.streifen.len()] } else { self.wissen.rate() };
        }
        if lage == Lage::Voll {
            let hoch = if self.meine >= LAMPEN { 1.25 } else { 0.8 };
            klang::spiele("gloeckchen", -15.0, hoch, 0.0);
        }
    }

    fn druecken(&mut self, rechts: bool) {
        self.wahl = rechts;
        self.knopf[rechts as usize] = 0.28;
        self.streifen.push(rechts);
        self.zug = 12.0;
        let er_gewinnt = rechts != self.rat;
        if !self.klemmt() {
            self.wissen.merke(rechts, er_gewinnt);
        }
        if er_gewinnt {
            self.meine += 1;
        } else {
            self.seine += 1;
        }
        klang::spiele("schalter", -14.0, 1.0, 0.03);
        klang::spiele("lampe_an", -22.0, if er_gewinnt { 1.3 } else { 0.9 }, 0.0);
        self.lage = Lage::Zeigt;
        self.seit = 0.0;
    }
}

/// So steht er in der Bude.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Ratekasten {
    geht_hin: bool,
    takt: f32,
    ebene: Option<Gd<CanvasLayer>>,
    #[var]
    pub spiel: Option<Gd<Ratespiel>>,
    danach: Option<&'static str>,
    /// Was er über ihn weiß, bleibt, bis er das Viertel verlässt.
    wissen: Gedaechtnis,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Ratekasten {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("ratekasten");
    }

    fn physics_process(&mut self, delta: f64) {
        self.takt += delta as f32;
        let an = (self.takt * 1.3).fract() < 0.6;
        self.base_mut().set_frame(an as i32);
        if self.geht_hin {
            self.hingehen(delta as f32);
            return;
        }
        if lebt(&self.spiel).is_some() || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if weg.x.abs() < 18.0 && weg.y.abs() < 12.0 && hat_frei(&self.hauptperson) {
            self.hauptperson.bind_mut().fuehren();
            self.geht_hin = true;
        }
    }
}

#[godot_api]
impl Ratekasten {
    fn hingehen(&mut self, delta: f32) {
        let ziel = self.base().get_global_position().x;
        let mut ort = self.hauptperson.get_global_position();
        let mut koerper = self.hauptperson.bind().koerper.clone();
        if (ziel - ort.x).abs() > 0.5 {
            self.hauptperson.bind_mut().blick = vorzeichen(ziel - ort.x);
            koerper.bind_mut().zeige("laufen", 0.6);
            ort.x = hin_zu(ort.x, ziel, 44.0 * delta);
            self.hauptperson.set_global_position(ort);
            return;
        }
        self.geht_hin = false;
        koerper.stop();
        koerper.set_animation("hinsetzen");
        koerper.set_frame(0);
        let mut ebene = CanvasLayer::new_alloc();
        ebene.set_layer(50);
        let mut spiel = Ratespiel::new_alloc();
        spiel.bind_mut().runden = self.runden();
        spiel.bind_mut().wissen = std::mem::take(&mut self.wissen);
        spiel.signals().verlassen().connect_other(&*self, Self::zumachen);
        spiel.signals().runde_vorbei().connect_other(&*self, Self::runde_vorbei);
        ebene.add_child(&spiel);
        self.base_mut().add_child(&ebene);
        self.ebene = Some(ebene);
        self.spiel = Some(spiel);
        klang::spiele("schalter", -12.0, 1.0, 0.0);
    }

    fn runden(&self) -> i32 {
        let ich = self.to_gd().upcast();
        spielstand::gemerkt(&ich).and_then(|r| r.try_to::<i32>().ok()).unwrap_or(0)
    }

    fn runde_vorbei(&mut self, er: bool, eigene: i32) {
        let klemmte = self.runden() >= KLEMMT;
        let ich = self.to_gd().upcast();
        spielstand::merke(&ich, (self.runden() + 1).min(KLEMMT + 1));
        self.danach = Some(match (klemmte, er && eigene == 0) {
            (true, true) => "der zettel war schon fertig … bevor ich",
            (true, false) => "da … das stand nicht drauf. das war ich",
            (false, true) => "diesmal … ich. glaub ich",
            (false, false) => "der weiß das … bevor ichs weiß",
        });
        if er {
            spielstand::geschafft(&ich);
        }
    }

    fn zumachen(&mut self) {
        if let Some(mut ebene) = self.ebene.take() {
            ebene.queue_free();
        }
        if let Some(mut spiel) = self.spiel.take() {
            self.wissen = std::mem::take(&mut spiel.bind_mut().wissen);
        }
        self.hauptperson.bind_mut().freigeben();
        if let Some(was) = self.danach.take() {
            let ich = self.to_gd().upcast();
            // Hat er das schon einmal gedacht, denkt er es nicht noch mal.
            denke_einmal(&ich, was, was);
        }
    }
}
