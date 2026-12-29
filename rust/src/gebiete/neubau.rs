//! Das Viertel hinter der Terrasse. Alles ist fertig, und noch nie hat jemand hier gewohnt. Während er hindurchgeht,
//! wird es Nacht und wieder Morgen. Am Ende hört die Straße auf, und die Sonne geht auf. Danach geht es weiter ins
//! offene Land.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::verrueckter::Verrueckter;
use crate::gebiete::aufzug::Aufzug;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::kleinigkeit::Kleinigkeit;
use crate::gebiete::moebel;
use crate::gebiete::strassenlampe::Strassenlampe;
use crate::gebiete::tageszeit::AUFGANG;
use crate::hilfe::{Weg, lade_szene, lebt, lerp, mit_alpha, sanft, warte, wurf, zufall};
use crate::spiel::{klang, spielstand};

/// So weit ist der Tag am Schluss.
const MORGEN: f32 = 0.775;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Neubau {
    /// Stellen (x) und Tageszeit dort. Dazwischen geht es gleichmäßig weiter.
    #[export]
    #[init(val = PackedVector2Array::from([
        Vector2::new(0.0, 0.03), Vector2::new(620.0, 0.26), Vector2::new(1420.0, 0.56), Vector2::new(1700.0, 0.62),
        Vector2::new(2664.0, 0.66), Vector2::new(3084.0, 0.695),
    ]))]
    pub zeiten: PackedVector2Array,
    /// So schnell läuft das Licht eine Laterne weiter (Bildpunkte je Sekunde).
    #[export]
    #[init(val = 210.0)]
    pub lichtwelle: f32,
    /// Irgendwo dazwischen (x) kommt der Verrückte.
    #[export]
    #[init(val = Vector2::new(1010.0, 1200.0))]
    pub ueberfall: Vector2,
    /// Hier bleibt die Hauptperson stehen und schaut (x).
    #[export]
    #[init(val = 3104.0)]
    pub ende: f32,
    /// Dazwischen (x) hören die Häuser im Hintergrund auf, und das Land wird frei.
    #[export]
    #[init(val = Vector2::new(2694.0, 2964.0))]
    pub weite: Vector2,
    #[export]
    #[init(val = 15.0)]
    pub sonnenaufgang: f32,

    weit: f32,
    zeit: f32,
    strom: Option<f32>,
    ueberfall_bei: f32,
    er: Option<Gd<Verrueckter>>,
    schluss: Option<f32>,
    /// So spät ist es, wenn die Sonne da ist. Kommt er später noch einmal her, ist es so spät wie im offenen Land.
    #[init(val = MORGEN)]
    morgen_um: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Schaltkasten")]
    kasten: OnReady<Gd<Kleinigkeit>>,
    #[init(node = "../Welt/Aufzug")]
    aufzug: OnReady<Gd<Aufzug>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Neubau {
    fn ready(&mut self) {
        if self.gebiet.bind().einstieg == "zurueck" {
            self.zurueck();
        } else {
            self.ueberfall_bei = zufall(self.ueberfall.x, self.ueberfall.y);
        }
        self.kasten.signals().bemerkt().connect_other(&*self, |ich: &mut Self| ich.strom = Some(0.0));
        self.gebiet.signals().bereit().connect_other(&*self, Self::licht);
        // Nach der Kamera, sonst hinken die Lichtkreise der Laternen hinterher.
        self.base_mut().set_physics_process_priority(110);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        self.weit = self.weit.max(x);
        if let Some(seit) = &mut self.strom {
            *seit += delta;
            let (kasten, weite) = (self.kasten.get_global_position().x, *seit * self.lichtwelle);
            for mut l in self.lampen() {
                if (l.get_global_position().x - kasten).abs() < weite {
                    l.bind_mut().anschalten();
                }
            }
        }
        if self.ueberfall_bei > 0.0 && x > self.ueberfall_bei {
            self.ueberfall_bei = 0.0;
            self.auftauchen();
        }
        // Auf die Baustelle folgt er nicht.
        if x > self.aufzug.get_global_position().x - 190.0
            && let Some(mut er) = lebt(&self.er)
        {
            er.bind_mut().fliehen(true);
        }
        if let Some(seit) = &mut self.schluss {
            *seit += delta;
        } else if x > self.ende {
            self.schluss = Some(0.0);
            self.gebiet.bind_mut().verlassen = true;
            let ich = self.to_gd();
            let _frei = self.base_mut();
            godot::task::spawn(async move {
                let _ = Self::morgen(ich).await;
            });
        }
        self.licht();
        let frei = sanft(self.weite.x, self.weite.y, x);
        for (name, a) in [
            ("Hintergrund/Fern", 1.0 - frei),
            ("Hintergrund/Mitte", 1.0 - frei),
            ("Hintergrund/Weite", frei),
            ("Hintergrund/Wiese", frei),
            ("Vordergrund/Vorn", 1.0 - frei),
        ] {
            let mut ebene = self.gebiet.get_node_as::<Node2D>(name);
            ebene.set_visible(a > 0.0);
            let ton = mit_alpha(ebene.get_modulate(), a);
            ebene.set_modulate(ton);
        }
    }
}

#[godot_api]
impl Neubau {
    /// Er kommt aus dem offenen Land zurück. Der Strom ist an, und es ist so spät wie dort.
    fn zurueck(&mut self) {
        let zeit = spielstand::spielstand().bind().im_land.map_or(MORGEN, |l| l.zeit);
        self.morgen_um = if zeit > 1.0 { zeit - 1.0 } else { zeit };
        self.weit = self.ende;
        (self.schluss, self.strom) = (Some(self.sonnenaufgang), Some(60.0));
        let mut gebiet = self.gebiet.bind_mut();
        gebiet.hereinlaufen = false;
        gebiet.umgebungston = "land_schleife".into();
        gebiet.umgebung_db = -6.0;
        gebiet.musik = GString::new();
        let x = gebiet.breite - 30.0;
        drop(gebiet);
        let mut hauptperson = self.gebiet.get_node_as::<Hauptperson>("Figuren/Hauptperson");
        let y = hauptperson.get_position().y;
        hauptperson.set_position(Vector2::new(x, y));
        hauptperson.bind_mut().blick = -1.0;
    }

    fn lampen(&self) -> Vec<Gd<Strassenlampe>> {
        let gruppe = self.base().get_tree().get_nodes_in_group("lampe");
        gruppe.iter_shared().filter_map(|l| l.try_cast().ok()).collect()
    }

    /// Es wird nur später, auch wenn er umkehrt.
    fn licht(&mut self) {
        let z = self.zeiten.as_slice();
        let bis = z.iter().position(|p| p.x > self.weit).unwrap_or(z.len() - 1).max(1);
        let (a, b) = (z[bis - 1], z[bis]);
        let mut zeit = lerp(a.y, b.y, ((self.weit - a.x) / (b.x - a.x)).clamp(0.0, 1.0));
        if let Some(seit) = self.schluss {
            zeit = lerp(zeit, self.morgen_um, (seit / self.sonnenaufgang).min(1.0));
        }
        self.zeit = zeit;
        let bild = self.base().get_viewport().map(|v| v.get_canvas_transform()).unwrap_or_default();
        // Am Morgen verblasst ihr Schein.
        let nacht = 1.0 - ((zeit - 0.6) / (AUFGANG - 0.6)).clamp(0.0, 1.0);
        let mut lampen = Vec::new();
        for l in self.lampen() {
            let kopf = l.bind().kopf;
            let ort = bild * (l.get_global_position() + kopf * 0.62);
            let staerke = l.bind().hell() * nacht;
            if staerke > 0.0 && (-150.0..630.0).contains(&ort.x) {
                lampen.push(Vector4::new(ort.x, ort.y, 122.0, staerke));
            }
        }
        let drinnen = moebel::lampenlicht(&self.to_gd().upcast());
        lampen.truncate(10 - drinnen.len());
        for (ort, weit, hell) in drinnen {
            let ort = bild * ort;
            lampen.push(Vector4::new(ort.x, ort.y, weit, hell));
        }
        let mut gebiet = self.gebiet.bind_mut();
        let auf = if zeit < 0.9 { (zeit - AUFGANG) / (MORGEN - AUFGANG) } else { 3.0 };
        let ort = Vector2::new(338.0, 200.0 - 92.0 * auf.max(0.0));
        let sonne = if auf > 0.0 { Vector3::new(ort.x, ort.y, 15.0) } else { Vector3::ZERO };
        gebiet.tageszeit(zeit, sonne);
        gebiet.lichtfleck(ort);
        gebiet.lampen(&lampen);
    }

    #[func]
    fn tageszeit(&self) -> f32 {
        self.zeit
    }

    fn auftauchen(&mut self) {
        let mitte = self.gebiet.bind().kamera.get_global_position().x;
        let mut er = lade_szene("res://figuren/verrueckter.tscn").cast::<Verrueckter>();
        er.set_position(Vector2::new(mitte + if wurf() < 0.5 { -268.0 } else { 268.0 }, 200.0));
        self.gebiet.get_node_as::<Node>("Figuren").add_child(&er);
        self.er = Some(er);
    }

    async fn morgen(ich: Gd<Self>) -> Result<(), Weg> {
        let gebiet = ich.bind().gebiet.clone();
        let (mut hauptperson, mut kamera) = (gebiet.bind().hauptperson.clone(), gebiet.bind().kamera.clone());
        hauptperson.bind_mut().steuerbar = false;
        hauptperson.bind_mut().blick = 1.0;
        let ort = hauptperson.get_global_position() + Vector2::new(70.0, -78.0);
        kamera.bind_mut().schaue_auf(ort, 0.8, 5.0);
        klang::umgebung("", 5.0, 0.0);
        klang::musik("", 0.0, 0.0);
        warte(&ich, 1.5).await?;
        klang::spiele("morgen", -7.0, 1.0, 0.0);
        let dauer = ich.bind().sonnenaufgang;
        warte(&ich, dauer as f64 + 3.0).await?;
        // Dahinter hat noch niemand etwas gebaut. Es geht trotzdem weiter.
        klang::umgebung("land_schleife", 5.0, -6.0);
        kamera.bind_mut().schaue_zurueck(3.5);
        hauptperson.bind_mut().steuerbar = true;
        gebiet.clone().bind_mut().verlassen = false;
        Ok(())
    }
}
