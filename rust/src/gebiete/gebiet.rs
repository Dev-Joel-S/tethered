//! Grundlage aller Gebiete: Farben, Kamera, Nebel, Übergang zum nächsten Gebiet.

use godot::classes::{ColorRect, ShaderMaterial};
use godot::prelude::*;

use crate::daten::Palette;
use crate::figuren::held::{Held, Zustand};
use crate::hilfe::{Weg, lerp, warte};
use crate::kamera::Kamera;
use crate::spiel::{dialog, klang};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gebiet {
    #[export]
    pub palette: Option<Gd<Palette>>,
    #[export]
    #[init(val = 2000.0)]
    pub breite: f32,
    /// Weiter links kommt der Held nicht (x).
    #[export]
    pub links: f32,
    /// Der Held darf in beide Richtungen. Die Farben werden dann mit allem kräftiger, was er schon gesehen hat,
    /// egal auf welcher Seite.
    #[export]
    pub frei: bool,
    #[export]
    pub umgebungston: GString,
    #[export]
    pub umgebung_db: f32,
    #[export]
    #[init(val = "schritt_erde".into())]
    pub schritt_ton: GString,
    /// Dorthin geht es am rechten Rand weiter. Leer lassen, wenn das Gebiet anders endet.
    #[export]
    pub danach: GString,
    /// Läuft der Held von links ins Bild?
    #[export]
    pub hereinlaufen: bool,

    /// Springt mitten ins Gebiet, nur für Testsprünge.
    #[var]
    pub einstieg: GString,
    #[var]
    pub verlassen: bool,

    #[var]
    #[init(node = "Figuren/Held")]
    pub held: OnReady<Gd<Held>>,
    #[var]
    #[init(node = "Kamera")]
    pub kamera: OnReady<Gd<Kamera>>,
    nach: Option<Gd<ShaderMaterial>>,
    /// Wie weit er schon links und rechts war (x).
    gesehen: Option<(f32, f32)>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gebiet {
    fn ready(&mut self) {
        let (breite, held) = (self.breite, self.held.clone());
        {
            let mut kamera = self.kamera.bind_mut();
            kamera.grenze_rechts = breite;
            kamera.ziel = Some(held.upcast());
        }
        let ton = self.schritt_ton.clone();
        self.held.bind_mut().schritt_ton = ton;
        self.einfaerben();
        self.farbkraft();
        self.kamera.bind_mut().springen();
        if !self.umgebungston.is_empty() {
            klang::umgebung(&self.umgebungston.to_string(), 2.5, self.umgebung_db);
        }
        if self.hereinlaufen {
            let ich = self.to_gd();
            let _frei = self.base_mut();
            godot::task::spawn(async move {
                let _ = Self::herein(ich).await;
            });
        }
        self.signals().bereit().emit();
    }

    fn exit_tree(&mut self) {
        let _frei = self.base_mut();
        dialog::abbrechen();
    }

    fn physics_process(&mut self, _delta: f64) {
        let ort = self.held.get_global_position();
        let (von, bis) = self.gesehen.unwrap_or((ort.x, ort.x));
        self.gesehen = Some((von.min(ort.x), bis.max(ort.x)));
        self.farbkraft();
        let gefuehrt = self.held.bind().zustand == Zustand::Gefuehrt;
        let rechter_rand = self.breite - 10.0;
        let linker_rand = self.links + 10.0;
        if ort.x < linker_rand && !gefuehrt {
            self.held.set_global_position(Vector2::new(linker_rand, ort.y));
        } else if self.danach.is_empty() && ort.x > rechter_rand {
            self.held.set_global_position(Vector2::new(rechter_rand, ort.y));
        }
        if !self.danach.is_empty() && !self.verlassen && ort.x > self.breite - 14.0 {
            self.verlassen = true;
            self.fuehre_nach_rechts(true);
            let nebel = self.palette.as_ref().map_or(Color::BLACK, |p| p.bind().nebel);
            let danach = self.danach.clone();
            self.signals().weiter().emit(&danach, nebel.darkened(0.35), 1.1, 1.4);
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
            _ if !self.frei => self.held.get_global_position().x - self.links,
            Some((von, bis)) => bis - von,
            None => 0.0,
        };
        (weit / weite).clamp(0.0, 1.0)
    }

    fn einfaerben(&mut self) {
        let palette = self.palette.clone().expect("Das Gebiet hat keine Palette.");
        let himmel = self.base().get_node_as::<ColorRect>("Himmel/Flaeche").get_material();
        self.nach = self
            .base()
            .get_node_as::<ColorRect>("Nachbearbeitung/Flaeche")
            .get_material()
            .and_then(|m| m.try_cast().ok());
        {
            let p = palette.bind();
            if let Some(mut himmel) = himmel.and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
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
        let Some(palette) = &self.palette else {
            return;
        };
        let kraft = {
            let p = palette.bind();
            lerp(p.farbkraft_anfang, p.farbkraft_ende, self.fortschritt())
        };
        if let Some(nach) = &mut self.nach {
            nach.set_shader_parameter("farbkraft", &kraft.to_variant());
        }
    }

    fn fuehre_nach_rechts(&mut self, an: bool) {
        let mut held = self.held.bind_mut();
        held.steuerbar = !an;
        held.automatik = if an { 1.0 } else { 0.0 };
    }

    async fn herein(mut ich: Gd<Self>) -> Result<(), Weg> {
        ich.bind_mut().fuehre_nach_rechts(true);
        warte(&ich, 1.1).await?;
        let mut gebiet = ich.bind_mut();
        if !gebiet.verlassen {
            gebiet.fuehre_nach_rechts(false);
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
