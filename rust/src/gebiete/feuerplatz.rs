//! Ein Ring aus Steinen in einer Höhle. Holz liegt draußen unter dem Schnee. Trägt er es hierher und macht Funken,
//! brennt es eine Weile, und ihm wird warm.
//!
//! Der Ursprung ist die Mitte des Rings am Boden.

use godot::classes::{CpuParticles2D, INode2D, Input, Node2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::licht::Licht;
use crate::hilfe::{self, hin_zu, lade_szene, sanft};
use crate::spiel::{klang, spielstand};

/// So lange brennt ein Arm voll Holz.
const BRENNT: f32 = 90.0;
/// So oft schlägt er die Steine aneinander, bis es fängt.
const FUNKEN: i32 = 3;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Feuerplatz {
    /// Hier liegt Holz, vom Ring aus gesehen.
    #[export]
    pub holz: PackedVector2Array,

    /// So viele Sekunden brennt es noch.
    #[var]
    pub rest: f32,
    #[var]
    pub traegt: bool,
    /// So hoch ist die Flamme gerade, 0 bis 1.
    flamme: f32,
    zeit: f32,
    schlaegt: Option<(i32, f32)>,
    buendel: Vec<Gd<Sprite2D>>,
    getragen: Option<Gd<Sprite2D>>,
    flammen: Option<Gd<Sprite2D>>,
    licht: Option<Gd<Licht>>,
    funken: Option<Gd<CpuParticles2D>>,
    knistert: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

fn bild(name: &str, versatz: Vector2, z: i32) -> Gd<Sprite2D> {
    let mut b = Sprite2D::new_alloc();
    b.set_texture(&load::<Texture2D>(&format!("res://assets/grafik/{name}.png")));
    b.set_centered(false);
    b.set_offset(versatz);
    b.set_z_index(z);
    b
}

#[godot_api]
impl INode2D for Feuerplatz {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("waerme");
        self.base_mut().add_to_group("feuer");
        self.base_mut().add_to_group("leuchtet");
        self.base_mut().add_to_group("feuerplatz");
        let ring = bild("gebirge/feuerring", Vector2::new(-20.0, -12.0), -1);
        self.base_mut().add_child(&ring);
        for i in 0..self.holz.len() {
            let mut b = bild("gebirge/holz", Vector2::new(-15.0, -11.0), 2);
            b.set_position(self.holz[i]);
            self.base_mut().add_child(&b);
            self.buendel.push(b);
        }
        let mut flammen = bild("lager/flammen", Vector2::new(-15.0, -28.0), 0);
        flammen.set_hframes(8);
        flammen.hide();
        self.base_mut().add_child(&flammen);
        self.flammen = Some(flammen);
        let mut getragen = bild("gebirge/holz", Vector2::new(-15.0, -26.0), 9);
        getragen.hide();
        getragen.set_as_top_level(true);
        self.base_mut().add_child(&getragen);
        self.getragen = Some(getragen);
        if let Ok(mut l) = lade_szene("res://gebiete/licht.tscn").try_cast::<Licht>() {
            l.set_position(Vector2::new(0.0, -14.0));
            l.set_scale(Vector2::new(3.4, 2.6));
            l.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
            l.set("flackern", &0.5.to_variant());
            self.base_mut().add_child(&l);
            self.licht = Some(l);
        }
        let mut f = CpuParticles2D::new_alloc();
        f.set_emitting(false);
        f.set_one_shot(true);
        f.set_amount(9);
        f.set_lifetime(0.4);
        f.set_explosiveness_ratio(0.95);
        f.set_direction(Vector2::new(0.3, -1.0));
        f.set_spread(70.0);
        f.set_gravity(Vector2::new(0.0, 190.0));
        f.set_param_max(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 62.0);
        f.set_param_min(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 20.0);
        f.set_color(Color::from_rgb(1.0, 0.9, 0.55));
        f.set_position(Vector2::new(0.0, -9.0));
        self.base_mut().add_child(&f);
        self.funken = Some(f);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.brennen(delta);
        let hier = self.base().get_global_position();
        let ort = self.hauptperson.get_global_position() - hier;
        self.tragen();
        if self.schlaegt.is_some() {
            self.schlagen(delta);
            return;
        }
        if ort.length() > 900.0 {
            return;
        }
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar && er.zustand == Zustand::Frei && !er.geduckt && self.hauptperson.is_on_floor()
        };
        if !kann || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        if self.traegt {
            if ort.x.abs() < 30.0 && ort.y.abs() < 14.0 {
                self.ablegen();
            }
            return;
        }
        if self.hauptperson.bind().haende_voll {
            return;
        }
        let nah = (0..self.buendel.len()).find(|&i| {
            let weg = self.holz[i] - ort;
            self.buendel[i].is_visible() && weg.x.abs() < 18.0 && weg.y.abs() < 16.0
        });
        if let Some(i) = nah {
            let x = hier.x + self.holz[i].x;
            self.hauptperson.bind_mut().greife("pfluecken", x);
            self.buendel[i].hide();
            self.traegt = true;
            self.hauptperson.bind_mut().haende_voll = true;
            klang::spiele("holz_schlag", -14.0, 1.0, 0.05);
        }
    }
}

#[godot_api]
impl Feuerplatz {
    #[func]
    fn wie_warm(&self) -> f32 {
        self.flamme
    }

    /// Für die Fackel, siehe gebiete/stock.rs.
    #[func]
    fn feuer_an(&self) -> bool {
        self.flamme > 0.2
    }

    /// Was hier hell ist, siehe `sumpf::beleuchten`.
    #[func]
    fn lampen(&self) -> PackedVector4Array {
        let ort = self.base().get_global_position();
        let f = self.flamme;
        if f <= 0.02 {
            return PackedVector4Array::new();
        }
        PackedVector4Array::from([Vector4::new(ort.x, ort.y - 12.0, 150.0 * f, f)])
    }

    /// Unter dem Schnee liegt noch mehr Holz.
    #[func]
    fn nachlegen(&mut self) {
        if !self.traegt {
            for b in &mut self.buendel {
                b.show();
            }
        }
    }

    #[func]
    pub fn brennt(&self) -> bool {
        self.rest > 0.0
    }

    fn tragen(&mut self) {
        // Hat ihm etwas die Hände leer gemacht, ist das Holz weg und liegt wieder, wo es war.
        if self.traegt && !self.hauptperson.bind().haende_voll {
            self.traegt = false;
            if let Some(b) = self.buendel.iter_mut().find(|b| !b.is_visible()) {
                b.show();
            }
        }
        let (ort, blick) = (self.hauptperson.get_global_position(), self.hauptperson.bind().blick);
        let an = self.traegt;
        if let Some(g) = &mut self.getragen {
            g.set_visible(an);
            g.set_global_position(ort + Vector2::new(5.0 * blick, 7.0));
        }
    }

    fn ablegen(&mut self) {
        self.traegt = false;
        let x = self.base().get_global_position().x;
        let mut er = self.hauptperson.bind_mut();
        er.haende_voll = false;
        er.steuerbar = false;
        er.greife("pfluecken", x);
        drop(er);
        klang::spiele("holz_schlag", -11.0, 1.0, 0.04);
        self.schlaegt = Some((0, -0.9));
    }

    /// Drei Mal schlagen, beim dritten Mal fängt es. Das kann er, ohne dass es ihm jemand gezeigt hat.
    fn schlagen(&mut self, delta: f32) {
        let Some((zahl, seit)) = self.schlaegt else {
            return;
        };
        let seit = seit + delta;
        if seit < 0.62 {
            self.schlaegt = Some((zahl, seit));
            return;
        }
        let x = self.base().get_global_position().x;
        self.hauptperson.bind_mut().greife("greifen", x);
        klang::spiele("funken", -9.0, 1.0 + 0.06 * zahl as f32, 0.03);
        if let Some(f) = &mut self.funken {
            f.restart();
        }
        if zahl + 1 < FUNKEN {
            self.schlaegt = Some((zahl + 1, 0.0));
            return;
        }
        self.schlaegt = None;
        self.rest = BRENNT;
        self.hauptperson.bind_mut().steuerbar = true;
        klang::spiele_bei(&self.to_gd().upcast(), "feuer_an", -8.0, 420.0, 0.03);
        spielstand::geschafft(&self.to_gd().upcast());
    }

    fn brennen(&mut self, delta: f32) {
        let weg = (self.hauptperson.get_global_position() - self.base().get_global_position()).length();
        // Solange er danebensitzt, geht es nicht aus.
        if self.rest > 0.0 {
            self.rest = (self.rest - delta).max(if weg < 90.0 { 8.0 } else { 0.0 });
        }
        let soll = if self.rest > 0.0 { 0.45 + 0.55 * sanft(0.0, 30.0, self.rest) } else { 0.0 };
        self.flamme = hin_zu(self.flamme, soll, 0.8 * delta);
        let (flamme, zeit) = (self.flamme, self.zeit);
        if let Some(f) = &mut self.flammen {
            f.set_visible(flamme > 0.02);
            f.set_frame((zeit * 11.0) as i32 % 8);
            f.set_scale(Vector2::new(1.0, 1.0));
            f.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, (flamme * 1.6).min(1.0)));
        }
        if let Some(l) = &mut self.licht {
            l.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, flamme));
        }
        self.knistert -= delta;
        if flamme > 0.3 && self.knistert < 0.0 && weg < 380.0 {
            self.knistert = hilfe::zufall(0.25, 1.1);
            klang::spiele_bei(&self.to_gd().upcast(), "knistern", -14.0, 300.0, 0.15);
        }
    }

    /// Über Nacht brennt es herunter, und der Wind weht neues Holz an.
    #[func]
    fn neuer_tag(&mut self) {
        // Hat es am Abend gebrannt, ist am Morgen noch Glut da.
        self.rest = if self.rest > 0.0 { 60.0 } else { 0.0 };
        self.flamme = self.flamme.min(self.rest);
        self.traegt = false;
        self.schlaegt = None;
        for b in &mut self.buendel {
            b.show();
        }
    }
}
