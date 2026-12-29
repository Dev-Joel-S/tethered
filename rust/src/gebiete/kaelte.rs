//! Die Kälte im Gebirge. Sie steigt im Wind und fällt am Feuer, in den Höhlen und hinter einem Felsen. Er geht dann
//! langsamer, man sieht seinen Atem, und am Rand wird das Bild weiß. Eine Anzeige gibt es dafür nicht.

use godot::classes::{CanvasLayer, ColorRect, CpuParticles2D, INode2D, Node2D, Shader, ShaderMaterial, control};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu, lerp, sanft};
use crate::spiel::{klang, spielstand};

/// Im Wind ist ihm nach so vielen Sekunden ganz kalt, bei Windstille braucht es länger.
const IM_WIND: f32 = 62.0;
const OHNE_WIND: f32 = 170.0;
/// So schnell wird ihm wieder warm: am Feuer, in einer Höhle, hinter einem Felsen.
const FEUER: f32 = 6.0;
const HOEHLE: f32 = 16.0;
const FELSEN: f32 = 30.0;
/// Kälter wird es ihm dort nicht.
const IN_DER_HOEHLE: f32 = 0.12;
const HINTER_DEM_FELSEN: f32 = 0.3;
/// So langsam ist er am Ende.
const LANGSAM: f32 = 0.6;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Kaelte {
    /// Hier weht kein Wind, in Weltkoordinaten.
    #[export]
    pub hoehlen: Array<Rect2>,
    /// Hinter diesen Felsen auch nicht, aber kalt ist es trotzdem.
    #[export]
    pub windschatten: Array<Rect2>,
    /// Nur zwischen diesen Stellen (x) wird es kalt.
    #[export]
    pub wo: Vector2,

    /// 0 warm, 1 ganz kalt.
    #[var]
    pub wert: f32,
    /// Der Wind, 0 bis 1. Der Ablauf setzt ihn.
    #[var]
    pub wind: f32,
    /// Es ist schwarz oder er schläft.
    #[var]
    pub pause: bool,
    zeit: f32,
    atem: f32,
    frost: Option<Gd<ShaderMaterial>>,
    hauch: Option<Gd<CpuParticles2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Kaelte {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.wert = spielstand::spielstand().bind().welt.get("kalt").map_or(0.0, |k| hilfe::zahl(&k));
        // Nach allen, die auch an seinem Tempo drehen.
        self.base_mut().set_physics_process_priority(30);
        let mut lage = CanvasLayer::new_alloc();
        lage.set_layer(21);
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://gebiete/shader/frost.gdshader"));
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_material(&stoff);
        flaeche.set_anchors_preset(control::LayoutPreset::FULL_RECT);
        flaeche.set_mouse_filter(control::MouseFilter::IGNORE);
        lage.add_child(&flaeche);
        self.base_mut().add_child(&lage);
        self.frost = Some(stoff);
        let hauch = hauch();
        self.base_mut().add_child(&hauch);
        self.hauch = Some(hauch);
    }

    fn exit_tree(&mut self) {
        spielstand::spielstand().bind_mut().welt.set("kalt", self.wert);
        if self.hauptperson.is_instance_valid() {
            self.hauptperson.bind_mut().friert = 0.0;
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let ort = self.hauptperson.get_global_position() - Vector2::new(0.0, 12.0);
        if !self.pause {
            self.wirken(ort, delta);
        }
        self.hauptperson.bind_mut().friert = self.wert;
        self.atmen(ort, delta);
        if let Some(f) = &mut self.frost {
            f.set_shader_parameter("kalt", &sanft(0.3, 1.0, self.wert).to_variant());
        }
    }
}

#[godot_api]
impl Kaelte {
    /// Wie nah er an etwas Warmem ist, 0 bis 1.
    #[func]
    pub fn waerme(&self, ort: Vector2) -> f32 {
        let alle = self.base().get_tree().get_nodes_in_group("waerme");
        let mut warm: f32 = 0.0;
        for w in alle.iter_shared() {
            if let Ok(mut w) = w.try_cast::<Node2D>() {
                let weg = (w.get_global_position() - ort - Vector2::new(0.0, 6.0)).length();
                if weg < 74.0 {
                    warm = warm.max(hilfe::zahl(&w.call("wie_warm", &[])) * (1.0 - sanft(46.0, 74.0, weg)));
                }
            }
        }
        warm
    }

    #[func]
    pub fn in_hoehle(&self, ort: Vector2) -> bool {
        self.hoehlen.iter_shared().any(|h| h.contains_point(ort))
    }

    #[func]
    pub fn geschuetzt(&self, ort: Vector2) -> bool {
        self.windschatten.iter_shared().any(|h| h.contains_point(ort))
    }

    fn wirken(&mut self, ort: Vector2, delta: f32) {
        let warm = self.waerme(ort);
        if warm > 0.0 {
            self.wert = hin_zu(self.wert, 0.0, warm * delta / FEUER);
            return;
        }
        if ort.x < self.wo.x || ort.x > self.wo.y {
            self.wert = hin_zu(self.wert, 0.0, delta / HOEHLE);
            return;
        }
        if self.in_hoehle(ort) {
            if self.wert > IN_DER_HOEHLE {
                self.wert = hin_zu(self.wert, IN_DER_HOEHLE, delta / HOEHLE);
            }
            return;
        }
        if self.geschuetzt(ort) {
            let schritt = if self.wert > HINTER_DEM_FELSEN { delta / FELSEN } else { delta / OHNE_WIND };
            self.wert = hin_zu(self.wert, HINTER_DEM_FELSEN, schritt);
            return;
        }
        let uhr = spielstand::spielstand().bind().uhr;
        let nachts = sanft(0.06, 0.2, uhr) * (1.0 - sanft(0.6, 0.72, uhr));
        // Wer sich bewegt, dem wird es langsamer kalt.
        let laeuft = if self.hauptperson.get_velocity().length() > 30.0 { 0.85 } else { 1.0 };
        let dauer = lerp(OHNE_WIND, IM_WIND, self.wind.clamp(0.0, 1.0));
        self.wert += (1.0 + 0.25 * nachts) * laeuft * delta / dauer;
        if self.wert >= 1.0 {
            // Er setzt sich nur kurz hin.
            self.wert = 0.45;
            klang::spiele("boe", -12.0, 0.7, 0.0);
            self.hauptperson.clone().signals().ausser_atem().emit();
        }
    }

    /// So viel langsamer ist er dann.
    pub fn tempo(wert: f32) -> f32 {
        lerp(1.0, LANGSAM, sanft(0.35, 0.95, wert))
    }

    fn atmen(&mut self, ort: Vector2, delta: f32) {
        let er = self.hauptperson.bind();
        let (blick, zustand) = (er.blick, er.zustand);
        drop(er);
        self.atem -= delta * lerp(1.0, 1.9, self.wert);
        let kalt = self.wo.x < ort.x && ort.x < self.wo.y;
        let Some(hauch) = &mut self.hauch else {
            return;
        };
        let geduckt = if zustand == Zustand::Frei && self.hauptperson.bind().geduckt { 9.0 } else { 0.0 };
        hauch.set_global_position(ort + Vector2::new(4.0 * blick, -11.0 + geduckt));
        if self.atem < 0.0 && kalt && !self.pause {
            self.atem = 2.7;
            hauch.set_direction(Vector2::new(blick, -0.25));
            hauch.set_color(Color::from_rgba(0.95, 0.98, 1.0, lerp(0.16, 0.42, self.wert)));
            hauch.restart();
        }
    }
}

fn hauch() -> Gd<CpuParticles2D> {
    let mut p = CpuParticles2D::new_alloc();
    p.set_emitting(false);
    p.set_one_shot(true);
    p.set_amount(7);
    p.set_lifetime(1.1);
    p.set_explosiveness_ratio(0.72);
    p.set_spread(16.0);
    p.set_gravity(Vector2::new(0.0, -7.0));
    p.set_param_min(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 7.0);
    p.set_param_max(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 15.0);
    p.set_param_min(godot::classes::cpu_particles_2d::Parameter::SCALE, 1.0);
    p.set_param_max(godot::classes::cpu_particles_2d::Parameter::SCALE, 2.2);
    p.set_z_index(9);
    p
}
