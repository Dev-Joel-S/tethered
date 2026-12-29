//! Was über Gebiete hinweg gilt. Gespeichert wird an Schlafplätzen: Dort geht es beim nächsten Start weiter.

use std::collections::{HashMap, HashSet};

use godot::classes::file_access::ModeFlags;
use godot::classes::{DirAccess, FileAccess, INode, Json, Node};
use godot::global::Error;
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

/// So lange dauert es in Sekunden Spielzeit, bis das Schlimmste vorbei ist.
const HEILZEIT: f32 = 210.0;
/// Bekommt er etwas aus eigener Kraft hin, trägt das Bein gleich etwas besser.
const GESCHAFFT: f32 = 0.05;
/// Besser wird es nicht, solange er nicht geschlafen hat. Er humpelt also.
pub const HUMPELT: f32 = 0.6;
/// Ändert sich, was in der Datei steht, steigt die Zahl. Ältere Dateien werden dann nicht mehr gelesen.
const FASSUNG: i64 = 1;
/// Gehört zu keinem Knoten: So heißen in der Datei die Werte, die immer gelten.
const EIGENE: [&str; 4] = ["vogel_frei", "katze_war_da", "geschlafen", "titel_da"];

#[derive(Clone, Copy)]
pub struct ImLand {
    /// So weit rechts war er schon (x).
    pub weit: f32,
    /// Tageszeit, siehe gebiete/tageszeit.rs. Über 1 heißt, es ist schon der nächste Tag.
    pub zeit: f32,
    /// Hat er am See gesessen? Von da an wird es von allein später.
    pub laeuft: bool,
}

/// Autoload "Spielstand".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct SpielstandKnoten {
    /// Ist der Faden der Hauptperson gerissen? Erst dann sieht sie die Fäden der anderen.
    #[var]
    pub frei: bool,
    /// 1 = frisch verletzt, 0 = vollständig geheilt.
    #[var]
    pub verletzung: f32,
    /// So oft hat in der Stadt schon derselbe Abend von vorn angefangen.
    #[var]
    pub abende: i32,
    /// Hat er oben auf der Bank gesessen und den Titel gesehen? Der kommt nur einmal.
    #[var]
    pub titel_da: bool,
    /// Hat er dem Vogel den Käfig aufgemacht?
    #[var]
    pub vogel_frei: bool,
    /// War die Katze schon da? Sie kommt nur einmal.
    #[var]
    pub katze_war_da: bool,
    /// Was er im Wald zum Kochen gesammelt hat.
    #[var]
    pub zutaten: i32,
    /// Hat er draußen schon einmal geschlafen? Von da an ist das Bein heil.
    #[var]
    pub geschlafen: bool,
    /// Der wievielte Tag draußen es ist, und wie spät, siehe gebiete/tageszeit.rs.
    #[var]
    #[init(val = 1)]
    pub tag: i32,
    #[var]
    #[init(val = ANKUNFT)]
    pub uhr: f32,
    /// Wo er zuletzt geschlafen hat: Szene und Name des Schlafplatzes. Leer heißt, noch nirgends.
    #[var]
    pub schlaf_szene: GString,
    #[var]
    pub schlaf_platz: GString,
    /// Gerade geladen: Er liegt noch da und wacht gleich auf.
    #[var]
    pub wacht_auf: bool,
    /// Was sich in der Welt verändert hat und so bleibt, je Knoten ein Wert.
    #[var]
    pub welt: VarDictionary,
    /// Dorthin wird gespeichert. Leer heißt gar nicht, so laufen die Prüfungen.
    #[var]
    #[init(val = "user://spielstand.json".into())]
    pub datei: GString,
    /// Wie weit er im offenen Land schon war, und wie spät es dort ist.
    pub im_land: Option<ImLand>,
    /// Wo er war, als eine Störung kam (x). Beim nächsten Mal kommt sie genau dort wieder.
    pub stoerungen_bei: HashMap<String, f32>,
    /// Welche es an diesem Abend schon gab.
    pub stoerungen_heute: HashSet<String>,
    /// Was er schon hinbekommen hat. Jedes zählt nur einmal.
    geschafft: HashSet<String>,
    /// Wie oft jemand an diesem Abend schon zu diesem Satz kam. Derselbe Abend bringt dieselben Sätze.
    pub gesagt_heute: HashMap<String, usize>,
    /// Was heute schon passiert ist. Kommt er am selben Abend noch einmal her, ist es noch so.
    pub heute: HashSet<String>,
    /// Was er von den Leuten schon kennt: an welchem Abend zuletzt gehört, und an wie vielen.
    gehoert: HashMap<String, (i32, i32)>,

    base: Base<Node>,
}

#[godot_api]
impl INode for SpielstandKnoten {}

#[godot_api]
impl SpielstandKnoten {
    #[func]
    pub fn neu_beginnen(&mut self) {
        self.frei = false;
        self.verletzung = 0.0;
        self.abende = 0;
        self.titel_da = false;
        self.vogel_frei = false;
        self.katze_war_da = false;
        self.zutaten = 0;
        self.geschlafen = false;
        self.tag = 1;
        self.uhr = ANKUNFT;
        self.schlaf_szene = GString::new();
        self.schlaf_platz = GString::new();
        self.welt = VarDictionary::new();
        self.wacht_auf = false;
        self.im_land = None;
        self.stoerungen_bei.clear();
        self.stoerungen_heute.clear();
        self.geschafft.clear();
        self.gesagt_heute.clear();
        self.heute.clear();
        self.gehoert.clear();
    }

    #[func]
    pub fn verletzen(&mut self) {
        self.verletzung = 1.0;
    }

    /// Er hat geschlafen, es ist der nächste Morgen.
    #[func]
    pub fn ausgeschlafen(&mut self, szene: GString, platz: GString) {
        self.schlaf_szene = szene;
        self.schlaf_platz = platz;
        self.geschlafen = true;
        self.verletzung = 0.0;
        self.tag += 1;
        self.uhr = MORGEN;
    }

    /// In der Stadt fängt derselbe Abend noch einmal an. Nur er weiß noch etwas davon.
    #[func]
    pub fn neuer_abend(&mut self) {
        self.abende += 1;
        self.gesagt_heute.clear();
        self.heute.clear();
        self.stoerungen_heute.clear();
    }

    /// Jemand sagt das gerade.
    pub fn hoeren(&mut self, was: &str) {
        let heute = self.abende;
        let e = self.gehoert.entry(was.to_string()).or_insert((heute, 0));
        if e.0 != heute || e.1 == 0 {
            *e = (heute, e.1 + 1);
        }
    }

    /// An so vielen früheren Abenden hat er das schon gehört.
    #[func]
    pub fn kennt(&self, was: GString) -> i32 {
        let heute = self.abende;
        self.gehoert.get(&was.to_string()).map_or(0, |(wann, zahl)| zahl - (*wann == heute) as i32)
    }

    #[func]
    pub fn speichern(&mut self) -> bool {
        if self.datei.is_empty() {
            return false;
        }
        let mut d = VarDictionary::new();
        d.set("fassung", FASSUNG);
        d.set("szene", &self.schlaf_szene);
        d.set("platz", &self.schlaf_platz);
        d.set("tag", self.tag);
        d.set("uhr", self.uhr);
        d.set("verletzung", self.verletzung);
        d.set("zutaten", self.zutaten);
        d.set("abende", self.abende);
        for (name, wert) in EIGENE.iter().zip([self.vogel_frei, self.katze_war_da, self.geschlafen, self.titel_da]) {
            d.set(*name, wert);
        }
        let mut gehoert = VarDictionary::new();
        for (was, (_, zahl)) in &self.gehoert {
            gehoert.set(was.as_str(), *zahl);
        }
        d.set("gehoert", &gehoert);
        let geschafft: VarArray = self.geschafft.iter().map(|g| g.to_variant()).collect();
        d.set("geschafft", &geschafft);
        d.set("welt", &self.welt);
        // Erst daneben schreiben, dann tauschen. Geht zwischendurch der Strom aus, ist der alte Stand noch da.
        let neben = format!("{}.neu", self.datei);
        let Some(mut datei) = FileAccess::open(&neben, ModeFlags::WRITE) else {
            godot_warn!("Der Spielstand lässt sich nicht schreiben: {}", self.datei);
            return false;
        };
        datei.store_string(&Json::stringify_ex(&d.to_variant()).indent(" ").done());
        datei.close();
        DirAccess::rename_absolute(&neben, &self.datei) == Error::OK
    }

    /// Holt den letzten Stand. Falsch, wenn es keinen gibt oder er nicht zu lesen ist.
    #[func]
    pub fn laden(&mut self) -> bool {
        if self.datei.is_empty() || !FileAccess::file_exists(&self.datei) {
            return false;
        }
        let mut leser = Json::new_gd();
        if leser.parse(&FileAccess::get_file_as_string(&self.datei)) != Error::OK {
            return false;
        }
        let Ok(d) = leser.get_data().try_to::<VarDictionary>() else {
            return false;
        };
        let zahl = |name: &str| d.get(name).map_or(0.0, |w| crate::hilfe::zahl(&w));
        let wort = |name: &str| d.get(name).and_then(|w| w.try_to::<GString>().ok()).unwrap_or_default();
        let ja = |name: &str| d.get(name).is_some_and(|w| w.booleanize());
        if zahl("fassung") as i64 != FASSUNG || wort("szene").is_empty() || wort("platz").is_empty() {
            return false;
        }
        self.neu_beginnen();
        self.frei = true;
        self.wacht_auf = true;
        self.schlaf_szene = wort("szene");
        self.schlaf_platz = wort("platz");
        self.tag = (zahl("tag") as i32).max(1);
        self.uhr = zahl("uhr").clamp(0.0, 1.0);
        self.verletzung = zahl("verletzung").clamp(0.0, 1.0);
        self.zutaten = zahl("zutaten") as i32;
        self.abende = (zahl("abende") as i32).max(0);
        (self.vogel_frei, self.katze_war_da) = (ja(EIGENE[0]), ja(EIGENE[1]));
        (self.geschlafen, self.titel_da) = (ja(EIGENE[2]), ja(EIGENE[3]));
        if let Some(Ok(liste)) = d.get("gehoert").map(|w| w.try_to::<VarDictionary>()) {
            // Der Abend, an dem gespeichert wurde, ist vorbei.
            let vorbei = self.abende - 1;
            self.gehoert = liste
                .iter_shared()
                .map(|(was, zahl)| (was.to_string(), (vorbei, crate::hilfe::zahl(&zahl) as i32)))
                .collect();
        }
        if let Some(Ok(liste)) = d.get("geschafft").map(|w| w.try_to::<VarArray>()) {
            self.geschafft = liste.iter_shared().map(|g| g.to_string()).collect();
        }
        if let Some(Ok(welt)) = d.get("welt").map(|w| w.try_to::<VarDictionary>()) {
            self.welt = welt;
        }
        true
    }

    /// Das Spiel ist zu Ende gespielt, beim nächsten Start geht es von vorn los.
    #[func]
    pub fn vergessen(&mut self) {
        if !self.datei.is_empty() && FileAccess::file_exists(&self.datei) {
            DirAccess::remove_absolute(&self.datei);
        }
    }

    fn heiler(&mut self, wieviel: f32) {
        let bis = if self.geschlafen { 0.0 } else { HUMPELT };
        if self.verletzung > bis {
            self.verletzung = (self.verletzung - wieviel).max(bis);
        }
    }
}

/// So spät ist es, wenn er im Verfallsviertel ankommt, und wenn er aufwacht.
pub const ANKUNFT: f32 = 0.86;
pub const MORGEN: f32 = 0.74;

fn name_von(was: &Gd<Node>) -> String {
    let gebiet = was.get_owner().map_or(String::new(), |g| g.get_name().to_string());
    format!("{gebiet}/{}", was.get_name())
}

/// Merkt sich, was aus einem Ding geworden ist. Es bleibt so, auch nach dem Speichern.
pub fn merke(was: &Gd<Node>, wert: impl ToGodot) {
    spielstand().bind_mut().welt.set(name_von(was), &wert.to_variant());
}

pub fn gemerkt(was: &Gd<Node>) -> Option<Variant> {
    spielstand().bind().welt.get(name_von(was))
}

pub fn spielstand() -> Gd<SpielstandKnoten> {
    get_autoload_by_name("Spielstand")
}

pub fn frei() -> bool {
    spielstand().bind().frei
}

pub fn verletzung() -> f32 {
    spielstand().bind().verletzung
}

pub fn heilen(delta: f32) {
    spielstand().bind_mut().heiler(delta / HEILZEIT);
}

/// Auf einmal, zum Beispiel durch etwas Warmes im Bauch.
pub fn staerken(wieviel: f32) {
    spielstand().bind_mut().heiler(wieviel);
}

/// Er hat hier etwas bewirkt.
pub fn geschafft(was: &Gd<Node>) {
    let wo = name_von(was);
    let mut stand = spielstand();
    let mut stand = stand.bind_mut();
    if stand.geschafft.insert(wo) {
        stand.heiler(GESCHAFFT);
    }
}

/// Ist das heute schon passiert?
pub fn war_heute(was: &str) -> bool {
    spielstand().bind().heute.contains(was)
}

pub fn heute(was: &str) {
    spielstand().bind_mut().heute.insert(was.to_string());
}

/// Die Nacht hinter der Grenze ist um. In der Stadt ist es dann wieder derselbe Abend.
pub fn nacht_drueben() {
    spielstand().bind_mut().welt.set("nacht_drueben", true);
}
