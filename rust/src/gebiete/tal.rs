//! Das grüne Tal. Nichts jagt hier, nichts kommt von oben, es gibt Obst und Wasser. Der Weg nach oben steht die ganze Zeit
//! offen, und niemand fragt, ob er bleibt.
//!
//! Beim ersten Bissen leuchtet alles. Beim zweiten vom selben Baum schon weniger, und am nächsten Tag schmeckt es nicht
//! wieder wie beim ersten Mal. Eine andere Frucht hilft ein bisschen (Rolls und andere 1981).
//!
//! Schläft er dreimal hintereinander hier, ist das eine Antwort. Danach vergehen die Tage von allein.

use godot::classes::{
    CanvasItemMaterial, CanvasLayer, ColorRect, CpuParticles2D, INode, Node, Sprite2D, canvas_item_material, control,
};
use godot::prelude::*;

use crate::figuren::kitz::Kitz;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::obstbaum::Obstbaum;
use crate::gebiete::sumpf::beleuchten;
use crate::gebiete::tageslauf::Tageslauf;
use crate::hilfe::{Weg, blende, hin_zu, sanft, warte};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

const MORGEN: f32 = 0.715;
/// So viele Nächte am Stück, und er ist geblieben.
pub const NAECHTE: i32 = 3;
const FRUECHTE: [(f32, f32, f32); 3] = [(1.0, 0.93, 0.4), (0.62, 0.56, 1.0), (1.0, 0.76, 0.34)];
/// So viel weniger ist es bei jedem Mal vom selben.
const WENIGER: f32 = 0.6;
/// Und so viel davon kommt über Nacht zurück.
const ERHOLT: f32 = 0.5;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Tal {
    /// Zwischen diesen Stellen (x) geht der Weg in die Wolken.
    #[export]
    pub wolken: Vector2,
    /// Wo er sich hinsetzt, wenn er bleibt (x).
    #[export]
    pub sitzplatz: f32,

    /// Wie oft er von jeder Sorte schon gegessen hat. Über Nacht wird es weniger, aber nicht null.
    #[var]
    pub satt: Vector3,
    /// Wie gut es gerade schmeckt, 0 bis 1.
    #[var]
    pub schmeckt: f32,
    #[var]
    pub naechte: i32,
    #[var]
    pub bleibt: bool,
    gegessen: i32,
    begonnen: bool,
    ton: String,
    farbe: Color,
    glanz: Option<Gd<ColorRect>>,
    dunst: Option<Gd<ColorRect>>,
    funken: Option<Gd<CpuParticles2D>>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Tal {
    fn ready(&mut self) {
        self.base_mut().set_physics_process_priority(110);
        self.naechte =
            spielstand::spielstand().bind().welt.get("tal/naechte").map_or(0, |n| crate::hilfe::zahl(&n) as i32);
        let mut lage = CanvasLayer::new_alloc();
        lage.set_layer(18);
        let mut heller = CanvasItemMaterial::new_gd();
        heller.set_blend_mode(canvas_item_material::BlendMode::ADD);
        for addiert in [false, true] {
            let mut f = ColorRect::new_alloc();
            f.set_anchors_preset(control::LayoutPreset::FULL_RECT);
            f.set_mouse_filter(control::MouseFilter::IGNORE);
            f.set_color(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
            lage.add_child(&f);
            if addiert {
                f.set_material(&heller);
                self.glanz = Some(f);
            } else {
                self.dunst = Some(f);
            }
        }
        self.base_mut().add_child(&lage);
        let mut p = CpuParticles2D::new_alloc();
        p.set_emitting(false);
        p.set_one_shot(true);
        p.set_lifetime(1.6);
        p.set_explosiveness_ratio(0.85);
        p.set_direction(Vector2::new(0.0, -1.0));
        p.set_spread(180.0);
        p.set_gravity(Vector2::new(0.0, 22.0));
        p.set_param_min(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 14.0);
        p.set_param_max(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 58.0);
        p.set_as_top_level(true);
        p.set_z_index(20);
        self.base_mut().add_child(&p);
        self.funken = Some(p);
        for b in self.base().get_tree().get_nodes_in_group("obstbaum").iter_shared() {
            if let Ok(b) = b.try_cast::<Obstbaum>() {
                b.signals().gegessen().connect_other(&*self, |ich: &mut Self, sorte, ort| ich.kosten(sorte, ort));
            }
        }
        let tag = self.tageslauf.clone();
        tag.signals().neuer_tag().connect_other(&*self, |ich: &mut Self| ich.noch_eine_nacht());
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if !self.begonnen {
            self.beginnen();
        }
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        self.schmeckt = hin_zu(self.schmeckt, 0.0, delta / 3.2);
        let (kraft, farbe) = (self.schmeckt, self.farbe);
        if let Some(g) = &mut self.glanz {
            g.set_color(Color::from_rgba(farbe.r, farbe.g, farbe.b, 0.3 * kraft));
        }
        let oben = 0.86 * sanft(self.wolken.x, self.wolken.y, x);
        if let Some(d) = &mut self.dunst {
            if !self.bleibt {
                d.set_color(Color::from_rgba(0.93, 0.96, 0.95, oben));
            }
        }
        self.klingen();
        beleuchten(&self.gebiet);
    }
}

#[godot_api]
impl Tal {
    fn beginnen(&mut self) {
        self.begonnen = true;
        self.ton = self.gebiet.bind().umgebungston.to_string();
        self.gebiet.bind().kamera.clone().bind_mut().grenze_oben = -1500.0;
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            if !stand.welt.contains_key("im_tal") {
                stand.welt.set("im_tal", true);
                stand.uhr = MORGEN;
            }
        }
        self.wachsen();
    }

    fn klingen(&mut self) {
        let nacht = {
            let u = spielstand::spielstand().bind().uhr;
            u > 0.1 && u < 0.64
        };
        let ton = if nacht { "tal_nacht_schleife" } else { "tal_schleife" };
        if self.ton != ton {
            self.ton = ton.to_string();
            klang::umgebung(ton, 6.0, -5.0);
        }
    }

    // ------------------------------------------------------------ Wie es schmeckt

    /// Das erste Mal ist das beste. Das weiß man immer erst beim zweiten.
    fn kosten(&mut self, sorte: i32, ort: Vector2) {
        let s = sorte.clamp(0, 2) as usize;
        let mut satt = [self.satt.x, self.satt.y, self.satt.z];
        let kraft = WENIGER.powf(satt[s]) * WENIGER.sqrt().powf((satt[0] + satt[1] + satt[2] - satt[s]) * 0.6);
        satt[s] += 1.0;
        self.satt = Vector3::new(satt[0], satt[1], satt[2]);
        self.gegessen += 1;
        self.schmeckt = kraft;
        let f = FRUECHTE[s];
        self.farbe = Color::from_rgb(f.0, f.1, f.2);
        klang::spiele("obst", -7.0 + 5.0 * (kraft - 1.0), 1.0, 0.05);
        if kraft > 0.3 {
            klang::spiele("schimmern", -12.0 + 16.0 * (kraft - 1.0), 0.9 + 0.25 * s as f32, 0.0);
        }
        let farbe = self.farbe;
        if let Some(p) = &mut self.funken {
            p.set_global_position(ort);
            p.set_amount(((44.0 * kraft) as i32).max(2));
            p.set_color(farbe.lerp(Color::WHITE, 0.35));
            p.restart();
        }
        let text = match self.gegessen {
            1 => "oh … oh das ist",
            2 => "auch gut",
            4 => "schmeckt nach … Obst",
            7 => "hm",
            _ => return,
        };
        self.denke(text);
        if self.gegessen == 1 {
            spielstand::geschafft(&self.to_gd().upcast());
        }
    }

    fn denke(&self, text: &str) {
        gedanken::denke(&self.to_gd().upcast(), &text.into());
    }

    // ------------------------------------------------------------ Bleiben

    /// Mit jeder Nacht wächst der Weg nach oben ein Stück weiter zu. Durch kommt er trotzdem.
    fn wachsen(&mut self) {
        let bild = [0, 1, 3, 5][self.naechte.clamp(0, 3) as usize];
        for r in self.base().get_tree().get_nodes_in_group("waechst").iter_shared() {
            if let Ok(mut r) = r.try_cast::<Sprite2D>() {
                r.set_frame(bild);
            }
        }
    }

    fn noch_eine_nacht(&mut self) {
        self.naechte += 1;
        self.satt *= 1.0 - ERHOLT;
        spielstand::spielstand().bind_mut().welt.set("tal/naechte", self.naechte);
        self.wachsen();
        match self.naechte {
            1 => self.denke("gut geschlafen … hier"),
            2 => self.denke("wieder schön"),
            _ => {}
        }
        if self.naechte >= NAECHTE && !self.bleibt {
            self.bleibt = true;
            let ich = self.to_gd();
            godot::task::spawn(async move {
                let _ = Self::bleiben(ich).await;
            });
        }
    }

    /// Er steht auf und setzt sich an den Stamm. Dann kommen die Tage und gehen wieder.
    async fn bleiben(mut ich: Gd<Self>) -> Result<(), Weg> {
        warte(&ich, 0.05).await?;
        let mut er = ich.bind().gebiet.bind().hauptperson.clone();
        let mut kamera = ich.bind().gebiet.bind().kamera.clone();
        // Erst wach werden lassen, das macht der Tageslauf.
        while ich.bind().tageslauf.bind().schlaeft {
            warte(&ich, 0.1).await?;
        }
        spielstand::spielstand().bind_mut().welt.set("tal/naechte", 0);
        klang::musik("musik_bleiben", -4.0, 0.0);
        warte(&ich, 1.0).await?;
        er.bind_mut().steuerbar = false;
        er.bind_mut().fuehren();
        let koerper = er.bind().koerper.clone();
        let ziel = ich.bind().sitzplatz;
        let weg = ziel - er.get_global_position().x;
        er.bind_mut().blick = if weg < 0.0 { -1.0 } else { 1.0 };
        koerper.clone().bind_mut().zeige("laufen", 0.7);
        blende(&ich, &er, "global_position:x", ziel.to_variant(), (weg.abs() / 46.0) as f64).await?;
        er.bind_mut().blick = 1.0;
        koerper.clone().bind_mut().spiele_neu("hinsetzen", 1.0);
        warte(&ich, 1.4).await?;
        koerper.clone().bind_mut().zeige("sitzen", 1.0);
        let mitte = er.get_global_position() + Vector2::new(30.0, -74.0);
        kamera.bind_mut().fahre_zurueck(mitte, 0.72, 18.0);
        ich.clone().bind_mut().denke("morgen vielleicht");
        // Fünf Tage in einer halben Minute
        let mut seit = 0.0;
        while seit < 30.0 {
            warte(&ich, 0.016).await?;
            let schritt = ich.get_physics_process_delta_time() as f32;
            seit += schritt;
            let tempo = 0.16 * sanft(1.0, 6.0, seit) * (1.0 - 0.6 * sanft(22.0, 30.0, seit));
            let mut stand = spielstand::spielstand();
            let uhr = stand.bind().uhr;
            stand.bind_mut().uhr = (uhr + tempo * schritt).rem_euclid(1.0);
        }
        let dunst = ich.bind().dunst.clone().ok_or(Weg)?;
        blende(&ich, &dunst, "color", Color::from_rgba(0.86, 0.94, 0.82, 0.9).to_variant(), 4.0).await?;
        ich.bind_mut().gebiet.signals().weiter().emit("bleiben", Color::from_rgb(0.86, 0.94, 0.82), 1.6, 2.6);
        Ok(())
    }

    /// Für den Bot: wie es um das Zicklein steht.
    #[func]
    fn kitz(&self) -> GString {
        let k = self.base().get_tree().get_first_node_in_group("kitz");
        k.and_then(|k| k.try_cast::<Kitz>().ok()).map_or("".into(), |k| k.bind().was())
    }
}
