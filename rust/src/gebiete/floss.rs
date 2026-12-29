//! Ein Floß mit einer langen Stange. Steht er darauf, stößt er sich mit E vom Grund ab, dahin, wohin er schaut.
//! Danach gleitet es. Jeder Stoß macht Wellen, und je schneller es schon ist, desto größere. Geduckt paddelt er mit der
//! Hand. Das ist langsam, aber kein Tier spürt es.

use godot::classes::{AnimatableBody2D, CollisionShape2D, INode2D, Input, RectangleShape2D, Texture2D};
use godot::prelude::*;

use crate::figuren::brocken::Brocken;
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::wasser::Wasser;
use crate::hilfe::{self, hin_zu, sanft, vorzeichen};
use crate::spiel::klang;

/// Ein Stoß dauert so lange, und ab hier schiebt er.
const STOSS: f32 = 1.15;
const SCHIEBT_AB: f32 = 0.34;
const SCHIEBT_BIS: f32 = 0.86;
const KRAFT: f32 = 62.0;
const HOECHSTENS: f32 = 54.0;
/// So schnell wird es langsamer, mit ihm und ohne ihn.
const BREMST: f32 = 6.5;
const BREMST_LEER: f32 = 26.0;
const STANGE: f32 = 66.0;
/// Mit der Hand: so viel Tempo gibt ein Zug, und so lange dauert er.
const ZUG: f32 = 15.0;
const ZUG_DAUER: f32 = 0.7;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Floss {
    #[export]
    pub textur: Option<Gd<Texture2D>>,
    /// So weit kann seine Mitte fahren (x, Weltkoordinaten).
    #[export]
    pub wo: Vector2,

    #[var]
    pub tempo: f32,
    stoss: Option<f32>,
    richtung: f32,
    /// Die Stange liegt quer, oder er hat sie in der Hand.
    zeit: f32,
    halb: f32,
    /// Hier war es festgemacht.
    start: f32,
    ring: f32,
    knarrt: f32,
    paddelt: f32,
    deck: Option<Gd<AnimatableBody2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Floss {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let textur = self.textur.clone().expect("Floss braucht eine Textur.");
        self.halb = textur.get_width() as f32 / 2.0;
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(self.halb * 2.0 - 4.0, 5.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 2.5));
        form.set_one_way_collision(true);
        let mut deck = AnimatableBody2D::new_alloc();
        deck.set_collision_layer(1);
        deck.set_collision_mask(0);
        deck.add_child(&form);
        deck.set_as_top_level(true);
        let ort = self.base().get_global_position();
        self.start = ort.x;
        self.ring = ort.x;
        self.base_mut().add_child(&deck);
        deck.set_global_position(ort);
        self.deck = Some(deck);
        self.base_mut().add_to_group("floss");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let drauf = self.drauf();
        if self.stoss.is_some() {
            self.stossen(delta);
        } else if drauf && Input::singleton().is_action_pressed("hochziehen") && self.kann() {
            if self.hauptperson.bind().geduckt {
                self.paddeln();
            } else {
                self.ansetzen();
            }
        }
        self.paddelt -= delta;
        if self.stoss.is_none_or(|t| !(SCHIEBT_AB..SCHIEBT_BIS).contains(&t)) {
            let bremst = if drauf { BREMST } else { BREMST_LEER };
            self.tempo = hin_zu(self.tempo, 0.0, bremst * delta);
        }
        self.gleiten(delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(textur) = self.textur.clone() else {
            return;
        };
        let hebt = ((self.zeit * 1.3).sin() * 0.7).round();
        let ecke = Vector2::new(-self.halb, hebt - 1.0);
        self.base_mut().draw_texture(&textur, ecke);
        let holz = Color::from_rgb(0.56, 0.5, 0.33);
        let dunkel = Color::from_rgb(0.37, 0.34, 0.23);
        if let Some(t) = self.stoss {
            // Erst hinten einstechen, dann schiebt er sich daran vorbei.
            let hand = {
                let er = self.hauptperson.bind();
                self.hauptperson.get_global_position() + er.koerper.get_position() + er.koerper.bind().hand()
            } - self.base().get_global_position();
            let weit = sanft(SCHIEBT_AB - 0.1, SCHIEBT_BIS + 0.1, t);
            let raus = sanft(SCHIEBT_BIS, STOSS, t);
            let w = (-0.12 - 0.62 * weit * (1.0 - raus)) * self.richtung;
            let r = Vector2::new(w.sin(), w.cos());
            let hoch = 20.0 + 14.0 * raus + 10.0 * (1.0 - sanft(0.0, SCHIEBT_AB, t));
            let (oben, unten) = (hand - r * hoch, hand + r * (STANGE - hoch));
            self.base_mut().draw_line_ex(oben, unten, dunkel).width(2.0).done();
            self.base_mut().draw_line_ex(oben, unten, holz).width(1.0).done();
        } else {
            let ecke = Vector2::new(9.0 - self.halb, hebt - 3.0);
            self.base_mut().draw_rect(Rect2::new(ecke, Vector2::new(STANGE, 2.0)), dunkel);
            self.base_mut().draw_rect(Rect2::new(ecke, Vector2::new(STANGE, 1.0)), holz);
        }
    }
}

#[godot_api]
impl Floss {
    #[func]
    pub fn drauf(&self) -> bool {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        weg.x.abs() < self.halb + 2.0 && weg.y.abs() < 4.0
    }

    /// Über Nacht treibt es zurück.
    #[func]
    pub fn neuer_tag(&mut self) {
        (self.tempo, self.stoss) = (0.0, None);
        let ort = Vector2::new(self.start, self.base().get_global_position().y);
        self.base_mut().set_global_position(ort);
        if let Some(d) = &mut self.deck {
            d.set_global_position(ort);
        }
    }

    #[func]
    pub fn stoesst(&self) -> bool {
        self.stoss.is_some()
    }

    fn kann(&self) -> bool {
        let er = self.hauptperson.bind();
        er.steuerbar
            && !er.haende_voll
            && er.zustand == Zustand::Frei
            && self.hauptperson.is_on_floor()
            && self.hauptperson.get_velocity().x.abs() < 30.0
    }

    fn paddeln(&mut self) {
        if self.paddelt > 0.0 {
            return;
        }
        self.paddelt = ZUG_DAUER;
        let hin = vorzeichen(self.hauptperson.bind().blick);
        self.tempo = (self.tempo + hin * ZUG).clamp(-26.0_f32.max(self.tempo.abs()), 26.0_f32.max(self.tempo.abs()));
        self.welle(0.05);
        klang::spiele("tropft", -20.0, 0.9, 0.15);
    }

    fn ansetzen(&mut self) {
        self.stoss = Some(0.0);
        self.richtung = vorzeichen(self.hauptperson.bind().blick);
        self.hauptperson.bind_mut().fuehren();
        let mut koerper = self.hauptperson.bind().koerper.clone();
        koerper.bind_mut().spiele_neu("staken", 1.0);
    }

    fn stossen(&mut self, delta: f32) {
        let Some(vorher) = self.stoss else {
            return;
        };
        let t = vorher + delta;
        self.stoss = Some(t);
        if self.hauptperson.bind().zustand != Zustand::Gefuehrt {
            // Etwas hat ihn heruntergeholt.
            self.stoss = None;
            return;
        }
        if vorher < SCHIEBT_AB && t >= SCHIEBT_AB {
            let schnell = (self.tempo.abs() / HOECHSTENS).min(1.0);
            self.welle(0.55 + 1.1 * schnell);
            klang::spiele("waten", -13.0, 0.8, 0.12);
            if self.knarrt <= 0.0 {
                klang::spiele("ast_knarren", -23.0, 1.1, 0.1);
                self.knarrt = 3.0;
            }
        }
        if (SCHIEBT_AB..SCHIEBT_BIS).contains(&t) {
            let soll = self.tempo + self.richtung * KRAFT * delta;
            self.tempo = soll.clamp(-HOECHSTENS, HOECHSTENS);
        }
        if t >= STOSS {
            self.stoss = None;
            self.hauptperson.bind_mut().freigeben();
        }
    }

    fn welle(&self, staerke: f32) {
        let x = self.base().get_global_position().x;
        for w in self.base().get_tree().get_nodes_in_group("wasser").iter_shared() {
            if let Ok(mut w) = w.try_cast::<Wasser>() {
                w.bind_mut().kraeuseln(x - self.halb * self.richtung, staerke);
            }
        }
    }

    /// Ist eins der Tiere aufgestanden, kommt es nicht an ihm vorbei.
    fn versperrt(&self, x: f32, richtung: f32) -> bool {
        self.base().get_tree().get_nodes_in_group("brocken").iter_shared().any(|b| {
            b.try_cast::<Brocken>().is_ok_and(|b| {
                let weg = b.get_global_position().x - x;
                let steht = !matches!(b.bind().was_es_tut().to_string().as_str(), "Liegt" | "Schaut" | "LegtSich");
                steht && weg * richtung > 0.0 && weg.abs() < self.halb + 44.0
            })
        })
    }

    fn gleiten(&mut self, delta: f32) {
        self.knarrt -= delta;
        let ort = self.base().get_global_position();
        if self.tempo != 0.0 && self.versperrt(ort.x, self.tempo.signum()) {
            self.tempo = 0.0;
        }
        let x = (ort.x + self.tempo * delta).clamp(self.wo.x, self.wo.y);
        let weg = x - ort.x;
        if self.tempo.abs() > 6.0 && weg == 0.0 {
            klang::spiele("holz_schlag", -13.0, 0.75, 0.08);
            self.tempo = 0.0;
        }
        if weg == 0.0 {
            return;
        }
        let neu = Vector2::new(x, ort.y);
        self.base_mut().set_global_position(neu);
        if let Some(d) = &mut self.deck {
            d.set_global_position(neu);
        }
        // Solange er stakt, läuft er nicht selbst. Dann nimmt es ihn hier mit.
        if self.stoss.is_some() {
            // Hängt ihm etwas im Weg, bleibt er daran hängen, und das Floß fährt unter ihm weg.
            if self.hauptperson.move_and_collide(Vector2::new(weg, 0.0)).is_some() {
                self.stoss = None;
                self.hauptperson.bind_mut().freigeben();
            }
        }
        if (x - self.ring).abs() > 26.0 {
            self.ring = x;
            self.welle(0.08);
        }
    }
}
