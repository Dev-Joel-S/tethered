//! Grundlage aller Gebiete: Farben, Kamera, Nebel, Übergang zum nächsten Gebiet.

use godot::classes::{ColorRect, ShaderMaterial};
use godot::prelude::*;

use crate::daten::Palette;
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::begleitung::Begleitung;
use crate::gebiete::klangraum;
use crate::gebiete::tageszeit::{Stimmung, stimmung_um};
use crate::hilfe::{Weg, hin_zu, lerp, sanft, warte};
use crate::kamera::Kamera;
use crate::spiel::klang::Raum;
use crate::spiel::{dialog, klang};
use crate::ui::gedanken::Gedanken;

/// So viele Laternen kennt der Shader der Nachbearbeitung.
const LAMPEN: usize = 10;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gebiet {
    #[export]
    pub palette: Option<Gd<Palette>>,
    /// Bis dahin wandeln sich die Farben, während er durch das Gebiet geht. Leer heißt, sie bleiben.
    #[export]
    pub palette_ende: Option<Gd<Palette>>,
    /// Von hier bis dort geschieht das (x).
    #[export]
    pub wandel: Vector2,
    #[export]
    #[init(val = 2000.0)]
    pub breite: f32,
    /// Weiter links kommt die Hauptperson nicht (x).
    #[export]
    pub links: f32,
    /// Die Hauptperson darf in beide Richtungen. Die Farben werden dann mit allem kräftiger, was sie schon gesehen hat,
    /// egal auf welcher Seite.
    #[export]
    pub frei: bool,
    #[export]
    pub umgebungston: GString,
    #[export]
    pub umgebung_db: f32,
    /// Das Stück, das zu diesem Ort gehört, siehe werkzeuge/musik.py. Leer heißt, hier ist keins.
    #[export]
    pub musik: GString,
    #[export]
    pub musik_db: f32,
    /// Nach so vielen Sekunden fängt es an.
    #[export]
    #[init(val = 9.0)]
    pub musik_nach: f32,
    /// Wie es hier hallt. Einzelne Stellen können anders klingen, siehe klangraum.rs.
    #[export]
    pub raum: Raum,
    #[export]
    #[init(val = "schritt_erde".into())]
    pub schritt_ton: GString,
    /// Dorthin geht es am rechten Rand weiter. Leer lassen, wenn das Gebiet anders endet.
    #[export]
    pub danach: GString,
    /// Und dorthin am linken Rand. Leer heißt, dort ist Schluss.
    #[export]
    pub davor: GString,
    /// Läuft die Hauptperson von links ins Bild?
    #[export]
    pub hereinlaufen: bool,

    /// Springt mitten ins Gebiet, nur für Testsprünge.
    #[var]
    pub einstieg: GString,
    #[var]
    pub verlassen: bool,

    #[var]
    #[init(node = "Figuren/Hauptperson")]
    pub hauptperson: OnReady<Gd<Hauptperson>>,
    #[var]
    #[init(node = "Kamera")]
    pub kamera: OnReady<Gd<Kamera>>,
    /// Die zweite Person mit der Katze, siehe begleitung.rs.
    #[var]
    pub begleitung: Option<Gd<Begleitung>>,
    /// Wie weit die Farben gerade gewandelt sind, 0 bis 1.
    gewandelt: f32,
    himmel: Option<Gd<ShaderMaterial>>,
    nach: Option<Gd<ShaderMaterial>>,
    /// Wie bedrohlich es gerade ist, 0 bis 1. Der Ablauf des Gebiets setzt es, das Bild und der Ton gehen langsam mit.
    #[var]
    pub spannung: f32,
    spuerbar: f32,
    takt: u32,
    /// Wie weit er schon links und rechts war (x).
    gesehen: Option<(f32, f32)>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gebiet {
    fn ready(&mut self) {
        let (breite, hauptperson) = (self.breite, self.hauptperson.clone());
        {
            let mut kamera = self.kamera.bind_mut();
            kamera.grenze_rechts = breite;
            kamera.ziel = Some(hauptperson.upcast());
        }
        let ton = self.schritt_ton.clone();
        self.hauptperson.bind_mut().schritt_ton = ton;
        self.einfaerben();
        self.farbkraft();
        self.kamera.bind_mut().springen();
        if !self.umgebungston.is_empty() {
            klang::umgebung(&self.umgebungston.to_string(), 2.5, self.umgebung_db);
        }
        klang::musik(&self.musik.to_string(), self.musik_db, self.musik_nach);
        klang::raum(self.raum, true);
        if self.hereinlaufen {
            let ich = self.to_gd();
            let _frei = self.base_mut();
            godot::task::spawn(async move {
                let _ = Self::herein(ich).await;
            });
        }
        let mut begleitung = Begleitung::new_alloc();
        begleitung.set_name("Begleitung");
        self.base_mut().add_child(&begleitung);
        self.begleitung = Some(begleitung);
        let mut gedanken = Gedanken::new_alloc();
        gedanken.set_name("Gedanken");
        self.base_mut().add_child(&gedanken);
        self.signals().bereit().emit();
    }

    fn exit_tree(&mut self) {
        klang::spannung(0.0);
        let _frei = self.base_mut();
        dialog::abbrechen();
    }

    fn physics_process(&mut self, delta: f64) {
        self.anspannen(delta as f32);
        self.takt += 1;
        if self.takt % 8 == 0 {
            let hier = klangraum::bei(&self.hauptperson.clone().upcast());
            klang::raum(hier.unwrap_or(self.raum), false);
        }
        let ecke = self.kamera.get_screen_center_position() - Vector2::new(240.0, 135.0);
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("ecke", &ecke.to_variant());
        }
        let ort = self.hauptperson.get_global_position();
        let (von, bis) = self.gesehen.unwrap_or((ort.x, ort.x));
        self.gesehen = Some((von.min(ort.x), bis.max(ort.x)));
        if (self.wandlung() - self.gewandelt).abs() > 0.008 {
            self.einfaerben();
        }
        self.farbkraft();
        let gefuehrt = self.hauptperson.bind().zustand == Zustand::Gefuehrt;
        let rechter_rand = self.breite - 10.0;
        let linker_rand = self.links + 10.0;
        if !self.davor.is_empty() && !self.verlassen && !gefuehrt && ort.x < self.links + 14.0 {
            self.gehen(self.davor.clone(), -1.0);
        } else if ort.x < linker_rand && !gefuehrt && !self.verlassen {
            self.hauptperson.set_global_position(Vector2::new(linker_rand, ort.y));
        } else if self.danach.is_empty() && ort.x > rechter_rand {
            self.hauptperson.set_global_position(Vector2::new(rechter_rand, ort.y));
        }
        if !self.danach.is_empty() && !self.verlassen && ort.x > self.breite - 14.0 {
            self.gehen(self.danach.clone(), 1.0);
        }
    }
}

#[godot_api]
impl Gebiet {
    /// Bitte an die Hauptszene, zur nächsten Szene zu wechseln.
    #[signal]
    pub fn weiter(szenenname: GString, farbe: Color, raus: f32, rein: f32);
    /// Alles ist gefärbt und steht, jetzt darf der Ablauf des Gebiets anfangen.
    #[signal]
    pub fn bereit();

    /// 0 am linken Rand, 1 am rechten. Ist er frei, zählt der Teil der Straße, den er schon gesehen hat.
    #[func]
    pub fn fortschritt(&self) -> f32 {
        let weite = self.breite - self.links;
        let weit = match self.gesehen {
            _ if !self.frei => self.hauptperson.get_global_position().x - self.links,
            Some((von, bis)) => bis - von,
            None => 0.0,
        };
        (weit / weite).clamp(0.0, 1.0)
    }

    /// Der Rand wird etwas dunkler, und darunter liegt ein tiefer Ton. Es kommt schneller, als es geht.
    fn anspannen(&mut self, delta: f32) {
        if self.spuerbar == 0.0 && self.spannung == 0.0 {
            return;
        }
        let tempo = if self.spannung > self.spuerbar { 0.9 } else { 0.35 };
        self.spuerbar = hin_zu(self.spuerbar, self.spannung, tempo * delta);
        klang::spannung(self.spuerbar);
        let vignette = self.farben().bind().vignette;
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("vignette", &(vignette + 0.3 * self.spuerbar).to_variant());
        }
    }

    /// Er läuft aus dem Bild, dann kommt die nächste Szene.
    fn gehen(&mut self, wohin: GString, richtung: f32) {
        self.verlassen = true;
        self.fuehre(richtung);
        let nebel = self.farben().bind().nebel;
        self.signals().weiter().emit(&wohin, nebel.darkened(0.35), 1.1, 1.4);
    }

    /// Darf jetzt eine gespielte Katze dabei sein?
    pub fn katze_darf(&mut self, an: bool) {
        if let Some(begleitung) = &mut self.begleitung {
            begleitung.bind_mut().darf = an;
        }
    }

    /// Himmel und Licht zu einer Tageszeit, siehe tageszeit.rs. `sonne`: Mitte und Halbmesser im Bild.
    pub fn tageszeit(&mut self, zeit: f32, sonne: Vector3) {
        self.stimme(&stimmung_um(zeit), sonne);
    }

    pub fn stimme(&mut self, s: &Stimmung, sonne: Vector3) {
        if let Some(himmel) = &mut self.himmel {
            himmel.set_shader_parameter("oben", &s.oben.to_variant());
            himmel.set_shader_parameter("unten", &s.unten.to_variant());
            himmel.set_shader_parameter("licht", &s.licht.to_variant());
            himmel.set_shader_parameter("sterne", &s.sterne.to_variant());
            himmel.set_shader_parameter("sonne", &sonne.to_variant());
        }
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("ton", &Vector3::new(s.ton.r, s.ton.g, s.ton.b).to_variant());
        }
    }

    /// Damit wird alles malgenommen, was kein Licht abbekommt.
    pub fn toene(&mut self, ton: Vector3) {
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("ton", &ton.to_variant());
        }
    }

    /// Verschiebt den hellen Fleck am Himmel.
    pub fn lichtfleck(&mut self, ort: Vector2) {
        if let Some(himmel) = &mut self.himmel {
            himmel.set_shader_parameter("licht_ort", &ort.to_variant());
        }
    }

    /// Himmel und Licht wieder wie in der Palette.
    pub fn tageszeit_aus(&mut self) {
        self.einfaerben();
        if let Some(himmel) = &mut self.himmel {
            himmel.set_shader_parameter("sterne", &0.0.to_variant());
            himmel.set_shader_parameter("sonne", &Vector3::ZERO.to_variant());
        }
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("ton", &Vector3::ONE.to_variant());
        }
    }

    /// Laternen, die nachts hell bleiben: Ort im Bild, Halbmesser, Stärke. Höchstens zehn. Fenster leuchten
    /// dann nicht mehr von selbst.
    pub fn lampen(&mut self, lampen: &[Vector4]) {
        let mut alle = lampen.to_vec();
        alle.resize(LAMPEN, Vector4::ZERO);
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("lampen", &PackedVector4Array::from(alle).to_variant());
            nach.set_shader_parameter("fenster_hell", &0.0.to_variant());
            nach.set_shader_parameter("lampen_zahl", &(lampen.len().min(LAMPEN) as i32).to_variant());
        }
    }

    fn wandlung(&self) -> f32 {
        if self.palette_ende.is_none() {
            return 0.0;
        }
        sanft(self.wandel.x, self.wandel.y, self.hauptperson.get_global_position().x)
    }

    /// Die Farben, wie sie hier und jetzt gelten.
    fn farben(&self) -> Gd<Palette> {
        let palette = self.palette.clone().expect("Das Gebiet hat keine Palette.");
        match &self.palette_ende {
            Some(ende) => palette.bind().misch(&ende.bind(), self.gewandelt),
            None => palette,
        }
    }

    fn einfaerben(&mut self) {
        self.gewandelt = self.wandlung();
        let palette = self.farben();
        let material = |pfad: &str| {
            let flaeche = self.base().get_node_as::<ColorRect>(pfad);
            flaeche.get_material().and_then(|m| m.try_cast::<ShaderMaterial>().ok())
        };
        (self.himmel, self.nach) = (material("Himmel/Flaeche"), material("Nachbearbeitung/Flaeche"));
        {
            let p = palette.bind();
            if let Some(himmel) = &mut self.himmel {
                himmel.set_shader_parameter("oben", &p.himmel_oben.to_variant());
                himmel.set_shader_parameter("unten", &p.himmel_unten.to_variant());
                himmel.set_shader_parameter("licht", &p.licht.to_variant());
            }
            if let Some(nach) = &mut self.nach {
                nach.set_shader_parameter("vignette", &p.vignette.to_variant());
            }
        }
        faerbe_kinder(&self.to_gd().upcast(), &palette);
    }

    fn farbkraft(&mut self) {
        let palette = self.farben();
        let kraft = {
            let p = palette.bind();
            lerp(p.farbkraft_anfang, p.farbkraft_ende, self.fortschritt())
        };
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("farbkraft", &kraft.to_variant());
        }
    }

    /// Lässt ihn von allein laufen, bei 0 hat ihn wieder der Spieler.
    fn fuehre(&mut self, richtung: f32) {
        let mut hauptperson = self.hauptperson.bind_mut();
        hauptperson.steuerbar = richtung == 0.0;
        hauptperson.automatik = richtung;
    }

    async fn herein(mut ich: Gd<Self>) -> Result<(), Weg> {
        ich.bind_mut().fuehre(1.0);
        warte(&ich, 1.1).await?;
        let mut gebiet = ich.bind_mut();
        if !gebiet.verlassen {
            gebiet.fuehre(0.0);
        }
        Ok(())
    }
}

/// Alles, was eine Funktion einfaerben() hat, bekommt die Farben des Gebiets.
fn faerbe_kinder(knoten: &Gd<Node>, palette: &Gd<Palette>) {
    for mut k in knoten.get_children().iter_shared() {
        if k.has_method("einfaerben") {
            k.call("einfaerben", &[palette.to_variant()]);
        }
        faerbe_kinder(&k, palette);
    }
}
