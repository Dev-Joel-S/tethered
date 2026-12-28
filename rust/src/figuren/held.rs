//! Der Held. Läuft, springt, duckt sich, hängt an Kanten und zieht sich hoch, klettert Leitern und versteckt sich.
//! Ohne Faden und mit heilem Bein rennt er von selbst, wenn er eine Weile in dieselbe Richtung läuft.

use std::collections::VecDeque;

use godot::classes::{
    CharacterBody2D, CollisionShape2D, ICharacterBody2D, Input, Marker2D, PhysicsShapeQueryParameters2D,
    RectangleShape2D,
};
use godot::prelude::*;

use crate::faden::Faden;
use crate::figuren::koerper::Koerper;
use crate::gebiete::leiter::Leiter;
use crate::gebiete::schiebbar::Schiebbar;
use crate::gebiete::versteck::Versteck;
use crate::hilfe::{self, Treffer, Weg, hin_zu, lerp, sanft, vorzeichen};
use crate::spiel::{klang, spielstand};

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Zustand {
    #[default]
    Frei,
    Haengt,
    ZiehtHoch,
    Gestossen,
    Gefuehrt,
    Klettert,
    Versteckt,
}

const TEMPO: f32 = 78.0;
const BESCHLEUNIGUNG: f32 = 430.0;
const BREMSE: f32 = 620.0;
const LUFTKONTROLLE: f32 = 0.7;
/// Bilder zwischen Tastendruck und Bewegung, solange er am Faden hängt: 67 Millisekunden. Um so viel länger kommt
/// Menschen der Abstand zwischen Tun und Folge vor, wenn sie etwas auf Befehl tun (Caspar u. a. 2016).
const VERSPAETUNG: usize = 4;
const SPRUNG: f32 = 204.0;
const FALLEN_MAX: f32 = 330.0;
const DUCK_TEMPO: f32 = 0.45;
/// So lange darf man nach der Kante noch springen.
const NACHSICHT: f32 = 0.1;
/// So früh darf man vor der Landung schon drücken.
const VORLAUF: f32 = 0.12;
const STEH_HOEHE: f32 = 28.0;
const DUCK_HOEHE: f32 = 16.0;
const HOCHZIEH_ZEIT: f32 = 0.55;
/// So viel schneller ist er, wenn er rennt, und so lange muss er dafür laufen.
const RENNEN: f32 = 1.5;
const ANLAUF: f32 = 0.55;
/// Mit einem schlimmeren Bein rennt er nicht.
const RENNT_BIS: f32 = 0.25;
const KLETTERN: f32 = 52.0;
/// Fällt er tiefer, geht er bei der Landung in die Knie.
const TIEFER_FALL: f32 = 84.0;

#[derive(Clone, Copy, Default)]
struct Wunsch {
    x: f32,
    springt: bool,
}

#[derive(GodotClass)]
#[class(init, base = CharacterBody2D)]
pub struct Held {
    /// Nimmt der Held Eingaben an?
    #[export]
    #[init(val = true)]
    pub steuerbar: bool,
    /// 0 = leichtfüßig, 1 = so zäh wie am Ende des Waldes.
    #[export(range = (0.0, 1.0))]
    pub zaehigkeit: f32,
    #[export]
    #[init(val = "schritt_erde".into())]
    pub schritt_ton: GString,
    /// Die Spannung des Fadens bestimmt die Zähigkeit.
    #[export]
    pub faden_bremst: bool,

    /// Läuft ohne Eingabe in diese Richtung (-1 bis 1), zum Beispiel beim Gebietswechsel.
    #[var]
    pub automatik: f32,
    /// Solange Antworten offen sind, gehören Springen und Ducken dem Gespräch.
    #[var]
    pub auswahl_offen: bool,
    #[var]
    pub zustand: Zustand,
    #[var]
    #[init(val = 1.0)]
    pub blick: f32,
    #[var]
    pub geduckt: bool,
    /// Schiebt gerade etwas vor sich her.
    #[var]
    pub schiebt: bool,
    /// Etwas hält ihn auf. 1 heißt, er kommt normal voran.
    #[var]
    #[init(val = 1.0)]
    pub gebremst: f32,
    /// Er trägt etwas, das er werfen kann. Dann wirft er es, statt sich zu verstecken.
    #[var]
    pub haende_voll: bool,
    /// Er trägt etwas Schweres, damit rennt er nicht.
    #[var]
    pub traegt_schwer: bool,

    #[var]
    #[init(node = "Koerper")]
    pub koerper: OnReady<Gd<Koerper>>,
    #[init(node = "Form")]
    form: OnReady<Gd<CollisionShape2D>>,
    #[init(node = "Kopf")]
    kopfpunkt: OnReady<Gd<Marker2D>>,
    /// Fehlt, sobald der Held frei ist.
    #[var]
    pub faden: Option<Gd<Faden>>,

    #[init(val = OnReady::new(hilfe::schwerkraft))]
    schwerkraft: OnReady<f32>,
    luftzeit: f32,
    sprungwunsch: f32,
    #[init(val = true)]
    war_am_boden: bool,
    kante: Vector2,
    haenge_sperre: f32,
    zugzeit: f32,
    zug_start: Vector2,
    abstand_zur_last: f32,
    /// So lange läuft er schon in dieselbe Richtung.
    anlauf: f32,
    /// Höchster Punkt seit dem Absprung.
    hoechster: f32,
    /// So lange steckt ihm die Landung noch in den Knien.
    landepause: f32,
    leiter: Option<Gd<Leiter>>,
    versteck: Option<Gd<Versteck>>,
    /// Was er zuletzt wollte. Solange er am Faden hängt, folgt der Körper mit etwas Verspätung.
    wuensche: VecDeque<Wunsch>,
    wunsch: Wunsch,
    /// Bewegung und Bild beim letzten Mal, für die Schrittgeräusche.
    letztes_bild: (String, i32),

    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Held {
    fn ready(&mut self) {
        // Eigene Form, damit das Ducken keine anderen Figuren verändert.
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(8.0, STEH_HOEHE));
        self.form.set_shape(&kasten);
        let mut faden = self.base().get_node_as::<Faden>("Kopf/Faden");
        if spielstand::frei() {
            faden.queue_free();
        } else {
            self.faden = Some(faden);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.faden_bremst
            && let Some(faden) = &self.faden
        {
            self.zaehigkeit = faden.bind().spannung;
        }
        self.wollen();
        match self.zustand {
            Zustand::Frei => self.bewegen(delta),
            Zustand::Haengt => self.haengen(),
            Zustand::ZiehtHoch => self.hochziehen(delta),
            Zustand::Gestossen => self.umgestossen(delta),
            Zustand::Gefuehrt => {}
            Zustand::Klettert => self.klettern(delta),
            Zustand::Versteckt => self.im_dunkeln(),
        }
        if self.steuerbar || self.automatik != 0.0 {
            spielstand::heilen(delta);
        }
        let links = self.blick < 0.0;
        self.koerper.set_flip_h(links);
        let kopf = self.koerper.get_position() + self.koerper.bind().kopf();
        self.kopfpunkt.set_position(kopf);
        self.schrittgeraeusch();
    }
}

#[godot_api]
impl Held {
    #[constant]
    const FREI: i32 = Zustand::Frei as i32;
    #[constant]
    const HAENGT: i32 = Zustand::Haengt as i32;
    #[constant]
    const ZIEHT_HOCH: i32 = Zustand::ZiehtHoch as i32;
    #[constant]
    const GESTOSSEN: i32 = Zustand::Gestossen as i32;
    #[constant]
    const GEFUEHRT: i32 = Zustand::Gefuehrt as i32;
    #[constant]
    const KLETTERT: i32 = Zustand::Klettert as i32;
    #[constant]
    const VERSTECKT: i32 = Zustand::Versteckt as i32;

    #[signal]
    fn gelandet();
    #[signal]
    fn aufgestanden();

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    // ------------------------------------------------------------ Laufen, Springen

    fn eingabe_x(&self) -> f32 {
        if self.automatik != 0.0 {
            return self.automatik;
        }
        if !self.steuerbar {
            return 0.0;
        }
        self.wunsch.x
    }

    /// Hängt er noch? Dann vergeht zwischen Wollen und Tun ein Augenblick mehr.
    fn wollen(&mut self) {
        let input = Input::singleton();
        let x = input.get_axis("links", "rechts");
        let x = if x.abs() < 0.2 { 0.0 } else { (x * 1.2).clamp(-1.0, 1.0) };
        self.wuensche.push_back(Wunsch { x, springt: input.is_action_just_pressed("springen") });
        let spaeter = if self.faden_bremst && self.faden.is_some() { VERSPAETUNG } else { 0 };
        self.wunsch = Wunsch::default();
        while self.wuensche.len() > spaeter {
            let w = self.wuensche.pop_front().unwrap_or_default();
            self.wunsch = Wunsch { x: w.x, springt: w.springt || self.wunsch.springt };
        }
    }

    fn tempo(&self) -> f32 {
        let mut t = TEMPO * lerp(1.0, 0.6, self.zaehigkeit);
        let v = spielstand::verletzung();
        if v > 0.0 {
            t *= lerp(1.0, 0.56, v);
            // Das verletzte Bein trägt kaum: Der Schritt stockt.
            if self.base().is_on_floor() && self.koerper.bind().bewegung().starts_with("humpeln") {
                let bild = self.koerper.get_frame() as f32 + self.koerper.get_frame_progress();
                let takt = (std::f32::consts::TAU * bild / 8.0).cos();
                t *= 1.0 + 0.45 * v * takt;
            }
        }
        t * self.gebremst * lerp(1.0, RENNEN, sanft(ANLAUF, ANLAUF + 0.5, self.anlauf))
    }

    /// Rennt er gerade?
    #[func]
    pub fn rennt(&self) -> bool {
        self.anlauf > ANLAUF + 0.15
    }

    fn anlaufen(&mut self, x: f32, delta: f32, am_boden: bool) {
        let kann = spielstand::frei()
            && spielstand::verletzung() < RENNT_BIS
            && self.zaehigkeit < 0.05
            && self.automatik == 0.0
            && !self.geduckt
            && !self.schiebt
            && !self.traegt_schwer;
        let laeuft = x.abs() > 0.9 && x * self.blick > 0.0 && self.base().get_velocity().x.abs() > 50.0;
        if !kann || !laeuft {
            self.anlauf = 0.0;
        } else if am_boden {
            self.anlauf += delta;
        }
    }

    fn bewegen(&mut self, delta: f32) {
        let input = Input::singleton();
        self.landepause = (self.landepause - delta).max(0.0);
        let x = if self.landepause > 0.0 { 0.0 } else { self.eingabe_x() };
        let am_boden = self.base().is_on_floor();
        let frei_waehlbar = self.steuerbar && self.automatik == 0.0 && !self.auswahl_offen && self.landepause == 0.0;
        self.anlaufen(x, delta, am_boden);
        if frei_waehlbar && (self.leiter_suchen(am_boden) || (am_boden && self.versteck_suchen())) {
            return;
        }
        let verletzung = spielstand::verletzung();

        self.luftzeit = if am_boden { 0.0 } else { self.luftzeit + delta };
        self.haenge_sperre = (self.haenge_sperre - delta).max(0.0);
        self.sprungwunsch = (self.sprungwunsch - delta).max(0.0);
        if frei_waehlbar && self.wunsch.springt {
            self.sprungwunsch = VORLAUF;
        }

        let will_ducken = frei_waehlbar && am_boden && input.is_action_pressed("ducken");
        if will_ducken != self.geduckt && (will_ducken || self.platz_zum_stehen()) {
            self.ducken(will_ducken);
        }

        let mut ziel = x * self.tempo() * if self.geduckt { DUCK_TEMPO } else { 1.0 };
        let last = if am_boden && !self.geduckt { self.schiebbar_vor(x) } else { None };
        if let Some(last) = &last {
            let hoechstens = last.bind().tempo;
            ziel = ziel.clamp(-hoechstens, hoechstens);
        }
        let mut kraft = if ziel.abs() > 1.0 { BESCHLEUNIGUNG } else { BREMSE };
        kraft *= lerp(1.0, 0.42, self.zaehigkeit);
        if !am_boden {
            kraft *= LUFTKONTROLLE;
        }
        let mut v = self.base().get_velocity();
        v.x = hin_zu(v.x, ziel, kraft * delta);
        v.y = (v.y + *self.schwerkraft * delta).min(FALLEN_MAX);

        if self.sprungwunsch > 0.0 && self.luftzeit < NACHSICHT && !self.geduckt {
            v.y = -SPRUNG * lerp(1.0, 0.86, self.zaehigkeit) * lerp(1.0, 0.86, verletzung);
            self.sprungwunsch = 0.0;
            self.luftzeit = NACHSICHT;
            klang::spiele("sprung", -12.0, 1.0, 0.08);
        } else if v.y < -40.0 && frei_waehlbar && !input.is_action_pressed("springen") {
            // kurzer Druck, kleiner Sprung
            v.y += *self.schwerkraft * 0.9 * delta;
        }

        self.schiebt = last.is_some() && v.x * x > 0.0;
        if self.schiebt
            && let Some(mut last) = last
        {
            // Erst die kleine Lücke schließen, dann geht beides gleich schnell.
            let weit = v.x.abs() * delta - (self.abstand_zur_last - 0.5).max(0.0);
            last.bind_mut().schiebe(vorzeichen(x) * weit.max(0.0));
        }

        let fall = v.y;
        self.base_mut().set_velocity(v);
        self.base_mut().move_and_slide();
        let am_boden = self.base().is_on_floor();
        if am_boden && !self.war_am_boden && fall > 60.0 {
            klang::spiele("landung", lerp(-16.0, -5.0, (fall / FALLEN_MAX).clamp(0.0, 1.0)), 1.0, 0.08);
            self.signals().gelandet().emit();
        }
        let y = self.base().get_global_position().y;
        if am_boden {
            if !self.war_am_boden && y - self.hoechster > TIEFER_FALL {
                self.hart_gelandet();
            }
            self.hoechster = y;
        } else {
            self.hoechster = self.hoechster.min(y);
        }
        self.war_am_boden = am_boden;

        if x.abs() > 0.1 {
            self.blick = x.signum();
        }
        let v = self.base().get_velocity();
        if !am_boden && v.y > -70.0 && self.haenge_sperre == 0.0 && frei_waehlbar {
            self.kante_suchen();
        }
        if self.zustand == Zustand::Frei {
            self.bild_waehlen(v, verletzung);
        }
    }

    /// Was direkt vor ihm steht und sich in diese Richtung noch schieben lässt.
    fn schiebbar_vor(&mut self, x: f32) -> Option<Gd<Schiebbar>> {
        if x.abs() < 0.1 {
            return None;
        }
        let d = x.signum();
        let treffer = self.strahl(Vector2::new(0.0, -8.0), Vector2::new(d * 8.0, -8.0))?;
        let last = treffer.was?.try_cast::<Schiebbar>().ok()?;
        self.abstand_zur_last = (treffer.ort.x - self.base().get_global_position().x).abs() - 4.0;
        let geht = last.bind().frei(d);
        geht.then_some(last)
    }

    fn bild_waehlen(&mut self, tempo: Vector2, verletzung: f32) {
        let v = tempo.x.abs();
        if self.landepause > 0.0 {
            self.zeige("ducken", 1.0);
        } else if !self.base().is_on_floor() && self.luftzeit > 0.06 {
            self.zeige(if tempo.y < 20.0 { "sprung" } else { "fall" }, 1.0);
        } else if self.geduckt {
            if v > 6.0 {
                self.zeige("schleichen", v / 34.0);
            } else {
                self.zeige("ducken", 1.0);
            }
        } else if self.schiebt {
            self.zeige("schieben", (v / 30.0).clamp(0.4, 1.2));
        } else if v > 7.0 {
            if verletzung > 0.55 {
                self.zeige("humpeln", (v / 44.0).clamp(0.5, 1.3));
            } else if verletzung > 0.12 {
                self.zeige("humpeln_leicht", (v / 58.0).clamp(0.5, 1.3));
            } else if v > 92.0 {
                self.zeige("rennen", (v / 117.0).clamp(0.7, 1.1));
            } else {
                let gang = if self.zaehigkeit > 0.4 { "laufen_schwer" } else { "laufen" };
                self.zeige(gang, (v / 72.0).clamp(0.35, 1.2));
            }
        } else {
            self.zeige(if verletzung > 0.3 { "stehen_verletzt" } else { "stehen" }, 1.0);
        }
    }

    fn ducken(&mut self, an: bool) {
        self.geduckt = an;
        let h = if an { DUCK_HOEHE } else { STEH_HOEHE };
        if let Some(form) = self.form.get_shape() {
            form.cast::<RectangleShape2D>().set_size(Vector2::new(8.0, h));
        }
        self.form.set_position(Vector2::new(0.0, -h / 2.0));
    }

    fn platz_zum_stehen(&self) -> bool {
        let Some(mut raum) = self.base().get_world_2d().and_then(|w| w.get_direct_space_state()) else {
            return true;
        };
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(8.0, STEH_HOEHE - 3.0));
        let mitte = self.base().get_global_position() + Vector2::new(0.0, -STEH_HOEHE / 2.0 - 0.5);
        let mut frage = PhysicsShapeQueryParameters2D::new_gd();
        frage.set_shape(&kasten);
        frage.set_transform(Transform2D::from_angle_origin(0.0, mitte));
        frage.set_collision_mask(self.base().get_collision_mask());
        frage.set_exclude(&array![self.base().get_rid()]);
        raum.intersect_shape_ex(&frage).max_results(1).done().is_empty()
    }

    // ------------------------------------------------------------ Kanten

    /// Beide Punkte sind von den Füßen aus gemessen.
    fn strahl(&self, von: Vector2, nach: Vector2) -> Option<Treffer> {
        let ich = self.base();
        let hier = ich.get_global_position();
        hilfe::strahl(ich.get_world_2d(), hier + von, hier + nach, ich.get_collision_mask(), Some(ich.get_rid()))
    }

    fn kante_suchen(&mut self) {
        let d = self.blick;
        let Some(wand) = self.strahl(Vector2::new(0.0, -22.0), Vector2::new(d * 9.0, -22.0)) else {
            return;
        };
        if wand.normale.x.abs() < 0.8 {
            return;
        }
        if self.strahl(Vector2::new(0.0, -37.0), Vector2::new(d * 11.0, -37.0)).is_some() {
            return;
        }
        if let Some(oben) = self.strahl(Vector2::new(d * 8.0, -37.0), Vector2::new(d * 8.0, -22.0)) {
            self.haengen_an(Vector2::new(wand.ort.x, oben.ort.y), d);
        }
    }

    /// Hängt den Helden an eine Kante (Weltkoordinaten der Ecke).
    #[func]
    pub fn haengen_an(&mut self, kante: Vector2, richtung: f32) {
        self.kante = kante;
        self.blick = richtung;
        self.zustand = Zustand::Haengt;
        if self.geduckt {
            self.ducken(false);
        }
        self.zeige("haengen", 1.0);
        let hand = self.koerper.bind().hand_bei("haengen", 0, richtung < 0.0);
        let ort = kante - Vector2::new(richtung * 2.0, 0.0) - hand;
        let mut ich = self.base_mut();
        ich.set_velocity(Vector2::ZERO);
        ich.set_global_position(ort);
        drop(ich);
        self.hoechster = ort.y;
        self.anlauf = 0.0;
        klang::spiele("greifen", -8.0, 1.0, 0.1);
    }

    fn haengen(&mut self) {
        self.base_mut().set_velocity(Vector2::ZERO);
        self.zeige("haengen", 1.0);
        if !self.steuerbar {
            return;
        }
        let input = Input::singleton();
        if input.is_action_just_pressed("ducken") {
            self.zustand = Zustand::Frei;
            self.haenge_sperre = 0.35;
        } else if input.is_action_pressed("hochziehen") || input.is_action_just_pressed("springen") {
            self.zustand = Zustand::ZiehtHoch;
            self.zugzeit = 0.0;
            self.zug_start = self.base().get_global_position();
            let tempo = 1.0 / lerp(1.0, 1.7, self.zaehigkeit);
            self.koerper.bind_mut().spiele_neu("hochziehen", tempo);
            klang::spiele("sprung", -16.0, 0.8, 0.08);
        }
    }

    fn hochziehen(&mut self, delta: f32) {
        self.zugzeit += delta / lerp(HOCHZIEH_ZEIT, HOCHZIEH_ZEIT * 1.7, self.zaehigkeit);
        let ziel = self.kante + Vector2::new(self.blick * 7.0, 0.0);
        let hoch = sanft(0.0, 0.65, self.zugzeit);
        let vor = sanft(0.35, 1.0, self.zugzeit);
        let start = self.zug_start;
        let mut ort = Vector2::new(lerp(start.x, ziel.x, vor), lerp(start.y, ziel.y, hoch));
        if self.zugzeit >= 1.0 {
            ort = ziel;
            self.zustand = Zustand::Frei;
            self.war_am_boden = true;
            self.hoechster = ziel.y;
            self.sprungwunsch = 0.0;
        }
        self.base_mut().set_global_position(ort);
    }

    // ------------------------------------------------------------ Leitern

    fn leiter_suchen(&mut self, am_boden: bool) -> bool {
        let input = Input::singleton();
        let hinauf = input.is_action_pressed("hochziehen");
        let hinunter = am_boden && input.is_action_just_pressed("ducken");
        if self.haenge_sperre > 0.0 || !(hinauf || hinunter) {
            return false;
        }
        let ort = self.base().get_global_position();
        for l in self.base().get_tree().get_nodes_in_group("leiter").iter_shared() {
            let Ok(leiter) = l.try_cast::<Leiter>() else {
                continue;
            };
            let (fuss, oben) = (leiter.get_global_position(), leiter.bind().oben());
            let weg = (ort.x - fuss.x).abs();
            let von_unten = hinauf && weg < 7.0 && ort.y > oben + 12.0 && ort.y < fuss.y + 9.0;
            let von_oben = hinunter && weg < 17.0 && (ort.y - oben).abs() < 6.0;
            if !(von_unten || von_oben) {
                continue;
            }
            if self.geduckt {
                self.ducken(false);
            }
            self.blick = leiter.bind().richtung;
            self.zustand = Zustand::Klettert;
            let y = if von_oben { oben + 36.0 } else { ort.y.min(fuss.y) };
            let mut ich = self.base_mut();
            ich.set_velocity(Vector2::ZERO);
            ich.set_global_position(Vector2::new(fuss.x, y));
            drop(ich);
            self.leiter = Some(leiter);
            klang::spiele("greifen", -10.0, 1.1, 0.1);
            return true;
        }
        false
    }

    fn klettern(&mut self, delta: f32) {
        let Some(leiter) = hilfe::lebt(&self.leiter) else {
            self.freigeben();
            return;
        };
        let (fuss, oben) = (leiter.get_global_position(), leiter.bind().oben());
        let input = Input::singleton();
        let mut ort = self.base().get_global_position();
        self.hoechster = ort.y;
        let mut v = 0.0;
        if self.steuerbar {
            if input.is_action_just_pressed("springen") {
                let ab = input.get_axis("links", "rechts");
                let ab = if ab.abs() > 0.2 { ab.signum() } else { -self.blick };
                self.zustand = Zustand::Frei;
                self.haenge_sperre = 0.3;
                self.blick = ab;
                self.war_am_boden = false;
                self.base_mut().set_velocity(Vector2::new(ab * 74.0, -112.0));
                klang::spiele("sprung", -13.0, 1.0, 0.08);
                return;
            }
            v = input.is_action_pressed("ducken") as i32 as f32 - input.is_action_pressed("hochziehen") as i32 as f32;
        }
        let tempo = KLETTERN * lerp(1.0, 0.62, spielstand::verletzung());
        ort.y += v * tempo * delta;
        self.zeige("klettern", if v == 0.0 { 0.0 } else { tempo / KLETTERN });
        if ort.y >= fuss.y {
            ort.y = fuss.y;
            self.base_mut().set_global_position(ort);
            self.haenge_sperre = 0.2;
            self.freigeben();
            return;
        }
        self.base_mut().set_global_position(ort);
        if ort.y < oben + 34.0 && v < 0.0 {
            // Oben angekommen, zieht er sich über die Kante.
            spielstand::geschafft(&leiter.clone().upcast());
            self.kante = Vector2::new(ort.x + self.blick * 5.0, oben);
            self.zustand = Zustand::ZiehtHoch;
            self.zugzeit = 0.0;
            self.zug_start = ort;
            self.koerper.bind_mut().spiele_neu("hochziehen", 1.0);
        }
    }

    // ------------------------------------------------------------ Verstecken

    /// Steht er in einer dunklen Tür oder hockt er hinter etwas? `von` ist, wer nach ihm sucht (x).
    #[func]
    pub fn verborgen(&self, von: f32) -> bool {
        if self.zustand == Zustand::Versteckt {
            return true;
        }
        let ort = self.base().get_global_position();
        self.geduckt
            && self
                .base()
                .get_tree()
                .get_nodes_in_group("versteck")
                .iter_shared()
                .any(|v| v.try_cast::<Versteck>().is_ok_and(|v| v.bind().deckt(ort, von)))
    }

    fn versteck_suchen(&mut self) -> bool {
        if self.haende_voll || !Input::singleton().is_action_just_pressed("hochziehen") {
            return false;
        }
        let ort = self.base().get_global_position();
        for v in self.base().get_tree().get_nodes_in_group("versteck").iter_shared() {
            let Ok(v) = v.try_cast::<Versteck>() else {
                continue;
            };
            if !v.bind().tuer_bei(ort) {
                continue;
            }
            self.zustand = Zustand::Versteckt;
            let da = Vector2::new(v.get_global_position().x, ort.y);
            self.base_mut().set_velocity(Vector2::ZERO);
            self.base_mut().set_global_position(da);
            self.verdunkeln(true);
            self.versteck = Some(v);
            klang::spiele(&self.schritt_ton.to_string(), -18.0, 0.8, 0.0);
            return true;
        }
        false
    }

    fn im_dunkeln(&mut self) {
        self.zeige("stehen", 1.0);
        let input = Input::singleton();
        let raus = ["hochziehen", "links", "rechts", "springen"].iter().any(|a| input.is_action_just_pressed(*a));
        if self.steuerbar && raus {
            self.verdunkeln(false);
            self.versteck = None;
            self.freigeben();
        }
    }

    /// Er tritt in die Tür zurück, dahinter ist es schwarz.
    fn verdunkeln(&mut self, an: bool) {
        let ton = if an { Color::from_rgb(0.1, 0.11, 0.13) } else { Color::WHITE };
        let mut ich = self.base_mut();
        ich.set_z_index(if an { -4 } else { 10 });
        let ziel = ich.get_node_as::<Node2D>("Koerper");
        ich.create_tween().tween_property(&ziel, "modulate", &ton.to_variant(), 0.18);
    }

    fn hart_gelandet(&mut self) {
        self.landepause = 0.42;
        self.anlauf = 0.0;
        let mut v = self.base().get_velocity();
        v.x = 0.0;
        self.base_mut().set_velocity(v);
        klang::spiele("stoss", -9.0, 0.8, 0.05);
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        if let Some(mut kamera) = kamera.and_then(|k| k.try_cast::<crate::kamera::Kamera>().ok()) {
            kamera.bind_mut().wackeln(2.2, 0.3);
        }
    }

    // ------------------------------------------------------------ Von außen gesteuert

    /// Dort setzt die Sprechblase an.
    #[func]
    pub fn sprechpunkt(&self) -> Vector2 {
        self.base().get_global_position() + Vector2::new(0.0, -34.0)
    }

    /// Übergibt den Helden an eine Szene. Position und Bild bestimmt dann die Szene.
    #[func]
    pub fn fuehren(&mut self) {
        self.zustand = Zustand::Gefuehrt;
        self.anlauf = 0.0;
        self.base_mut().set_velocity(Vector2::ZERO);
        self.automatik = 0.0;
        if self.geduckt {
            self.ducken(false);
        }
    }

    #[func]
    pub fn freigeben(&mut self) {
        self.zustand = Zustand::Frei;
        self.base_mut().set_velocity(Vector2::ZERO);
        self.war_am_boden = true;
        self.hoechster = self.base().get_global_position().y;
    }

    /// Der Held wird umgestoßen, bleibt kurz liegen und rappelt sich auf.
    #[func]
    pub fn stossen(&mut self, richtung: f32, #[opt(default = 130.0)] wucht: f32) {
        if matches!(self.zustand, Zustand::Gestossen | Zustand::Gefuehrt | Zustand::Versteckt) {
            return;
        }
        if self.geduckt {
            self.ducken(false);
        }
        self.zustand = Zustand::Gestossen;
        self.anlauf = 0.0;
        self.blick = -vorzeichen(richtung);
        self.base_mut().set_velocity(Vector2::new(vorzeichen(richtung) * wucht, -95.0));
        self.koerper.bind_mut().spiele_neu("gestossen", 1.0);
        klang::spiele("stoss", -2.0, 1.0, 0.0);
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::aufrappeln(ich).await;
        });
    }

    async fn aufrappeln(mut ich: Gd<Self>) -> Result<(), Weg> {
        hilfe::warte(&ich, 1.5).await?;
        let mut koerper = ich.bind().koerper.clone();
        koerper.bind_mut().spiele_neu("hochkommen", 1.0);
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(&ich)?;
        ich.bind_mut().freigeben();
        ich.signals().aufgestanden().emit();
        Ok(())
    }

    fn umgestossen(&mut self, delta: f32) {
        let mut v = self.base().get_velocity();
        v.x = hin_zu(v.x, 0.0, 170.0 * delta);
        v.y = (v.y + *self.schwerkraft * delta).min(FALLEN_MAX);
        self.base_mut().set_velocity(v);
        self.base_mut().move_and_slide();
    }

    /// Ein Ton, wenn im Bild gerade ein Fuß aufsetzt.
    fn schrittgeraeusch(&mut self) {
        let f = self.koerper.get_frame();
        let koerper = self.koerper.clone();
        let koerper = koerper.bind();
        let a = koerper.bewegung();
        if f == self.letztes_bild.1 && a == self.letztes_bild.0 {
            return;
        }
        self.letztes_bild = (a.to_string(), f);
        if self.zustand != Zustand::Frei || !self.base().is_on_floor() {
            return;
        }
        let ton = self.schritt_ton.to_string();
        let geht = matches!(a, "laufen" | "laufen_schwer" | "rennen" | "humpeln" | "humpeln_leicht" | "schieben");
        if geht && (f == 3 || f == 7) {
            let mut laut = -13.0;
            let mut hoehe = lerp(1.0, 0.78, self.zaehigkeit);
            if a.starts_with("humpeln") && f == 3 {
                laut -= 7.0 * spielstand::verletzung();
                hoehe *= 0.85;
            }
            klang::spiele(&ton, laut + 3.0 * self.zaehigkeit, hoehe, 0.12);
        } else if a == "schleichen" && f % 3 == 0 {
            klang::spiele(&ton, -21.0, 1.1, 0.12);
        }
    }
}
