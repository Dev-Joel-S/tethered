//! Führt Gespräche aus daten/dialoge/*.json. Die Hauptperson kann dabei weiterlaufen.
//!
//! Aufbau einer Datei:
//!   person, haltung, stimme, stimmhoehe, start
//!   rueckkehr: Sätze, wenn die Hauptperson weggelaufen war und wiederkommt
//!   knoten: { name: {
//!       saetze:     mehrere Fassungen desselben Satzes, eine wird gewählt
//!       fest:       wahr, wenn es mit Absicht nur eine Fassung gibt
//!       zoegern:    Sekunden mit Pünktchen davor
//!       straff:     wahr, wenn sich beim Zögern der Faden der Figur strafft
//!       weicht_aus: wahr, wenn die Figur sich dabei abwendet und ein paar Schritte weggeht
//!       antworten:  [{ text, weiter }]   und dazu immer   schweigen: { weiter }
//!                   Mit kennt: Name eines Knotens. Steht erst zur Wahl, wenn er ihn an einem früheren Abend gehört hat.
//!                   Mit statt: Text der Antwort, die dafür wegfällt.
//!       weiter:     nächster Knoten, wenn es keine Antworten gibt
//!   } }
//!   Ohne antworten und ohne weiter endet das Gespräch.

use std::collections::HashMap;

use godot::classes::{CanvasLayer, FileAccess, ICanvasLayer, Input, Json};
use godot::prelude::*;
use godot::tools::{get_autoload_by_name, try_get_autoload_by_name};

use crate::figuren::hauptperson::Hauptperson;
use crate::hilfe::{self, lebt, zahl};
use crate::spiel::{klang, spielstand};
use crate::ui::antworten::Antworten;
use crate::ui::sprechblase::Sprechblase;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Phase {
    #[default]
    Ruhe,
    Luft,
    Zoegern,
    Spricht,
    Nachklang,
    Wahl,
    HauptpersonSpricht,
    HauptpersonNachklang,
}

const ORDNER: &str = "res://daten/dialoge/";
const SCHWEIGEN: &str = "(schweigen)";
/// Weiter weg pausiert das Gespräch, näher dran geht es weiter.
const WEG: f32 = 185.0;
const WIEDER_DA: f32 = 120.0;

// ------------------------------------------------------------ Die Datei

#[derive(Default)]
struct Gespraech {
    stimme: String,
    stimmhoehe: f32,
    start: String,
    rueckkehr: Vec<String>,
    knoten: HashMap<String, Knoten>,
}

#[derive(Default)]
struct Knoten {
    saetze: Vec<String>,
    fest: bool,
    zoegern: f32,
    straff: bool,
    weicht_aus: bool,
    antworten: Vec<Antwort>,
    schweigen: String,
    weiter: String,
}

struct Antwort {
    text: String,
    weiter: String,
    kennt: String,
    statt: String,
}

fn text(d: &VarDictionary, schluessel: &str) -> String {
    d.get(schluessel).and_then(|v| v.try_to::<String>().ok()).unwrap_or_default()
}

fn saetze(d: &VarDictionary, schluessel: &str) -> Vec<String> {
    let roh = d.get(schluessel).and_then(|v| v.try_to::<VarArray>().ok()).unwrap_or_default();
    roh.iter_shared().filter_map(|s| s.try_to::<String>().ok()).collect()
}

impl Gespraech {
    fn aus(d: &VarDictionary) -> Option<Gespraech> {
        let mut knoten = HashMap::new();
        for (name, k) in d.get("knoten")?.try_to::<VarDictionary>().ok()?.iter_shared() {
            knoten.insert(name.try_to::<String>().ok()?, Knoten::aus(&k.try_to().ok()?));
        }
        let start = text(d, "start");
        knoten.contains_key(&start).then(|| Gespraech {
            stimme: text(d, "stimme"),
            stimmhoehe: d.get("stimmhoehe").map_or(1.0, |v| zahl(&v)),
            start,
            rueckkehr: saetze(d, "rueckkehr"),
            knoten,
        })
    }
}

impl Knoten {
    fn aus(d: &VarDictionary) -> Knoten {
        let antworten = d.get("antworten").and_then(|v| v.try_to::<VarArray>().ok()).unwrap_or_default();
        let schweigen = d.get("schweigen").and_then(|v| v.try_to::<VarDictionary>().ok()).unwrap_or_default();
        Knoten {
            saetze: saetze(d, "saetze"),
            fest: d.get("fest").is_some_and(|v| v.booleanize()),
            zoegern: d.get("zoegern").map_or(0.0, |v| zahl(&v)),
            straff: d.get("straff").is_some_and(|v| v.booleanize()),
            weicht_aus: d.get("weicht_aus").is_some_and(|v| v.booleanize()),
            antworten: antworten
                .iter_shared()
                .filter_map(|a| a.try_to::<VarDictionary>().ok())
                .map(|a| Antwort {
                    text: text(&a, "text"),
                    weiter: text(&a, "weiter"),
                    kennt: text(&a, "kennt"),
                    statt: text(&a, "statt"),
                })
                .collect(),
            schweigen: text(&schweigen, "weiter"),
            weiter: text(d, "weiter"),
        }
    }
}

// ------------------------------------------------------------ Das Gespräch

/// Autoload "Dialog".
#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct DialogKnoten {
    #[var]
    pub pausiert: bool,
    /// Name der Datei, solange das Gespräch läuft.
    #[var]
    pub gespraech: GString,
    /// Wo im Gespräch man gerade ist.
    #[var]
    pub knoten: GString,

    phase: Phase,
    daten: Gespraech,
    person: Option<Gd<Node2D>>,
    hauptperson: Option<Gd<Hauptperson>>,
    zeit: f32,
    dauer: f32,
    naechster: String,
    /// Was er gerade sagen kann, und wohin es führt.
    angebot: Vec<(String, String)>,
    nach_luft: String,
    sperre: bool,

    #[init(val = OnReady::from_base_fn(|_| Sprechblase::new_alloc()))]
    blase_person: OnReady<Gd<Sprechblase>>,
    #[init(val = OnReady::from_base_fn(|_| Sprechblase::new_alloc()))]
    blase_hauptperson: OnReady<Gd<Sprechblase>>,
    #[init(val = OnReady::from_base_fn(|_| Antworten::new_alloc()))]
    antworten: OnReady<Gd<Antworten>>,

    base: Base<CanvasLayer>,
}

#[godot_api]
impl ICanvasLayer for DialogKnoten {
    fn ready(&mut self) {
        {
            let mut blase = self.blase_hauptperson.bind_mut();
            blase.grund = Color::from_rgba(0.1, 0.135, 0.17, 0.94);
            blase.kante = Color::from_rgba(0.47, 0.55, 0.62, 0.9);
        }
        let teile: [Gd<Node>; 3] = [
            self.blase_person.clone().upcast(),
            self.blase_hauptperson.clone().upcast(),
            self.antworten.clone().upcast(),
        ];
        let mut ich = self.base_mut();
        ich.set_layer(60);
        ich.set_physics_process_priority(120);
        for mut k in teile {
            k.set_physics_process_priority(121);
            ich.add_child(&k);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let input = Input::singleton();
        if self.sperre && !input.is_action_pressed("springen") {
            self.sperre = false;
        }
        self.springen_sperren();
        if self.phase == Phase::Ruhe {
            return;
        }
        if !self.beide_da() {
            self.schluss(false);
            return;
        }
        if self.abstand_pruefen() {
            return;
        }
        self.zeit += delta as f32;
        let druck = input.is_action_just_pressed("bestaetigen");
        let ueberspringen = druck && !input.is_action_just_pressed("springen");
        let vorbei = self.zeit >= self.dauer || (ueberspringen && self.zeit > 0.1);
        match self.phase {
            Phase::Ruhe => {}
            Phase::Luft => {
                if self.zeit >= self.dauer {
                    self.betrete(self.nach_luft.clone());
                }
            }
            Phase::Zoegern => {
                if self.zeit >= self.dauer {
                    self.an_person("anspannen", 0.0.to_variant());
                    self.sagen();
                }
            }
            Phase::Spricht => {
                if ueberspringen && self.zeit > 0.15 {
                    self.blase_person.bind_mut().sofort();
                }
                if !self.blase_person.bind().schreibt() {
                    self.an_person("rede", false.to_variant());
                    let fragt = self.hier().is_some_and(|k| !k.antworten.is_empty());
                    self.neue_phase(Phase::Nachklang, if fragt { 0.45 } else { self.dauer });
                }
            }
            Phase::Nachklang => {
                if vorbei {
                    self.nach_satz();
                }
            }
            Phase::Wahl => self.wahl(druck),
            Phase::HauptpersonSpricht => {
                if ueberspringen && self.zeit > 0.15 {
                    self.blase_hauptperson.bind_mut().sofort();
                }
                if !self.blase_hauptperson.bind().schreibt() {
                    self.neue_phase(Phase::HauptpersonNachklang, self.dauer);
                }
            }
            Phase::HauptpersonNachklang => {
                if vorbei {
                    self.blase_hauptperson.bind_mut().verschwinde();
                    self.blase_person.bind_mut().verschwinde();
                    self.luft(self.naechster.clone(), 0.35);
                }
            }
        }
    }
}

#[godot_api]
impl DialogKnoten {
    #[signal]
    pub fn begonnen(gespraech: GString);
    #[signal]
    pub fn beendet(gespraech: GString);
    /// Vorzeitig zu Ende, zum Beispiel weil jemand anderes die Hauptperson anspricht.
    #[signal]
    pub fn abgebrochen(gespraech: GString);

    #[func]
    pub fn laeuft(&self) -> bool {
        self.phase != Phase::Ruhe
    }

    /// Rohdaten einer Gesprächsdatei. Leer, wenn sie fehlt oder kaputt ist.
    #[func]
    pub fn lies(name: GString) -> VarDictionary {
        let roh = FileAccess::get_file_as_string(&format!("{ORDNER}{name}.json"));
        Json::parse_string(&roh).try_to().unwrap_or_default()
    }

    /// Beginnt ein Gespräch. person braucht sprechpunkt(), rede() und anspannen(), siehe figuren/npc.rs.
    #[func]
    pub fn beginne(&mut self, name: GString, person: Gd<Node2D>) -> bool {
        if self.laeuft() {
            if !self.pausiert || lebt(&self.person).is_some_and(|p| p == person) {
                return false;
            }
            // Von dort ist die Hauptperson weggelaufen, jetzt spricht jemand anderes.
            self.abbrechen();
        }
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast());
        let (Some(daten), Some(hauptperson)) = (Gespraech::aus(&Self::lies(name.clone())), hauptperson) else {
            godot_error!("Gespräch fehlt oder ist kaputt: {name}");
            return false;
        };
        {
            let mut blase = self.blase_person.bind_mut();
            blase.figur = Some(person.clone());
            blase.stimme = daten.stimme.clone();
            blase.stimmhoehe = daten.stimmhoehe;
        }
        {
            let mut blase = self.blase_hauptperson.bind_mut();
            blase.figur = Some(hauptperson.clone().upcast());
            blase.stimme = "stimme_mittel".to_string();
            blase.stimmhoehe = 0.88;
        }
        self.antworten.bind_mut().figur = Some(hauptperson.clone().upcast());
        let start = daten.start.clone();
        self.daten = daten;
        self.hauptperson = Some(hauptperson);
        self.person = Some(person);
        self.pausiert = false;
        self.gespraech = name.clone();
        self.signals().begonnen().emit(&name);
        self.betrete(start);
        true
    }

    /// Bricht ab, zum Beispiel beim Gebietswechsel.
    #[func]
    pub fn abbrechen(&mut self) {
        if self.laeuft() {
            self.schluss(false);
        }
    }

    /// Was gerade zur Auswahl steht.
    #[func]
    pub fn auswahl(&self) -> PackedStringArray {
        self.angebot.iter().map(|a| GString::from(&a.0)).collect()
    }

    /// Für Prüfungen und den Bot: die Einträge, die gerade zur Wahl stehen.
    #[func]
    pub fn offene_antworten(&self) -> i32 {
        let offen = self.phase == Phase::Wahl && !self.pausiert;
        if offen { self.antworten.bind().texte.len() as i32 } else { 0 }
    }

    #[func]
    pub fn gewaehlte_zeile(&self) -> i32 {
        self.antworten.bind().wahl as i32
    }

    fn hier(&self) -> Option<&Knoten> {
        self.daten.knoten.get(&self.knoten.to_string())
    }

    fn beide_da(&self) -> bool {
        lebt(&self.hauptperson).is_some() && lebt(&self.person).is_some()
    }

    fn an_person(&mut self, was: &str, wert: Variant) {
        if let Some(mut person) = lebt(&self.person) {
            person.call(was, &[wert]);
        }
    }

    fn betrete(&mut self, knoten: String) {
        self.knoten = GString::from(&knoten);
        self.an_person("rede", false.to_variant());
        let Some((zoegern, straff)) = self.hier().map(|k| (k.zoegern, k.straff)) else {
            godot_error!("Gespräch {} springt ins Leere: {knoten}", self.gespraech);
            self.schluss(false);
            return;
        };
        if zoegern > 0.0 {
            self.blase_person.bind_mut().zoegere();
            if straff {
                self.an_person("anspannen", 1.0.to_variant());
            }
            self.neue_phase(Phase::Zoegern, zoegern);
        } else {
            self.sagen();
        }
    }

    /// Der Satz des Knotens, und was die Figur dabei tut.
    fn sagen(&mut self) {
        let Some(k) = self.hier() else {
            return;
        };
        let weicht_aus = k.weicht_aus;
        let wo = format!("{}/{}", self.gespraech, self.knoten);
        let mut satz = waehle(wo.clone(), &k.saetze);
        // Zu oft gehört, dann sind es nur noch Laute.
        let oft = spielstand::spielstand().bind().kennt(wo.as_str().into());
        if oft >= 2 && !k.fest {
            satz = zerfallen(&satz, oft as usize - 1);
        }
        spielstand::spielstand().bind_mut().hoeren(&wo);
        if weicht_aus {
            self.an_person("ausweichen", 24.0.to_variant());
        }
        self.seiten();
        self.an_person("rede", true.to_variant());
        self.neue_phase(Phase::Spricht, 0.7 + satz.chars().count() as f32 * 0.034);
        self.blase_person.bind_mut().sprich(&satz);
    }

    fn neue_phase(&mut self, phase: Phase, dauer: f32) {
        self.phase = phase;
        self.zeit = 0.0;
        self.dauer = dauer;
        self.springen_sperren();
    }

    /// Solange Antworten offen sind, gehören hoch, runter und Leertaste der Auswahl.
    fn springen_sperren(&mut self) {
        let gesperrt = (self.phase == Phase::Wahl && !self.pausiert) || self.sperre;
        if let Some(mut hauptperson) = lebt(&self.hauptperson) {
            hauptperson.bind_mut().auswahl_offen = gesperrt;
        }
    }

    /// Jeder spricht zur Außenseite, damit sich die Blasen nicht im Weg sind.
    fn seiten(&mut self) {
        let rechts = if self.abstand() >= 0.0 { 1.0 } else { -1.0 };
        self.blase_person.bind_mut().seite = rechts;
        self.blase_hauptperson.bind_mut().seite = -rechts;
    }

    /// Wie weit die Person rechts von der Hauptperson steht.
    fn abstand(&self) -> f32 {
        match (lebt(&self.hauptperson), lebt(&self.person)) {
            (Some(hauptperson), Some(person)) => person.get_global_position().x - hauptperson.get_global_position().x,
            _ => 0.0,
        }
    }

    fn luft(&mut self, knoten: String, dauer: f32) {
        self.nach_luft = knoten;
        self.neue_phase(Phase::Luft, dauer);
    }

    fn nach_satz(&mut self) {
        let Some(k) = self.hier() else {
            return;
        };
        if !k.antworten.is_empty() {
            self.angebot = self.anbieten(k);
            let mut eintraege: Vec<String> = self.angebot.iter().map(|a| a.0.clone()).collect();
            eintraege.push(SCHWEIGEN.to_string());
            self.neue_phase(Phase::Wahl, 0.0);
            self.antworten.bind_mut().zeige(eintraege);
        } else if !k.weiter.is_empty() {
            self.luft(k.weiter.clone(), 0.12);
        } else {
            self.schluss(true);
        }
    }

    /// Wer einen Abend schon kennt, kann mehr sagen.
    fn anbieten(&self, k: &Knoten) -> Vec<(String, String)> {
        let stand = spielstand::spielstand();
        let stand = stand.bind();
        let geht = |a: &&Antwort| {
            let wo = format!("{}/{}", self.gespraech, a.kennt);
            a.kennt.is_empty() || stand.kennt(wo.as_str().into()) > 0
        };
        let da: Vec<&Antwort> = k.antworten.iter().filter(geht).collect();
        let bleibt = |a: &&&Antwort| !da.iter().any(|b| b.statt == a.text);
        da.iter().filter(bleibt).map(|a| (a.text.clone(), a.weiter.clone())).collect()
    }

    fn wahl(&mut self, druck: bool) {
        let input = Input::singleton();
        if input.is_action_just_pressed("auswahl_hoch") {
            self.antworten.bind_mut().waehle(-1);
            klang::spiele("auswahl", -16.0, 1.0, 0.0);
        } else if input.is_action_just_pressed("auswahl_runter") {
            self.antworten.bind_mut().waehle(1);
            klang::spiele("auswahl", -16.0, 1.0, 0.0);
        } else if druck && self.zeit > 0.25 {
            self.sperre = input.is_action_pressed("springen");
            klang::spiele("gewaehlt", -14.0, 1.0, 0.0);
            self.antworten.bind_mut().verschwinde();
            self.seiten();
            let nummer = self.antworten.bind().wahl;
            let Some(k) = self.hier() else {
                return;
            };
            match self.angebot.get(nummer).cloned() {
                Some((text, weiter)) => {
                    self.naechster = weiter;
                    self.neue_phase(Phase::HauptpersonSpricht, 0.5 + text.chars().count() as f32 * 0.028);
                    self.blase_hauptperson.bind_mut().sprich(&text);
                }
                None => {
                    self.naechster = k.schweigen.clone();
                    self.blase_person.bind_mut().verschwinde();
                    self.blase_hauptperson.bind_mut().zoegere();
                    self.neue_phase(Phase::HauptpersonNachklang, 1.3);
                }
            }
        }
    }

    /// Läuft die Hauptperson weg, wartet das Gespräch. Kommt sie zurück, geht es an derselben Stelle weiter.
    fn abstand_pruefen(&mut self) -> bool {
        let weit = self.abstand().abs();
        if !self.pausiert && weit > WEG {
            self.pausiert = true;
            self.blasen_weg();
            self.an_person("anspannen", 0.0.to_variant());
            self.an_person("rede", false.to_variant());
            self.springen_sperren();
        } else if self.pausiert && weit < WIEDER_DA {
            self.pausiert = false;
            if matches!(self.phase, Phase::HauptpersonSpricht | Phase::HauptpersonNachklang) {
                self.luft(self.naechster.clone(), 0.3);
            } else if self.phase != Phase::Luft {
                let knoten = self.knoten.to_string();
                if self.daten.rueckkehr.is_empty() {
                    self.luft(knoten, 0.3);
                } else {
                    let satz = waehle(format!("{}/rueckkehr", self.gespraech), &self.daten.rueckkehr);
                    self.seiten();
                    self.an_person("rede", true.to_variant());
                    self.blase_person.bind_mut().sprich(&satz);
                    self.luft(knoten, 1.9);
                }
            }
        }
        self.pausiert
    }

    fn blasen_weg(&mut self) {
        self.blase_person.bind_mut().verschwinde();
        self.blase_hauptperson.bind_mut().verschwinde();
        self.antworten.bind_mut().verschwinde();
    }

    fn schluss(&mut self, vollstaendig: bool) {
        let war = std::mem::take(&mut self.gespraech);
        self.phase = Phase::Ruhe;
        self.pausiert = false;
        self.blasen_weg();
        self.an_person("rede", false.to_variant());
        self.an_person("anspannen", 0.0.to_variant());
        if let Some(mut hauptperson) = lebt(&self.hauptperson) {
            hauptperson.bind_mut().auswahl_offen = false;
        }
        self.person = None;
        if vollstaendig {
            self.signals().beendet().emit(&war);
        } else {
            self.signals().abgebrochen().emit(&war);
        }
    }
}

/// Nimmt eine Fassung nach der anderen. Fängt der Abend von vorn an, kommen dieselben Sätze in derselben Reihenfolge.
fn waehle(schluessel: String, saetze: &[String]) -> String {
    let mut stand = spielstand::spielstand();
    let mut stand = stand.bind_mut();
    let mal = stand.gesagt_heute.entry(schluessel).or_insert(0);
    *mal += 1;
    saetze.get((*mal - 1) % saetze.len().max(1)).cloned().unwrap_or_default()
}

/// In jedem längeren Wort fehlen ein paar Buchstaben, immer dieselben.
fn zerfallen(satz: &str, wieviele: usize) -> String {
    let mut zeichen: Vec<char> = satz.chars().collect();
    let mut von = 0;
    while von < zeichen.len() {
        let bis = (von..zeichen.len()).find(|i| !zeichen[*i].is_alphabetic()).unwrap_or(zeichen.len());
        let lang = bis - von;
        if lang >= 4 {
            for k in 0..wieviele.min(lang / 3) {
                zeichen[von + 1 + (von * 5 + lang * 3 + k * 4) % (lang - 1)] = ' ';
            }
        }
        von = bis + 1;
    }
    zeichen.into_iter().collect()
}

// ------------------------------------------------------------ Für alle anderen

pub fn dialog() -> Gd<DialogKnoten> {
    get_autoload_by_name("Dialog")
}

pub fn pausiert() -> bool {
    dialog().bind().pausiert
}

/// Läuft gerade ein Gespräch, bei dem beide dabei sind?
pub fn im_gespraech() -> bool {
    let dialog = dialog();
    let dialog = dialog.bind();
    dialog.laeuft() && !dialog.pausiert
}

/// Beim Verlassen eines Gebiets. Beim Beenden kann der Dialog schon weg sein.
pub fn abbrechen() {
    if let Ok(mut dialog) = try_get_autoload_by_name::<DialogKnoten>("Dialog")
        && dialog.is_instance_valid()
    {
        dialog.bind_mut().abbrechen();
    }
}
