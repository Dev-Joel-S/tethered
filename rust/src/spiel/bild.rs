//! Zeichnet das Bild feiner, als das Pixelraster ist. Das Spiel rechnet überall mit 480x270, und Figuren und Häuser
//! behalten ihre großen Pixel. Bewegen können sie sich aber in kleineren Schritten. Deshalb laufen Kamera, Ebenen und
//! Figuren weich, statt jede für sich von Pixel zu Pixel zu springen.

use std::sync::atomic::{AtomicI32, Ordering};

use godot::classes::node::ProcessMode;
use godot::classes::{DisplayServer, INode, Node, RenderingServer};
use godot::prelude::*;

const GRUND: Vector2i = Vector2i::new(480, 270);
/// Feiner als so wird es nicht. Das reicht für weiche Bewegung, auch wenn der Bildschirm noch mehr könnte.
const FEINSTENS: i32 = 6;

static FEINHEIT: AtomicI32 = AtomicI32::new(1);

/// So viele Bildpunkte hat ein Spielpixel gerade, waagerecht wie senkrecht.
pub fn feinheit() -> i32 {
    FEINHEIT.load(Ordering::Relaxed)
}

/// Rundet auf die Punkte, die das Bild wirklich hat. Für alles, was mitwandern und trotzdem scharf bleiben soll.
pub fn raste(ort: Vector2) -> Vector2 {
    let f = feinheit() as f32;
    (ort * f).round() / f
}

/// Autoload "Bild".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct BildKnoten {
    base: Base<Node>,
}

#[godot_api]
impl INode for BildKnoten {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        FEINHEIT.store(teiler(), Ordering::Relaxed);
    }

    /// Godot setzt die Fläche bei jeder Fensteränderung zurück, deshalb wird sie laufend gesetzt.
    /// Ohne Änderung kostet das nichts.
    fn process(&mut self, _delta: f64) {
        let f = teiler();
        FEINHEIT.store(f, Ordering::Relaxed);
        let Some(fenster) = self.base().get_window() else {
            return;
        };
        let flaeche = fenster.get_viewport_rid();
        let groesser = Transform2D::from_angle_scale_skew_origin(0.0, Vector2::splat(f as f32), 0.0, Vector2::ZERO);
        let mut server = RenderingServer::singleton();
        server.viewport_set_size(flaeche, GRUND.x * f, GRUND.y * f);
        server.viewport_set_global_canvas_transform(flaeche, groesser);
    }
}

#[godot_api]
impl BildKnoten {
    #[func]
    fn feinheit(&self) -> i32 {
        feinheit()
    }
}

/// Der größte Teiler der Vergrößerung bis sechs, sonst die Vergrößerung selbst. So bleibt sie ganzzahlig: Bis
/// 2880x1620 ist das Bild so fein wie der Bildschirm, bei 3840x2160 halb so fein.
fn teiler() -> i32 {
    let fenster = DisplayServer::singleton().window_get_size();
    let stufe = (fenster.x / GRUND.x).min(fenster.y / GRUND.y).max(1);
    (2..=FEINSTENS).rev().find(|t| stufe % t == 0).unwrap_or(stufe)
}
