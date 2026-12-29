//! Seine Stadt. Alle gehen ihrem Tag nach. Nach dem Gespräch mit der Nachbarin geht die Treppe auf. Setzt er
//! sich oben auf die Bank, vergehen eine Nacht und ein Tag, und unten fängt derselbe Abend von vorn an.

use godot::classes::canvas_item::TextureFilter;
use godot::classes::{AnimatedSprite2D, CanvasItem, Engine, INode, Input, Node, Shader, ShaderMaterial, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::npc::Npc;
use crate::gebiete::abendgang::Abendgang;
use crate::gebiete::ball::Ball;
use crate::gebiete::daheim::Daheim;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::katzenbesuch::Katzenbesuch;
use crate::gebiete::moebel;
use crate::gebiete::panorama::Fernfaeden;
use crate::gebiete::schlafplatz::Schlafplatz;
use crate::gebiete::stoerungen::Stoerungen;
use crate::gebiete::tageszeit::sonne_um;
use crate::gebiete::treppe::Treppe;
use crate::hilfe::{self, Weg, blende, vorzeichen, warte};
use crate::spiel::{dialog, klang, spielstand};
use crate::traeume;

/// So nah an der Bank kann er sich setzen.
const SITZWEITE: f32 = 17.0;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Stadt {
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

    /// Nacht und Tag über der Stadt: Sekunden, und wievielmal schneller alles läuft.
    #[export_group(name = "Zeitraffer")]
    #[export]
    #[init(val = 17.0)]
    pub raffer_dauer: f32,
    #[export]
    #[init(val = 5.0)]
    pub raffer_tempo: f32,
    /// Sekunden, bis die Kamera danach wieder bei der Hauptperson ist.
    #[export]
    #[init(val = 9.0)]
    pub raffer_rueckweg: f32,

    /// Er liegt im Bett, oder gleich.
    schlaeft: bool,
    sitzt: bool,
    /// Er darf aufstehen, sobald er will.
    wach: bool,
    /// Vergangene Spielzeit im Zeitraffer.
    raffer: Option<f32>,
    oben: bool,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Treppe")]
    treppe: OnReady<Gd<Treppe>>,
    #[init(node = "../Welt/BankOben")]
    bank: OnReady<Gd<Sprite2D>>,
    #[init(node = "../Figuren/Hauptperson")]
    hauptperson: OnReady<Gd<Hauptperson>>,
    #[init(node = "../Figuren/Ball")]
    ball: OnReady<Gd<Ball>>,
    #[init(node = "../Stoerungen")]
    stoerungen: OnReady<Gd<Stoerungen>>,
    #[init(node = "../Abendgang")]
    abendgang: OnReady<Gd<Abendgang>>,
    #[init(node = "../Fernsicht/Panorama/Faeden")]
    ferne: OnReady<Gd<Fernfaeden>>,
    #[init(node = "../Katzenbesuch")]
    katzenbesuch: OnReady<Gd<Katzenbesuch>>,
    #[init(node = "../Welt/Daheim")]
    daheim: OnReady<Gd<Daheim>>,
    #[init(node = "../Welt/Bett")]
    bett: OnReady<Gd<Schlafplatz>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Stadt {
    /// Noch bevor irgendetwas auf der Straße nachsieht, was heute schon war.
    fn enter_tree(&mut self) {
        let Some(gebiet) = self.base().get_parent().and_then(|p| p.try_cast::<Gebiet>().ok()) else {
            return;
        };
        let einstieg = gebiet.bind().einstieg.to_string();
        // Von der Bank, aus dem Bett oder nach einer Nacht drüben: Es ist derselbe Abend noch einmal.
        let mut stand = spielstand::spielstand();
        let nacht = stand.bind_mut().welt.remove("nacht_drueben").is_some();
        if ["wieder", "daheim", "treppe"].contains(&einstieg.as_str()) || (nacht && einstieg == "terrasse") {
            stand.bind_mut().neuer_abend();
        }
    }

    fn ready(&mut self) {
        dialog::dialog().signals().beendet().connect_other(&*self, Self::nach_gespraech);
        self.gebiet.signals().bereit().connect_other(&*self, Self::bereit);
        self.bett.signals().gewaehlt().connect_other(&*self, |ich: &mut Self, _| ich.schlafen());
        // Was er in der Hand hat, kommt mit über die Grenze.
        self.gebiet.signals().weiter().connect_other(&*self, |ich: &mut Self, wohin, _, _, _| {
            if wohin == "neubau" {
                moebel::einpacken(&ich.to_gd().upcast());
            }
        });
    }

    fn exit_tree(&mut self) {
        Engine::singleton().set_time_scale(1.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.raffen(delta);
        if self.sitzt {
            if self.wach && will_weiter() {
                self.wach = false;
                self.starte(Self::aufstehen(self.to_gd()));
            }
            return;
        }
        self.wind_oben();
        self.bank_pruefen();
    }
}

#[godot_api]
impl Stadt {
    fn bereit(&mut self) {
        let einstieg = self.gebiet.bind().einstieg.to_string();
        match einstieg.as_str() {
            "treppe" => self.an_der_treppe(),
            "wieder" => {
                self.stoerungen.bind_mut().wiederholen();
                self.auf_der_bank();
                self.starte(Self::nacht_und_tag(self.to_gd()));
            }
            "daheim" => {
                spielstand::spielstand().bind_mut().wacht_auf = false;
                self.stoerungen.bind_mut().wiederholen();
                self.im_bett();
                self.starte(Self::aufwachen(self.to_gd()));
            }
            "terrasse" => {
                self.stoerungen.bind_mut().wiederholen();
                self.treppe.bind_mut().offen = true;
                self.hauptperson.set_global_position(Vector2::new(3104.0, 72.0));
                self.hauptperson.bind_mut().blick = -1.0;
                self.gebiet.bind().kamera.clone().bind_mut().springen();
            }
            _ => {}
        }
    }

    fn starte(&mut self, ablauf: impl Future<Output = Result<(), Weg>> + 'static) {
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = ablauf.await;
        });
    }

    /// Mitten hinein, nur für Testsprünge: Das Gespräch ist schon vorbei.
    fn an_der_treppe(&mut self) {
        self.hauptperson.set_global_position(Vector2::new(2040.0, 200.0));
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
        if welches != self.letztes_gespraech {
            return;
        }
        self.katzenbesuch.bind_mut().beginnen();
        // Als er in die Stadt kam, war es schon spät, und der alte Mann war längst wieder unten. An jedem Abend danach ist
        // er von Anfang an da und sieht ihn gehen.
        if spielstand::spielstand().bind().abende > 0 {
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
        let oben = self.treppe.bind().drauf && self.hauptperson.get_global_position().y < grenze;
        if oben != self.oben {
            self.oben = oben;
            if oben {
                klang::umgebung("wind_schleife", 4.0, -9.0);
                klang::musik("", 0.0, 0.0);
            } else {
                let gebiet = self.gebiet.bind();
                klang::musik(&gebiet.musik.to_string(), gebiet.musik_db, gebiet.musik_nach);
                let (ton, db) = (self.gebiet.bind().umgebungston.to_string(), self.gebiet.bind().umgebung_db);
                klang::umgebung(&ton, 4.0, db);
            }
        }
    }

    /// Er setzt sich nur, wenn er will.
    fn bank_pruefen(&mut self) {
        let weg = self.hauptperson.get_global_position() - self.bank.get_global_position();
        let hauptperson = self.hauptperson.bind();
        let bereit = hauptperson.steuerbar && hauptperson.zustand == Zustand::Frei && self.hauptperson.is_on_floor();
        if !bereit || weg.x.abs() > SITZWEITE || weg.y.abs() > 12.0 {
            return;
        }
        let input = Input::singleton();
        let will = input.is_action_just_pressed("hochziehen") || input.is_action_just_pressed("ducken");
        if !will {
            return;
        }
        drop(hauptperson);
        self.sitzt = true;
        self.gebiet.bind_mut().verlassen = true;
        self.starte(Self::schluss(self.to_gd()));
    }

    /// Er sitzt noch genauso da wie vorhin.
    fn auf_der_bank(&mut self) {
        self.sitzt = true;
        self.treppe.bind_mut().offen = true;
        let bank = self.bank.get_global_position();
        self.hauptperson.set_global_position(Vector2::new(bank.x, bank.y - 1.0));
        self.hauptperson.set_z_index(-2);
        let mut hauptperson = self.hauptperson.bind_mut();
        hauptperson.steuerbar = false;
        hauptperson.fuehren();
        hauptperson.koerper.bind_mut().zeige("sitzen", 1.0);
        drop(hauptperson);
        self.gebiet.bind_mut().verlassen = true;
        self.gebiet.bind().kamera.clone().bind_mut().springen();
    }

    // ------------------------------------------------------------ Daheim

    /// Er liegt da, als hätte er die ganze Zeit gelegen.
    fn im_bett(&mut self) {
        self.schlaeft = true;
        self.daheim.bind_mut().aufwachen();
        let ort = self.bett.bind().bett();
        self.hauptperson.set_global_position(ort);
        self.hauptperson.reset_physics_interpolation();
        let mut er = self.hauptperson.bind_mut();
        er.steuerbar = false;
        er.fuehren();
        // Der Kopf liegt auf dem Kissen.
        er.blick = 1.0;
        er.koerper.bind_mut().zeige("liegen", 1.0);
        drop(er);
        self.gebiet.bind_mut().verlassen = true;
        self.gebiet.bind().kamera.clone().bind_mut().springen();
    }

    fn schlafen(&mut self) {
        if !std::mem::replace(&mut self.schlaeft, true) {
            self.gebiet.bind_mut().verlassen = true;
            self.starte(Self::einschlafen(self.to_gd()));
        }
    }

    /// Er schläft ein, und es wird nicht morgen.
    async fn einschlafen(ich: Gd<Self>) -> Result<(), Weg> {
        warte(&ich, 0.02).await?;
        let (gebiet, mut er) = (ich.bind().gebiet.clone(), ich.bind().hauptperson.clone());
        let bett = ich.bind().bett.bind().bett();
        er.bind_mut().steuerbar = false;
        er.bind_mut().fuehren();
        let mut koerper = er.bind().koerper.clone();
        let weg = bett.x - er.get_global_position().x;
        if weg.abs() > 2.0 {
            er.bind_mut().blick = vorzeichen(weg);
            koerper.bind_mut().zeige("laufen", 0.6);
            blende(&ich, &er, "global_position:x", bett.x.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        er.bind_mut().blick = 1.0;
        koerper.bind_mut().rueckwaerts("aufstehen");
        blende(&ich, &er, "global_position:y", bett.y.to_variant(), 0.5).await?;
        warte(&ich, 0.7).await?;
        koerper.bind_mut().rueckwaerts("aufwachen");
        warte(&ich, 1.6).await?;
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            stand.ausgeschlafen("daheim".into(), "Bett".into());
            stand.speichern();
        }
        // Auch wer hier träumt, wacht am selben Abend auf.
        let schon_dunkel = traeume::traeumen(&ich.clone().upcast(), "stadt").await?;
        let dauer = if schon_dunkel { 0.3 } else { 1.6 };
        gebiet.signals().weiter().emit("daheim", Color::from_rgb(0.0, 0.0, 0.0), dauer, 1.8);
        Ok(())
    }

    async fn aufwachen(ich: Gd<Self>) -> Result<(), Weg> {
        warte(&ich, 2.6).await?;
        ich.clone().bind_mut().schlagen();
        warte(&ich, 1.6).await?;
        let mut er = ich.bind().hauptperson.clone();
        let mut koerper = er.bind().koerper.clone();
        let boden = ich.bind().bett.get_global_position().y;
        for bewegung in ["aufwachen", "aufstehen"] {
            koerper.bind_mut().spiele_neu(bewegung, 1.0);
            if bewegung == "aufstehen" {
                blende(&ich, &er, "global_position:y", boden.to_variant(), 0.6).await?;
            }
            while koerper.is_playing() {
                warte(&ich, 0.05).await?;
            }
        }
        er.bind_mut().freigeben();
        er.bind_mut().steuerbar = true;
        {
            let mut stadt = ich.clone();
            let mut stadt = stadt.bind_mut();
            stadt.schlaeft = false;
            stadt.gebiet.bind_mut().verlassen = false;
        }
        warte(&ich, 5.0).await?;
        traeume::nachhall(&ich.upcast());
        Ok(())
    }

    /// Himmel und Licht laufen einmal durch, alles darunter beeilt sich.
    fn raffen(&mut self, delta: f32) {
        let Some(vorbei) = &mut self.raffer else {
            return;
        };
        *vorbei += delta;
        let zeit = *vorbei / (self.raffer_dauer * self.raffer_tempo);
        if zeit >= 1.0 {
            self.raffer = None;
            Engine::singleton().set_time_scale(1.0);
            self.gebiet.bind_mut().tageszeit_aus();
            self.signals().derselbe_abend().emit();
        } else {
            self.gebiet.bind_mut().tageszeit(zeit, sonne_um(zeit, 104.0));
        }
    }

    #[signal]
    fn derselbe_abend();
    #[signal]
    fn glockenschlag();

    /// Nur wenn der Abend von vorn beginnt, schlägt die Glocke, ein einziges Mal. Mit dem Schlag geht ein Zug durch
    /// alle Fäden zugleich, auch durch die fernen. Niemand schaut auf.
    fn schlagen(&mut self) {
        klang::spiele("stadt_glocke", -10.0, 1.0, 0.0);
        for mut b in bewohner(&self.to_gd().upcast()) {
            b.bind_mut().ruck(0.9);
        }
        self.ferne.bind_mut().ruck();
        self.signals().glockenschlag().emit();
    }

    async fn nacht_und_tag(mut ich: Gd<Self>) -> Result<(), Weg> {
        // Erst wenn alles einmal gezeichnet ist, weiß die Totale, wo sie steht.
        warte(&ich, 0.2).await?;
        let gebiet = ich.bind().gebiet.clone();
        let mut kamera = gebiet.bind().kamera.clone();
        Self::totale(&ich, &gebiet, 0.1);
        klang::umgebung("wind_schleife", 3.0, -12.0);
        warte(&ich, 4.0).await?;
        {
            let mut stadt = ich.bind_mut();
            Engine::singleton().set_time_scale(stadt.raffer_tempo as f64);
            stadt.raffer = Some(0.0);
        }
        ich.signals().derselbe_abend().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(&ich)?;
        ich.bind_mut().schlagen();
        warte(&ich, 2.2).await?;
        let rueckweg = ich.bind().raffer_rueckweg;
        kamera.bind_mut().fahre_heran(rueckweg);
        warte(&ich, rueckweg as f64 + 0.2).await?;
        for mut b in bewohner(&ich.clone().upcast()) {
            let mut b = b.bind_mut();
            let laenge = b.faden_laenge;
            b.faden.bind_mut().set_laenge(laenge);
        }
        ich.bind_mut().wach = true;
        Ok(())
    }

    async fn aufstehen(mut ich: Gd<Self>) -> Result<(), Weg> {
        let mut hauptperson = ich.bind().hauptperson.clone();
        let mut koerper = hauptperson.bind().koerper.clone();
        koerper.bind_mut().rueckwaerts("hinsetzen");
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(&ich)?;
        hauptperson.set_z_index(0);
        hauptperson.bind_mut().steuerbar = true;
        hauptperson.bind_mut().freigeben();
        let mut stadt = ich.bind_mut();
        stadt.sitzt = false;
        stadt.gebiet.bind_mut().verlassen = false;
        Ok(())
    }

    /// Fährt zurück, bis man die ganze Stadt sieht.
    fn totale(ich: &Gd<Self>, gebiet: &Gd<Gebiet>, dauer: f32) {
        let (mitte, zoom) = (ich.bind().totale_mitte, ich.bind().totale_zoom);
        verkleinerbar(&gebiet.clone().upcast());
        for mut b in bewohner(&ich.clone().upcast()) {
            // Weit weg wirken die Fäden sonst zu kurz.
            b.bind_mut().faden.bind_mut().set_laenge(420.0);
        }
        gebiet.bind().kamera.clone().bind_mut().fahre_zurueck(mitte, zoom, dauer);
    }

    async fn schluss(ich: Gd<Self>) -> Result<(), Weg> {
        let (gebiet, mut hauptperson) = (ich.bind().gebiet.clone(), ich.bind().hauptperson.clone());
        ich.bind().ball.clone().bind_mut().ablegen();
        hauptperson.bind_mut().steuerbar = false;
        hauptperson.bind_mut().fuehren();
        Self::hinsetzen(&ich, hauptperson).await?;

        warte(&ich, 2.6).await?;
        ich.bind().abendgang.clone().bind_mut().leise = true;
        let (dauer, stille) = (ich.bind().totale_dauer, ich.bind().totale_stille);
        Self::totale(&ich, &gebiet, dauer);
        klang::umgebung("", dauer * 0.8, 0.0);
        klang::musik("", 0.0, 0.0);
        warte(&ich, (dauer + stille) as f64).await?;
        let mut stand = spielstand::spielstand();
        let erstes_mal = !std::mem::replace(&mut stand.bind_mut().titel_da, true);
        let wohin = if erstes_mal { "titel" } else { "wieder" };
        gebiet.signals().weiter().emit(wohin, Color::from_rgb(0.03, 0.035, 0.045), 3.5, 1.6);
        Ok(())
    }

    /// Geht bis vor die Bank und setzt sich, mit dem Rücken zu uns.
    async fn hinsetzen(ich: &Gd<Self>, mut hauptperson: Gd<Hauptperson>) -> Result<(), Weg> {
        let bank = ich.bind().bank.get_global_position().x;
        let weg = bank - hauptperson.get_global_position().x;
        let mut koerper = hauptperson.bind().koerper.clone();
        if weg.abs() > 1.0 {
            hauptperson.bind_mut().blick = vorzeichen(weg);
            koerper.bind_mut().zeige("laufen", 0.7);
            blende(ich, &hauptperson, "position:x", bank.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        hauptperson.bind_mut().blick = 1.0;
        koerper.bind_mut().zeige("stehen", 1.0);
        warte(ich, 0.5).await?;
        // Er sitzt hinter der Lehne, also zwischen Geländer und Bank.
        hauptperson.set_z_index(-2);
        koerper.bind_mut().spiele_neu("hinsetzen", 1.0);
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(ich)?;
        klang::spiele("landung", -26.0, 1.4, 0.0);
        koerper.bind_mut().zeige("sitzen", 1.0);
        Ok(())
    }
}

/// Drückt er etwas, womit er sonst laufen, springen oder aufstehen würde?
fn will_weiter() -> bool {
    let input = Input::singleton();
    ["links", "rechts", "springen", "hochziehen", "bestaetigen"].iter().any(|a| input.is_action_just_pressed(*a))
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
