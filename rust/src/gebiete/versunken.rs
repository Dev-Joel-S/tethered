//! Die versunkene Stadt. Sie ist viel älter als seine, aber die Straße ist dieselbe: dieselben Häuser in derselben
//! Reihenfolge, derselbe Brunnen, dieselbe Treppe. Und dort, wo er wohnt, steht auch hier ein Haus.

use godot::classes::{INode, Node, Node2D, Sprite2D, StaticBody2D};
use godot::prelude::*;

use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::sumpf::beleuchten;
use crate::gebiete::tageslauf::Tageslauf;
use crate::hilfe::{self, Weg, blende, hin_zu, warte};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

/// Er kommt am hellen Vormittag an.
const VORMITTAG: f32 = 0.76;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Versunken {
    /// Sein Zimmer, in der Welt.
    #[export]
    pub zimmer: Rect2,

    ton: String,
    /// Wie lange er schon in dem Zimmer ist.
    drin: f32,
    rastet: f32,
    #[var]
    pub hat_schluessel: bool,
    #[var]
    pub offen: bool,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Versunken {
    fn ready(&mut self) {
        let mut stand = spielstand::spielstand();
        let mut stand = stand.bind_mut();
        if !stand.welt.contains_key("in_der_tiefe") {
            stand.welt.set("in_der_tiefe", true);
            stand.uhr = VORMITTAG;
        }
        self.hat_schluessel = stand.welt.contains_key("tiefe/schluessel");
        self.offen = stand.welt.contains_key("tiefe/offen");
        drop(stand);
        self.ton = self.gebiet.bind().umgebungston.to_string();
        if self.hat_schluessel
            && let Some(mut s) = self.gebiet.try_get_node_as::<Node2D>("Welt/Schluessel")
        {
            s.queue_free();
        }
        if self.offen {
            self.base_mut().call_deferred("aufstellen", &[]);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let er = self.gebiet.bind().hauptperson.clone();
        let ort = er.get_global_position();
        self.klingen(er.bind().unter);
        beleuchten(&self.gebiet);
        self.greifen(ort, delta);
        self.am_gitter(ort, delta);
    }
}

#[godot_api]
impl Versunken {
    fn klingen(&mut self, unter: bool) {
        let ton = if unter { "tiefe_schleife" } else { "versunken_schleife" };
        if self.ton != ton {
            self.ton = ton.to_string();
            klang::umgebung(ton, if unter { 0.9 } else { 1.4 }, if unter { -3.0 } else { -6.0 });
        }
    }

    /// Der Schlüssel hängt, wo er bei ihm auch hängt. Die Hand weiß das, bevor er es weiß.
    fn greifen(&mut self, ort: Vector2, delta: f32) {
        let drin = self.zimmer.contains_point(ort - Vector2::new(0.0, 10.0));
        self.drin = if drin { self.drin + delta } else { 0.0 };
        if self.hat_schluessel || !drin || self.drin < 0.6 {
            return;
        }
        let Some(mut haken) = self.gebiet.try_get_node_as::<Node2D>("Welt/Schluessel") else {
            return;
        };
        if (haken.get_global_position() - ort + Vector2::new(0.0, 14.0)).length() > 27.0 {
            return;
        }
        self.hat_schluessel = true;
        spielstand::spielstand().bind_mut().welt.set("tiefe/schluessel", true);
        klang::spiele("schluessel", -9.0, 1.0, 0.03);
        haken.queue_free();
        gedanken::denke(&self.to_gd().upcast(), &"da hängt er … immer".into());
    }

    fn am_gitter(&mut self, ort: Vector2, delta: f32) {
        self.rastet = hin_zu(self.rastet, 0.0, delta);
        if self.offen || self.rastet > 0.0 {
            return;
        }
        let Some(gitter) = self.gebiet.try_get_node_as::<StaticBody2D>("Welt/Gitter") else {
            return;
        };
        let weg = gitter.get_global_position() - ort;
        if weg.x.abs() > 21.0 || weg.y.abs() > 30.0 {
            return;
        }
        if !self.hat_schluessel {
            self.rastet = 6.0;
            klang::spiele("tor", -14.0, 1.3, 0.05);
            gedanken::denke(&self.to_gd().upcast(), &"zu. der Schlüssel ist … zu Hause".into());
            return;
        }
        self.offen = true;
        spielstand::spielstand().bind_mut().welt.set("tiefe/offen", true);
        spielstand::geschafft(&self.to_gd().upcast());
        let ich = self.to_gd();
        godot::task::spawn(async move {
            let _ = Self::aufschliessen(ich).await;
        });
    }

    async fn aufschliessen(ich: Gd<Self>) -> Result<(), Weg> {
        warte(&ich, 0.02).await?;
        ich.bind().gebiet.bind().hauptperson.clone().bind_mut().zugreifen();
        klang::spiele("schluessel_2", -8.0, 0.9, 0.0);
        warte(&ich, 0.7).await?;
        klang::spiele("tor", -7.0, 1.0, 0.03);
        let gitter = ich.bind().gebiet.get_node_as::<Node2D>("Welt/Gitter");
        let bild = gitter.get_node_as::<Sprite2D>("Bild");
        blende(&ich, &bild, "scale:x", 0.16.to_variant(), 0.9).await?;
        ich.clone().bind_mut().aufstellen();
        Ok(())
    }

    #[func]
    fn aufstellen(&mut self) {
        let Some(mut gitter) = self.gebiet.try_get_node_as::<StaticBody2D>("Welt/Gitter") else {
            return;
        };
        gitter.set_collision_layer(0);
        if let Some(mut b) = gitter.try_get_node_as::<Sprite2D>("Bild") {
            b.set_scale(Vector2::new(0.16, 1.0));
        }
    }

    /// Nur für Prüfungen: wie spät es hier ist.
    #[func]
    fn uhr(&self) -> f32 {
        let _ = &self.tageslauf;
        hilfe::zahl(&spielstand::spielstand().bind().uhr.to_variant())
    }
}
