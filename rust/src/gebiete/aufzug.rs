//! Ein Bauaufzug mit Gegengewicht. Unten hält ihn ein Haken. Im Korb auf der anderen Seite liegt ein Stein,
//! zu wenig für einen Menschen. Legt die Hauptperson weitere dazu und löst dann auf der Bühne den Haken, geht es
//! hoch. Reicht das Gewicht nicht, ruckt sie nur und sinkt zurück.
//!
//! Der Ursprung ist die Mitte der Bühne, wenn sie unten steht.

use godot::classes::{AnimatableBody2D, CollisionShape2D, Input, RectangleShape2D, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu};
use crate::spiel::klang;

/// So nah muss er an einem Stein oder am Korb stehen.
const GREIFWEITE: f32 = 13.0;
const KORBWEITE: f32 = 20.0;
const HALBER_STEIN: f32 = 4.0;
/// Bildpunkte je Sekunde.
const TEMPO: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wo {
    Liegt,
    Getragen,
    ImKorb,
}

struct Stein {
    bild: Gd<Sprite2D>,
    wo: Wo,
    fall: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Aufzug {
    #[export]
    #[init(val = 128.0)]
    pub hoehe: f32,
    #[export]
    #[init(val = 44.0)]
    pub breite: f32,
    /// Oberkante des Korbs, wenn die Bühne unten ist, und wie weit er sinkt.
    #[export]
    #[init(val = Vector2::new(-39.0, -50.0))]
    pub korb: Vector2,
    #[export]
    #[init(val = 32.0)]
    pub korb_weg: f32,
    /// Höhe der Rolle über dem Boden.
    #[export]
    #[init(val = 192.0)]
    pub rolle: f32,
    /// So viele Steine müssen im Korb liegen, einer ist schon drin.
    #[export]
    #[init(val = 3)]
    pub noetig: i32,
    /// Wo die übrigen Steine liegen, von hier aus.
    #[export]
    pub steine: PackedVector2Array,
    #[export]
    #[init(val = Color::from_rgb(0.72, 0.69, 0.54))]
    pub seil: Color,
    #[export]
    pub bild_buehne: Option<Gd<Texture2D>>,
    #[export]
    pub bild_korb: Option<Gd<Texture2D>>,
    #[export]
    pub bild_stein: Option<Gd<Texture2D>>,

    /// Höhe der Bühne über dem Boden.
    #[var]
    pub stand: f32,
    #[init(val = 1)]
    im_korb: i32,
    /// Wohin die Bühne gerade will. Steht sie am Ziel, bleibt sie dort.
    ziel: f32,
    schwung: f32,
    /// Der Haken ist los, aber das Gewicht reicht nicht.
    ruckt: bool,
    seit_ton: f32,
    alle: Vec<Stein>,
    buehne: Option<Gd<AnimatableBody2D>>,
    korb_bild: Option<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Aufzug {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(self.breite, 6.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        form.set_position(Vector2::new(0.0, 3.0));
        // Kommt sie herunter, während er darunter steht, drückt sie ihn nicht in den Boden.
        form.set_one_way_collision(true);
        let mut buehne = AnimatableBody2D::new_alloc();
        buehne.set_collision_layer(1);
        buehne.set_collision_mask(0);
        buehne.add_child(&form);
        if let Some(textur) = &self.bild_buehne {
            let mut bild = bild(textur);
            bild.set_offset(Vector2::new(-textur.get_width() as f32 / 2.0, 0.0));
            buehne.add_child(&bild);
        }
        self.base_mut().add_child(&buehne);
        self.buehne = Some(buehne);
        if let Some(textur) = self.bild_korb.clone() {
            let mut b = bild(&textur);
            b.set_offset(Vector2::new(-textur.get_width() as f32 / 2.0, 0.0));
            b.set_z_index(3);
            self.base_mut().add_child(&b);
            self.korb_bild = Some(b);
        }
        let orte: Vec<Vector2> = self.steine.to_vec();
        self.stein(Vector2::ZERO, Wo::ImKorb);
        for ort in orte {
            self.stein(ort, Wo::Liegt);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.bewegen(delta);
        if self.greift() {
            self.zugreifen();
        }
        self.steine_setzen(delta);
        let schwer = self.traegt_stein();
        self.hauptperson.bind_mut().traegt_schwer = schwer;
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let (rolle, stand, halb, farbe) = (-self.rolle, -self.stand, self.breite / 2.0, self.seil);
        let korb = self.korb_ort();
        let knoten = stand - 46.0;
        let mitte = |a: f32, b: f32| Vector2::new(a, b);
        let seile = [
            (mitte(korb.x, rolle), mitte(korb.x, korb.y - 14.0)),
            (mitte(korb.x, korb.y - 14.0), korb + Vector2::new(-9.0, 1.0)),
            (mitte(korb.x, korb.y - 14.0), korb + Vector2::new(9.0, 1.0)),
            (mitte(korb.x, rolle), mitte(0.0, rolle)),
            (mitte(0.0, rolle), mitte(0.0, knoten)),
            (mitte(0.0, knoten), mitte(2.0 - halb, stand)),
            (mitte(0.0, knoten), mitte(halb - 2.0, stand)),
        ];
        for (von, nach) in seile {
            self.base_mut().draw_line_ex(von, nach, farbe).width(1.0).done();
        }
    }
}

fn bild(textur: &Gd<Texture2D>) -> Gd<Sprite2D> {
    let mut bild = Sprite2D::new_alloc();
    bild.set_texture(textur);
    bild.set_centered(false);
    bild
}

#[godot_api]
impl Aufzug {
    #[signal]
    fn oben_angekommen();

    fn stein(&mut self, ort: Vector2, wo: Wo) {
        let Some(textur) = self.bild_stein.clone() else {
            return;
        };
        let mut b = Sprite2D::new_alloc();
        b.set_texture(&textur);
        b.set_position(ort);
        b.set_z_index(if wo == Wo::ImKorb { 2 } else { 1 });
        self.base_mut().add_child(&b);
        self.alle.push(Stein { bild: b, wo, fall: 0.0 });
    }

    fn korb_ort(&self) -> Vector2 {
        self.korb + Vector2::new(0.0, self.korb_weg * self.stand / self.hoehe)
    }

    /// Wo die Hauptperson gerade steht, von hier aus.
    fn hauptperson_ort(&self) -> Vector2 {
        self.base().to_local(self.hauptperson.get_global_position())
    }

    #[func]
    pub fn auf_der_buehne(&self) -> bool {
        let ort = self.hauptperson_ort();
        ort.x.abs() < self.breite / 2.0 && (ort.y + self.stand).abs() < 6.0
    }

    #[func]
    pub fn steine_im_korb(&self) -> i32 {
        self.im_korb
    }

    #[func]
    pub fn traegt_stein(&self) -> bool {
        self.alle.iter().any(|s| s.wo == Wo::Getragen)
    }

    /// Der nächste Stein, der noch irgendwo liegt (in der Welt). Ohne einen kommt die eigene Stelle.
    #[func]
    pub fn naechster_stein(&self) -> Vector2 {
        let hauptperson = self.hauptperson.get_global_position();
        let orte = self.alle.iter().filter(|s| s.wo == Wo::Liegt).map(|s| s.bild.get_global_position());
        orte.min_by(|a, b| (a.x - hauptperson.x).abs().total_cmp(&(b.x - hauptperson.x).abs()))
            .unwrap_or(self.base().get_global_position())
    }

    fn greift(&self) -> bool {
        let hauptperson = self.hauptperson.bind();
        hauptperson.steuerbar
            && hauptperson.zustand == Zustand::Frei
            && self.hauptperson.is_on_floor()
            && Input::singleton().is_action_just_pressed("hochziehen")
    }

    fn zugreifen(&mut self) {
        let hauptperson = self.hauptperson_ort();
        if let Some(i) = self.alle.iter().position(|s| s.wo == Wo::Getragen) {
            let korb = self.korb_ort();
            let am_korb = (hauptperson.x - korb.x).abs() < KORBWEITE && (hauptperson.y - 6.0 - korb.y).abs() < 26.0;
            self.alle[i].wo = if am_korb { Wo::ImKorb } else { Wo::Liegt };
            self.alle[i].fall = 0.0;
            if am_korb {
                self.im_korb += 1;
                self.schwung = 1.0;
                klang::spiele("stein", -9.0, 0.95, 0.05);
                klang::spiele("ast_knarren", -20.0, 1.3, 0.05);
            }
            return;
        }
        let naechster = self
            .alle
            .iter_mut()
            .filter(|s| s.wo == Wo::Liegt)
            .map(|s| (s.bild.get_position() - hauptperson + Vector2::new(0.0, HALBER_STEIN), s))
            .filter(|(weg, _)| weg.x.abs() < GREIFWEITE && weg.y.abs() < 14.0)
            .min_by(|a, b| a.0.x.abs().total_cmp(&b.0.x.abs()));
        if let Some((_, s)) = naechster {
            s.wo = Wo::Getragen;
            klang::spiele("stein", -15.0, 1.15, 0.05);
        } else if self.auf_der_buehne() || (self.stand >= self.hoehe && hauptperson.x.abs() < 34.0) {
            // Ist sie oben, erreicht er das Seil von der Kante aus und auch unten im Schacht.
            self.haken();
        }
    }

    /// Löst den Haken oder holt die Bühne am Seil wieder herunter.
    fn haken(&mut self) {
        if self.ziel != self.stand || self.ruckt {
            return;
        }
        klang::spiele("schalter", -12.0, 1.2, 0.04);
        if self.stand > 0.0 {
            self.ziel = 0.0;
        } else if self.im_korb >= self.noetig {
            self.ziel = self.hoehe;
        } else {
            self.ruckt = true;
            self.ziel = 3.0 + 4.0 * self.im_korb as f32;
        }
    }

    fn bewegen(&mut self, delta: f32) {
        self.schwung = hin_zu(self.schwung, 0.0, delta * 1.6);
        let rest = (self.ziel - self.stand).abs();
        if rest > 0.0 {
            // Sanft anfahren und sanft ankommen.
            let weg = (self.stand.min(self.hoehe - self.stand)).min(rest);
            let tempo = if self.ruckt { 22.0 } else { (6.0 + weg * 2.4).min(TEMPO) };
            self.stand = hin_zu(self.stand, self.ziel, tempo * delta);
            self.seit_ton -= delta;
            if self.seit_ton <= 0.0 {
                self.seit_ton = 0.55;
                klang::spiele_bei(&self.to_gd().upcast(), "seil", -17.0, 400.0, 0.08);
            }
            if self.stand == self.ziel {
                klang::spiele("stein", if self.ruckt { -22.0 } else { -13.0 }, 0.7, 0.03);
                if self.stand >= self.hoehe {
                    self.signals().oben_angekommen().emit();
                } else if self.ruckt && self.stand > 0.0 {
                    self.ziel = 0.0;
                } else {
                    self.ruckt = false;
                }
            }
        }
        let (stand, korb) = (self.stand, self.korb_ort());
        let wippt = (self.schwung * self.schwung * 3.0 * (self.schwung * 22.0).sin()).round();
        if let Some(b) = &mut self.buehne {
            b.set_position(Vector2::new(0.0, -stand));
        }
        if let Some(k) = &mut self.korb_bild {
            k.set_position((korb + Vector2::new(0.0, wippt)).round());
        }
    }

    fn steine_setzen(&mut self, delta: f32) {
        let korb = self.korb_bild.as_ref().map_or(self.korb, |k| k.get_position());
        let (hauptperson, blick, frei) = {
            let hauptperson = self.hauptperson.bind();
            let koerper = &hauptperson.koerper;
            // Auch beim Klettern lässt er den Stein nicht los, sonst käme er aus dem Schacht nie wieder heraus.
            let hand = koerper.get_position() + koerper.bind().hand();
            (
                hand,
                hauptperson.blick,
                matches!(hauptperson.zustand, Zustand::Frei | Zustand::Haengt | Zustand::ZiehtHoch),
            )
        };
        let hand = self.hauptperson_ort() + hauptperson + Vector2::new(blick * 2.0, 1.0);
        let welt = self.base().get_world_2d();
        let mut fach = 0;
        for s in &mut self.alle {
            match s.wo {
                Wo::ImKorb => {
                    let platz = [(-5.0, 7.0), (5.0, 7.0), (0.0, 0.0), (-5.0, -1.0), (6.0, -1.0)][fach.min(4)];
                    fach += 1;
                    s.bild.set_position(korb + Vector2::new(platz.0, platz.1));
                    s.bild.set_z_index(2);
                }
                Wo::Getragen => {
                    if frei {
                        let ort = s.bild.get_position().lerp(hand, 0.35);
                        s.bild.set_position(ort);
                    } else {
                        s.wo = Wo::Liegt;
                    }
                }
                Wo::Liegt => {
                    let ort = s.bild.get_global_position();
                    let boden = hilfe::boden_unter(welt.clone(), ort - Vector2::new(0.0, 8.0), 260.0);
                    let boden = boden.unwrap_or(ort.y + HALBER_STEIN) - HALBER_STEIN;
                    s.fall += 560.0 * delta;
                    let mut y = ort.y + s.fall * delta;
                    if y >= boden {
                        if s.fall > 60.0 {
                            klang::spiele_bei(&s.bild.clone().upcast(), "stein", -16.0, 300.0, 0.08);
                        }
                        (y, s.fall) = (boden, 0.0);
                    }
                    s.bild.set_global_position(Vector2::new(ort.x, y));
                }
            }
        }
    }
}
