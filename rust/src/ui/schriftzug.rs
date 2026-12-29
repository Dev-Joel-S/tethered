//! Der Titel aus einzelnen Buchstaben, jeder an seinem Faden. Gezeichnet wird er von werkzeuge/schriftzug.py.

use godot::classes::{FileAccess, Json, Node2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::faden::Faden;
use crate::hilfe::{lade_szene, zahl};

const HOCH: f32 = 33.0;
/// Dieser Buchstabe hält nicht.
const LOSE: usize = 4;

pub struct Schriftzug {
    /// Der Buchstabe, der später reißt, mit seinem Faden. None, wenn er schon liegt.
    pub lose: Option<(Gd<Sprite2D>, Gd<Faden>)>,
    /// So sieht er schief aus.
    pub schief: Rect2,
}

/// Setzt den Titel mittig ins Bild. `liegt`: Dort liegt der lose Buchstabe schon.
pub fn baue(titel: &Gd<Node2D>, oben: f32, farbe: Color, liegt: Option<Vector2>) -> Schriftzug {
    let blatt: Gd<Texture2D> = load("res://assets/grafik/titel.png");
    let text = FileAccess::get_file_as_string("res://assets/grafik/titel.json");
    let glyphen: Vec<Glyphe> =
        Json::parse_string(&text).to::<VarArray>().iter_shared().map(|g| Glyphe::lies(&g)).collect();
    let (schief, wort) = glyphen.split_last().expect("titel.json ist leer.");
    let letzter = &wort[wort.len() - 1];
    let links = (240.0 - (letzter.x + letzter.breite) / 2.0).round();
    let mut lose = None;
    for (i, g) in wort.iter().enumerate() {
        let unten = liegt.filter(|_| i == LOSE);
        let mut b = Sprite2D::new_alloc();
        b.set_centered(false);
        b.set_texture(&blatt);
        b.set_region_enabled(true);
        b.set_region_rect(if unten.is_some() { schief.teil() } else { g.teil() });
        b.set_self_modulate(farbe);
        b.set_position(unten.unwrap_or(Vector2::new(links + g.x, oben + g.oben)));
        titel.clone().add_child(&b);
        if unten.is_some() {
            continue;
        }
        let mut f = lade_szene("res://faden/faden.tscn").cast::<Faden>();
        {
            let mut faden = f.bind_mut();
            faden.set_laenge(160.0);
            faden.spannung = 0.35 + 0.08 * (i % 3) as f32;
            faden.verblassen_ab = 0.3;
            faden.riss = 0.7;
        }
        f.set_z_index(1);
        f.set_position(Vector2::new(g.haken + 0.5, 0.0));
        b.add_child(&f);
        if i == LOSE {
            lose = Some((b, f));
        }
    }
    Schriftzug { lose, schief: schief.teil() }
}

/// Wo ein Buchstabe im Schriftzug steht.
struct Glyphe {
    x: f32,
    breite: f32,
    oben: f32,
    /// Dort sitzt der Faden, von der linken Kante gemessen.
    haken: f32,
}

impl Glyphe {
    fn lies(roh: &Variant) -> Glyphe {
        let d: VarDictionary = roh.to();
        let z = |name: &str| zahl(&d.at(name));
        Glyphe { x: z("x"), breite: z("breite"), oben: z("oben"), haken: z("haken") }
    }

    fn teil(&self) -> Rect2 {
        Rect2::from_components(self.x, self.oben, self.breite, HOCH - self.oben)
    }
}
