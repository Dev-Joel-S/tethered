//! Wasser: ein Bach, durch den man waten kann, oder ein See, der nur daliegt. Es spiegelt, was darüber zu sehen ist.

use godot::classes::back_buffer_copy::CopyMode;
use godot::classes::control::MouseFilter;
use godot::classes::{BackBufferCopy, ColorRect, Shader, ShaderMaterial};
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::spielkatze;
use crate::hilfe::{self, mit_alpha};
use crate::spiel::klang;

/// So langsam kommt er im Wasser voran.
const WATEN: f32 = 0.58;

struct Ring {
    x: f32,
    alter: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Wasser {
    /// Breite und Tiefe. Die linke obere Ecke ist der Ort des Knotens.
    #[export]
    #[init(val = Vector2::new(200.0, 20.0))]
    pub groesse: Vector2,
    #[export]
    #[init(val = Color::from_rgb(0.2, 0.36, 0.42))]
    pub farbe: Color,
    #[export]
    #[init(val = 0.6)]
    pub spiegelung: f32,
    #[export]
    #[init(val = 0.4)]
    pub klar: f32,
    #[export]
    #[init(val = 1.0)]
    pub unruhe: f32,
    /// So schnell fließt es (Bildpunkte je Sekunde).
    #[export]
    pub fliesst: f32,
    /// So schräg sind die Ufer (Bildpunkte je Zeile).
    #[export]
    pub ufer: f32,
    #[export]
    pub watbar: bool,
    /// Hier ist es tiefer, als er groß ist. Er muss schwimmen.
    #[export]
    pub tief: bool,

    drin: bool,
    ton_vorher: GString,
    letzter_ring: f32,
    /// Wo die Katze zuletzt einen Ring gemacht hat, solange sie drin ist.
    katze_drin: Option<f32>,
    ringe: Vec<Ring>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Wasser {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&load::<Shader>("res://gebiete/shader/wasser.gdshader"));
        for (name, wert) in [
            ("farbe", self.farbe.to_variant()),
            ("hoch", self.groesse.y.to_variant()),
            ("spiegelung", self.spiegelung.to_variant()),
            ("klar", self.klar.to_variant()),
            ("unruhe", self.unruhe.to_variant()),
            ("fliesst", self.fliesst.to_variant()),
            ("breit", self.groesse.x.to_variant()),
            ("ufer", self.ufer.to_variant()),
        ] {
            material.set_shader_parameter(name, &wert);
        }
        self.base_mut().add_to_group("wasser");
        if self.tief {
            self.base_mut().add_to_group("tief");
        }
        // Erst das Bild festhalten, wie es bis hierher gezeichnet ist, dann spiegeln. Die Ringe liegen obenauf.
        let mut kopie = BackBufferCopy::new_alloc();
        kopie.set_copy_mode(CopyMode::VIEWPORT);
        kopie.set_draw_behind_parent(true);
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_size(self.groesse);
        flaeche.set_material(&material);
        flaeche.set_mouse_filter(MouseFilter::IGNORE);
        flaeche.set_draw_behind_parent(true);
        self.base_mut().add_child(&kopie);
        self.base_mut().add_child(&flaeche);
    }

    fn physics_process(&mut self, delta: f64) {
        if !self.watbar {
            return;
        }
        let hier = self.base().get_global_position();
        let ort = self.hauptperson.get_global_position() - hier;
        let drin = self.drin(self.hauptperson.get_global_position());
        if drin != self.drin {
            self.drin = drin;
            let mut er = self.hauptperson.bind_mut();
            if drin {
                self.ton_vorher = er.schritt_ton.clone();
                er.schritt_ton = "waten".into();
                er.gebremst = WATEN;
            } else {
                er.schritt_ton = self.ton_vorher.clone();
                er.gebremst = 1.0;
            }
            drop(er);
            if drin {
                klang::spiele("platsch", -15.0, 1.1, 0.1);
                let fiel = !self.hauptperson.is_on_floor();
                self.ring(ort.x);
                self.wellen(ort.x, if fiel { 3.2 } else { 0.7 });
            }
        }
        if drin && (ort.x - self.letzter_ring).abs() > 11.0 {
            self.ring(ort.x);
            let wie = self.wie_laut_er_geht();
            self.wellen(ort.x, wie);
        }
        self.katze_platscht(hier);
        if self.ringe.is_empty() {
            return;
        }
        for r in &mut self.ringe {
            r.alter += delta as f32;
        }
        self.ringe.retain(|r| r.alter < 1.5);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let breit = self.groesse.x;
        let striche: Vec<(Rect2, Color)> = self
            .ringe
            .iter()
            .flat_map(|r| {
                let weit = 3.0 + r.alter * 17.0;
                let deckung = 0.55 * (1.0 - r.alter / 1.5);
                [-1.0, 1.0].map(|s| {
                    let lang = 3.0 + r.alter * 5.0;
                    let von = (r.x + s * weit - lang / 2.0).clamp(0.0, breit - lang);
                    let kasten = Rect2::from_components(von.round(), 1.0 + (r.alter * 2.0).floor(), lang.round(), 1.0);
                    (kasten, mit_alpha(Color::from_rgb(0.86, 0.93, 0.92), deckung))
                })
            })
            .collect();
        for (kasten, farbe) in striche {
            self.base_mut().draw_rect(kasten, farbe);
        }
    }
}

#[godot_api]
impl Wasser {
    fn katze_platscht(&mut self, hier: Vector2) {
        let sie = spielkatze::sie().filter(|s| self.drin(s.ort)).map(|s| s.ort.x - hier.x);
        if let Some(x) = sie {
            if self.katze_drin.is_none() {
                klang::spiele("platsch", -21.0, 1.5, 0.1);
            }
            if self.katze_drin.is_none_or(|alt| (alt - x).abs() > 9.0) {
                self.katze_drin = Some(x);
                self.ringe.push(Ring { x, alter: 0.4 });
                self.wellen(x, 0.05);
                klang::spiele("waten", -24.0, 1.5, 0.1);
            }
        } else {
            self.katze_drin = None;
        }
    }

    /// Wer hier lebt, spürt jede Welle. Geduckt macht er fast keine, rennend große.
    fn wie_laut_er_geht(&self) -> f32 {
        let er = self.hauptperson.bind();
        if er.geduckt {
            0.06
        } else if er.rennt() {
            1.0
        } else if er.unter {
            0.2
        } else {
            0.4
        }
    }

    /// `x` ist von hier aus gemessen.
    fn wellen(&mut self, x: f32, staerke: f32) {
        let hier = self.base().get_global_position().x + x;
        let mut baum = self.base().get_tree();
        baum.call_group("spuert_wellen", "welle", &[hier.to_variant(), staerke.to_variant()]);
    }

    /// Hier (x in der Welt) bewegt sich etwas auf dem Wasser.
    pub fn kraeuseln(&mut self, x: f32, staerke: f32) {
        let hier = x - self.base().get_global_position().x;
        if (0.0..self.groesse.x).contains(&hier) {
            self.ringe.push(Ring { x: hier, alter: 0.2 });
            self.wellen(hier, staerke);
        }
    }

    /// Etwas ist ins Wasser gefallen (Weltkoordinaten). Stimmt das, wird es hier still und dort laut.
    pub fn platschen(&mut self, von: Vector2, nach: Vector2, staerke: f32) -> bool {
        let hier = self.base().get_global_position();
        let x = nach.x - hier.x;
        if von.y > hier.y || nach.y < hier.y || !(0.0..self.groesse.x).contains(&x) {
            return false;
        }
        for alter in [0.0, 0.25, 0.5] {
            self.ringe.push(Ring { x, alter });
        }
        let ich = self.to_gd().upcast();
        klang::spiele_bei(&ich, "platsch", -6.0, 420.0, 0.08);
        self.wellen(x, staerke);
        true
    }

    fn ring(&mut self, x: f32) {
        self.letzter_ring = x;
        self.ringe.push(Ring { x, alter: 0.0 });
    }

    /// Steht jemand mit diesen Füßen im Wasser?
    pub fn drin(&self, fuesse: Vector2) -> bool {
        let ort = fuesse - self.base().get_global_position();
        self.watbar && (0.0..self.groesse.x).contains(&ort.x) && ort.y > 3.0 && ort.y < self.groesse.y + 6.0
    }

    #[func]
    fn steht_er_drin(&self) -> bool {
        self.drin
    }
}
