//! Luft, die unter Wasser unter einer Zimmerdecke stehen geblieben ist. Darin kann er atmen.

use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Luftblase {
    /// Breite und Höhe. Die linke obere Ecke ist der Ort des Knotens, unten ist der Wasserspiegel.
    #[export]
    #[init(val = Vector2::new(80.0, 24.0))]
    pub groesse: Vector2,
    /// Nur hier (x, von der Ecke aus) sieht man den Spiegel, sonst ist ein Boden davor. Dann steht im ganzen Raum Luft.
    #[export]
    pub luke: Vector2,

    zeit: f32,
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Luftblase {
    fn ready(&mut self) {
        self.base_mut().add_to_group("luftblase");
    }

    fn process(&mut self, delta: f64) {
        self.zeit += delta as f32;
        self.base_mut().queue_redraw();
    }

    /// Die Luft ist heller als das Wasser, und der Spiegel wackelt.
    fn draw(&mut self) {
        let (g, zeit) = (self.groesse, self.zeit);
        let luft = Color::from_rgba(0.74, 0.88, 0.88, 0.3);
        let kante = Color::from_rgba(0.93, 0.98, 0.97, 0.85);
        let (mut x, bis) = if self.luke == Vector2::ZERO { (0.0, g.x) } else { (self.luke.x, self.luke.y) };
        if self.luke == Vector2::ZERO {
            self.base_mut().draw_rect(Rect2::new(Vector2::ZERO, g), luft);
        }
        while x < bis {
            let y = g.y + ((x * 0.11 + zeit * 1.9).sin() * 0.8).round();
            self.base_mut().draw_rect(Rect2::from_components(x, y, 4.0_f32.min(bis - x), 1.0), kante);
            x += 4.0;
        }
    }
}

/// Steht man mit den Füßen hier im Trockenen, obwohl ringsum Wasser ist?
pub fn trocken(knoten: &Gd<Node>, fuesse: Vector2) -> bool {
    let alle = knoten.get_tree().get_nodes_in_group("luftblase");
    alle.iter_shared().any(|l| {
        l.try_cast::<Luftblase>().is_ok_and(|l| {
            let r = l.bind().raum();
            r.contains_point(fuesse) && fuesse.y < r.end().y - 2.0
        })
    })
}

#[godot_api]
impl Luftblase {
    pub fn raum(&self) -> Rect2 {
        Rect2::new(self.base().get_global_position(), self.groesse)
    }

    /// Ist dieser Punkt in der Blase oder dicht darunter, dann die Höhe ihres Spiegels.
    pub fn spiegel(&self, ort: Vector2) -> Option<f32> {
        let hier = self.base().get_global_position();
        let weg = ort - hier;
        let drin = weg.x > 0.0 && weg.x < self.groesse.x && weg.y > 0.0 && weg.y < self.groesse.y + 52.0;
        drin.then_some(hier.y + self.groesse.y)
    }
}
