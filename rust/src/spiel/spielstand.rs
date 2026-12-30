//! Was über Gebiete hinweg gilt. Gespeichert wird von selbst: am Anfang jedes Gebiets und wenn er schläft. Es gibt vier
//! Plätze, und auf dem, der gerade läuft, steht immer der letzte Stand.

use std::collections::{HashMap, HashSet};

use godot::classes::file_access::ModeFlags;
use godot::classes::{DirAccess, FileAccess, INode, Json, Node, Time};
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

/// So viele Spielstände gibt es.
pub const STAENDE: i32 = 4;
/// Hier wird nicht gespeichert: Da ist entweder noch nichts passiert oder schon alles.
const OHNE: [&str; 5] = ["aufbruch", "titelbild", "titel", "ende", "bleiben"];

/// Was im Menü zu einem Stand steht.
#[derive(Clone, Default)]
pub struct Eintrag {
    pub szene: String,
    pub tag: i32,
    pub abende: i32,
    /// Wann gespeichert wurde, in Sekunden seit 1970.
    pub wann: f64,
}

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
    /// Welcher Spielstand gerade läuft, 1 bis 4.
    #[var]
    #[init(val = 1)]
    pub stand: i32,
    /// Der letzte Punkt, an dem es weitergehen kann.
    punkt: VarDictionary,
    /// Gerade geholt: Der Punkt gilt noch, auch wenn er jetzt erst ankommt.
    geholt: bool,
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
        self.punkt = VarDictionary::new();
        self.geholt = false;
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

    /// Er hat geschlafen. Dort geht es weiter.
    #[func]
    pub fn speichern(&mut self) -> bool {
        self.punkt = self.zusammen("");
        self.schreiben(self.stand)
    }

    /// Ein neues Gebiet fängt an. Von hier aus ginge es weiter.
    #[func]
    pub fn ankommen(&mut self, szene: GString) {
        if std::mem::take(&mut self.geholt) {
            return;
        }
        let szene = szene.to_string();
        let ohne = OHNE.contains(&szene.as_str());
        if !ohne || szene == "aufbruch" {
            self.punkt = self.zusammen(&szene);
        }
        if !ohne {
            self.schreiben(self.stand);
        }
    }

    /// Alles, was in die Datei kommt. Ohne Ort liegt er im Bett.
    fn zusammen(&self, ort: &str) -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("fassung", FASSUNG);
        d.set("ort", ort);
        d.set("frei", self.frei);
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
        for (was, (wann, zahl)) in &self.gehoert {
            gehoert.set(was.as_str(), &varray![*wann, *zahl]);
        }
        d.set("gehoert", &gehoert);
        let liste = |menge: &HashSet<String>| -> VarArray { menge.iter().map(|g| g.to_variant()).collect() };
        d.set("geschafft", &liste(&self.geschafft));
        d.set("heute", &liste(&self.heute));
        d.set("stoerungen_heute", &liste(&self.stoerungen_heute));
        let mut bei = VarDictionary::new();
        for (was, x) in &self.stoerungen_bei {
            bei.set(was.as_str(), *x);
        }
        d.set("stoerungen_bei", &bei);
        let mut gesagt = VarDictionary::new();
        for (wer, zahl) in &self.gesagt_heute {
            gesagt.set(wer.as_str(), *zahl as i64);
        }
        d.set("gesagt_heute", &gesagt);
        if let Some(l) = self.im_land {
            d.set("im_land", &varray![l.weit, l.zeit, l.laeuft]);
        }
        d.set("welt", &self.welt.duplicate_deep());
        d
    }

    /// Der erste heißt wie früher, die anderen haben ihre Nummer dahinter.
    fn wo(&self, stand: i32) -> GString {
        if stand <= 1 || self.datei.is_empty() {
            return self.datei.clone();
        }
        let datei = self.datei.to_string();
        GString::from(&format!("{}_{stand}.json", datei.trim_end_matches(".json")))
    }

    /// Schreibt den letzten Punkt auf diesen Platz.
    #[func]
    pub fn schreiben(&mut self, stand: i32) -> bool {
        if self.datei.is_empty() || self.punkt.is_empty() {
            return false;
        }
        let wo = self.wo(stand);
        self.punkt.set("wann", Time::singleton().get_unix_time_from_system());
        // Erst daneben schreiben, dann tauschen. Geht zwischendurch der Strom aus, ist der alte Stand noch da.
        let neben = format!("{wo}.neu");
        let Some(mut datei) = FileAccess::open(&neben, ModeFlags::WRITE) else {
            godot_warn!("Der Spielstand lässt sich nicht schreiben: {wo}");
            return false;
        };
        datei.store_string(&Json::stringify_ex(&self.punkt.to_variant()).indent(" ").done());
        datei.close();
        DirAccess::rename_absolute(&neben, &wo) == Error::OK
    }

    /// Was auf diesem Platz steht. Nichts, wenn er leer oder nicht zu lesen ist.
    fn lesen(&self, stand: i32) -> Option<VarDictionary> {
        let wo = self.wo(stand);
        if wo.is_empty() || !FileAccess::file_exists(&wo) {
            return None;
        }
        let mut leser = Json::new_gd();
        if leser.parse(&FileAccess::get_file_as_string(&wo)) != Error::OK {
            return None;
        }
        let d = leser.get_data().try_to::<VarDictionary>().ok()?;
        let da = |name: &str| !wort(&d, name).is_empty();
        (zahl(&d, "fassung") as i64 == FASSUNG && (da("ort") || da("szene") && da("platz"))).then_some(d)
    }

    pub fn eintrag(&self, stand: i32) -> Option<Eintrag> {
        let d = self.lesen(stand)?;
        let ort = wort(&d, "ort");
        let wann = d.get("wann").and_then(|w| w.try_to::<f64>().ok());
        Some(Eintrag {
            szene: if ort.is_empty() { wort(&d, "szene") } else { ort }.to_string(),
            tag: (zahl(&d, "tag") as i32).max(1),
            abende: zahl(&d, "abende") as i32,
            wann: wann.unwrap_or_else(|| FileAccess::get_modified_time(&self.wo(stand)) as f64),
        })
    }

    /// Der Stand, an dem zuletzt gespielt wurde. 0 heißt, es gibt keinen.
    #[func]
    pub fn letzter(&self) -> i32 {
        let alle = (1..=STAENDE).filter_map(|i| self.eintrag(i).map(|e| (i, e.wann)));
        alle.max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(i, _)| i)
    }

    /// Der erste leere Platz. 0 heißt, es ist keiner mehr frei.
    #[func]
    pub fn leerer(&self) -> i32 {
        (1..=STAENDE).find(|i| self.eintrag(*i).is_none()).unwrap_or(0)
    }

    /// Wo es nach dem Laden weitergeht.
    #[func]
    pub fn weiter_bei(&self) -> GString {
        let ort = wort(&self.punkt, "ort");
        if ort.is_empty() { self.schlaf_szene.clone() } else { ort }
    }

    /// Holt den Stand, der gerade gewählt ist. Falsch, wenn es ihn nicht gibt oder er nicht zu lesen ist.
    #[func]
    pub fn laden(&mut self) -> bool {
        let Some(d) = self.lesen(self.stand) else {
            return false;
        };
        let ja = |name: &str| d.get(name).is_some_and(|w| w.booleanize());
        let worte = |name: &str| -> HashSet<String> {
            let liste = d.get(name).and_then(|w| w.try_to::<VarArray>().ok()).unwrap_or_default();
            liste.iter_shared().map(|g| g.to_string()).collect()
        };
        let paare = |name: &str| d.get(name).and_then(|w| w.try_to::<VarDictionary>().ok()).unwrap_or_default();
        let im_bett = wort(&d, "ort").is_empty();
        self.neu_beginnen();
        // Früher gab es nur Stände aus dem Bett, und da war er immer schon frei.
        self.frei = !d.contains_key("frei") || ja("frei");
        self.wacht_auf = im_bett;
        self.geholt = true;
        self.schlaf_szene = wort(&d, "szene");
        self.schlaf_platz = wort(&d, "platz");
        self.tag = (zahl(&d, "tag") as i32).max(1);
        self.uhr = zahl(&d, "uhr").clamp(0.0, 1.0);
        self.verletzung = zahl(&d, "verletzung").clamp(0.0, 1.0);
        self.zutaten = zahl(&d, "zutaten") as i32;
        self.abende = (zahl(&d, "abende") as i32).max(0);
        (self.vogel_frei, self.katze_war_da) = (ja(EIGENE[0]), ja(EIGENE[1]));
        (self.geschlafen, self.titel_da) = (ja(EIGENE[2]), ja(EIGENE[3]));
        // In älteren Ständen steht nur, wie oft. Der Abend, an dem gespeichert wurde, ist dann vorbei.
        let vorbei = self.abende - 1;
        for (was, wert) in paare("gehoert").iter_shared() {
            let paar = match wert.try_to::<VarArray>() {
                Ok(p) if p.len() == 2 => (crate::hilfe::zahl(&p.at(0)) as i32, crate::hilfe::zahl(&p.at(1)) as i32),
                _ => (vorbei, crate::hilfe::zahl(&wert) as i32),
            };
            self.gehoert.insert(was.to_string(), paar);
        }
        self.geschafft = worte("geschafft");
        self.welt = paare("welt");
        self.stoerungen_bei =
            paare("stoerungen_bei").iter_shared().map(|(was, x)| (was.to_string(), crate::hilfe::zahl(&x))).collect();
        // Nach dem Schlafen ist ein neuer Tag, sonst geht derselbe weiter.
        if !im_bett {
            self.heute = worte("heute");
            self.stoerungen_heute = worte("stoerungen_heute");
            self.gesagt_heute = paare("gesagt_heute")
                .iter_shared()
                .map(|(wer, zahl)| (wer.to_string(), crate::hilfe::zahl(&zahl) as usize))
                .collect();
        }
        if let Some(Ok(l)) = d.get("im_land").map(|w| w.try_to::<VarArray>())
            && l.len() == 3
        {
            self.im_land = Some(ImLand {
                weit: crate::hilfe::zahl(&l.at(0)),
                zeit: crate::hilfe::zahl(&l.at(1)),
                laeuft: l.at(2).booleanize(),
            });
        }
        self.punkt = d;
        true
    }

    /// Räumt einen Platz leer.
    #[func]
    pub fn loeschen(&mut self, stand: i32) {
        let wo = self.wo(stand);
        if !wo.is_empty() && FileAccess::file_exists(&wo) {
            DirAccess::remove_absolute(&wo);
        }
    }

    /// Räumt den Platz leer, der gerade läuft.
    #[func]
    pub fn vergessen(&mut self) {
        self.loeschen(self.stand);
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

fn zahl(d: &VarDictionary, name: &str) -> f32 {
    d.get(name).map_or(0.0, |w| crate::hilfe::zahl(&w))
}

fn wort(d: &VarDictionary, name: &str) -> GString {
    d.get(name).and_then(|w| w.try_to::<GString>().ok()).unwrap_or_default()
}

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
