//! Ein Schneeball am Hang. Schiebt er ihn, wird er mit jedem Meter größer. Lässt er bergauf los, rollt er zurück, und
//! alles war umsonst, bis auf das, was unterwegs daran hängen geblieben ist. Groß genug füllt er die Spalte.

use godot::classes::{AnimatableBody2D, CollisionShape2D, INode2D, Node2D, RectangleShape2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu, lerp};
use crate::spiel::{klang, spielstand};

const KLEIN: f32 = 6.0;
const GROSS: f32 = 23.0;
/// So viel dicker wird er je Pixel Weg.
const WAECHST: f32 = 0.058;
/// Ab dieser Dicke bleibt er in der Spalte stecken.
const PASST: f32 = 15.0;
/// Bilder je Umdrehung und Größen im Blatt, siehe werkzeuge/gebirge.py.
const DREHUNGEN: i32 = 12;
const GROESSEN: i32 = 8;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schneeball {
    /// Weiter rollt er nicht (x, Welt).
    #[export]
    pub wo: Vector2,
    /// Von hier bis dort ist die Spalte (x, Welt), und so hoch liegt der Rand (y).
    #[export]
    pub spalte: Vector3,

    #[var]
    #[init(val = KLEIN)]
    pub dicke: f32,
    #[var]
    pub steckt: bool,
    v: f32,
    drehung: f32,
    faellt: Option<f32>,
    heim: Vector2,
    rauscht: f32,
    bild: Option<Gd<Sprite2D>>,
    bruecke: Option<Gd<AnimatableBody2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schneeball {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.heim = self.base().get_global_position();
        // Vor ihm, damit er im selben Bild merkt, dass er schiebt.
        self.base_mut().set_physics_process_priority(-5);
        self.base_mut().add_to_group("schneeball");
        let mut b = Sprite2D::new_alloc();
        b.set_texture(&load::<Texture2D>("res://assets/grafik/gebirge/schneeball.png"));
        b.set_hframes(DREHUNGEN);
        b.set_vframes(GROESSEN);
        self.base_mut().add_child(&b);
        self.bild = Some(b);
        if spielstand::spielstand().bind().welt.contains_key(self.name_im_stand()) {
            self.dicke = 18.0;
            self.fuellen();
        }
        self.malen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.steckt {
            return;
        }
        if let Some(v) = self.faellt {
            self.fallen(v, delta);
            return;
        }
        let hier = self.base().get_global_position();
        let er = self.hauptperson.get_global_position();
        if (er.x - hier.x).abs() > 700.0 {
            return;
        }
        let steigung = self.steigung(hier);
        // Er drückt dagegen: Der Ball bleibt vor seinen Händen.
        let weg = hier.x - er.x;
        let griff = self.dicke + 5.0;
        let mut drueckt = false;
        let (x, kann) = {
            let h = self.hauptperson.bind();
            (h.eingabe_x(), h.zustand == Zustand::Frei && !h.geduckt && !h.haende_voll)
        };
        let auf_hoehe = (er.y - self.boden(hier.x)).abs() < 26.0 && self.hauptperson.is_on_floor();
        if kann && auf_hoehe && weg.abs() < griff + 3.0 {
            let d = weg.signum();
            if x * d > 0.1 {
                drueckt = true;
                self.v = 0.0;
                let neu = er.x + d * griff;
                let neu = if d > 0.0 { neu.max(hier.x) } else { neu.min(hier.x) };
                self.rolle(neu.clamp(hier.x - 3.0, hier.x + 3.0), true);
            } else if steigung * d < -0.05 {
                // Er steht davor und hält ihn auf.
                drueckt = true;
                self.v = 0.0;
            }
        }
        self.hauptperson.bind_mut().schiebt_kugel = drueckt && x.abs() > 0.1;
        if !drueckt {
            // Der Hang entscheidet. steigung > 0 heißt, nach rechts geht es hinunter.
            self.v += steigung * 210.0 * delta;
            self.v = hin_zu(self.v, 0.0, 14.0 * delta);
            if self.v.abs() > 1.0 {
                let neu = hier.x + self.v * delta;
                self.rolle(neu, false);
                self.rauscht -= delta;
                if self.rauscht < 0.0 && self.v.abs() > 25.0 {
                    self.rauscht = 0.34;
                    klang::spiele_bei(&self.to_gd().upcast(), "schnee_rollt", -15.0, 420.0, 0.1);
                }
            }
        }
    }
}

#[godot_api]
impl Schneeball {
    fn name_im_stand(&self) -> String {
        format!("schneeball/{}", self.base().get_name())
    }

    fn boden(&self, x: f32) -> f32 {
        let hier = self.base().get_global_position();
        let welt = self.base().get_world_2d();
        hilfe::boden_unter(welt, Vector2::new(x, hier.y - 60.0), 260.0).unwrap_or(hier.y + self.dicke)
    }

    fn steigung(&self, hier: Vector2) -> f32 {
        let s = (self.boden(hier.x + 7.0) - self.boden(hier.x - 7.0)) / 14.0;
        if s.abs() < 0.04 { 0.0 } else { s.clamp(-1.0, 1.0) }
    }

    fn rolle(&mut self, x: f32, geschoben: bool) {
        let hier = self.base().get_global_position();
        let neu = x.clamp(self.wo.x, self.wo.y);
        if neu != x {
            self.v = 0.0;
        }
        let weg = neu - hier.x;
        if geschoben {
            self.dicke = (self.dicke + weg.abs() * WAECHST).min(GROSS);
            self.rauscht -= weg.abs();
            if self.rauscht < 0.0 {
                self.rauscht = 22.0;
                klang::spiele_bei(&self.to_gd().upcast(), "schnee_rollt", -17.0, 360.0, 0.12);
            }
        }
        self.drehung += weg / self.dicke;
        if neu > self.spalte.x + 3.0 && neu < self.spalte.y - 3.0 {
            self.base_mut().set_global_position(Vector2::new(neu, hier.y));
            self.faellt = Some(0.0);
            self.hauptperson.bind_mut().schiebt_kugel = false;
            return;
        }
        let y = self.boden(neu) - self.dicke + 1.0;
        self.base_mut().set_global_position(Vector2::new(neu, lerp(hier.y, y, 0.5)));
        self.malen();
    }

    fn fallen(&mut self, v: f32, delta: f32) {
        let v = v + 620.0 * delta;
        self.faellt = Some(v);
        let mut hier = self.base().get_global_position();
        let mitte = (self.spalte.x + self.spalte.y) / 2.0;
        hier.x = hin_zu(hier.x, mitte, 60.0 * delta);
        hier.y += v * delta;
        if self.dicke >= PASST && hier.y + 4.0 > self.spalte.z {
            self.faellt = None;
            self.fuellen();
            klang::spiele("landung", -5.0, 0.6, 0.0);
            klang::spiele("schnee_rutscht", -7.0, 1.0, 0.0);
            spielstand::spielstand().bind_mut().welt.set(self.name_im_stand(), true);
            spielstand::geschafft(&self.to_gd().upcast());
            return;
        }
        if hier.y > self.spalte.z + 330.0 {
            // Zu klein. Unten hört man es, und am Hang liegt schon wieder einer.
            klang::spiele("schnee_rutscht", -16.0, 1.3, 0.0);
            self.dicke = KLEIN;
            self.v = 0.0;
            self.faellt = None;
            hier = self.heim;
        }
        self.base_mut().set_global_position(hier);
        self.malen();
    }

    /// Jetzt kann er darüber gehen.
    fn fuellen(&mut self) {
        self.steckt = true;
        let breit = self.spalte.y - self.spalte.x;
        let ort = Vector2::new((self.spalte.x + self.spalte.y) / 2.0, self.spalte.z);
        self.base_mut().set_global_position(ort);
        let mut k = AnimatableBody2D::new_alloc();
        k.set_sync_to_physics(false);
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(breit + 8.0, 18.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 9.0));
        k.add_child(&form);
        self.base_mut().add_child(&k);
        self.bruecke = Some(k);
        // Er ist zerdrückt und füllt sie ganz aus.
        let mut b = Sprite2D::new_alloc();
        b.set_texture(&load::<Texture2D>("res://assets/grafik/gebirge/fuellung.png"));
        b.set_centered(false);
        b.set_position(Vector2::new(-54.0, -2.0));
        b.set_z_index(-1);
        self.base_mut().add_child(&b);
        if let Some(ball) = &mut self.bild {
            ball.hide();
        }
        self.malen();
    }

    fn malen(&mut self) {
        let groesse = ((self.dicke - 5.0) / 2.6).round().clamp(0.0, GROESSEN as f32 - 1.0) as i32;
        let voll = std::f32::consts::TAU;
        let dreh = (self.drehung.rem_euclid(voll) / voll * DREHUNGEN as f32) as i32 % DREHUNGEN;
        if let Some(b) = &mut self.bild {
            b.set_frame(groesse * DREHUNGEN + dreh);
        }
    }

    #[func]
    fn neuer_tag(&mut self) {
        if !self.steckt {
            let heim = self.heim;
            self.dicke = KLEIN;
            self.v = 0.0;
            self.base_mut().set_global_position(heim);
            self.malen();
        }
    }
}
