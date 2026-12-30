//! Was er träumt, wenn er sich schlafen legt. Jeder Traum ist ein kleines Spiel aus Dingen, die er kennt: Schirme, die letzte
//! Bahn, ein Band, das Amt, sein Zimmer. Dahinter steckt jedes Mal ein alter Gedanke und eine neuere Untersuchung, aber
//! nichts davon wird nachgespielt oder gesagt. So macht es auch der Kopf: Erlebtes kommt im Traum selten am Stück vor,
//! sondern in Bruchstücken, neu zusammengesetzt (Horton 2017). Die Quellen stehen in LESESTOFF.md.
//!
//! Verlieren kann man in keinem. Jeder hört von selbst auf, wenn man getan hat, worum es geht, und sonst irgendwann.
//! Weder er noch sonst jemand hängt darin an etwas.

pub mod bahn;
pub mod band;
pub mod buch;
pub mod koffer;
pub mod nummer;
pub mod schirme;
pub mod tafel;
pub mod treppe;
pub mod zimmer;

use godot::classes::{AudioStreamPlayer, CanvasLayer, INode2D, Input, Node2D};
use godot::prelude::*;

use crate::hilfe::{Weg, hin_zu, noch_da};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;
use tafel::{Tafel, Vorrat};

/// Was gerade gedrückt ist. Springen und nach oben sind im Traum dasselbe.
#[derive(Clone, Copy, Default)]
pub struct Eingabe {
    pub quer: f32,
    pub hoch: bool,
    pub hoch_neu: bool,
    pub runter: bool,
}

impl Eingabe {
    fn jetzt() -> Self {
        let i = Input::singleton();
        Eingabe {
            quer: i.get_axis("links", "rechts"),
            hoch: i.is_action_pressed("springen") || i.is_action_pressed("hochziehen"),
            hoch_neu: i.is_action_just_pressed("springen") || i.is_action_just_pressed("hochziehen"),
            runter: i.is_action_pressed("ducken"),
        }
    }
}

/// Ein Traum. Er rechnet und malt, alles andere macht `Traum`.
pub trait Bild {
    /// Einen Schritt weiter. Wahr, wenn er zu Ende ist.
    fn weiter(&mut self, delta: f32, e: Eingabe) -> bool;
    fn male(&self, t: &mut Tafel);
    /// Was davon beim Aufwachen übrig ist.
    fn danach(&self) -> &'static str;
    /// Für die Prüfungen: Zahlen, an denen man sieht, wie es steht.
    fn stand(&self) -> Vec<f32>;
}

pub const ALLE: [&str; 7] = ["bahn", "schirme", "band", "nummer", "zimmer", "treppe", "koffer"];

fn baue(name: &str) -> Option<Box<dyn Bild>> {
    Some(match name {
        "bahn" => Box::new(bahn::Bahn::neu()),
        "schirme" => Box::new(schirme::Schirme::neu()),
        "band" => Box::new(band::Band::neu()),
        "nummer" => Box::new(nummer::Nummer::neu()),
        "zimmer" => Box::new(zimmer::Zimmer::neu()),
        "treppe" => Box::new(treppe::Treppe::neu()),
        "koffer" => Box::new(koffer::Koffer::neu()),
        _ => return None,
    })
}

/// Was an welchem Ort naheliegt, der Reihe nach.
fn passt_zu(ort: &str) -> &'static [&'static str] {
    match ort {
        "verfall" => &["bahn", "band"],
        "haeuser" => &["zimmer", "nummer"],
        "stadt" => &["schirme", "nummer", "bahn", "zimmer", "band"],
        "neubau" => &["band", "zimmer", "schirme"],
        "sumpf" => &["bahn", "nummer", "band"],
        "versunken" => &["zimmer", "schirme", "band"],
        "gebirge" => &["treppe", "koffer"],
        "tal" => &["koffer", "treppe"],
        _ => &[],
    }
}

/// Was er vor dem Einschlafen gelesen hat, träumt er. Sonst kommt im selben Bett derselbe Traum wie beim letzten Mal. In
/// einem neuen Bett ist es einer, den er noch nicht hatte, und kennt er hier schon alle,
/// kommt der, den er am längsten nicht hatte, egal woher. Eine Nacht ganz ohne gibt es so nicht mehr.
fn naechster(ort: &str, bett: &str) -> Option<String> {
    let gelesen = spielstand::spielstand().bind_mut().welt.remove("gelesen").map(|g| g.to_string());
    gelesen.filter(|g| ALLE.contains(&g.as_str())).or_else(|| {
        let stand = spielstand::spielstand();
        let stand = stand.bind();
        // Nur für Prüfungen, denen ein Traum dazwischenkäme.
        if stand.welt.contains_key("traumlos") {
            return None;
        }
        let hier = stand.welt.get(bett).map(|n| n.to_string()).filter(|n| ALLE.contains(&n.as_str()));
        let alte = passt_zu(ort);
        if alte.is_empty() {
            return None;
        }
        let kennt = |n: &str| stand.welt.contains_key(format!("getraeumt/{n}"));
        let neu = alte.iter().find(|n| !kennt(n));
        // Die zwei aus den Bergen bleiben dort, bis er sie kennt.
        let zuletzt = |n: &str| stand.welt.get(format!("traum_zuletzt/{n}")).map_or(0, |v| v.to::<i64>());
        let wieder = || {
            let da = ALLE.iter().filter(|n| kennt(n) || !["treppe", "koffer"].contains(n));
            da.min_by_key(|n| (kennt(n), zuletzt(n)))
        };
        hier.or_else(|| neu.or_else(wieder).map(|n| n.to_string()))
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Phase {
    /// Es wird dunkel, dann hell.
    #[default]
    Kommt,
    Laeuft,
    Geht,
    Aus,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Traum {
    #[var]
    pub welcher: GString,
    szene: Option<Box<dyn Bild>>,
    vorrat: Vorrat,
    phase: Phase,
    /// Wie sehr das Zimmer darunter schon weg ist, und wie hell der Traum.
    decke: f32,
    hell: f32,
    seit: f32,
    musik: Option<Gd<AudioStreamPlayer>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Traum {
    fn ready(&mut self) {
        self.szene = baue(&self.welcher.to_string());
        let mut musik = AudioStreamPlayer::new_alloc();
        musik.set_bus("Effekte");
        musik.set_volume_db(-60.0);
        if let Some(stueck) = klang::hole(&format!("traum_{}_schleife", self.welcher)) {
            musik.set_stream(&stueck);
        }
        self.base_mut().add_child(&musik);
        musik.play();
        self.musik = Some(musik);
        self.base_mut().add_to_group("traum");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        klang::musik_schweigt(1.0);
        match self.phase {
            Phase::Kommt => {
                self.decke = hin_zu(self.decke, 1.0, delta / 1.4);
                if self.decke == 1.0 {
                    self.hell = hin_zu(self.hell, 1.0, delta / 1.6);
                }
                if self.hell == 1.0 {
                    self.wechsle(Phase::Laeuft);
                }
            }
            Phase::Laeuft => {}
            Phase::Geht => {
                self.hell = hin_zu(self.hell, 0.0, delta / 2.0);
                if self.hell == 0.0 {
                    self.wechsle(Phase::Aus);
                    self.signals().vorbei().emit();
                }
            }
            Phase::Aus => {}
        }
        klang::entfernt(self.decke);
        if let Some(musik) = &mut self.musik {
            musik.set_volume_db(-60.0 + 48.0 * self.hell.sqrt());
        }
        // Schon beim Hellwerden kann man sich bewegen.
        if self.hell > 0.4
            && self.phase != Phase::Aus
            && let Some(szene) = &mut self.szene
        {
            let e = if self.phase == Phase::Geht { Eingabe::default() } else { Eingabe::jetzt() };
            if szene.weiter(delta, e) && self.phase == Phase::Laeuft {
                self.wechsle(Phase::Geht);
            }
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let schwarz = Color::from_rgba(0.0, 0.0, 0.0, self.decke);
        let alles = Rect2::from_components(0.0, 0.0, 480.0, 270.0);
        self.base_mut().draw_rect(alles, schwarz);
        if self.hell == 0.0 {
            return;
        }
        let Some(szene) = self.szene.take() else {
            return;
        };
        let mut tafel = Tafel { auf: self.to_gd().upcast(), vorrat: &mut self.vorrat };
        szene.male(&mut tafel);
        self.szene = Some(szene);
        self.rand();
        let zu = Color::from_rgba(0.0, 0.0, 0.0, 1.0 - self.hell);
        self.base_mut().draw_rect(alles, zu);
    }
}

#[godot_api]
impl Traum {
    #[signal]
    pub fn vorbei();

    fn wechsle(&mut self, phase: Phase) {
        self.phase = phase;
        self.seit = 0.0;
    }

    /// Am Rand ist nichts mehr zu erkennen.
    fn rand(&mut self) {
        for i in 0..7 {
            let i = i as f32;
            let dunkel = Color::from_rgba(0.02, 0.03, 0.05, 0.62 * (1.0 - i / 7.0).powf(1.6));
            let (b, h) = (6.0, 4.0);
            for r in [
                Rect2::from_components(0.0, i * h, 480.0, h),
                Rect2::from_components(0.0, 270.0 - (i + 1.0) * h, 480.0, h),
                Rect2::from_components(i * b, 0.0, b, 270.0),
                Rect2::from_components(480.0 - (i + 1.0) * b, 0.0, b, 270.0),
            ] {
                self.base_mut().draw_rect(r, dunkel);
            }
        }
    }

    /// Für die Prüfungen.
    #[func]
    fn stand(&self) -> PackedFloat32Array {
        self.szene.as_ref().map(|s| s.stand().into_iter().collect()).unwrap_or_default()
    }

    #[func]
    fn laeuft(&self) -> bool {
        self.phase == Phase::Laeuft
    }
}

/// Träumt, falls es zu diesem Ort Träume gibt, und sagt, ob es so war. Das Bett merkt sich, welcher es war. Danach ist alles schwarz, und wer das bestellt hat, macht wieder hell.
pub async fn traeumen(ich: &Gd<Node>, ort: &str, bett: &str) -> Result<bool, Weg> {
    let bett = format!("traum_im_bett/{ort}/{bett}");
    let Some(name) = naechster(ort, &bett) else {
        return Ok(false);
    };
    let mut ebene = CanvasLayer::new_alloc();
    ebene.set_layer(70);
    let mut traum = Traum::new_alloc();
    traum.bind_mut().welcher = name.as_str().into();
    ebene.add_child(&traum);
    ich.clone().add_child(&ebene);
    let fertig = traum.signals().vorbei().to_fallible_future();
    fertig.await.map_err(|_| Weg)?;
    noch_da(ich)?;
    let danach = traum.bind().szene.as_ref().map_or("", |s| s.danach());
    let mut stand = spielstand::spielstand();
    {
        let mut stand = stand.bind_mut();
        let erstes = !stand.welt.contains_key(format!("getraeumt/{name}"));
        stand.welt.set(format!("getraeumt/{name}"), true);
        stand.welt.set(bett.as_str(), name.as_str());
        let wievielter = stand.welt.get("traum_zahl").map_or(0, |v| v.to::<i64>()) + 1;
        stand.welt.set("traum_zahl", wievielter);
        stand.welt.set(format!("traum_zuletzt/{name}"), wievielter);
        if erstes {
            stand.welt.set("nachhall", danach);
        }
    }
    klang::entfernt(0.0);
    // Die schwarze Fläche bleibt noch einen Augenblick, bis der andere so weit ist.
    let mut ebene = ebene.clone();
    let mut tween = ebene.create_tween();
    tween.tween_interval(0.4);
    tween.signals().finished().connect_other(&ebene, |e: &mut CanvasLayer| e.queue_free());
    Ok(true)
}

/// Er ist aufgewacht. Etwas davon ist noch da, jedenfalls beim ersten Mal.
pub fn nachhall(ich: &Gd<Node>) -> bool {
    let text = spielstand::spielstand().bind_mut().welt.remove("nachhall").map(|t| t.to_string()).unwrap_or_default();
    if text.is_empty() {
        return false;
    }
    gedanken::denke(ich, &text.as_str().into());
    true
}
