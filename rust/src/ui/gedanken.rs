//! Was ihm durch den Kopf geht. Kein Satz an den Spieler: Meistens bricht es ab, Silben fehlen, und nach ein paar
//! Sekunden ist es weg. Am Anfang denkt er noch in ganzen Sätzen. Die Texte stehen in daten/gedanken.json.

use godot::classes::{FileAccess, Font, INode2D, Json, Node2D};
use godot::prelude::*;

use crate::figuren::hauptperson::Zustand;
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{hin_zu, lerp, wurf, zahl, zufall};
use crate::spiel::bild::raste;
use crate::spiel::{dialog, spielstand};
use crate::ui::{SCHRIFTGROESSE, schrift, textbreite};

const DATEI: &str = "res://daten/gedanken.json";
/// Zwischen zwei Gedanken ist mindestens so lange Ruhe.
const RUHE: f32 = 9.0;
/// So nah muss er der Stelle kommen (x).
const NAH: f32 = 30.0;
/// So nah muss er jemandem kommen.
const SICHTWEITE: f32 = 190.0;
/// Und so kurz ist die Pause, wenn der nächste Gedanke zum vorigen gehört.
const LUFT: f32 = 1.6;
/// So lange bleibt ein Gedanke stehen, wenn alles da ist.
const HAELT: f32 = 2.4;
/// In dieser Zeit fallen die Buchstaben wieder weg.
const ZERFALL: f32 = 1.3;
const FARBE: Color = Color::from_rgb(0.93, 0.95, 0.95);
const SCHATTEN: Color = Color::from_rgb(0.03, 0.04, 0.06);
const RAND: f32 = 8.0;

/// Wo oder wobei ihm etwas durch den Kopf geht.
struct Stelle {
    x: Option<f32>,
    /// Wenn jemand aus dieser Gruppe in der Nähe zu sehen ist.
    bei: String,
    /// Kommt gleich nach dem vorigen Gedanken, egal wo er dann ist.
    folgt: bool,
    text: String,
    gedacht: bool,
    /// In der Stadt: vom wievielten Abend an, und bis zu welchem.
    abende: [i32; 2],
}

/// Ein Buchstabe, wann er kommt und geht, und wie deutlich er ist.
struct Zeichen {
    text: String,
    x: f32,
    kommt: f32,
    geht: f32,
    kraft: f32,
    tiefer: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gedanken {
    stellen: Vec<Stelle>,
    /// Wenn er lange dasteht, und wenn ihn etwas umgeworfen hat.
    beim_stehen: Vec<String>,
    nach_dem_sturz: Vec<String>,

    zeichen: Vec<Zeichen>,
    breit: f32,
    zeit: f32,
    ende: f32,
    #[init(val = 1.5)]
    ruhe: f32,
    steht: f32,
    lag: bool,
    ort: Vector2,
    /// Zu welcher Stelle der Gedanke gehört.
    stelle: Option<usize>,
    /// Der Gedanke, der gerade zu sehen ist. Leer heißt, keiner.
    #[var]
    pub jetzt: GString,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(val = OnReady::new(schrift))]
    schrift: OnReady<Gd<Font>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gedanken {
    fn ready(&mut self) {
        self.base_mut().set_z_index(60);
        self.base_mut().add_to_group("gedanken");
        let alle: VarDictionary = Json::parse_string(&FileAccess::get_file_as_string(DATEI)).to();
        let gebiet = self.gebiet.bind();
        let datei = gebiet.base().get_scene_file_path().get_file().get_basename();
        let orte: VarDictionary = alle.at("orte").to();
        let hier = orte.get(&gebiet.einstieg).or_else(|| orte.get(&datei));
        drop(gebiet);
        if let Some(liste) = hier {
            self.stellen = liste
                .to::<VarArray>()
                .iter_shared()
                .map(|s| {
                    let s: VarDictionary = s.to();
                    Stelle {
                        x: s.get("x").map(|x| zahl(&x)),
                        bei: s.get("bei").map(|b| b.to_string()).unwrap_or_default(),
                        folgt: s.contains_key("folgt"),
                        abende: [("ab", 0.0), ("bis", 9999.0)]
                            .map(|(k, sonst)| s.get(k).map_or(sonst, |w| zahl(&w)) as i32),
                        text: s.at("text").to_string(),
                        gedacht: false,
                    }
                })
                .collect();
        }
        let reihe = |name: &str| alle.at(name).to::<VarArray>().iter_shared().map(|t| t.to_string()).collect();
        self.beim_stehen = reihe("stehen");
        self.nach_dem_sturz = reihe("sturz");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.wandern(delta);
        if !self.zeichen.is_empty() {
            self.zeit += delta;
            // Spricht ihn jemand an, ist der Gedanke weg. Danach fällt er ihm wieder ein.
            let mut ton = self.base().get_modulate();
            if dialog::im_gespraech() || ton.a < 1.0 {
                ton.a = hin_zu(ton.a, 0.0, 4.0 * delta);
                self.base_mut().set_modulate(ton);
                if ton.a == 0.0 {
                    if let Some(i) = self.stelle.take() {
                        self.stellen[i].gedacht = false;
                    }
                    self.ende = 0.0;
                }
            }
            if self.zeit > self.ende {
                self.zeichen.clear();
                self.jetzt = GString::new();
                let folgt = self.stellen.iter().any(|s| s.folgt && !s.gedacht && self.dran(s, Vector2::ZERO));
                self.ruhe = if folgt { LUFT } else { RUHE };
            }
            self.base_mut().queue_redraw();
            return;
        }
        self.ruhe = (self.ruhe - delta).max(0.0);
        let (ort, zustand, steuerbar, still) = {
            let gebiet = self.gebiet.bind();
            let er = gebiet.hauptperson.bind();
            let still = gebiet.hauptperson.get_velocity().length() < 4.0;
            (gebiet.hauptperson.get_global_position(), er.zustand, er.steuerbar, still)
        };
        let lag = zustand == Zustand::Gestossen;
        let kam_hoch = self.lag && !lag;
        self.lag = lag;
        if zustand != Zustand::Frei || !steuerbar || dialog::im_gespraech() {
            self.steht = 0.0;
            return;
        }
        self.steht = if still { self.steht + delta } else { 0.0 };
        if self.gebiet.bind().spannung > 0.3 {
            return;
        }
        if kam_hoch && self.ruhe < RUHE - 3.0 && wurf() < 0.6 {
            let texte = self.nach_dem_sturz.clone();
            self.irgendeiner(&texte);
            return;
        }
        if self.ruhe > 0.0 {
            return;
        }
        if let Some(i) = self.stellen.iter().position(|s| !s.gedacht && self.dran(s, ort)) {
            self.stellen[i].gedacht = true;
            let text = GString::from(&self.stellen[i].text);
            self.denke(text);
            self.stelle = Some(i);
        } else if self.steht > 13.0 && spielstand::frei() {
            self.steht = -20.0;
            let texte = self.beim_stehen.clone();
            self.irgendeiner(&texte);
        }
    }

    fn draw(&mut self) {
        let schrift = self.schrift.clone();
        let zeit = self.zeit;
        let zeichen = std::mem::take(&mut self.zeichen);
        for z in &zeichen {
            let da = ((zeit - z.kommt) / 0.12).clamp(0.0, 1.0) * (1.0 - ((zeit - z.geht) / 0.35).clamp(0.0, 1.0));
            if da <= 0.0 {
                continue;
            }
            // Was geht, sinkt dabei ein wenig.
            let weg = ((zeit - z.geht) / 0.35).clamp(0.0, 1.0) * 2.0;
            let ort = raste(Vector2::new(z.x, z.tiefer + weg));
            let rund =
                [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (1.0, 1.0)].map(|(x, y)| (Vector2::new(x, y), SCHATTEN, 0.3));
            let selbst = [(Vector2::new(0.0, 1.0), SCHATTEN, 0.7), (Vector2::ZERO, FARBE, 1.0)];
            for (versatz, farbe, kraft) in rund.into_iter().chain(selbst) {
                self.base_mut()
                    .draw_string_ex(&schrift, ort + versatz, &z.text)
                    .font_size(SCHRIFTGROESSE)
                    .modulate(Color { a: da * z.kraft * kraft, ..farbe })
                    .done();
            }
        }
        self.zeichen = zeichen;
    }
}

#[godot_api]
impl Gedanken {
    /// Ein Gedanke kommt stockend, Wort für Wort. Bei „…“ hängt er. Seit dem Riss sind manche Buchstaben kaum zu lesen.
    #[func]
    pub fn denke(&mut self, text: GString) {
        let zerrissen = spielstand::frei();
        self.stelle = None;
        self.zeichen.clear();
        self.jetzt = text.clone();
        let mut bisher = String::new();
        let mut kommt = 0.0;
        for c in text.to_string().chars() {
            let x = textbreite(&self.schrift, &bisher, SCHRIFTGROESSE);
            bisher.push(c);
            kommt += match c {
                ' ' => zufall(0.12, 0.38),
                '…' => 0.55,
                '.' => 0.3,
                _ => 0.045,
            };
            if c == ' ' {
                continue;
            }
            let kraft = if zerrissen && c != '…' && wurf() < 0.2 { zufall(0.12, 0.45) } else { 0.92 };
            let tiefer = if zerrissen && wurf() < 0.16 { 1.0 } else { 0.0 };
            self.zeichen.push(Zeichen { text: c.into(), x, kommt, geht: 0.0, kraft, tiefer });
        }
        self.breit = textbreite(&self.schrift, &bisher, SCHRIFTGROESSE);
        for z in &mut self.zeichen {
            z.geht = kommt + HAELT + wurf() * ZERFALL;
        }
        self.zeit = 0.0;
        self.ende = kommt + HAELT + ZERFALL + 0.4;
        self.ort = self.soll();
        let ort = self.ort;
        let mut ich = self.base_mut();
        ich.set_modulate(Color::WHITE);
        ich.set_global_position(ort);
        ich.reset_physics_interpolation();
        ich.queue_redraw();
    }

    fn dran(&self, s: &Stelle, ort: Vector2) -> bool {
        let abend = spielstand::spielstand().bind().abende;
        if abend < s.abende[0] || abend > s.abende[1] {
            return false;
        }
        if s.folgt {
            let i = self.stellen.iter().position(|t| std::ptr::eq(t, s)).unwrap_or(0);
            return i > 0 && self.stellen[i - 1].gedacht;
        }
        if let Some(x) = s.x {
            return (x - ort.x).abs() < NAH;
        }
        self.base().get_tree().get_nodes_in_group(&s.bei).iter_shared().any(|n| {
            n.try_cast::<Node2D>()
                .is_ok_and(|n| n.is_visible_in_tree() && (n.get_global_position() - ort).length() < SICHTWEITE)
        })
    }

    fn irgendeiner(&mut self, texte: &[String]) {
        if !texte.is_empty() {
            let i = (wurf() * texte.len() as f32) as usize;
            self.denke(GString::from(&texte[i.min(texte.len() - 1)]));
        }
    }

    /// Hinter ihm, neben dem Kopf, und immer ganz im Bild.
    fn soll(&self) -> Vector2 {
        let gebiet = self.gebiet.bind();
        let er = gebiet.hauptperson.get_global_position();
        let blick = gebiet.hauptperson.bind().blick;
        let x = if blick > 0.0 { er.x - self.breit - 12.0 } else { er.x + 12.0 };
        let halb = 240.0 / gebiet.kamera.get_zoom().x;
        let mitte = gebiet.kamera.get_screen_center_position().x;
        let links = mitte - halb + RAND;
        Vector2::new(x.clamp(links, (mitte + halb - RAND - self.breit).max(links)), er.y - 40.0)
    }

    /// Der Gedanke bleibt nicht genau bei ihm, er hinkt etwas nach.
    fn wandern(&mut self, delta: f32) {
        if self.zeichen.is_empty() {
            return;
        }
        let soll = self.soll();
        self.ort = Vector2::new(
            lerp(self.ort.x, soll.x, 1.0 - (-5.0 * delta).exp()),
            lerp(self.ort.y, soll.y, 1.0 - (-3.0 * delta).exp()),
        );
        let ort = self.ort;
        self.base_mut().set_global_position(ort);
    }
}

/// Lässt ihn das jetzt denken.
pub fn denke(knoten: &Gd<Node>, text: &GString) {
    if let Some(g) = knoten.get_tree().get_first_node_in_group("gedanken").and_then(|g| g.try_cast::<Gedanken>().ok()) {
        g.clone().bind_mut().denke(text.clone());
    }
}
