//! Der Tag draußen: Es wird Abend, die Glocke schlägt, die Losen kommen, es wird Nacht und wieder Morgen. Hier steht
//! auch, was beim Schlafen passiert, und wie es weitergeht, wenn ihn die Hunde oder ein Loser hatten. Die Welt bleibt
//! dabei, wie sie ist, nur ein Tag ist vergangen.

use godot::classes::{CanvasLayer, ColorRect, INode, Node};
use godot::prelude::*;

use crate::figuren::hauptperson::Zustand;
use crate::figuren::jaeger::Jaeger;
use crate::figuren::rudel::Rudel;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::losen::Losen;
use crate::gebiete::mantel::Mantel;
use crate::gebiete::schlafplatz::Schlafplatz;
use crate::gebiete::tageszeit::{Stimmung, stimmung_um};
use crate::hilfe::{self, Weg, blende, lerp, sanft, warte};
use crate::spiel::{klang, spielstand};

/// So viele Sekunden dauert ein Tag.
const TAG: f32 = 900.0;
/// So lange vor der Glocke werden die Hunde still und verkriechen sich.
const VORHER: f32 = 7.0;
/// Erst danach trauen sie sich wieder heraus.
const NACHHER: f32 = 4.0;
/// Beim allerersten Mal wartet die Glocke höchstens so lange auf einen guten Moment.
const GEDULD: f32 = 150.0;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Tageslauf {
    /// Beim ersten Mal schlägt die Glocke erst zwischen diesen Stellen (x), wenn ein Dach in der Nähe ist.
    #[export]
    pub erste_glocke: Vector2,
    /// Ab hier (x) wartet die Glocke nicht mehr auf den Mantel.
    #[export]
    pub zu_spaet: f32,
    /// Hier wacht er auf, wenn er noch nirgends geschlafen hat.
    #[export]
    pub erster_platz: NodePath,
    #[export]
    pub szenenname: GString,
    /// Nur zwischen diesen Stellen (x) vergeht die Zeit, und nur hier kommen die Losen. Null heißt überall.
    #[export]
    pub wo: Vector2,

    /// Es ist schwarz, oder gleich.
    #[var]
    pub schlaeft: bool,
    /// Steht die Uhr? Nur für Prüfungen.
    #[var]
    pub steht: bool,
    takt: i32,
    gewartet: f32,
    danach: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Losen")]
    losen: OnReady<Gd<Losen>>,
    #[init(node = "../Figuren/Rudel")]
    rudel: OnReady<Gd<Rudel>>,
    jaeger: Option<Gd<Jaeger>>,
    dunkel: Option<Gd<ColorRect>>,
    palette: Option<[Color; 3]>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Tageslauf {
    fn ready(&mut self) {
        let mut lage = CanvasLayer::new_alloc();
        lage.set_layer(60);
        let mut dunkel = ColorRect::new_alloc();
        dunkel.set_color(Color::from_rgba(0.0, 0.0, 0.0, 0.0));
        dunkel.set_anchors_preset(godot::classes::control::LayoutPreset::FULL_RECT);
        lage.add_child(&dunkel);
        self.base_mut().add_child(&lage);
        self.dunkel = Some(dunkel);
        for p in self.base().get_tree().get_nodes_in_group("schlafplatz").iter_shared() {
            if let Ok(p) = p.try_cast::<Schlafplatz>() {
                p.signals().gewaehlt().connect_other(&*self, |ich: &mut Self, platz| ich.hinlegen(platz));
            }
        }
        self.rudel.signals().erwischt().connect_other(&*self, |ich: &mut Self, richtung| ich.umgeworfen(richtung));
        self.jaeger = self.base().get_tree().get_first_node_in_group("jaeger").and_then(|j| j.try_cast().ok());
        if let Some(j) = &self.jaeger {
            j.signals().erwischt().connect_other(&*self, |ich: &mut Self, richtung| ich.umgeworfen(richtung));
        }
        self.losen.signals().mitgenommen().connect_other(&*self, |ich: &mut Self| ich.ausgehen(1.6));
        self.losen.signals().vorbei().connect_other(&*self, |ich: &mut Self| ich.danach = NACHHER);
        // Beginnt das Spiel mit einem gespeicherten Stand, liegt er schon da.
        if std::mem::take(&mut spielstand::spielstand().bind_mut().wacht_auf) {
            self.gebiet.bind_mut().hereinlaufen = false;
            self.schwarz(1.0);
            self.schlaeft = true;
            let ich = self.to_gd();
            self.gebiet.signals().bereit().connect_other(&ich, |ich: &mut Self| {
                let ich = ich.to_gd();
                godot::task::spawn(async move {
                    let _ = Self::aufwachen(ich).await;
                });
            });
        }
        self.palette = self.gebiet.bind().palette.as_ref().map(|p| {
            let p = p.bind();
            [p.himmel_oben, p.himmel_unten, p.licht]
        });
        if spielstand::spielstand().bind().tag > 1 {
            self.erkalten();
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.takt += 1;
        let hier = self.hier();
        if !self.schlaeft && !self.steht && (hier || self.losen.bind().unterwegs()) {
            self.vergehen(delta);
        }
        if self.takt % 6 == 1 {
            self.himmel();
        }
        let zeit = uhr();
        self.rudel.bind_mut().dunkel = nacht(zeit);
        let hinter_ihm = self.rudel.bind().hinter_ihm_her();
        let gespannt: f32 = if self.schlaeft {
            0.0
        } else if hinter_ihm {
            0.6
        } else if self.losen.bind().unterwegs() {
            0.22
        } else {
            0.0
        };
        let jaeger = self.jaeger.as_ref().map_or(0.0, |j| j.bind().gefahr());
        if hier {
            self.gebiet.bind_mut().spannung = if self.schlaeft { 0.0 } else { gespannt.max(jaeger) };
        }
    }
}

fn uhr() -> f32 {
    spielstand::spielstand().bind().uhr
}

/// 0 am Tag, 1 mitten in der Nacht.
fn nacht(zeit: f32) -> f32 {
    let abend = sanft(0.02, 0.22, zeit) * (1.0 - sanft(0.6, 0.73, zeit));
    if zeit > 0.9 { 0.0 } else { abend }
}

#[godot_api]
impl Tageslauf {
    /// Eine Nacht ist vergangen.
    #[signal]
    pub fn neuer_tag();

    /// Ist er dort, wo die Zeit vergeht?
    #[func]
    pub fn hier(&self) -> bool {
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        self.wo == Vector2::ZERO || (x > self.wo.x && x < self.wo.y)
    }

    // ------------------------------------------------------------ Die Zeit

    fn vergehen(&mut self, delta: f32) {
        let kurz_davor = 1.0 - VORHER / TAG;
        let schon_einmal = self.erste_glocke == Vector2::ZERO || spielstand::gemerkt(&self.to_gd().upcast()).is_some();
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        // Am ersten Tag wird es schneller Abend, sobald er zwischen den Hütten ist. Sonst wäre er oft vorher durch.
        let eilig = !schon_einmal && x > self.erste_glocke.x && uhr() > 0.5 && uhr() < kurz_davor;
        let mut zeit = uhr() + delta / TAG * if eilig { 4.0 } else { 1.0 };
        if eilig {
            zeit = zeit.min(kurz_davor);
        }
        if zeit >= kurz_davor && !schon_einmal && !self.rudel.bind().verkriechen {
            self.gewartet += delta;
            if self.takt % 12 != 0 || !self.guter_moment() {
                zeit = kurz_davor;
            }
        }
        if zeit > kurz_davor && !self.losen.bind().unterwegs() {
            self.rudel.bind_mut().verkriechen = true;
        }
        if zeit >= 1.0 {
            zeit -= 1.0;
            self.glocke();
        }
        spielstand::spielstand().bind_mut().uhr = zeit;
        if self.danach > 0.0 {
            self.danach -= delta;
            if self.danach <= 0.0 {
                self.rudel.bind_mut().verkriechen = false;
                self.wind(true);
            }
        }
    }

    /// Ein Dach gleich nebenan, kein Hund im Nacken, und im Bild hängt der Mantel. Wartet er lange, reicht das Dach.
    fn guter_moment(&self) -> bool {
        let gebiet = self.gebiet.bind();
        let er = gebiet.hauptperson.get_global_position();
        let hier = er.x > self.erste_glocke.x && er.x < self.erste_glocke.y;
        if !hier || gebiet.hauptperson.bind().zustand == Zustand::Gestossen || self.rudel.bind().hinter_ihm_her() {
            return false;
        }
        let welt = self.rudel.get_world_2d();
        let dach = (-5..=5).any(|i| {
            let p = Vector2::new(er.x + i as f32 * 15.0, er.y - 20.0);
            hilfe::strahl(welt.clone(), p, p - Vector2::new(0.0, 160.0), 1, None).is_some()
        });
        let mantel = self.base().get_tree().get_nodes_in_group("mantel").iter_shared().any(|m| {
            m.try_cast::<Mantel>().is_ok_and(|m| {
                let weit = (m.get_global_position().x - er.x).abs();
                m.bind().haengt() && weit > 30.0 && weit < 215.0
            })
        });
        dach && (mantel || self.gewartet > GEDULD || er.x > self.zu_spaet)
    }

    /// Schlägt jetzt, egal wie spät es ist.
    #[func]
    pub fn glocke(&mut self) {
        spielstand::merke(&self.to_gd().upcast(), true);
        klang::spiele("glocke_fern", -3.0, 1.0, 0.0);
        klang::musik_schweigt(90.0);
        self.rudel.bind_mut().verkriechen = true;
        self.losen.bind_mut().kommen();
        self.wind(false);
    }

    /// Solange sie da sind, ist es windstill.
    fn wind(&mut self, an: bool) {
        let gebiet = self.gebiet.bind();
        let laut = gebiet.umgebung_db - if an { 0.0 } else { 26.0 };
        klang::umgebung(&gebiet.umgebungston.to_string(), if an { 6.0 } else { 4.0 }, laut);
    }

    fn himmel(&mut self) {
        let Some([oben, unten, licht]) = self.palette else {
            return;
        };
        let zeit = uhr();
        // Von hier an gegen Abend wird das Licht warm, danach übernimmt die Nacht.
        let warm = sanft(0.93, 1.0, zeit) * (zeit > 0.5) as i32 as f32
            + (1.0 - sanft(0.0, 0.1, zeit)) * (zeit < 0.5) as i32 as f32;
        let dunkel = nacht(zeit);
        let hier = Stimmung { oben, unten, licht, ton: Color::WHITE, sterne: 0.0 };
        let dort = stimmung_um(zeit);
        let mut s = hier.misch(&dort, 0.4 * warm.max(0.0) * (1.0 - dunkel) + 0.88 * dunkel);
        // Man soll auch nachts sehen, wohin man tritt.
        let abends = Color::from_rgb(1.0, 0.95, 0.86);
        let nachts = Color::from_rgb(0.54, 0.62, 0.84);
        s.ton = Color::WHITE.lerp(abends, warm as f64).lerp(nachts, dunkel as f64);
        s.sterne = lerp(0.0, 0.7, dunkel);
        self.gebiet.bind_mut().stimme(&s, Vector3::ZERO);
    }

    // ------------------------------------------------------------ Schlafen

    fn schwarz(&mut self, a: f32) {
        if let Some(d) = &mut self.dunkel {
            d.set_color(Color::from_rgba(0.0, 0.0, 0.0, a));
        }
    }

    fn hinlegen(&mut self, platz: Gd<Schlafplatz>) {
        if self.schlaeft || self.losen.bind().haelt_ihn() {
            return;
        }
        self.schlaeft = true;
        let ich = self.to_gd();
        godot::task::spawn(async move {
            let _ = Self::einschlafen(ich, platz).await;
        });
    }

    async fn einschlafen(ich: Gd<Self>, mut platz: Gd<Schlafplatz>) -> Result<(), Weg> {
        // Erst wenn alles andere in diesem Bild fertig ist.
        warte(&ich, 0.02).await?;
        let mut er = ich.bind().gebiet.bind().hauptperson.clone();
        let bett = platz.bind().bett();
        er.bind_mut().fuehren();
        let koerper = er.bind().koerper.clone();
        let weg = bett.x - er.get_global_position().x;
        if weg.abs() > 2.0 {
            er.bind_mut().blick = weg.signum();
            let lahm = spielstand::verletzung() > 0.55;
            koerper.clone().bind_mut().zeige(if lahm { "humpeln" } else { "laufen" }, 0.6);
            blende(&ich, &er, "global_position:x", bett.x.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        er.bind_mut().blick = 1.0;
        platz.bind_mut().schiebe_tuer(true, 1.3);
        koerper.clone().bind_mut().rueckwaerts("aufstehen");
        blende(&ich, &er, "global_position:y", bett.y.to_variant(), 0.5).await?;
        warte(&ich, 0.7).await?;
        koerper.clone().bind_mut().rueckwaerts("aufwachen");
        warte(&ich, 1.1).await?;
        let dunkel = ich.bind().dunkel.clone().ok_or(Weg)?;
        blende(&ich, &dunkel, "color:a", 1.0.to_variant(), 1.4).await?;
        ich.clone().bind_mut().vergessen_wo(&platz);
        Self::nacht_vorbei(ich).await
    }

    /// Ein Hund hat ihn. Es wird schwarz, noch bevor er richtig liegt.
    fn umgeworfen(&mut self, richtung: f32) {
        if self.schlaeft {
            return;
        }
        self.gebiet.bind().hauptperson.clone().bind_mut().stossen(richtung, 120.0);
        self.ausgehen(0.45);
    }

    fn ausgehen(&mut self, dauer: f64) {
        if self.schlaeft {
            return;
        }
        self.schlaeft = true;
        let ich = self.to_gd();
        godot::task::spawn(async move {
            if warte(&ich, 0.02).await.is_err() {
                return;
            }
            let Some(dunkel) = ich.bind().dunkel.clone() else {
                return;
            };
            if blende(&ich, &dunkel, "color:a", 1.0.to_variant(), dauer).await.is_ok() {
                let _ = Self::nacht_vorbei(ich).await;
            }
        });
    }

    /// Von jetzt an ist das sein Platz.
    fn vergessen_wo(&mut self, platz: &Gd<Schlafplatz>) {
        let mut stand = spielstand::spielstand();
        let mut stand = stand.bind_mut();
        stand.schlaf_szene = self.szenenname.clone();
        stand.schlaf_platz = platz.get_name().to_string().as_str().into();
    }

    fn platz(&self) -> Option<Gd<Schlafplatz>> {
        let (szene, name) = {
            let stand = spielstand::spielstand();
            let stand = stand.bind();
            (stand.schlaf_szene.clone(), stand.schlaf_platz.to_string())
        };
        let alle = self.base().get_tree().get_nodes_in_group("schlafplatz");
        let seiner = alle
            .iter_shared()
            .filter(|p| szene == self.szenenname && p.get_name().to_string() == name)
            .find_map(|p| p.try_cast::<Schlafplatz>().ok());
        seiner.or_else(|| self.base().try_get_node_as::<Schlafplatz>(&self.erster_platz))
    }

    /// Alles ist schwarz, und ein Tag vergeht.
    async fn nacht_vorbei(mut ich: Gd<Self>) -> Result<(), Weg> {
        let platz = ich.bind().platz().ok_or(Weg)?;
        ich.bind_mut().vergessen_wo(&platz);
        let (mut losen, mut rudel) = (ich.bind().losen.clone(), ich.bind().rudel.clone());
        if losen.bind().unterwegs() {
            losen.bind_mut().schluss();
        }
        rudel.bind_mut().pause = true;
        if let Some(mut j) = ich.bind().jaeger.clone() {
            j.bind_mut().pause = true;
        }
        klang::spiele("tuer_zu", -30.0, 0.7, 0.0);
        warte(&ich, 1.5).await?;
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            let (szene, name) = (stand.schlaf_szene.clone(), stand.schlaf_platz.clone());
            stand.ausgeschlafen(szene, name);
        }
        rudel.bind_mut().neuer_tag();
        ich.bind_mut().erkalten();
        ich.bind_mut().danach = 0.0;
        ich.bind_mut().wind(true);
        let mut baum = ich.get_tree();
        baum.call_group("merkt", "merken", &[]);
        for gruppe in ["vogel", "jaeger", "stock"] {
            baum.call_group(gruppe, "neuer_tag", &[]);
        }
        spielstand::spielstand().bind_mut().speichern();
        ich.signals().neuer_tag().emit();
        Self::aufwachen(ich).await
    }

    async fn aufwachen(mut ich: Gd<Self>) -> Result<(), Weg> {
        warte(&ich, 0.02).await?;
        let mut platz = ich.bind().platz().ok_or(Weg)?;
        let gebiet = ich.bind().gebiet.clone();
        let mut er = gebiet.bind().hauptperson.clone();
        let bett = platz.bind().bett();
        {
            let mut er = er.bind_mut();
            er.haende_voll = false;
            er.traegt_schwer = false;
            er.fuehren();
            er.blick = 1.0;
            er.koerper.bind_mut().zeige("liegen", 1.0);
        }
        er.set_global_position(bett);
        er.reset_physics_interpolation();
        platz.bind_mut().stelle_tuer(true);
        gebiet.bind().kamera.clone().bind_mut().springen();
        ich.bind_mut().himmel();
        ich.bind().rudel.clone().bind_mut().pause = false;
        if let Some(mut j) = ich.bind().jaeger.clone() {
            j.bind_mut().pause = false;
        }
        warte(&ich, 0.6).await?;
        let dunkel = ich.bind().dunkel.clone().ok_or(Weg)?;
        platz.bind_mut().schiebe_tuer(false, 2.2);
        blende(&ich, &dunkel, "color:a", 0.0.to_variant(), 1.8).await?;
        let koerper = er.bind().koerper.clone();
        let boden = platz.get_global_position().y;
        for bewegung in ["aufwachen", "aufstehen"] {
            koerper.clone().bind_mut().spiele_neu(bewegung, 1.15);
            if bewegung == "aufstehen" {
                blende(&ich, &er, "global_position:y", boden.to_variant(), 0.6).await?;
            }
            while koerper.is_playing() {
                warte(&ich, 0.05).await?;
            }
        }
        ich.bind_mut().schlaeft = false;
        let mut er = er.bind_mut();
        er.freigeben();
        er.steuerbar = true;
        Ok(())
    }

    /// Nach der ersten Nacht brennt hier nichts mehr. Das Radio ist still, die Lampen sind aus.
    #[func]
    pub fn erkalten(&mut self) {
        let baum = self.base().get_tree();
        for k in baum.get_nodes_in_group("warm").iter_shared() {
            let mut k = k;
            if k.has_method("stop") && !k.is_class("AnimatedSprite2D") {
                k.call("stop", &[]);
            }
            k.set_process_mode(godot::classes::node::ProcessMode::DISABLED);
            if let Ok(mut k) = k.try_cast::<godot::classes::CanvasItem>() {
                k.hide();
            }
        }
        for k in baum.get_nodes_in_group("erkaltet").iter_shared() {
            let mut k = k;
            let aus = k.get_meta("kalt");
            if !aus.is_nil() {
                k.set("texture", &aus);
            }
        }
    }
}
