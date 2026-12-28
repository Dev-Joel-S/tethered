//! Spielt eine Folge von Einstellungen ab. Für eine neue Cutscene die Szene cutscenes/cutscene.tscn
//! erben und die Liste füllen.

use godot::classes::{ColorRect, INode, Node, ShaderMaterial, Sprite2D};
use godot::prelude::*;

use crate::cutscenes::einstellung::Einstellung;
use crate::cutscenes::faden_nah::FadenNah;
use crate::faden::Faden;
use crate::hilfe::{lerp, mit_alpha, sanft, zufall};
use crate::spiel::{klang, spielstand};

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Cutscene {
    #[export]
    pub einstellungen: Array<Gd<Einstellung>>,
    #[export]
    pub danach: GString,
    #[export]
    #[init(val = Color::BLACK)]
    pub schlussfarbe: Color,
    #[export]
    pub schluss_raus: f32,
    #[export]
    #[init(val = 1.0)]
    pub schluss_rein: f32,
    #[export(range = (0.0, 1.2))]
    #[init(val = 0.24)]
    pub farbkraft: f32,
    /// Danach ist die Hauptperson frei und verletzt.
    #[export]
    pub befreit: bool,

    e: Option<Gd<Einstellung>>,
    zeit: f32,
    /// Die wievielte Einstellung als nächste kommt.
    naechste: usize,
    ton_gespielt: bool,
    gerissen: bool,

    #[init(node = "Leinwand/Bild")]
    bild: OnReady<Gd<Sprite2D>>,
    #[init(node = "Leinwand/Figur")]
    figur: OnReady<Gd<Sprite2D>>,
    #[init(node = "Leinwand/Faden")]
    faden: OnReady<Gd<Faden>>,
    #[init(node = "Leinwand/FadenNah")]
    nah: OnReady<Gd<FadenNah>>,
    #[init(node = "Leinwand/Blende")]
    blende: OnReady<Gd<ColorRect>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Cutscene {
    fn ready(&mut self) {
        let nach = self.base().get_node_as::<ColorRect>("Nachbearbeitung/Flaeche").get_material();
        if let Some(mut nach) = nach.and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            nach.set_shader_parameter("farbkraft", &self.farbkraft.to_variant());
        }
        self.weiterschalten();
    }

    fn process(&mut self, delta: f64) {
        let Some(e) = self.e.clone() else {
            return;
        };
        let e = e.bind();
        self.zeit += delta as f32;
        if !self.ton_gespielt && self.zeit >= e.ton_ab {
            self.ton_gespielt = true;
            klang::spiele(&e.ton.to_string(), e.ton_db, 1.0, 0.0);
        }
        if e.riss_bei >= 0.0 && !self.gerissen && self.zeit >= e.riss_bei {
            self.gerissen = true;
            if e.faden_zeigen {
                self.faden.bind_mut().reissen();
            }
        }
        if e.blende_dauer > 0.0 {
            let deckung = (1.0 - self.zeit / e.blende_dauer).clamp(0.0, 1.0);
            self.blende.set_color(mit_alpha(e.blende_farbe, deckung));
        }
        self.stellen(&e, (self.zeit / e.dauer).clamp(0.0, 1.0));
        if self.zeit >= e.dauer {
            drop(e);
            self.weiterschalten();
        }
    }
}

#[godot_api]
impl Cutscene {
    #[signal]
    fn weiter(szenenname: GString, farbe: Color, raus: f32, rein: f32);

    fn weiterschalten(&mut self) {
        let Some(einstellung) = self.einstellungen.get(self.naechste) else {
            self.e = None;
            if self.befreit {
                let mut stand = spielstand::spielstand();
                let mut stand = stand.bind_mut();
                stand.frei = true;
                stand.verletzen();
            }
            let (danach, farbe) = (self.danach.clone(), self.schlussfarbe);
            let (raus, rein) = (self.schluss_raus, self.schluss_rein);
            self.signals().weiter().emit(&danach, farbe, raus, rein);
            return;
        };
        self.naechste += 1;
        self.e = Some(einstellung.clone());
        let e = einstellung.bind();
        self.zeit = 0.0;
        self.ton_gespielt = e.ton.is_empty();
        self.gerissen = false;
        self.bild.set_texture(e.bild.as_ref());
        self.figur.set_texture(e.figur.as_ref());
        self.figur.set_visible(e.figur.is_some());
        self.nah.set_visible(e.faden_nah);
        self.nah.bind_mut().neu(e.riss_bei);
        self.blende.set_color(mit_alpha(e.blende_farbe, if e.blende_dauer > 0.0 { 1.0 } else { 0.0 }));
        if !e.umgebung.is_empty() {
            klang::umgebung(&e.umgebung.to_string(), 0.4, 0.0);
        }
        self.stellen(&e, 0.0);
        self.faden.set_visible(e.faden_zeigen);
        let kopf = self.faden.get_global_position();
        let mut faden = self.faden.bind_mut();
        faden.dicke = e.faden_dicke;
        if e.faden_zeigen {
            faden.set_gerissen(false);
            faden.set_laenge(kopf.y + 60.0);
            faden.verankern(Vector2::new(kopf.x, -60.0));
        }
    }

    /// Stellt alles so, wie es nach dem Anteil t der Einstellung aussieht.
    fn stellen(&mut self, e: &Einstellung, t: f32) {
        let weich = if e.auslaufen > 0.0 {
            lerp(t, 1.0 - (1.0 - t).powi(3), e.auslaufen)
        } else {
            lerp(t, t * t, -e.auslaufen)
        };
        let ruck = Vector2::new(zufall(-1.0, 1.0), zufall(-1.0, 1.0)) * e.wackeln;
        let bild = (e.von.lerp(e.bis, weich) + ruck).round();
        self.bild.set_position(bild);
        let mut kopf = bild + e.faden_kopf;
        if let Some(textur) = &e.figur {
            let halb = textur.get_size() / 2.0;
            let g = lerp(e.figur_groesse_von, e.figur_groesse_bis, weich);
            let winkel = lerp(e.figur_drehung_von, e.figur_drehung_bis, weich);
            let ort = (e.figur_von.lerp(e.figur_bis, weich) + halb + ruck).round();
            self.figur.set_position(ort);
            self.figur.set_rotation(winkel);
            self.figur.set_scale(Vector2::splat(g));
            kopf = ort + ((e.faden_kopf - halb) * g).rotated(winkel);
        }
        self.faden.set_global_position(kopf);
        {
            let mut faden = self.faden.bind_mut();
            faden.sichtbarkeit = lerp(e.faden_sichtbar_von, e.faden_sichtbar_bis, sanft(0.0, 0.8, t));
            faden.spannung = lerp(e.faden_spannung_von, e.faden_spannung_bis, t);
        }
        self.nah.bind_mut().spannung = if e.riss_bei > 0.0 { (self.zeit / e.riss_bei).clamp(0.0, 1.0) } else { t };
    }
}
