//! Der Held. Läuft, springt, duckt sich, hängt an Kanten und zieht sich hoch.

use godot::classes::{
    CharacterBody2D, CollisionShape2D, ICharacterBody2D, Input, Marker2D, PhysicsShapeQueryParameters2D,
    RectangleShape2D,
};
use godot::prelude::*;

use crate::faden::Faden;
use crate::figuren::koerper::Koerper;
use crate::gebiete::schiebbar::Schiebbar;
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
}

const TEMPO: f32 = 78.0;
const BESCHLEUNIGUNG: f32 = 430.0;
const BREMSE: f32 = 620.0;
const LUFTKONTROLLE: f32 = 0.7;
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
        match self.zustand {
            Zustand::Frei => self.bewegen(delta),
            Zustand::Haengt => self.haengen(),
            Zustand::ZiehtHoch => self.hochziehen(delta),
            Zustand::Gestossen => self.umgestossen(delta),
            Zustand::Gefuehrt => {}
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
        let x = Input::singleton().get_axis("links", "rechts");
        if x.abs() < 0.2 { 0.0 } else { (x * 1.2).clamp(-1.0, 1.0) }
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
        t
    }

    fn bewegen(&mut self, delta: f32) {
        let input = Input::singleton();
        let x = self.eingabe_x();
        let am_boden = self.base().is_on_floor();
        let frei_waehlbar = self.steuerbar && self.automatik == 0.0 && !self.auswahl_offen;
        let verletzung = spielstand::verletzung();

        self.luftzeit = if am_boden { 0.0 } else { self.luftzeit + delta };
        self.haenge_sperre = (self.haenge_sperre - delta).max(0.0);
        self.sprungwunsch = (self.sprungwunsch - delta).max(0.0);
        if frei_waehlbar && input.is_action_just_pressed("springen") {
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
        if !self.base().is_on_floor() && self.luftzeit > 0.06 {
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
            self.sprungwunsch = 0.0;
        }
        self.base_mut().set_global_position(ort);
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
    }

    /// Der Held wird umgestoßen, bleibt kurz liegen und rappelt sich auf.
    #[func]
    pub fn stossen(&mut self, richtung: f32, #[opt(default = 130.0)] wucht: f32) {
        if matches!(self.zustand, Zustand::Gestossen | Zustand::Gefuehrt) {
            return;
        }
        if self.geduckt {
            self.ducken(false);
        }
        self.zustand = Zustand::Gestossen;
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
        let geht = matches!(a, "laufen" | "laufen_schwer" | "humpeln" | "humpeln_leicht" | "schieben");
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
