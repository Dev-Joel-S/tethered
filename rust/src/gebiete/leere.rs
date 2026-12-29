//! Aufprall und Leere. Die Hauptperson liegt still, wacht auf, hält das Stück Faden und lässt es fallen.

use godot::classes::{ColorRect, INode, Node};
use godot::prelude::*;

use crate::faden::Faden;
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::gebiete::gebiet::Gebiet;
use crate::hilfe::{Weg, blende, lade_szene, noch_da, warte};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Leere {
    /// So lange liegt er reglos da, nur Wind.
    #[export]
    #[init(val = 7.0)]
    pub stille: f64,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Lider/Flaeche")]
    lider: OnReady<Gd<ColorRect>>,
    #[init(node = "../Welt")]
    welt: OnReady<Gd<Node2D>>,
    #[init(node = "../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,
    /// Das abgerissene Stück, solange er es in der Hand hat.
    in_der_hand: Option<Gd<Faden>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Leere {
    fn ready(&mut self) {
        // Nach der Hauptperson, damit das Stück Faden genau in der Hand bleibt.
        self.base_mut().set_physics_process_priority(20);
        self.gebiet.signals().bereit().connect_other(&*self, Self::bereit);
    }

    fn physics_process(&mut self, _delta: f64) {
        let mut ort = self.hauptperson.get_global_position();
        if ort.x < 96.0 {
            ort.x = 96.0;
            self.hauptperson.set_global_position(ort);
        }
        let hand = self.hand();
        if let Some(stueck) = &mut self.in_der_hand {
            stueck.set_global_position(hand);
        }
    }
}

#[godot_api]
impl Leere {
    fn bereit(&mut self) {
        if self.gebiet.bind().einstieg == "leere" {
            self.hauptperson.set_global_position(Vector2::new(230.0, 200.0));
            let mut kamera = self.gebiet.bind().kamera.clone();
            kamera.bind_mut().springen();
            klang::umgebung("leere_schleife", 3.0, 0.0);
            return;
        }
        // Dort unten ist er erst einmal allein.
        self.gebiet.bind_mut().katze_darf(false);
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::aufwachen(ich).await;
        });
    }

    fn hand(&self) -> Vector2 {
        let hauptperson = self.hauptperson.bind();
        self.hauptperson.get_global_position() + hauptperson.koerper.get_position() + hauptperson.koerper.bind().hand()
    }

    async fn aufwachen(mut ich: Gd<Self>) -> Result<(), Weg> {
        let mut hauptperson = ich.bind().hauptperson.clone();
        let mut koerper = hauptperson.bind().koerper.clone();
        let stille = ich.bind().stille;
        hauptperson.bind_mut().fuehren();
        koerper.bind_mut().zeige("liegen", 1.0);
        klang::umgebung("wind_schleife", 1.0, 0.0);
        warte(&ich, stille).await?;
        Self::blinzeln(&ich, true).await?;
        warte(&ich, 0.6).await?;
        Self::spiele(&ich, &mut koerper, "aufwachen").await?;
        warte(&ich, 1.1).await?;
        Self::spiele(&ich, &mut koerper, "kopf_fassen").await?;
        warte(&ich, 0.7).await?;

        // Das abgerissene Stück. Kein Gegenstand, er lässt es einfach fallen.
        let mut stueck = lade_szene("res://faden/faden.tscn").cast::<Faden>();
        {
            let mut f = stueck.bind_mut();
            f.oben_frei = true;
            f.set_laenge(14.0);
            f.dicke = crate::faden::FEIN;
            f.abschnitte = 7;
            f.wind = 2.0;
            f.boden_y = 199.0;
        }
        stueck.set_z_index(12);
        let mut welt = ich.bind().welt.clone();
        welt.add_child(&stueck);
        let hand = ich.bind().hand();
        stueck.set_global_position(hand);
        ich.bind_mut().in_der_hand = Some(stueck.clone());
        Self::spiele(&ich, &mut koerper, "faden_halten").await?;
        warte(&ich, 2.4).await?;
        koerper.bind_mut().spiele_neu("fallen_lassen", 1.0);
        warte(&ich, 0.35).await?;
        ich.bind_mut().in_der_hand = None;
        stueck.bind_mut().loslassen();
        warte(&ich, 2.2).await?;
        Self::blinzeln(&ich, false).await?;
        warte(&ich, 0.5).await?;
        Self::spiele(&ich, &mut koerper, "aufstehen").await?;
        hauptperson.bind_mut().freigeben();
        klang::umgebung("leere_schleife", 9.0, 0.0);
        ich.bind().gebiet.clone().bind_mut().katze_darf(true);
        Ok(())
    }

    /// Spielt eine Bewegung und wartet, bis sie zu Ende ist.
    async fn spiele(ich: &Gd<Self>, koerper: &mut Gd<Koerper>, bewegung: &str) -> Result<(), Weg> {
        koerper.bind_mut().spiele_neu(bewegung, 1.0);
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        noch_da(ich)
    }

    /// Lider zu, Lider auf. Dazwischen wechselt die Kamera die Nähe.
    async fn blinzeln(ich: &Gd<Self>, nah: bool) -> Result<(), Weg> {
        let lider = ich.bind().lider.clone();
        let mut kamera = ich.bind().gebiet.bind().kamera.clone();
        blende(ich, &lider, "color:a", 1.0.to_variant(), 0.28).await?;
        kamera.bind_mut().nah(nah);
        warte(ich, 0.3).await?;
        blende(ich, &lider, "color:a", 0.0.to_variant(), 0.7).await
    }
}
