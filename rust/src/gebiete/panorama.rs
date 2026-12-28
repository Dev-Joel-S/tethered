//! Die ganze Stadt, von der Terrasse aus gesehen. Ein gemaltes Bild und darüber die Fäden als einfache
//! Linien ohne Physik. Je höher die Hauptperson steigt, desto mehr löst es die Häuserzeilen im Hintergrund ab.
//! Fährt die Kamera zurück, schrumpft es langsamer als alles, was vorn steht.

use std::f32::consts::TAU;

use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, FileAccess, INode2D, Json, Node2D};
use godot::prelude::*;

use crate::faden::FARBE;
use crate::hilfe::{lerp, mit_alpha, sanft, wurf, zahl, zufall};
use crate::kamera::Kamera;

const LEUTE: Color = Color::from_rgb(0.13, 0.17, 0.21);
/// So lange dauert ein Zug durch alle Fäden, und so weit hebt er sie an (Bildpunkte des Panoramas).
const ZUG: f32 = 0.9;
const HUB: f32 = 5.0;
/// Gruppen von Leuten, die auf den Straßen langsam hin und her gehen.
const GRUPPEN: usize = 5;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Panorama {
    /// Mitte der Kamera auf der Straße und oben an der Bank. Dazwischen blendet das Bild ein.
    #[export]
    #[init(val = 138.0)]
    pub unten_y: f32,
    #[export]
    #[init(val = Vector2::new(2880.0, 10.0))]
    pub oben: Vector2,
    /// Bildpunkt links oben, wenn die Hauptperson an der Bank ist (Größe 1).
    #[export]
    #[init(val = Vector2::new(500.0, 104.0))]
    pub ecke_nah: Vector2,
    /// Bildpunkt links oben am Ende der Fahrt und wie groß das Bild dann ist.
    #[export]
    #[init(val = Vector2::new(0.0, 14.0))]
    pub ecke_fern: Vector2,
    #[export]
    #[init(val = 0.5)]
    pub groesse_fern: f32,

    #[init(node = "../../Kamera")]
    kamera: OnReady<Gd<Kamera>>,
    #[init(node = "../../Hintergrund")]
    hintergrund: OnReady<Gd<Node2D>>,
    #[init(node = "../../Vordergrund")]
    vordergrund: OnReady<Gd<Node2D>>,
    ecke: Vector2,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Panorama {
    fn ready(&mut self) {
        let mut ich = self.base_mut();
        ich.set_physics_process_priority(115);
        ich.hide();
    }

    fn physics_process(&mut self, _delta: f64) {
        let ort = self.kamera.get_global_position();
        let zoom = self.kamera.get_zoom().x;
        let faehrt = zoom < 1.0;
        let hoch = if faehrt { 1.0 } else { ((self.unten_y - ort.y) / (self.unten_y - self.oben.y)).clamp(0.0, 1.0) };
        // Erst kommt das Bild dazu, dann geht der Vordergrund davor weg. So scheint nie der leere Himmel durch.
        let da = sanft(0.12, 0.55, hoch);
        let weg = 1.0 - sanft(0.4, 0.95, hoch);
        self.base_mut().set_visible(da > 0.0);
        self.base_mut().set_modulate(mit_alpha(Color::WHITE, da));
        for ebene in [&mut self.hintergrund, &mut self.vordergrund] {
            ebene.set_visible(weg > 0.0);
            ebene.set_modulate(mit_alpha(Color::WHITE, weg));
        }
        if da <= 0.0 {
            return;
        }
        let mut anteil = 0.0;
        let mut groesse = 1.0;
        if faehrt {
            let ganz = self.kamera.bind().zoom_am_ende();
            groesse = zoom.powf(self.groesse_fern.ln() / ganz.ln());
            anteil = (1.0 / groesse - 1.0) / (1.0 / self.groesse_fern - 1.0);
        } else {
            self.ecke = self.ecke_nah + (ort - self.oben) * Vector2::new(0.08, 0.35);
        }
        let ecke = self.ecke.lerp(self.ecke_fern, anteil);
        let mut ich = self.base_mut();
        ich.set_scale(Vector2::splat(groesse));
        ich.set_position(-ecke * groesse);
    }
}

/// Alle Fäden der Totalen. Pro Gruppe ein Netz aus Linien, das nur einmal gebaut wird.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Fernfaeden {
    /// JSON mit den Stellen, an denen Fäden beginnen: [x, y, Nähe von 0 bis 1].
    #[export(file = "*.json")]
    pub stellen: GString,
    /// Länge ganz hinten und ganz vorn, in Bildpunkten des Panoramas.
    #[export]
    #[init(val = Vector2::new(60.0, 330.0))]
    pub laenge: Vector2,
    /// Deckkraft ganz hinten und ganz vorn.
    #[export]
    #[init(val = Vector2::new(0.3, 0.95))]
    pub deckung: Vector2,

    netze: Vec<Netz>,
    zeit: f32,
    /// Sekunden, die der Zug noch dauert.
    zug: f32,

    base: Base<Node2D>,
}

struct Netz {
    linien: Gd<ArrayMesh>,
    weite: f32,
    takt: f32,
    phase: f32,
}

#[godot_api]
impl INode2D for Fernfaeden {
    fn ready(&mut self) {
        let text = FileAccess::get_file_as_string(&self.stellen);
        let daten: VarDictionary = Json::parse_string(&text).try_to().unwrap_or_default();
        let punkte = |name: &str| -> Vec<(Vector2, f32)> {
            let liste: VarArray = daten.get(name).and_then(|l| l.try_to().ok()).unwrap_or_default();
            liste
                .iter_shared()
                .filter_map(|p| p.try_to::<VarArray>().ok())
                .map(|p| (Vector2::new(zahl(&p.at(0)), zahl(&p.at(1))), zahl(&p.at(2))))
                .collect()
        };
        let mut gruppen = vec![Linien::default(); GRUPPEN + 1];
        for (ort, naehe) in punkte("haeuser") {
            self.faden(&mut gruppen[0], ort, naehe);
        }
        for (i, (ort, naehe)) in punkte("strasse").into_iter().enumerate() {
            let gruppe = &mut gruppen[1 + i % GRUPPEN];
            let hoch = 1.5 + 5.0 * naehe;
            gruppe.strich((ort, LEUTE), (ort - Vector2::new(0.0, hoch), LEUTE));
            self.faden(gruppe, ort - Vector2::new(0.0, hoch), naehe);
        }
        self.netze = gruppen
            .into_iter()
            .enumerate()
            .filter(|(_, g)| !g.orte.is_empty())
            .map(|(i, g)| Netz {
                linien: g.netz(),
                weite: if i == 0 { 0.0 } else { zufall(3.0, 7.0) },
                takt: zufall(0.025, 0.05),
                phase: wurf() * TAU,
            })
            .collect();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.zug > 0.0 {
            self.zug -= delta;
            if self.zug <= 0.0 {
                // Alle stehen wieder da, wo sie angefangen haben, und gehen von dort aus los.
                self.zeit = 0.0;
                self.netze.iter_mut().for_each(|n| n.phase = 0.0);
            }
        } else {
            self.zeit += delta;
        }
        if self.base().is_visible_in_tree() {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let zieht = (self.zug / ZUG).clamp(0.0, 1.0);
        let hoch = -HUB * (zieht * std::f32::consts::PI).sin();
        let noch = if self.zug > 0.0 { sanft(0.2, 1.0, zieht) } else { 1.0 };
        for i in 0..self.netze.len() {
            let n = &self.netze[i];
            let x = noch * n.weite * (TAU * n.takt * self.zeit + n.phase).sin();
            let (linien, lage) = (n.linien.clone(), Transform2D::from_angle_origin(0.0, Vector2::new(x, hoch)));
            self.base_mut().draw_mesh_ex(&linien, Gd::null_arg()).transform(lage).done();
        }
    }
}

impl Fernfaeden {
    /// Ein Zug nach oben, der alle zugleich an ihre Stelle zurückholt.
    pub fn ruck(&mut self) {
        self.zug = ZUG;
    }

    /// Gerade nach oben, nach der Hälfte wird er blasser und hört auf.
    fn faden(&self, gruppe: &mut Linien, fuss: Vector2, naehe: f32) {
        let laenge = lerp(self.laenge.x, self.laenge.y, naehe) * zufall(0.85, 1.15);
        let schraeg = zufall(-0.004, 0.004) * laenge;
        let farbe = |anteil: f32| {
            let voll = lerp(self.deckung.x, self.deckung.y, naehe);
            mit_alpha(FARBE, voll * (1.0 - sanft(0.35, 1.0, anteil)))
        };
        let ort = |anteil: f32| fuss + Vector2::new(schraeg, -laenge) * anteil;
        let stufen = [0.0, 0.35, 0.55, 0.75, 1.0];
        for w in stufen.windows(2) {
            gruppe.strich((ort(w[0]), farbe(w[0])), (ort(w[1]), farbe(w[1])));
        }
    }
}

#[derive(Default, Clone)]
struct Linien {
    orte: Vec<Vector2>,
    farben: Vec<Color>,
}

impl Linien {
    fn strich(&mut self, von: (Vector2, Color), nach: (Vector2, Color)) {
        self.orte.extend([von.0, nach.0]);
        self.farben.extend([von.1, nach.1]);
    }

    fn netz(self) -> Gd<ArrayMesh> {
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        felder.set(ArrayType::VERTEX.ord() as usize, &PackedVector2Array::from(self.orte).to_variant());
        felder.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(self.farben).to_variant());
        let mut netz = ArrayMesh::new_gd();
        netz.add_surface_from_arrays(PrimitiveType::LINES, &felder);
        netz
    }
}
