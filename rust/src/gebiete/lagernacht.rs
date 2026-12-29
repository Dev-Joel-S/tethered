//! Am Lager wird es Nacht. Solange das Feuer brennt, bleibt hell, was davor liegt, und am Rand des Lichts sitzt jemand
//! und schaut. Brennt es herunter, rücken sie nach und tun nichts (Maier und Seligman 2016: Angst verlernt man nicht,
//! man lernt, dass man etwas tun kann). Mit Holz geht das Feuer weiter, im Sitzen nickt er ein, und wer nicht bleiben
//! will, geht im Dunkeln weiter, bis es hinten von allein hell wird. Am Morgen sind überall Pfotenabdrücke.

use godot::prelude::*;

use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::kochstelle::Kochstelle;
use crate::hilfe::{hin_zu, lerp, sanft, wurf, zufall};
use crate::spiel::klang;
use crate::ui::gedanken;

/// So dunkel wird alles, was kein Licht abbekommt.
const DUNKEL: Vector3 = Vector3::new(0.27, 0.34, 0.52);
/// So lange braucht der Abend.
const ABEND: f32 = 16.0;
const MORGEN: f32 = 13.0;
/// Bleibt er wach, dauert die Nacht so lange.
const NACHT: f32 = 170.0;
/// Sitzt er so lange ruhig am Feuer, nickt er ein, aber nicht gleich am Anfang.
const EINNICKEN: f32 = 11.0;
const MUEDE_AB: f32 = 34.0;
/// So nah kommen sie ihm höchstens.
const ABSTAND: f32 = 30.0;
const BODEN: f32 = 200.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Zeit {
    #[default]
    Tag,
    Nacht,
    /// Es ist schwarz, er schläft im Sitzen.
    Nickt,
    Morgen,
}

struct Augen {
    /// Rechts oder links vom Feuer, und wie weit vom Rand des Lichts.
    seite: f32,
    neben: f32,
    x: f32,
    hoch: f32,
    weit: f32,
    da: f32,
    /// Ab hier in der Nacht sitzt er da.
    kommt: f32,
    blinzelt: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Lagernacht {
    /// Ab hier (x) wird es dunkel.
    #[export]
    pub ab: f32,
    /// Dazwischen (x) wird es wieder hell, wenn er einfach weitergeht.
    #[export]
    pub hell: Vector2,

    zeit: Zeit,
    seit: f32,
    /// 0 ist hell, 1 ganz dunkel.
    #[var]
    pub dunkel: f32,
    sitzt: f32,
    #[init(val = 12.0)]
    ruft: f32,
    #[init(val = 0.0)]
    schwarz: f32,
    gedacht: i32,
    lange: f32,
    augen: Vec<Augen>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[export]
    pub feuer: Option<Gd<Kochstelle>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Lagernacht {
    fn ready(&mut self) {
        for (i, kommt) in [16.0, 27.0, 41.0, 58.0, 70.0, 92.0].into_iter().enumerate() {
            self.augen.push(Augen {
                seite: if i % 2 == 0 { 1.0 } else { -1.0 },
                neben: zufall(4.0, 60.0),
                x: 0.0,
                hoch: zufall(7.0, 17.0),
                weit: zufall(4.0, 6.0).round(),
                da: 0.0,
                kommt,
                blinzelt: zufall(1.0, 4.0),
            });
        }
        // Nach der Kamera, sonst hinkt der Lichtkreis hinterher.
        self.base_mut().set_physics_process_priority(110);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        if self.zeit == Zeit::Tag {
            if x < self.ab {
                return;
            }
            self.wechsle(Zeit::Nacht);
            klang::umgebung("wald_schleife", 10.0, -7.0);
        }
        self.seit += delta;
        let Some(feuer) = self.feuer.clone() else {
            return;
        };
        let gesessen = feuer.bind().sitzt();
        match self.zeit {
            Zeit::Nacht => {
                self.dunkel = hin_zu(self.dunkel, 1.0, delta / ABEND);
                self.sitzt = if gesessen && feuer.bind().ruhig() { self.sitzt + delta } else { 0.0 };
                if self.sitzt > EINNICKEN && self.seit > MUEDE_AB {
                    self.wechsle(Zeit::Nickt);
                } else if self.seit > NACHT || x > self.hell.y {
                    self.wechsle(Zeit::Morgen);
                }
            }
            Zeit::Nickt => {
                self.schwarz = hin_zu(self.schwarz, 1.0, delta / 3.2);
                if self.seit > 5.2 {
                    self.dunkel = 0.62;
                    self.wechsle(Zeit::Morgen);
                    feuer.clone().bind_mut().ausgebrannt();
                }
            }
            _ => {
                self.schwarz = hin_zu(self.schwarz, 0.0, delta / 3.0);
                self.dunkel = hin_zu(self.dunkel, 0.0, delta / MORGEN);
            }
        }
        self.rufen(delta);
        self.denken(delta);
        self.schauen(delta, x, feuer.get_global_position().x, feuer.bind().feuer);
        self.beleuchten(x, &feuer);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let mut punkte = Vec::new();
        for a in &self.augen {
            if a.da <= 0.0 || (a.blinzelt < 0.12 && a.blinzelt > 0.0) {
                continue;
            }
            for dx in [0.0, a.weit] {
                punkte.push((Vector2::new((a.x + dx).round(), BODEN - a.hoch.round()), a.da));
            }
        }
        for (ort, da) in punkte {
            let auge = Rect2::new(ort, Vector2::new(2.0, 1.0));
            self.base_mut().draw_rect(auge, Color::from_rgba(0.9, 1.0, 0.62, da));
        }
        if self.zeit == Zeit::Morgen {
            self.pfoten();
        }
        if self.schwarz > 0.0 {
            let mitte = self.gebiet.bind().kamera.get_screen_center_position();
            let alles = Rect2::new(mitte - Vector2::new(400.0, 300.0), Vector2::new(800.0, 600.0));
            let a = self.schwarz;
            self.base_mut().draw_rect(alles, Color::from_rgba(0.004, 0.006, 0.01, a));
        }
    }
}

#[godot_api]
impl Lagernacht {
    /// Für die Prüfungen: Tag, Nacht, Nickt oder Morgen.
    #[func]
    fn was(&self) -> GString {
        GString::from(&format!("{:?}", self.zeit))
    }

    /// Wie nah ihm der nächste ist. Ist keiner da, ist es sehr weit.
    #[func]
    fn naechster(&self) -> f32 {
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        self.augen.iter().filter(|a| a.da > 0.5).map(|a| (a.x - x).abs()).fold(9999.0, f32::min)
    }

    fn wechsle(&mut self, zeit: Zeit) {
        self.zeit = zeit;
        self.seit = 0.0;
    }

    /// Erst sieht er sie. Sitzen sie irgendwann neben ihm, merkt er, dass sie nichts tun.
    fn denken(&mut self, delta: f32) {
        let nah = self.naechster();
        let (text, noetig) = match self.gedacht {
            0 if self.zeit == Zeit::Nacht && nah < 170.0 => ("da … schaut wer", 1.5),
            1 if self.zeit == Zeit::Nacht && nah < 52.0 => ("die tun … gar nichts", 9.0),
            0..=2 if self.zeit == Zeit::Morgen && self.dunkel < 0.2 => ("die waren … hier", 1.0),
            _ => {
                self.lange = 0.0;
                return;
            }
        };
        self.lange += delta;
        if self.lange > noetig {
            self.lange = 0.0;
            self.gedacht = if self.zeit == Zeit::Morgen { 3 } else { self.gedacht + 1 };
            gedanken::denke(&self.to_gd().upcast(), &GString::from(text));
        }
    }

    /// Weit weg ruft ein Kauz, und näher knackt etwas.
    fn rufen(&mut self, delta: f32) {
        self.ruft -= delta;
        if self.ruft > 0.0 || self.dunkel < 0.6 || self.zeit != Zeit::Nacht {
            return;
        }
        self.ruft = zufall(9.0, 19.0);
        if wurf() < 0.55 {
            klang::spiele("kauz", -24.0, 1.0, 0.05);
        } else {
            klang::spiele("ast_knarren", -23.0, 1.3, 0.1);
        }
    }

    /// Sie sitzen da, wo das Licht aufhört. Geht er auf sie zu, weichen sie zurück.
    fn schauen(&mut self, delta: f32, er: f32, feuer: f32, kraft: f32) {
        let rand = 34.0 + 96.0 * kraft;
        let nacht = self.zeit == Zeit::Nacht;
        let (seit, dunkel) = (self.seit, self.dunkel);
        for a in &mut self.augen {
            let will = nacht && seit > a.kommt && dunkel > 0.8;
            // Ist das Feuer aus, setzen sie sich zu ihm.
            let mitte = lerp(er, feuer, kraft);
            let mut soll = mitte + a.seite * (rand + a.neben * lerp(0.35, 1.0, kraft));
            if (soll - er).abs() < ABSTAND {
                soll = er + a.seite * ABSTAND;
            }
            if a.da == 0.0 {
                a.x = soll + a.seite * 40.0;
            }
            let flieht = (a.x - er).abs() < ABSTAND - 4.0;
            a.x = hin_zu(a.x, soll, if flieht { 130.0 } else { 15.0 } * delta);
            a.da = hin_zu(a.da, if will && !flieht { 1.0 } else { 0.0 }, delta * if flieht { 5.0 } else { 0.8 });
            a.blinzelt -= delta;
            if a.blinzelt < 0.0 {
                a.blinzelt = zufall(1.4, 6.0);
            }
        }
    }

    /// Das Feuer macht einen Kreis hell, der mit ihm kleiner wird.
    fn beleuchten(&mut self, x: f32, feuer: &Gd<Kochstelle>) {
        let d = self.dunkel * (1.0 - sanft(self.hell.x, self.hell.y, x));
        let bild = self.base().get_viewport().map(|v| v.get_canvas_transform()).unwrap_or_default();
        let ort = bild * (feuer.get_global_position() + Vector2::new(0.0, -12.0));
        let (kraft, schein) = (feuer.bind().feuer, feuer.bind().glimmen());
        let weit = lerp(30.0, 158.0, kraft) * lerp(0.97, 1.03, wurf());
        let hell = lerp(schein, 1.0, kraft) * d.min(1.0);
        let mut lampen = vec![Vector4::new(ort.x, ort.y, weit, hell)];
        // Augen leuchten im Dunkeln.
        for a in self.augen.iter().filter(|a| a.da > 0.0) {
            let ort = bild * Vector2::new(a.x + a.weit / 2.0 + 1.0, BODEN - a.hoch);
            lampen.push(Vector4::new(ort.x, ort.y, 6.0, a.da * d.min(1.0)));
        }
        let mut gebiet = self.gebiet.bind_mut();
        gebiet.toene(Vector3::ONE.lerp(DUNKEL, d));
        gebiet.lampen(&lampen);
    }

    /// Abdrücke im nassen Boden, rund um das Feuer und bis an seinen Platz.
    fn pfoten(&mut self) {
        let mitte = self.feuer.as_ref().map_or(0.0, |f| f.get_global_position().x);
        let farbe = Color::from_rgba(0.36, 0.42, 0.41, 0.6);
        for i in 0..26 {
            // Zwei Fährten: Eine führt vorbei, die andere hört neben ihm auf und führt wieder weg.
            let (von, weiter) = if i < 14 { (-160.0, i as f32 * 25.0) } else { (-46.0, (i - 14) as f32 * -19.0) };
            let x = mitte + von + weiter + (i * i * 7 % 11) as f32;
            let y = BODEN + 2.0 + (i * 5 % 4) as f32;
            self.base_mut().draw_rect(Rect2::from_components(x, y, 3.0, 1.0), farbe);
            for z in 0..2 {
                self.base_mut().draw_rect(Rect2::from_components(x + z as f32 * 2.0, y - 1.0, 1.0, 1.0), farbe);
            }
        }
    }
}
