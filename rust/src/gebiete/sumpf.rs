//! Der Sumpf hinter dem See. Nebel, flaches Wasser, Stege, die nachgeben. Die großen Steine darin sind Tiere, siehe
//! brocken.rs. Unter den dichten Bäumen in der Mitte ist es auch am Tag dunkel, dort leuchten nur die Glühwürmchen.

use godot::classes::{INode, Node, Node2D};
use godot::prelude::*;

use crate::gebiete::auf_dem_see::AufDemSee;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::kochstelle::Kochstelle;
use crate::gebiete::tageslauf::Tageslauf;
use crate::hilfe::{lerp, sanft};
use crate::spiel::{klang, spielstand};

/// Früh am Morgen kommt er an.
const MORGEN: f32 = 0.74;
const ABEND: f32 = 0.965;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Sumpf {
    /// Wo es unter den Bäumen dunkel wird, ganz dunkel ist, heller wird und wieder hell ist (x).
    #[export]
    pub dunkel: Vector4,

    ton: String,
    auf_dem_see: Option<Gd<AufDemSee>>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Sumpf {
    fn ready(&mut self) {
        let mut stand = spielstand::spielstand();
        let mut stand = stand.bind_mut();
        if !stand.welt.contains_key("im_sumpf") {
            stand.welt.set("im_sumpf", true);
            // Hat er am See geschlafen, ist es früh. Sonst wird es gerade Abend.
            stand.uhr = if stand.im_land.is_none_or(|l| l.zeit > 1.5) { MORGEN } else { ABEND };
        }
        self.ton = self.gebiet.bind().umgebungston.to_string();
        self.auf_dem_see = self.base().try_get_node_as::<AufDemSee>("../AufDemSee");
        self.base_mut().set_physics_process_priority(120);
    }

    fn physics_process(&mut self, _delta: f64) {
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        let d = self.dunkel;
        let schatten = sanft(d.x, d.y, x) * (1.0 - sanft(d.z, d.w, x));
        self.tageslauf.bind_mut().schatten = schatten;
        self.beleuchten();
        self.klingen(schatten);
    }
}

#[godot_api]
impl Sumpf {
    /// Alles, was hier leuchtet. Die nächsten zuerst, mehr als zehn gehen nicht.
    fn beleuchten(&mut self) {
        let bild = self.gebiet.get_viewport().map(|v| v.get_canvas_transform()).unwrap_or_default();
        let baum = self.base().get_tree();
        let mut alle: Vec<Vector4> = Vec::new();
        for l in baum.get_nodes_in_group("leuchtet").iter_shared() {
            let mut l = l;
            if let Ok(lampen) = l.call("lampen", &[]).try_to::<PackedVector4Array>() {
                alle.extend(lampen.as_slice());
            }
        }
        for l in baum.get_nodes_in_group("hell").iter_shared() {
            let Ok(mut l) = l.try_cast::<Node2D>() else {
                continue;
            };
            let weit = crate::hilfe::zahl(&l.call("haelt_ab", &[]));
            if weit > 0.0 {
                let ort = l.get_global_position();
                alle.push(Vector4::new(ort.x, ort.y - 8.0, weit * 1.5, 1.0));
            }
        }
        let kochstelle = self.gebiet.try_get_node_as::<Kochstelle>("Welt/Kochstelle");
        if let Some(k) = kochstelle {
            let ort = k.get_global_position();
            let (kraft, schein) = (k.bind().feuer, k.bind().glimmen());
            alle.push(Vector4::new(ort.x, ort.y - 12.0, lerp(26.0, 150.0, kraft), lerp(schein, 1.0, kraft)));
        }
        let mitte = self.gebiet.bind().kamera.get_screen_center_position().x;
        alle.retain(|l| (l.x - mitte).abs() < 260.0 + l.z);
        alle.sort_by(|a, b| (a.x - mitte).abs().total_cmp(&(b.x - mitte).abs()));
        let lampen: Vec<Vector4> = alle
            .iter()
            .map(|l| {
                let ort = bild * Vector2::new(l.x, l.y);
                Vector4::new(ort.x, ort.y, l.z, l.w)
            })
            .collect();
        self.gebiet.bind_mut().lampen(&lampen);
    }

    fn klingen(&mut self, schatten: f32) {
        let nacht = {
            let u = spielstand::spielstand().bind().uhr;
            u > 0.12 && u < 0.62
        };
        let still = self.auf_dem_see.as_ref().is_some_and(|a| a.bind().alles_still());
        let (ton, laut) = if still {
            ("", 0.0)
        } else if schatten > 0.5 || nacht {
            ("sumpf_nacht_schleife", -6.0)
        } else {
            ("sumpf_schleife", -6.0)
        };
        if self.ton != ton {
            self.ton = ton.to_string();
            klang::umgebung(ton, if ton.is_empty() { 3.0 } else { 6.0 }, laut);
        }
    }
}
