//! Baut aus einem Figurenblatt (PNG + JSON) fertige SpriteFrames.
//! Zum Austauschen reicht es, PNG und JSON in assets/grafik/figuren/ zu ersetzen.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use godot::classes::{AtlasTexture, FileAccess, Json, SpriteFrames, Texture2D};
use godot::prelude::*;

use crate::hilfe::{gibt_es, zahl};

const ORDNER: &str = "res://assets/grafik/figuren/";

thread_local! {
    static SPEICHER: RefCell<HashMap<String, Rc<Blatt>>> = RefCell::new(HashMap::new());
}

pub struct Blatt {
    pub bilder: Gd<SpriteFrames>,
    pub versatz: Vector2,
    pub erste: String,
    bewegungen: HashMap<String, Bewegung>,
}

struct Bewegung {
    schleife: bool,
    kopf: Vec<Vector2>,
    hand: Vec<Vector2>,
    /// Bilder, in denen ein Fuß aufsetzt.
    schritte: Vec<i32>,
}

#[derive(Clone, Copy)]
pub enum Stelle {
    Kopf,
    Hand,
}

impl Blatt {
    /// Jedes Blatt wird nur einmal gelesen.
    pub fn lade(name: &str) -> Option<Rc<Blatt>> {
        if let Some(da) = SPEICHER.with_borrow(|s| s.get(name).cloned()) {
            return Some(da);
        }
        if name.is_empty() || !gibt_es(&format!("{ORDNER}{name}.png")) {
            return None;
        }
        let neu = Rc::new(Blatt::lies(name));
        SPEICHER.with_borrow_mut(|s| s.insert(name.to_string(), neu.clone()));
        Some(neu)
    }

    /// Beim Beenden: alle Bilder loslassen.
    pub fn vergessen() {
        SPEICHER.with_borrow_mut(HashMap::clear);
    }

    fn lies(name: &str) -> Blatt {
        let textur: Gd<Texture2D> = load(&format!("{ORDNER}{name}.png"));
        let text = FileAccess::get_file_as_string(&format!("{ORDNER}{name}.json"));
        let daten: VarDictionary = Json::parse_string(&text).to();
        let breite = zahl(&daten.at("breite"));
        let hoehe = zahl(&daten.at("hoehe"));
        let fuss = zahl(&daten.at("fuss"));

        let mut bilder = SpriteFrames::new_gd();
        bilder.remove_animation("default");
        let mut bewegungen = HashMap::new();
        let mut erste = String::new();
        for (bewegung, d) in daten.at("bewegungen").to::<VarDictionary>().iter_shared() {
            let bewegung = bewegung.to::<String>();
            let d: VarDictionary = d.to();
            let schleife = d.at("schleife").booleanize();
            bilder.add_animation(&bewegung);
            bilder.set_animation_speed(&bewegung, zahl(&d.at("fps")) as f64);
            bilder.set_animation_loop(&bewegung, schleife);
            for i in 0..zahl(&d.at("bilder")) as usize {
                let mut teil = AtlasTexture::new_gd();
                teil.set_atlas(&textur);
                let ecke = Vector2::new(i as f32 * breite, zahl(&d.at("zeile")) * hoehe);
                teil.set_region(Rect2::new(ecke, Vector2::new(breite, hoehe)));
                bilder.add_frame(&bewegung, &teil);
            }
            if erste.is_empty() {
                erste = bewegung.clone();
            }
            let schritte = d.get("schritte").map(|s| s.to::<VarArray>()).unwrap_or_default();
            let punkte = Bewegung {
                schleife,
                kopf: liste(&d.at("kopf")),
                hand: liste(&d.at("hand")),
                schritte: schritte.iter_shared().map(|n| zahl(&n) as i32).collect(),
            };
            bewegungen.insert(bewegung, punkte);
        }
        Blatt { bilder, versatz: Vector2::new(-breite / 2.0, fuss - hoehe), erste, bewegungen }
    }

    /// Scheitel oder Hand im gegebenen Bild, relativ zu den Füßen.
    pub fn punkt(&self, stelle: Stelle, bewegung: &str, bild: i32, gespiegelt: bool) -> Vector2 {
        let Some(b) = self.bewegungen.get(bewegung) else {
            return Vector2::ZERO;
        };
        let liste = match stelle {
            Stelle::Kopf => &b.kopf,
            Stelle::Hand => &b.hand,
        };
        let p = liste[(bild.max(0) as usize).min(liste.len() - 1)];
        if gespiegelt { Vector2::new(-p.x, p.y) } else { p }
    }

    /// Welcher Fuß in diesem Bild aufsetzt, falls gerade einer aufsetzt.
    pub fn schritt(&self, bewegung: &str, bild: i32) -> Option<usize> {
        self.bewegungen.get(bewegung)?.schritte.iter().position(|&s| s == bild)
    }

    pub fn hat(&self, bewegung: &str) -> bool {
        self.bewegungen.contains_key(bewegung)
    }

    pub fn schleife(&self, bewegung: &str) -> bool {
        self.bewegungen.get(bewegung).is_some_and(|b| b.schleife)
    }
}

fn liste(roh: &Variant) -> Vec<Vector2> {
    roh.to::<VarArray>()
        .iter_shared()
        .map(|p| {
            let p: VarArray = p.to();
            Vector2::new(zahl(&p.at(0)), zahl(&p.at(1)))
        })
        .collect()
}
