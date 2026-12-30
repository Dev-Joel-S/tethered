//! Der Tag draußen: Es wird Abend, weit weg schlägt die Glocke, es wird Nacht und wieder Morgen. Hier steht auch, was
//! beim Schlafen passiert, und wie es weitergeht, wenn ihn die Hunde oder der Jäger hatten. Die Welt bleibt dabei, wie
//! sie ist, nur ein Tag ist vergangen.

use godot::classes::node::ProcessMode;
use godot::classes::{CanvasLayer, ColorRect, INode, Node};
use godot::prelude::*;

use crate::figuren::jaeger::Jaeger;
use crate::figuren::rudel::Rudel;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::schlafplatz::Schlafplatz;
use crate::gebiete::tageszeit::{Stimmung, stimmung_um};
use crate::hilfe::{Weg, blende, lerp, noch_da, sanft, warte};
use crate::spiel::{klang, spielstand};
use crate::traeume;

/// So viele Sekunden dauert ein Tag.
const TAG: f32 = 900.0;
/// So weit um die Stelle herum wird ihm mulmig, und wie sehr höchstens. Gefahr fühlt sich deutlich stärker an.
const ANGST_WEIT: f32 = 190.0;
const ANGST: f32 = 0.29;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Tageslauf {
    /// Hier wacht er auf, wenn er noch nirgends geschlafen hat.
    #[export]
    pub erster_platz: NodePath,
    #[export]
    pub szenenname: GString,
    /// Nur zwischen diesen Stellen (x) vergeht die Zeit. Null heißt überall.
    #[export]
    pub wo: Vector2,
    /// Wie schnell die Zeit hier vergeht.
    #[export]
    #[init(val = 1.0)]
    pub tempo: f32,

    /// Es ist schwarz, oder gleich.
    #[var]
    pub schlaeft: bool,
    /// Steht die Uhr? Nur für Prüfungen.
    #[var]
    pub steht: bool,
    takt: i32,
    /// Unter dichten Bäumen ist es auch am Tag dunkel, 0 bis 1.
    #[var]
    pub schatten: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    rudel: Option<Gd<Rudel>>,
    /// Andere Tiere, die ihn erwischen können (Gruppe "jagt"). Sie haben `erwischt`, `pause` und `gefahr`.
    andere: Vec<Gd<Node>>,
    jaeger: Option<Gd<Jaeger>>,
    dunkel: Option<Gd<ColorRect>>,
    palette: Option<[Color; 3]>,
    /// Wo es ihn schon einmal erwischt hat (x), und wie sehr ihm das noch im Bauch sitzt.
    angst: Vec<Vector2>,
    /// Auf welcher Seite davon er zuletzt weit genug weg war.
    seiten: Vec<f32>,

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
        self.rudel = self.base().try_get_node_as::<Rudel>("../Figuren/Rudel");
        if let Some(r) = &self.rudel {
            r.signals().erwischt().connect_other(&*self, |ich: &mut Self, richtung| ich.umgeworfen(richtung));
        }
        self.andere = self.base().get_tree().get_nodes_in_group("jagt").iter_shared().collect();
        let gebissen = self.base().callable("umgeworfen");
        for a in &mut self.andere {
            a.connect("erwischt", &gebissen);
        }
        let er = crate::hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        er.signals().ausser_atem().connect_other(&*self, |ich: &mut Self| ich.ausgehen(1.1));
        self.jaeger = self.base().get_tree().get_first_node_in_group("jaeger").and_then(|j| j.try_cast().ok());
        if let Some(j) = &self.jaeger {
            j.signals().erwischt().connect_other(&*self, |ich: &mut Self, richtung| ich.umgeworfen(richtung));
        }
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
        let gemerkt = spielstand::spielstand().bind().welt.get(self.angst_name());
        self.angst = gemerkt
            .and_then(|a| a.try_to::<Array<Vector2>>().ok())
            .map(|a| a.iter_shared().collect())
            .unwrap_or_default();
        self.seiten = vec![0.0; self.angst.len()];
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.takt += 1;
        let hier = self.hier();
        if !self.schlaeft && !self.steht && hier {
            self.vergehen(delta);
        }
        if self.takt % 6 == 1 {
            self.himmel();
        }
        let zeit = uhr();
        let mut hinter_ihm = false;
        if let Some(r) = &mut self.rudel {
            r.bind_mut().dunkel = nacht(zeit);
            hinter_ihm = r.bind().hinter_ihm_her();
        }
        let gespannt: f32 = if hinter_ihm { 0.6 } else { 0.0 };
        let jaeger = self.jaeger.as_ref().map_or(0.0, |j| j.bind().gefahr());
        if hier {
            let mulmig = self.mulmig();
            let andere = self.andere.iter().map(|a| crate::hilfe::zahl(&a.clone().call("gefahr", &[])));
            let andere = andere.fold(0.0, f32::max);
            let spannung = if self.schlaeft { 0.0 } else { gespannt.max(jaeger).max(mulmig).max(andere) };
            self.gebiet.bind_mut().spannung = spannung;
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
    /// Die Glocke hat geschlagen.
    #[signal]
    pub fn geschlagen();

    /// Ist er dort, wo die Zeit vergeht?
    #[func]
    pub fn hier(&self) -> bool {
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        self.wo == Vector2::ZERO || (x > self.wo.x && x < self.wo.y)
    }

    // ------------------------------------------------------------ Die Zeit

    fn vergehen(&mut self, delta: f32) {
        let mut zeit = uhr() + self.tempo * delta / TAG;
        if zeit >= 1.0 {
            zeit -= 1.0;
            self.glocke();
        }
        spielstand::spielstand().bind_mut().uhr = zeit;
    }

    /// In der Stadt fängt der Tag von vorn an. Hier draußen hört man das nur.
    #[func]
    pub fn glocke(&mut self) {
        klang::spiele("glocke_fern", -3.0, 1.0, 0.0);
        klang::musik_schweigt(14.0);
        self.signals().geschlagen().emit();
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
        s.ton = s.ton.lerp(Color::from_rgb(0.14, 0.2, 0.22), 0.8 * self.schatten as f64);
        s.sterne = lerp(0.0, 0.7, dunkel) * (1.0 - self.schatten);
        self.gebiet.bind_mut().stimme(&s, Vector3::ZERO);
    }

    // ------------------------------------------------------------ Schlafen

    fn schwarz(&mut self, a: f32) {
        if let Some(d) = &mut self.dunkel {
            d.set_color(Color::from_rgba(0.0, 0.0, 0.0, a));
        }
    }

    fn hinlegen(&mut self, platz: Gd<Schlafplatz>) {
        if self.schlaeft {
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
        let ort = ich.bind().szenenname.to_string();
        ich.clone().bind_mut().tiere_ruhen(true);
        let getraeumt = traeume::traeumen(&ich.clone().upcast(), &ort, &platz.get_name().to_string()).await;
        noch_da(&ich)?;
        ich.clone().bind_mut().tiere_ruhen(false);
        getraeumt?;
        Self::nacht_vorbei(ich).await
    }

    /// Solange er träumt, passiert draußen nichts, was er verschlafen könnte.
    fn tiere_ruhen(&mut self, ruhen: bool) {
        let wie = if ruhen { ProcessMode::DISABLED } else { ProcessMode::INHERIT };
        if let Some(r) = &mut self.rudel {
            r.set_process_mode(wie);
        }
        for a in &mut self.andere {
            a.set_process_mode(wie);
        }
        if let Some(j) = &mut self.jaeger {
            j.set_process_mode(wie);
        }
    }

    /// Pause heißt, sie sehen ihn nicht, solange es schwarz ist.
    fn halten(&mut self, an: bool) {
        if let Some(r) = &mut self.rudel {
            r.bind_mut().pause = an;
        }
        if let Some(j) = &mut self.jaeger {
            j.bind_mut().pause = an;
        }
        for a in &mut self.andere {
            a.set("pause", &an.to_variant());
        }
    }

    /// Ein Tier hat ihn. Es wird schwarz, noch bevor er richtig liegt.
    #[func]
    fn umgeworfen(&mut self, richtung: f32) {
        if self.schlaeft {
            return;
        }
        self.gebiet.bind().hauptperson.clone().bind_mut().stossen(richtung, 120.0);
        self.erschrecken();
        self.ausgehen(0.45);
    }

    // ------------------------------------------------------------ Was ihm im Bauch sitzt

    fn angst_name(&self) -> String {
        format!("angst/{}", self.szenenname)
    }

    /// Hier war es. Der Schreck bleibt an der Stelle, nicht am Tier.
    fn erschrecken(&mut self) {
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        if let Some(a) = self.angst.iter_mut().find(|a| (a.x - x).abs() < ANGST_WEIT / 2.0) {
            a.y = 1.0;
        } else {
            self.angst.push(Vector2::new(x, 1.0));
            self.seiten.push(0.0);
        }
        self.angst_merken();
    }

    /// Wie mulmig ihm hier ist. Kommt er heil vorbei, wird es jedes Mal weniger.
    fn mulmig(&mut self) -> f32 {
        if self.angst.is_empty() || self.schlaeft {
            return 0.0;
        }
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        let mut wert: f32 = 0.0;
        let mut anders = false;
        for (a, seite) in self.angst.iter_mut().zip(&mut self.seiten) {
            let weg = x - a.x;
            wert = wert.max(ANGST * a.y * (1.0 - weg.abs() / ANGST_WEIT).max(0.0).sqrt());
            if weg.abs() > ANGST_WEIT {
                if *seite * weg < 0.0 {
                    a.y -= 0.34;
                    anders = true;
                }
                *seite = weg.signum();
            }
        }
        if anders {
            let bleibt: Vec<bool> = self.angst.iter().map(|a| a.y > 0.05).collect();
            let mut b = bleibt.iter();
            self.angst.retain(|_| *b.next().unwrap_or(&true));
            let mut b = bleibt.iter();
            self.seiten.retain(|_| *b.next().unwrap_or(&true));
            self.angst_merken();
        }
        wert
    }

    fn angst_merken(&self) {
        let alle: Array<Vector2> = self.angst.iter().copied().collect();
        spielstand::spielstand().bind_mut().welt.set(self.angst_name(), &alle);
    }

    #[func]
    fn wie_mulmig(&mut self) -> f32 {
        self.mulmig()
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
        ich.bind_mut().halten(true);
        klang::spiele("tuer_zu", -30.0, 0.7, 0.0);
        warte(&ich, 1.5).await?;
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            let (szene, name) = (stand.schlaf_szene.clone(), stand.schlaf_platz.clone());
            stand.ausgeschlafen(szene, name);
        }
        if let Some(mut r) = ich.bind().rudel.clone() {
            r.bind_mut().neuer_tag();
        }
        ich.bind_mut().erkalten();
        let mut baum = ich.get_tree();
        baum.call_group("merkt", "merken", &[]);
        for gruppe in ["vogel", "jaeger", "stock", "jagt", "floss", "feuerplatz", "schneeball"] {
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
            er.traegt_lang = false;
            er.fuehren();
            er.blick = 1.0;
            er.koerper.bind_mut().zeige("liegen", 1.0);
        }
        er.set_global_position(bett);
        er.reset_physics_interpolation();
        platz.bind_mut().stelle_tuer(true);
        gebiet.bind().kamera.clone().bind_mut().springen();
        ich.bind_mut().himmel();
        ich.bind_mut().halten(false);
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
        {
            let mut er = er.bind_mut();
            er.freigeben();
            er.steuerbar = true;
        }
        traeume::nachhall(&ich.upcast());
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
