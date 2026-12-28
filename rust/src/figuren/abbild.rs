//! Ein Standbild einer Figur, das sich noch einmal woanders zeichnen lässt, zum Beispiel im Spiegel.

use godot::classes::{AtlasTexture, CanvasItem, SpriteFrames, Texture2D};
use godot::prelude::*;

use crate::figuren::koerper::Koerper;
use crate::spiel::bild::raste;

#[derive(Clone)]
pub struct Abbild {
    textur: Gd<Texture2D>,
    teil: Rect2,
    /// Oberkante von den Füßen aus.
    oben: f32,
    pub links: bool,
    pub fuss: Vector2,
    /// Von den Füßen aus.
    pub kopf: Vector2,
}

impl Abbild {
    /// So, wie die Figur gerade zu sehen ist.
    pub fn von(koerper: &Gd<Koerper>) -> Option<Abbild> {
        let bilder = koerper.get_sprite_frames()?;
        let bewegung = koerper.get_animation().to_string();
        let mut a = Abbild::aus(&bilder, &bewegung, koerper.get_frame(), koerper.get_offset().y)?;
        a.links = koerper.is_flipped_h();
        a.fuss = koerper.get_global_position();
        a.kopf = koerper.bind().kopf();
        Some(a)
    }

    pub fn aus(bilder: &Gd<SpriteFrames>, bewegung: &str, bild: i32, oben: f32) -> Option<Abbild> {
        let bild = bild % bilder.get_frame_count(bewegung).max(1);
        let teil = bilder.get_frame_texture(bewegung, bild)?.try_cast::<AtlasTexture>().ok()?;
        let textur = teil.get_atlas()?;
        Some(Abbild { textur, teil: teil.get_region(), oben, links: false, fuss: Vector2::ZERO, kopf: Vector2::ZERO })
    }

    /// Mit den Füßen an dieser Stelle, `mal` so groß und nur, was in den Rahmen passt.
    pub fn zeichne(&self, auf: &mut Gd<CanvasItem>, fuss: Vector2, mal: f32, rahmen: Rect2, farbe: Color) {
        let gross = self.teil.size * mal;
        let ecke = raste(Vector2::new(fuss.x - gross.x / 2.0, fuss.y + self.oben * mal));
        let Some(da) = Rect2::new(ecke, gross).intersect(rahmen) else {
            return;
        };
        let mut von = (da.position - ecke) / mal;
        let mut stueck = da.size / mal;
        if self.links {
            von.x = self.teil.size.x - von.x - stueck.x;
        }
        von += self.teil.position;
        if self.links {
            // Negative Breite heißt gespiegelt.
            stueck.x = -stueck.x;
        }
        auf.draw_texture_rect_region_ex(&self.textur, da, Rect2 { position: von, size: stueck }).modulate(farbe).done();
    }
}
