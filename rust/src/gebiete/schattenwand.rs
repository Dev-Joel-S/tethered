//! Eine Wand im Lampenlicht. Der Held wirft darauf einen Schatten. Es gehen auch Schatten vorbei, zu denen
//! niemand gehört.

use godot::classes::{CanvasItem, Texture2D};
use godot::prelude::*;

use crate::figuren::abbild::Abbild;
use crate::figuren::blatt::Blatt;
use crate::figuren::held::Held;
use crate::hilfe::{self, hin_zu, lerp};
use crate::spiel::klang;

/// Wer vorbeigeht, und was er trägt.
const ZUG: [(&str, &str, f32); 3] = [
    ("passant", "res://assets/grafik/verfall/stuhl.png", 0.0),
    ("frau_korb", "res://assets/grafik/verfall/korb.png", 58.0),
    ("mann_koffer", "res://assets/grafik/verfall/speichenrad.png", 121.0),
];
const GEHT: f32 = 47.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schattenwand {
    #[export]
    pub wand: Rect2,
    /// Wo die Lampen hängen (x), von hier aus.
    #[export]
    pub lampen: PackedFloat32Array,
    #[export]
    #[init(val = 135.0)]
    pub reichweite: f32,
    /// Ist der Held hier (x), gehen die anderen los.
    #[export]
    pub ab: f32,

    /// Wie weit der Erste schon ist. Unter 0 sind sie noch nicht losgegangen.
    #[var]
    #[init(val = -1.0)]
    pub zug: f32,
    schritt: f32,
    #[init(val = OnReady::manual())]
    held: OnReady<Gd<Held>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schattenwand {
    fn ready(&mut self) {
        let held = hilfe::finde_held(&self.to_gd().upcast()).expect("Der Held fehlt im Gebiet.");
        self.held.init(held);
        self.base_mut().set_physics_process_priority(30);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let held = self.held.get_global_position() - self.base().get_global_position();
        let laenge = self.wand.size.x + 260.0;
        if self.zug < 0.0 {
            if held.x > self.ab && self.wand.grow(12.0).contains_point(held) {
                self.zug = 0.0;
            }
        } else if self.zug < laenge {
            self.zug = hin_zu(self.zug, laenge, GEHT * delta);
            self.schritt -= delta;
            if self.schritt <= 0.0 {
                self.schritt = 0.23;
                klang::spiele("schritt_stein", -31.0, 0.62, 0.12);
            }
        }
        let nah = held.x > self.wand.position.x - 300.0 && held.x < self.wand.end().x + 300.0;
        if nah {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let hier = self.base().get_global_position();
        let wand = self.wand;
        let mut auf: Gd<CanvasItem> = self.to_gd().upcast();
        let koerper = self.held.bind().koerper.clone();
        if let Some(a) = Abbild::von(&koerper)
            && wand.grow(4.0).contains_point(a.fuss - hier)
        {
            // Je weiter weg von der Lampe, desto länger und blasser.
            let x = a.fuss.x - hier.x;
            let (lampe, hell) = self.licht(x);
            let fern = 1.0 - hell;
            let ort = Vector2::new(lampe + (x - lampe) * 1.35, wand.end().y);
            a.zeichne(&mut auf, ort, lerp(1.2, 1.55, fern), wand, schwarz(0.5 * hell));
        }
        if self.zug < 0.0 {
            return;
        }
        for (name, traegt, abstand) in ZUG {
            let x = wand.position.x - 20.0 + self.zug - abstand;
            let (_, hell) = self.licht(x);
            let Some(blatt) = Blatt::lade(name) else {
                continue;
            };
            let nr = ((self.zug + abstand) / GEHT * 13.5) as i32;
            let Some(a) = Abbild::aus(&blatt.bilder, "laufen", nr, blatt.versatz.y) else {
                continue;
            };
            let farbe = schwarz(0.55 * hell);
            a.zeichne(&mut auf, Vector2::new(x, wand.end().y), 1.25, wand, farbe);
            let last: Gd<Texture2D> = load(traegt);
            let gross = last.get_size();
            let kopf = 40.0 + [0.0, 0.0, 1.0, 1.0, 1.0, 0.0][(nr % 6) as usize];
            let ecke = Vector2::new((x - gross.x / 2.0).round(), wand.end().y - kopf - gross.y);
            // Was oben oder an der Seite über die Wand ragt, fällt weg.
            if let Some(da) = Rect2::new(ecke, gross).intersect(wand) {
                let von = Rect2::new(da.position - ecke, da.size);
                auf.draw_texture_rect_region_ex(&last, da, von).modulate(farbe).done();
            }
        }
    }
}

impl Schattenwand {
    /// Die nächste Lampe, und wie hell es an dieser Stelle ist.
    fn licht(&self, x: f32) -> (f32, f32) {
        let mut beste = (x, 0.0);
        for &l in self.lampen.as_slice() {
            let hell = 1.0 - (x - l).abs() / self.reichweite;
            if hell > beste.1 {
                beste = (l, hell);
            }
        }
        beste
    }
}

fn schwarz(a: f32) -> Color {
    Color::from_rgba(0.0, 0.0, 0.0, a.clamp(0.0, 1.0))
}
