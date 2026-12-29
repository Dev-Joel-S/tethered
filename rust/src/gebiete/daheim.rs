//! Sein Zimmer in der Stadt. Es brennt noch Licht, und macht er es aus, ist es am nächsten Abend wieder an. Am Fenster
//! sitzt die Spinne, jeden Abend dieselbe, jeden Abend an derselben Stelle.

use godot::classes::{INode2D, Input, Node2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::moebel::Wohnung;
use crate::hilfe::{self, hin_zu, mit_alpha};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

const GREIFWEITE: f32 = 13.0;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Daheim {
    /// Das Haus von außen, wenn drinnen kein Licht mehr brennt.
    #[export]
    pub haus_aus: Option<Gd<Texture2D>>,
    haus_an: Option<Gd<Texture2D>>,

    #[var]
    #[init(val = true)]
    pub licht: bool,
    hell: f32,
    seit: f32,
    /// Was ihm hier drin gleich durch den Kopf geht.
    gleich: Option<(f32, &'static str)>,

    #[init(node = "../Haus11")]
    haus: OnReady<Gd<Sprite2D>>,
    #[init(node = "Zimmer")]
    zimmer: OnReady<Gd<Wohnung>>,
    #[init(node = "Dunkel")]
    dunkel: OnReady<Gd<Sprite2D>>,
    #[init(node = "Lampe")]
    lampe: OnReady<Gd<Sprite2D>>,
    #[init(node = "Lampe/Licht")]
    schein: OnReady<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Daheim {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.haus_an = self.haus.get_texture();
        self.hell = 1.0;
        self.zimmer.signals().betreten().connect_other(&*self, Self::betreten);
        self.zeigen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        let offen = self.zimmer.bind().wie_offen();
        if let Some((dann, was)) = self.gleich {
            self.gleich = Some((dann - delta, was)).filter(|g| g.0 > 0.0);
            if self.gleich.is_none() && offen > 0.0 {
                gedanken::denke(&self.to_gd().upcast(), &was.into());
            }
        }
        let vorher = self.hell;
        self.hell = hin_zu(self.hell, self.licht as i32 as f32, delta * 9.0);
        if offen > 0.0 || vorher != self.hell {
            self.zeigen();
            self.schalten();
            self.spinne_sehen();
        }
    }
}

#[godot_api]
impl Daheim {
    /// Hier ist er schon, wenn er aufwacht.
    pub fn aufwachen(&mut self) {
        self.zimmer.bind_mut().gleich_offen();
        self.zeigen();
        let abende = spielstand::spielstand().bind().abende;
        let was = if merkmal("licht_aus") {
            "das hab ich doch … aus. gemacht"
        } else if abende < 2 {
            "noch mal … Abend"
        } else {
            "wieder … wieder"
        };
        self.gleich = Some((5.6, was));
        merken("licht_aus", false);
    }

    fn betreten(&mut self) {
        self.gleich = if merkmal("licht_aus") {
            merken("licht_aus", false);
            Some((1.0, "das hab ich doch … aus. gemacht"))
        } else if !merkmal("daheim") {
            Some((1.0, "das ist … mein Zeug"))
        } else {
            None
        };
        merken("daheim", true);
    }

    fn schalten(&mut self) {
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar && !er.haende_voll && er.zustand == Zustand::Frei && self.hauptperson.is_on_floor()
        };
        let weg = self.hauptperson.get_global_position().x - self.lampe.get_global_position().x;
        if !kann
            || weg.abs() > GREIFWEITE
            || !self.zimmer.bind().ganz_offen()
            || !Input::singleton().is_action_just_pressed("hochziehen")
        {
            return;
        }
        self.licht = !self.licht;
        klang::spiele("schalter", -15.0, 1.2, 0.04);
        self.hauptperson.bind_mut().zugreifen();
        merken("licht_aus", !self.licht);
        if !self.licht && !merkmal("licht_gefragt") {
            merken("licht_gefragt", true);
            self.gleich = Some((0.8, "wer hat … das angelassen"));
        }
        let bild = if self.licht { self.haus_an.clone() } else { self.haus_aus.clone() };
        if let Some(bild) = bild {
            self.haus.set_texture(&bild);
        }
    }

    /// Dieselbe Spinne, derselbe Mond. Erst am zweiten Abend fällt es ihm auf.
    fn spinne_sehen(&mut self) {
        let weg = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        let kennt = spielstand::spielstand().bind().abende > 0;
        if kennt && !self.licht && self.gleich.is_none() && weg.abs() < 26.0 && !merkmal("spinne") {
            merken("spinne", true);
            self.gleich = Some((1.4, "die saß da … gestern auch"));
        }
    }

    fn zeigen(&mut self) {
        let offen = self.zimmer.bind().wie_offen();
        let (hell, licht) = (self.hell, self.licht);
        self.dunkel.set_modulate(mit_alpha(Color::WHITE, offen * (1.0 - hell)));
        self.lampe.set_self_modulate(mit_alpha(Color::WHITE, offen));
        self.lampe.set_frame(!licht as i32);
        self.schein.set_modulate(mit_alpha(Color::WHITE, offen * hell));
        self.schein.set_visible(offen * hell > 0.0);
    }

    /// Für die Spinne: wie deutlich man drinnen etwas sieht.
    pub fn sicht(&self) -> f32 {
        self.zimmer.bind().wie_offen()
    }
}

pub fn merkmal(name: &str) -> bool {
    spielstand::spielstand().bind().welt.get(format!("daheim/{name}")).is_some_and(|w| w.booleanize())
}

fn merken(name: &str, wert: bool) {
    spielstand::spielstand().bind_mut().welt.set(format!("daheim/{name}"), wert);
}

/// Sie lässt sich herunter, wartet und klettert wieder hinauf. Der Abend gibt vor, wann.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Spinne {
    #[export]
    pub bild: Option<Gd<Texture2D>>,
    #[export]
    #[init(val = 15.0)]
    pub tief: f32,

    zeit: f32,
    #[init(node = "..")]
    daheim: OnReady<Gd<Daheim>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Spinne {
    fn physics_process(&mut self, delta: f64) {
        self.zeit += delta as f32;
        let sicht = self.daheim.bind().sicht();
        self.base_mut().set_modulate(mit_alpha(Color::WHITE, sicht));
        self.base_mut().set_visible(sicht > 0.0);
        if sicht > 0.0 {
            self.base_mut().queue_redraw();
        }
    }

    fn draw(&mut self) {
        let (y, laeuft) = self.stelle();
        let Some(bild) = self.bild.clone() else {
            return;
        };
        let nr = if laeuft { (self.zeit * 7.0) as i32 % 2 } else { 0 };
        let mut ich = self.base_mut();
        ich.draw_rect(Rect2::from_components(0.0, 0.0, 1.0, y), Color::from_rgba(0.8, 0.84, 0.82, 0.55));
        let von = Rect2::from_components(nr as f32 * 8.0, 0.0, 8.0, 7.0);
        ich.draw_texture_rect_region(&bild, Rect2::from_components(-3.0, y, 8.0, 7.0), von);
    }
}

#[godot_api]
impl Spinne {
    /// Wie tief sie gerade hängt, und ob sie sich bewegt.
    fn stelle(&self) -> (f32, bool) {
        let t = self.zeit % 26.0;
        let teil = match t {
            t if t < 5.0 => t / 5.0,
            t if t < 14.0 => 1.0,
            t if t < 21.0 => 1.0 - (t - 14.0) / 7.0,
            _ => 0.0,
        };
        ((2.0 + teil * self.tief).round(), teil > 0.0 && teil < 1.0)
    }

    #[func]
    fn tiefe(&self) -> f32 {
        self.stelle().0
    }
}
