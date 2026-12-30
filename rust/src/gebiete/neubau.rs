//! Das Viertel hinter der Terrasse. Alles ist fertig, und noch nie hat jemand hier gewohnt. Während er hindurchgeht,
//! wird es Nacht und wieder Morgen. Am Ende hört die Straße auf, und die Sonne geht auf. Danach geht es weiter ins
//! offene Land.

use godot::classes::{INode, Input, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::verrueckter::Verrueckter;
use crate::gebiete::aufzug::Aufzug;
use crate::gebiete::daheim;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::kleinigkeit::Kleinigkeit;
use crate::gebiete::moebel::{self, Wohnung};
use crate::gebiete::strassenlampe::Strassenlampe;
use crate::gebiete::tageszeit::AUFGANG;
use crate::hilfe::{self, Weg, blende, lade_szene, lebt, lerp, mit_alpha, sanft, warte, wurf, zufall};
use crate::spiel::{klang, spielstand};
use crate::traeume;
use crate::ui::gedanken;

/// So weit ist der Tag am Schluss.
const MORGEN: f32 = 0.775;
/// So dick ist die Decke, wenn er darauf liegt.
const LIEGT: f32 = 3.0;

fn merkmal(name: &str) -> bool {
    spielstand::spielstand().bind().welt.get(format!("neubau/{name}")).is_some_and(|w| w.booleanize())
}

fn merken(name: &str, wert: bool) {
    spielstand::spielstand().bind_mut().welt.set(format!("neubau/{name}"), wert);
}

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
    /// Wo zwischen den beiden Stellen er kommt, 0 bis 1.
    ueberfall_bei: Option<f32>,
    er: Option<Gd<Verrueckter>>,
    schluss: Option<f32>,
    schlaeft: bool,
    /// So lange sagt der Kopf nichts mehr.
    pause: f32,
    /// So spät ist es, wenn die Sonne da ist. Kommt er später noch einmal her, ist es so spät wie im offenen Land.
    #[init(val = MORGEN)]
    morgen_um: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Schaltkasten")]
    kasten: OnReady<Gd<Kleinigkeit>>,
    #[init(node = "../Welt/Wohnung")]
    wohnung: OnReady<Gd<Wohnung>>,
    #[init(node = "../Welt/Aufzug")]
    aufzug: OnReady<Gd<Aufzug>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Neubau {
    fn ready(&mut self) {
        let einstieg = self.gebiet.bind().einstieg.to_string();
        match einstieg.as_str() {
            "zurueck" => {
                let x = self.gebiet.bind().breite - 30.0;
                self.spaeter(x);
            }
            "wohnung" => self.in_der_wohnung(),
            _ => self.ueberfall_bei = Some(zufall(0.0, 1.0)),
        }
        let welt = self.gebiet.get_node_as::<Node2D>("Welt");
        moebel::auspacken(&welt, 200.0);
        self.wohnung.signals().betreten().connect_other(&*self, Self::betreten);
        self.wohnung.signals().hingelegt().connect_other(&*self, Self::hinlegen);
        self.kasten.signals().bemerkt().connect_other(&*self, |ich: &mut Self| {
            ich.strom = Some(0.0);
            merken("strom", true);
        });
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
        if self.ueberfall_bei.is_some_and(|wo| x > lerp(self.ueberfall.x, self.ueberfall.y, wo)) {
            self.ueberfall_bei = None;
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
        self.zuhause_suchen(delta);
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
    fn spaeter(&mut self, x: f32) {
        let zeit = spielstand::spielstand().bind().im_land.map_or(MORGEN, |l| l.zeit);
        self.morgen_um = if zeit > 1.0 { zeit - 1.0 } else { zeit };
        self.weit = self.ende;
        (self.schluss, self.strom) = (Some(self.sonnenaufgang), Some(60.0));
        let mut gebiet = self.gebiet.bind_mut();
        gebiet.hereinlaufen = false;
        gebiet.umgebungston = "land_schleife".into();
        gebiet.umgebung_db = -6.0;
        gebiet.musik = GString::new();
        drop(gebiet);
        let mut hauptperson = self.gebiet.get_node_as::<Hauptperson>("Figuren/Hauptperson");
        let y = hauptperson.get_position().y;
        hauptperson.set_position(Vector2::new(x, y));
        hauptperson.bind_mut().blick = -1.0;
    }

    // ------------------------------------------------------------ Die Wohnung

    /// Er hat auf der Decke geschlafen und wacht dort auf. Hier vergeht die Zeit, aber nur so weit, wie er schon war.
    fn in_der_wohnung(&mut self) {
        spielstand::spielstand().bind_mut().wacht_auf = false;
        let mitte = self.wohnung.get_global_position().x;
        let x = spielstand::spielstand().bind().welt.get("neubau/bett").map_or(mitte, |x| hilfe::zahl(&x));
        if merkmal("morgen") {
            self.spaeter(x);
        } else {
            self.gebiet.bind_mut().hereinlaufen = false;
            self.weit = x;
            self.strom = merkmal("strom").then_some(60.0);
        }
        self.schlaeft = true;
        self.gebiet.bind_mut().verlassen = true;
        let ich = self.to_gd();
        godot::task::spawn(async move {
            let _ = Self::aufwachen(ich, x).await;
        });
    }

    async fn aufwachen(mut ich: Gd<Self>, x: f32) -> Result<(), Weg> {
        warte(&ich, 0.02).await?;
        let gebiet = ich.bind().gebiet.clone();
        let mut er = gebiet.bind().hauptperson.clone();
        ich.bind().wohnung.clone().bind_mut().gleich_offen();
        er.set_global_position(Vector2::new(x, 200.0 - LIEGT));
        er.reset_physics_interpolation();
        {
            let mut er = er.bind_mut();
            er.steuerbar = false;
            er.fuehren();
            er.blick = 1.0;
            er.koerper.bind_mut().zeige("liegen", 1.0);
        }
        gebiet.bind().kamera.clone().bind_mut().springen();
        warte(&ich, 2.4).await?;
        let mut koerper = er.bind().koerper.clone();
        for bewegung in ["aufwachen", "aufstehen"] {
            koerper.bind_mut().spiele_neu(bewegung, 1.0);
            while koerper.is_playing() {
                warte(&ich, 0.05).await?;
            }
        }
        er.set_global_position(Vector2::new(x, 200.0));
        er.bind_mut().freigeben();
        er.bind_mut().steuerbar = true;
        ich.bind_mut().schlaeft = false;
        gebiet.clone().bind_mut().verlassen = false;
        traeume::nachhall(&ich.upcast());
        Ok(())
    }

    fn hinlegen(&mut self, x: f32) {
        if std::mem::replace(&mut self.schlaeft, true) {
            return;
        }
        self.gebiet.bind_mut().verlassen = true;
        let ich = self.to_gd();
        godot::task::spawn(async move {
            let _ = Self::einschlafen(ich, x).await;
        });
    }

    async fn einschlafen(ich: Gd<Self>, x: f32) -> Result<(), Weg> {
        warte(&ich, 0.02).await?;
        let gebiet = ich.bind().gebiet.clone();
        let mut er = gebiet.bind().hauptperson.clone();
        er.bind_mut().steuerbar = false;
        er.bind_mut().fuehren();
        let mut koerper = er.bind().koerper.clone();
        let weg = x - er.get_global_position().x;
        if weg.abs() > 2.0 {
            er.bind_mut().blick = weg.signum();
            koerper.bind_mut().zeige("laufen", 0.6);
            blende(&ich, &er, "global_position:x", x.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        er.bind_mut().blick = 1.0;
        koerper.bind_mut().rueckwaerts("aufstehen");
        blende(&ich, &er, "global_position:y", (200.0 - LIEGT).to_variant(), 0.5).await?;
        warte(&ich, 0.7).await?;
        koerper.bind_mut().rueckwaerts("aufwachen");
        warte(&ich, 1.6).await?;
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            stand.welt.set("neubau/bett", x);
            stand.ausgeschlafen("wohnung".into(), "Decke".into());
            stand.welt.set("nacht_drueben", true);
            // Draußen ist inzwischen ein neuer Tag.
            if let Some(land) = &mut stand.im_land {
                land.zeit = MORGEN;
            }
            stand.speichern();
        }
        let schon_dunkel = traeume::traeumen(&ich.clone().upcast(), "neubau", "Decke").await?;
        let dauer = if schon_dunkel { 0.3 } else { 1.6 };
        gebiet.signals().weiter().emit("wohnung", Color::from_rgb(0.0, 0.0, 0.0), dauer, 1.8);
        Ok(())
    }

    /// Die Tür ist an derselben Stelle wie seine, und die Hand macht, was sie immer macht.
    fn betreten(&mut self) {
        if !daheim::merkmal("daheim") || merkmal("schluessel") {
            return;
        }
        merken("schluessel", true);
        klang::spiele("schluessel", -15.0, 1.0, 0.03);
        self.hauptperson().bind_mut().zugreifen();
        gedanken::denke(&self.to_gd().upcast(), &"wieso hab ich … den Schlüssel in der Hand".into());
        self.pause = 7.0;
    }

    fn hauptperson(&self) -> Gd<Hauptperson> {
        self.gebiet.bind().hauptperson.clone()
    }

    /// Das Zimmer ist gebaut wie seins. Wo daheim etwas steht, sucht er es hier auch, einmal.
    fn zuhause_suchen(&mut self, delta: f32) {
        self.pause = (self.pause - delta).max(0.0);
        if self.pause > 0.0 || self.schlaeft || !self.wohnung.bind().ganz_offen() || !daheim::merkmal("daheim") {
            return;
        }
        let mitte = self.wohnung.get_global_position().x;
        let er = self.hauptperson();
        let weg = er.get_global_position().x - mitte;
        let frei = er.bind().steuerbar && !er.bind().haende_voll;
        let an_der_wand = (weg + 46.0).abs() < 7.0;
        let was = if moebel::wie_daheim(&self.to_gd().upcast(), mitte) {
            ("eingerichtet", "wie daheim … nur dass sie geht")
        } else if an_der_wand && frei && Input::singleton().is_action_just_pressed("hochziehen") {
            // Die Hand weiß noch, wo die Lampe steht.
            ("lampe", "da war doch … immer die Lampe")
        } else if (weg - 38.0).abs() < 8.0 && er.get_velocity().x.abs() < 5.0 {
            ("bett", "hier steht … mein Bett. nicht")
        } else {
            return;
        };
        if merkmal(was.0) {
            return;
        }
        merken(was.0, true);
        if was.0 == "lampe" {
            self.hauptperson().bind_mut().zugreifen();
            klang::spiele("greifen", -20.0, 1.2, 0.05);
        }
        gedanken::denke(&self.to_gd().upcast(), &was.1.into());
        self.pause = 7.0;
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
        merken("morgen", true);
        spielstand::nacht_drueben();
        Ok(())
    }
}
