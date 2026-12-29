//! Ein alter Spielkasten auf der Straße. Er geht hin, und wir sehen in das Fenster, siehe kastenspiel.rs. Wer ein paar
//! Augenblicke nach links oder rechts drückt, geht wieder weg. Hat er alle drei Runden geschafft, fällt unten etwas
//! heraus.

use godot::classes::{CanvasLayer, Input, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::kastenspiel::Kastenspiel;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe::{self, hin_zu, lebt, vorzeichen, zufall};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

const NAH: f32 = 26.0;
const GEHT: f32 = 44.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Kasten {
    /// Er spielt weiter, auch wenn niemand drückt. Und wer falsch drückt, merkt nichts davon.
    #[export]
    pub von_allein: bool,
    /// Er leuchtet und blinkt nicht. In der Stadt zieht nichts den Blick auf sich.
    #[export]
    pub dunkel: bool,
    /// Was ihm danach durch den Kopf geht.
    #[export]
    pub gedanke: GString,

    zeit: f32,
    #[init(val = 3.0)]
    bimmelt: f32,
    geht_hin: bool,
    ebene: Option<Gd<CanvasLayer>>,
    #[var]
    pub spiel: Option<Gd<Kastenspiel>>,
    #[init(node = "Bild")]
    bild: OnReady<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Kasten {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("kasten");
        if self.dunkel
            && let Some(mut schein) = self.base().try_get_node_as::<Node>("Schein")
        {
            schein.queue_free();
        }
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.auswerfen();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        let blinkt = if self.dunkel { 0 } else { (self.zeit * 2.2) as i32 % 2 };
        self.bild.set_frame(1 + blinkt);
        if self.geht_hin {
            self.hingehen(delta);
            return;
        }
        if lebt(&self.spiel).is_some() {
            return;
        }
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        // Von Weitem hört man ihn ab und zu bimmeln.
        self.bimmelt -= delta;
        if self.bimmelt < 0.0 {
            self.bimmelt = zufall(6.0, 11.0);
            let ort = self.to_gd().upcast();
            klang::spiele_bei(&ort, "gloeckchen", -24.0, 330.0, 0.02);
        }
        if weg.x.abs() > NAH || weg.y.abs() > 12.0 || !Input::singleton().is_action_just_pressed("hochziehen") {
            return;
        }
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar
                && !er.haende_voll
                && !er.auswahl_offen
                && er.zustand == Zustand::Frei
                && self.hauptperson.is_on_floor()
        };
        if kann {
            self.hauptperson.bind_mut().fuehren();
            self.geht_hin = true;
        }
    }
}

#[godot_api]
impl Kasten {
    fn hingehen(&mut self, delta: f32) {
        // Er stellt sich davor, mit dem Rücken zu uns.
        let ziel = self.base().get_global_position().x;
        let mut ort = self.hauptperson.get_global_position();
        let weg = ziel - ort.x;
        let mut koerper = self.hauptperson.bind().koerper.clone();
        if weg.abs() > 0.5 {
            self.hauptperson.bind_mut().blick = vorzeichen(weg);
            koerper.bind_mut().zeige("laufen", 0.6);
            ort.x = hin_zu(ort.x, ziel, GEHT * delta);
            self.hauptperson.set_global_position(ort);
            return;
        }
        self.geht_hin = false;
        koerper.stop();
        koerper.set_animation("hinsetzen");
        koerper.set_frame(0);
        self.aufmachen();
    }

    fn aufmachen(&mut self) {
        let mut ebene = CanvasLayer::new_alloc();
        ebene.set_layer(50);
        let mut spiel = Kastenspiel::new_alloc();
        spiel.bind_mut().von_allein = self.von_allein;
        spiel.signals().verlassen().connect_other(&*self, Self::zumachen);
        spiel.signals().gewonnen().connect_other(&*self, Self::gewonnen);
        ebene.add_child(&spiel);
        self.base_mut().add_child(&ebene);
        self.ebene = Some(ebene);
        self.spiel = Some(spiel);
        klang::spiele("schalter", -12.0, 1.1, 0.0);
    }

    fn zumachen(&mut self) {
        if let Some(mut ebene) = self.ebene.take() {
            ebene.queue_free();
        }
        self.spiel = None;
        self.hauptperson.bind_mut().freigeben();
        if !self.gedanke.is_empty() {
            gedanken::denke(&self.to_gd().upcast(), &std::mem::take(&mut self.gedanke));
        }
    }

    fn gewonnen(&mut self) {
        let ich = self.to_gd().upcast();
        if !self.von_allein && spielstand::gemerkt(&ich).is_none() {
            spielstand::merke(&ich, true);
            spielstand::geschafft(&ich);
            klang::spiele("blech", -13.0, 1.5, 0.0);
            self.auswerfen();
        }
    }

    /// Der kleine Blechmann liegt vor dem Kasten.
    fn auswerfen(&mut self) {
        let mut mann = Wurfding::new_alloc();
        {
            let mut m = mann.bind_mut();
            m.textur = Some(load::<Texture2D>("res://assets/grafik/kasten/blechmann.png"));
            m.weite = 180.0;
        }
        mann.set_name("Blechmann");
        mann.set_position(Vector2::new(24.0, -11.5));
        mann.set_z_index(8);
        self.base_mut().call_deferred("add_child", &[mann.to_variant()]);
    }
}
