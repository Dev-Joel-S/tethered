//! Das Buch auf dem Hocker in seinem Zimmer. E schlägt es auf, links und rechts blättern, E oder runter schlägt es wieder zu. Es sind alles
//! wirkliche Texte, aber die Tinte ist an vielen Stellen verwischt, und wer sie geschrieben hat, steht nicht dabei. Die
//! Seite, die er zuletzt gelesen hat, träumt er. Am nächsten Abend steckt das Lesezeichen wieder ganz vorn.

use godot::classes::{CanvasLayer, INode2D, Input, Json, Node2D, Sprite2D};
use godot::prelude::*;

use super::ALLE;
use super::tafel::{Tafel, Vorrat, weiss};
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::daheim::Daheim;
use crate::hilfe::{self, hin_zu, lebt, sanft};
use crate::spiel::{klang, spielstand};
use crate::ui::{SCHRIFTGROESSE, gedanken, schrift, textbreite};

const GREIFWEITE: f32 = 8.0;
/// So breit ist eine Zeile auf der rechten Seite.
const BREIT: f32 = 146.0;
const ZEILE: f32 = 13.0;

struct Seite {
    name: String,
    /// Fertig umbrochen. Ein Wort ist Text oder nur noch ein Fleck.
    zeilen: Vec<Vec<(f32, String)>>,
}

fn umbrechen(text: &str) -> Vec<Vec<(f32, String)>> {
    let schrift = schrift();
    let luecke = textbreite(&schrift, "a a", SCHRIFTGROESSE) - textbreite(&schrift, "aa", SCHRIFTGROESSE);
    let mut zeilen = Vec::new();
    for absatz in text.split('|') {
        let (mut zeile, mut x) = (Vec::new(), 0.0);
        for wort in absatz.split_whitespace() {
            let breit = textbreite(&schrift, &wort.replace('~', "n"), SCHRIFTGROESSE);
            if x + breit > BREIT && x > 0.0 {
                zeilen.push(std::mem::take(&mut zeile));
                x = 0.0;
            }
            zeile.push((x, wort.to_string()));
            x += breit + luecke;
        }
        zeilen.push(zeile);
        zeilen.push(Vec::new());
    }
    zeilen
}

fn lade() -> Vec<Seite> {
    let roh = godot::classes::FileAccess::get_file_as_string("res://daten/buch.json");
    let alles: VarDictionary = Json::parse_string(&roh).to();
    let seiten: VarArray = alles.at("seiten").to();
    seiten
        .iter_shared()
        .map(|s| {
            let s: VarDictionary = s.to();
            Seite { name: s.at("name").to_string(), zeilen: umbrechen(&s.at("text").to_string()) }
        })
        .collect()
}

/// Was man sieht, solange es offen ist.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Aufgeschlagen {
    seiten: Vec<Seite>,
    #[var]
    pub seite: i32,
    /// Die umgeblättert wird: von welcher Seite, in welche Richtung und wie weit.
    blatt: Option<(i32, f32, f32)>,
    da: f32,
    zu: bool,
    vorrat: Vorrat,
    zeit: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Aufgeschlagen {
    fn ready(&mut self) {
        self.seiten = lade();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.da = hin_zu(self.da, !self.zu as i32 as f32, delta / 0.45);
        if self.zu && self.da == 0.0 {
            self.signals().zugeschlagen().emit();
            return;
        }
        if let Some((_, _, wie)) = &mut self.blatt {
            *wie += delta / 0.42;
            if *wie >= 1.0 {
                self.blatt = None;
            }
        }
        if self.zeit > 0.3 && !self.zu && self.blatt.is_none() {
            let i = Input::singleton();
            let hin = i.is_action_just_pressed("rechts") as i32 - i.is_action_just_pressed("links") as i32;
            let neu = (self.seite + hin).clamp(0, self.seiten.len() as i32 - 1);
            if neu != self.seite {
                self.blatt = Some((self.seite, hin as f32, 0.0));
                self.seite = neu;
                klang::spiele("blaettern", -15.0, 1.0, 0.08);
            } else if ["hochziehen", "ducken", "springen"].iter().any(|t| i.is_action_just_pressed(*t)) {
                self.zu = true;
                klang::spiele("schritt_holz", -20.0, 0.7, 0.05);
            }
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let auf = sanft(0.0, 1.0, self.da);
        let mut vorrat = std::mem::take(&mut self.vorrat);
        let mut t = Tafel { auf: self.to_gd().upcast(), vorrat: &mut vorrat };
        t.kasten(0.0, 0.0, 480.0, 270.0, Color::from_rgba(0.03, 0.03, 0.05, auf));
        t.bild("buch", Vector2::ZERO, weiss(auf));
        // Das Lesezeichen hängt unten heraus.
        t.bild("lesezeichen", Vector2::new(386.0, 213.0 + 40.0 * (1.0 - auf)), weiss(auf));
        let wie = self.blatt.map_or(1.0, |b| b.2);
        if let Some((alt, _, _)) = self.blatt
            && wie < 0.5
        {
            self.seite_malen(&mut t, alt, auf * (1.0 - 2.0 * wie));
        } else {
            self.seite_malen(&mut t, self.seite, auf * if self.blatt.is_some() { 2.0 * wie - 1.0 } else { 1.0 });
        }
        if let Some((_, hin, wie)) = self.blatt {
            // Das Blatt kippt über die Mitte.
            let x = 240.0 + 166.0 * (wie * std::f32::consts::PI).cos() * hin;
            let (von, bis) = (x.min(240.0), x.max(240.0));
            let grau = 0.8 + 0.12 * (wie * std::f32::consts::PI).sin();
            t.kasten(von, 31.0, bis - von, 204.0, Color::from_rgb(grau, grau * 0.95, grau * 0.82));
            t.kasten(x - 1.0, 31.0, 2.0, 204.0, Color::from_rgb(0.55, 0.49, 0.39));
        }
        self.vorrat = vorrat;
    }
}

#[godot_api]
impl Aufgeschlagen {
    #[signal]
    pub fn zugeschlagen();

    #[func]
    fn name(&self) -> GString {
        self.seiten.get(self.seite as usize).map_or(GString::new(), |s| s.name.as_str().into())
    }

    fn seite_malen(&self, t: &mut Tafel, welche: i32, a: f32) {
        let Some(seite) = self.seiten.get(welche as usize) else {
            return;
        };
        t.bild(&format!("seite_{}", seite.name), Vector2::new(88.0, 72.0), weiss(a));
        let tinte = Color::from_rgba(0.2, 0.17, 0.16, a);
        let hoch = seite.zeilen.len() as f32 * ZEILE;
        let mut y = (138.0 - hoch / 2.0).max(50.0);
        let mut zufall = welche as u32 * 77 + 13;
        for zeile in &seite.zeilen {
            for (x, wort) in zeile {
                let ort = Vector2::new(253.0 + x, y);
                if !wort.starts_with('~') {
                    t.text(ort, wort, tinte);
                    continue;
                }
                // Da war mal was. Jetzt ist es ein Fleck.
                let breit = wort.chars().count() as f32 * 4.6;
                for i in 0..(breit * 1.6) as i32 {
                    zufall = zufall.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    let (dx, dy) = ((zufall >> 16) as f32 % breit, (zufall >> 8 & 15) as f32 / 15.0 * 6.0);
                    let b = 1.0 + (i % 3) as f32;
                    t.kasten(ort.x + dx, ort.y - 6.0 + dy, b, 1.0, Color::from_rgba(0.35, 0.31, 0.29, 0.34 * a));
                }
            }
            y += if zeile.is_empty() { ZEILE * 0.6 } else { ZEILE };
        }
    }
}

/// Wie es auf dem Hocker liegt.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Buch {
    ebene: Option<Gd<CanvasLayer>>,
    #[var]
    pub offen: Option<Gd<Aufgeschlagen>>,
    #[init(node = "..")]
    daheim: OnReady<Gd<Daheim>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl godot::classes::ISprite2D for Buch {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("buch");
        // Vor der Decke auf dem Stuhl daneben, sonst hätte er gleich beides in der Hand.
        self.base_mut().set_physics_process_priority(-5);
    }

    fn physics_process(&mut self, _delta: f64) {
        let sicht = self.daheim.bind().sicht();
        self.base_mut().set_self_modulate(weiss(sicht));
        if lebt(&self.offen).is_some() || sicht < 1.0 || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar
                && !er.haende_voll
                && !er.auswahl_offen
                && er.zustand == Zustand::Frei
                && self.hauptperson.is_on_floor()
        };
        if kann && weg.x.abs() < GREIFWEITE && weg.y.abs() < 40.0 {
            self.aufschlagen();
        }
    }
}

#[godot_api]
impl Buch {
    fn aufschlagen(&mut self) {
        let mut er = self.hauptperson.clone();
        er.bind_mut().fuehren();
        let mut koerper = er.bind().koerper.clone();
        koerper.stop();
        koerper.set_animation("hinsetzen");
        koerper.set_frame(0);
        let mut ebene = CanvasLayer::new_alloc();
        ebene.set_layer(50);
        let offen = Aufgeschlagen::new_alloc();
        offen.signals().zugeschlagen().connect_other(&*self, Self::zugeschlagen);
        ebene.add_child(&offen);
        self.base_mut().add_child(&ebene);
        self.ebene = Some(ebene);
        self.offen = Some(offen);
        klang::spiele("blaettern", -14.0, 0.85, 0.0);
    }

    fn zugeschlagen(&mut self) {
        let name = self.offen.take().map(|o| o.bind().name().to_string()).unwrap_or_default();
        if let Some(mut ebene) = self.ebene.take() {
            ebene.queue_free();
        }
        self.hauptperson.bind_mut().freigeben();
        let (getraeumt, erstes) = {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            if ALLE.contains(&name.as_str()) {
                stand.welt.set("gelesen", name.as_str());
            } else {
                stand.welt.remove("gelesen");
            }
            let erstes = !stand.welt.contains_key("buch");
            stand.welt.set("buch", true);
            (stand.welt.contains_key(format!("getraeumt/{name}")), erstes)
        };
        let was = if getraeumt && !spielstand::war_heute("buch_kennt") {
            spielstand::heute("buch_kennt");
            "da war ich … heut nacht"
        } else if erstes {
            "meins. mit Bleistift drin … von mir"
        } else {
            return;
        };
        gedanken::denke(&self.to_gd().upcast(), &was.into());
    }
}
