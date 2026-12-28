//! Seine Stadt. Alle gehen ihrem Tag nach. Nach dem Gespräch mit der Nachbarin geht die Treppe auf, und
//! auf der Bank ganz oben endet der Abschnitt.

use godot::classes::canvas_item::TextureFilter;
use godot::classes::{AnimatedSprite2D, CanvasItem, INode, Input, Node, Shader, ShaderMaterial, Sprite2D};
use godot::prelude::*;

use crate::figuren::held::{Held, Zustand};
use crate::figuren::npc::Npc;
use crate::gebiete::abendgang::Abendgang;
use crate::gebiete::ball::Ball;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::stoerungen::Stoerungen;
use crate::gebiete::treppe::Treppe;
use crate::hilfe::{self, Weg, blende, vorzeichen, warte};
use crate::spiel::{dialog, klang};

/// So nah an der Bank kann er sich setzen.
const SITZWEITE: f32 = 17.0;
/// Bleibt er so lange davor stehen, setzt er sich von selbst.
const VON_SELBST: f32 = 6.0;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Stadt {
    /// Abstand der Glockenschläge in Sekunden.
    #[export]
    #[init(val = 24.0)]
    pub glocke_alle: f32,
    /// Nach diesem Gespräch geht es zur Treppe.
    #[export]
    #[init(val = "nachbarin".into())]
    pub letztes_gespraech: GString,

    /// Mitte des Bildes, wenn die Kamera ganz zurückgefahren ist, und wie groß dann alles noch ist.
    #[export_group(name = "Totale")]
    #[export]
    #[init(val = Vector2::new(2500.0, -103.0))]
    pub totale_mitte: Vector2,
    #[export]
    #[init(val = 0.32)]
    pub totale_zoom: f32,
    /// Sekunden für die Fahrt und für die Stille danach.
    #[export]
    #[init(val = 14.0)]
    pub totale_dauer: f32,
    #[export]
    #[init(val = 6.0)]
    pub totale_stille: f32,

    #[init(val = 9.0)]
    bis_glocke: f32,
    vor_der_bank: f32,
    sitzt: bool,
    oben: bool,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Treppe")]
    treppe: OnReady<Gd<Treppe>>,
    #[init(node = "../Welt/BankOben")]
    bank: OnReady<Gd<Sprite2D>>,
    #[init(node = "../Figuren/Held")]
    held: OnReady<Gd<Held>>,
    #[init(node = "../Figuren/Ball")]
    ball: OnReady<Gd<Ball>>,
    #[init(node = "../Stoerungen")]
    stoerungen: OnReady<Gd<Stoerungen>>,
    #[init(node = "../Abendgang")]
    abendgang: OnReady<Gd<Abendgang>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Stadt {
    fn ready(&mut self) {
        dialog::dialog().signals().beendet().connect_other(&*self, Self::nach_gespraech);
        self.gebiet.signals().bereit().connect_other(&*self, Self::bereit);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.sitzt {
            return;
        }
        self.bis_glocke -= delta;
        if self.bis_glocke <= 0.0 {
            self.bis_glocke = self.glocke_alle;
            // Mit dem Schlag geht ein Zug durch alle Fäden zugleich. Niemand schaut auf.
            klang::spiele("stadt_glocke", -13.0, 1.0, 0.0);
            for mut b in bewohner(&self.to_gd().upcast()) {
                b.bind_mut().ruck(0.7);
            }
        }
        self.wind_oben();
        self.bank_pruefen(delta);
    }
}

#[godot_api]
impl Stadt {
    /// Mitten hinein, nur für Testsprünge: Das Gespräch ist schon vorbei.
    fn bereit(&mut self) {
        if self.gebiet.bind().einstieg != "treppe" {
            return;
        }
        self.held.set_global_position(Vector2::new(2040.0, 200.0));
        self.gebiet.bind().kamera.clone().bind_mut().springen();
        self.stoerungen.bind_mut().ueberspringen();
        let name = self.letztes_gespraech.clone();
        for mut b in bewohner(&self.to_gd().upcast()) {
            let mut b = b.bind_mut();
            b.gesprochen |= b.gespraech == name;
        }
        self.nach_gespraech(name);
    }

    fn nach_gespraech(&mut self, welches: GString) {
        if welches == self.letztes_gespraech {
            self.abendgang.bind_mut().beginnen();
        }
    }

    #[func]
    fn sitzt(&self) -> bool {
        self.sitzt
    }

    /// Über den Dächern hört man nur noch den Wind.
    fn wind_oben(&mut self) {
        let grenze = if self.oben { 130.0 } else { 100.0 };
        let oben = self.treppe.bind().drauf && self.held.get_global_position().y < grenze;
        if oben != self.oben {
            self.oben = oben;
            if oben {
                klang::umgebung("wind_schleife", 4.0, -9.0);
            } else {
                let (ton, db) = (self.gebiet.bind().umgebungston.to_string(), self.gebiet.bind().umgebung_db);
                klang::umgebung(&ton, 4.0, db);
            }
        }
    }

    fn bank_pruefen(&mut self, delta: f32) {
        let weg = self.held.get_global_position() - self.bank.get_global_position();
        let held = self.held.bind();
        let bereit = held.steuerbar && held.zustand == Zustand::Frei && self.held.is_on_floor();
        if !bereit || weg.x.abs() > SITZWEITE || weg.y.abs() > 12.0 {
            self.vor_der_bank = 0.0;
            return;
        }
        let steht = self.held.get_velocity().x.abs() < 2.0;
        self.vor_der_bank = if steht { self.vor_der_bank + delta } else { 0.0 };
        let input = Input::singleton();
        let will = input.is_action_just_pressed("hochziehen") || input.is_action_just_pressed("ducken");
        if !will && self.vor_der_bank < VON_SELBST {
            return;
        }
        drop(held);
        self.sitzt = true;
        self.gebiet.bind_mut().verlassen = true;
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::schluss(ich).await;
        });
    }

    async fn schluss(ich: Gd<Self>) -> Result<(), Weg> {
        let (gebiet, mut held) = (ich.bind().gebiet.clone(), ich.bind().held.clone());
        ich.bind().ball.clone().bind_mut().ablegen();
        held.bind_mut().steuerbar = false;
        held.bind_mut().fuehren();
        Self::hinsetzen(&ich, held).await?;

        warte(&ich, 2.6).await?;
        ich.bind().abendgang.clone().bind_mut().leise = true;
        let (mitte, zoom, dauer, stille) = {
            let s = ich.bind();
            (s.totale_mitte, s.totale_zoom, s.totale_dauer, s.totale_stille)
        };
        verkleinerbar(&gebiet.clone().upcast());
        for mut b in bewohner(&ich.clone().upcast()) {
            // Weit weg wirken die Fäden sonst zu kurz.
            b.bind_mut().faden.bind_mut().set_laenge(420.0);
        }
        gebiet.bind().kamera.clone().bind_mut().fahre_zurueck(mitte, zoom, dauer);
        klang::umgebung("", dauer * 0.8, 0.0);
        warte(&ich, (dauer + stille) as f64).await?;
        gebiet.signals().weiter().emit("ende", Color::from_rgb(0.03, 0.035, 0.045), 3.5, 1.6);
        Ok(())
    }

    /// Geht bis vor die Bank und setzt sich, mit dem Rücken zu uns.
    async fn hinsetzen(ich: &Gd<Self>, mut held: Gd<Held>) -> Result<(), Weg> {
        let bank = ich.bind().bank.get_global_position().x;
        let weg = bank - held.get_global_position().x;
        let mut koerper = held.bind().koerper.clone();
        if weg.abs() > 1.0 {
            held.bind_mut().blick = vorzeichen(weg);
            koerper.bind_mut().zeige("laufen", 0.7);
            blende(ich, &held, "position:x", bank.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        held.bind_mut().blick = 1.0;
        koerper.bind_mut().zeige("stehen", 1.0);
        warte(ich, 0.5).await?;
        // Er sitzt hinter der Lehne, also zwischen Geländer und Bank.
        held.set_z_index(-2);
        koerper.bind_mut().spiele_neu("hinsetzen", 1.0);
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(ich)?;
        klang::spiele("landung", -26.0, 1.4, 0.0);
        koerper.bind_mut().zeige("sitzen", 1.0);
        Ok(())
    }
}

/// Alle, die in der Stadt leben.
pub fn bewohner(knoten: &Gd<Node>) -> Vec<Gd<Npc>> {
    let gruppe = knoten.get_tree().get_nodes_in_group("bewohner");
    gruppe.iter_shared().filter_map(|b| b.try_cast::<Npc>().ok()).collect()
}

/// Gibt allen Bildern ein Material, mit dem sie beim Verkleinern nicht flimmern. In voller Größe sehen sie
/// damit genauso aus wie vorher.
fn verkleinerbar(gebiet: &Gd<CanvasItem>) {
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&load::<Shader>("res://gebiete/shader/stufenlos.gdshader"));
    let mut gebiet = gebiet.clone();
    gebiet.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS);
    let mut offen: Vec<Gd<Node>> = vec![gebiet.upcast()];
    while let Some(k) = offen.pop() {
        offen.extend(k.get_children().iter_shared());
        let ist_bild = k.clone().try_cast::<Sprite2D>().is_ok() || k.clone().try_cast::<AnimatedSprite2D>().is_ok();
        if let Ok(mut bild) = k.try_cast::<CanvasItem>()
            && ist_bild
            && bild.get_material().is_none()
        {
            bild.set_material(&material);
        }
    }
}
