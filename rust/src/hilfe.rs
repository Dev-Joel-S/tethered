//! Kleine Helfer, die überall gebraucht werden.

use godot::classes::tween::TweenProcessMode;
use godot::classes::{
    Node, Object, PackedScene, PhysicsRayQueryParameters2D, ProjectSettings, ResourceLoader, World2D,
};
use godot::obj::Inherits;
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;

// ------------------------------------------------------------ Rechnen

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Weicher Übergang von 0 bei `a` zu 1 bei `b`.
pub fn sanft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Geht höchstens `schritt` von `a` in Richtung `b`.
pub fn hin_zu(a: f32, b: f32, schritt: f32) -> f32 {
    if (b - a).abs() <= schritt { b } else { a + (b - a).signum() * schritt }
}

/// Vorzeichen, das bei 0 auch 0 ist.
pub fn vorzeichen(x: f32) -> f32 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

pub fn mit_alpha(farbe: Color, alpha: f32) -> Color {
    Color { a: alpha, ..farbe }
}

// ------------------------------------------------------------ Zufall (Godots Zufall, damit --saat wirkt)

/// Zwischen 0 und 1.
pub fn wurf() -> f32 {
    godot::global::randf() as f32
}

pub fn zufall(von: f32, bis: f32) -> f32 {
    godot::global::randf_range(von as f64, bis as f64) as f32
}

/// 0 bis `anzahl` - 1.
pub fn zufallszahl(anzahl: usize) -> usize {
    (godot::global::randi() as usize) % anzahl.max(1)
}

// ------------------------------------------------------------ Welt

pub struct Treffer {
    pub ort: Vector2,
    pub normale: Vector2,
    pub was: Option<Gd<Object>>,
}

/// Erster fester Körper zwischen zwei Punkten (Weltkoordinaten).
pub fn strahl(
    welt: Option<Gd<World2D>>,
    von: Vector2,
    nach: Vector2,
    maske: u32,
    ohne: Option<Rid>,
) -> Option<Treffer> {
    let mut raum = welt?.get_direct_space_state()?;
    let mut frage = PhysicsRayQueryParameters2D::create(von, nach)?;
    frage.set_collision_mask(maske);
    if let Some(rid) = ohne {
        frage.set_exclude(&array![rid]);
    }
    let treffer = raum.intersect_ray(&frage);
    if treffer.is_empty() {
        return None;
    }
    Some(Treffer {
        ort: treffer.at("position").to(),
        normale: treffer.at("normal").to(),
        was: treffer.at("collider").try_to().ok(),
    })
}

/// Höhe des Bodens unter einem Punkt.
pub fn boden_unter(welt: Option<Gd<World2D>>, von: Vector2, tiefe: f32) -> Option<f32> {
    strahl(welt, von, von + Vector2::new(0.0, tiefe), 1, None).map(|t| t.ort.y)
}

pub fn schwerkraft() -> f32 {
    ProjectSettings::singleton().get_setting("physics/2d/default_gravity").try_to::<f64>().unwrap_or(620.0) as f32
}

/// Der Knoten, falls es ihn noch gibt.
pub fn lebt<T: Inherits<Node>>(knoten: &Option<Gd<T>>) -> Option<Gd<T>> {
    knoten.as_ref().filter(|k| k.is_instance_valid()).cloned()
}

pub fn finde_hauptperson(knoten: &Gd<Node>) -> Option<Gd<Hauptperson>> {
    knoten.get_tree().get_first_node_in_group("hauptperson")?.try_cast().ok()
}

pub fn lade_szene(pfad: &str) -> Gd<Node> {
    let szene: Gd<PackedScene> = load(pfad);
    szene.instantiate().unwrap_or_else(|| panic!("Szene lässt sich nicht laden: {pfad}"))
}

pub fn gibt_es(pfad: &str) -> bool {
    ResourceLoader::singleton().exists(pfad)
}

/// Zahl aus JSON, egal ob ganz oder mit Komma.
pub fn zahl(wert: &Variant) -> f32 {
    wert.try_to::<f64>().map(|x| x as f32).unwrap_or_else(|_| wert.try_to::<i64>().unwrap_or(0) as f32)
}

// ------------------------------------------------------------ Abläufe über mehrere Sekunden

/// Der Knoten ist verschwunden, während gewartet wurde. Der Ablauf endet dann still.
pub struct Weg;

/// Wartet Spielzeit.
pub async fn warte<T: Inherits<Node>>(knoten: &Gd<T>, sekunden: f64) -> Result<(), Weg> {
    if !knoten.is_instance_valid() {
        return Err(Weg);
    }
    let fertig = {
        let mut tween = knoten.clone().upcast::<Node>().create_tween();
        tween.tween_interval(sekunden);
        tween.signals().finished().to_fallible_future()
    };
    fertig.await.map_err(|_| Weg)?;
    noch_da(knoten)
}

/// Blendet eine Eigenschaft auf einen neuen Wert und wartet, bis sie dort ist.
pub async fn blende<T: Inherits<Node>, Z: Inherits<Object>>(
    knoten: &Gd<T>,
    ziel: &Gd<Z>,
    eigenschaft: &str,
    wert: Variant,
    dauer: f64,
) -> Result<(), Weg> {
    if !knoten.is_instance_valid() || !ziel.is_instance_valid() {
        return Err(Weg);
    }
    let fertig = {
        let mut tween = knoten.clone().upcast::<Node>().create_tween();
        // Im selben Takt wie alles andere, sonst ruckelt es beim Zeichnen.
        tween.set_process_mode(TweenProcessMode::PHYSICS);
        tween.tween_property(&ziel.clone().upcast::<Object>(), eigenschaft, &wert, dauer);
        tween.signals().finished().to_fallible_future()
    };
    fertig.await.map_err(|_| Weg)?;
    noch_da(knoten)
}

pub fn noch_da<T: Inherits<Node>>(knoten: &Gd<T>) -> Result<(), Weg> {
    if knoten.is_instance_valid() { Ok(()) } else { Err(Weg) }
}
