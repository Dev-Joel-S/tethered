//! Der lange Fisch auf dem Platz. Er zieht unten seine Runden. Hungrig ist er immer, und er holt sich, was am längsten
//! im Wasser ist: ein Stück Holz, eine Boje, oder ihn. Wer herausklettert, ist für ihn nicht mehr da.
//!
//! Bevor er kommt, stieben die kleinen Fische auseinander, und man hört ihn.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::leib::{Farben, Leib};
use crate::figuren::schwarm::Schwarm;
use crate::hilfe::{self, hin_zu, lerp, zufall};
use crate::spiel::klang;

/// So lange (Sekunden) lässt er alles in Ruhe, was gerade erst ins Wasser gekommen ist.
const GEDULD: f32 = 5.5;
/// So lange braucht er mindestens herauf.
const KOMMT: f32 = 2.8;
const SCHNELL: f32 = 165.0;
const RUNDE: f32 = 46.0;
/// So lange ist er danach beschäftigt.
const FRISST: f32 = 8.0;
const GLIEDER: usize = 25;
const ABSTAND: f32 = 8.5;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tut {
    #[default]
    Kreist,
    /// Er hat etwas bemerkt und dreht sich hin.
    Merkt,
    Kommt,
    Schnappt,
    Frisst,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct LangerFisch {
    /// Sein Wasser, in Weltkoordinaten.
    #[export]
    pub wo: Rect2,
    /// Hier passt er nicht hinein.
    #[export]
    pub schutz: Array<Rect2>,
    /// Es ist schwarz.
    #[var]
    pub pause: bool,
    /// So lange ist er schon im Wasser.
    #[var]
    pub nass: f32,
    /// So oft hatte er ihn schon. Danach lässt er sich etwas mehr Zeit.
    erwischt_zahl: i32,

    tut: Tut,
    seit: f32,
    zeit: f32,
    v: Vector2,
    kopf: Vector2,
    leib: Leib,
    /// Kein Ziel, oder er selbst, oder etwas, das treibt.
    ziel: Option<Ziel>,
    maul: f32,
    dauer: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[derive(Clone, PartialEq)]
enum Ziel {
    Er,
    Ding(Gd<Node2D>),
}

#[godot_api]
impl INode2D for LangerFisch {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("jagt");
        self.kopf = self.base().get_global_position();
        self.leib = Leib::neu(self.kopf, GLIEDER, ABSTAND, 1.0);
        self.v = Vector2::new(RUNDE, 0.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        let weg = (self.hauptperson.get_global_position().x - self.wo.center().x).abs();
        if weg > self.wo.size.x / 2.0 + 420.0 {
            return;
        }
        let nass = self.er_ist_drin() && !self.pause && !self.einer_von_vielen();
        self.nass = if nass { self.nass + delta } else { (self.nass - 9.0 * delta).max(0.0) };
        self.handeln(delta);
        self.schwimmen(delta);
        self.scheuchen();
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let farben = Farben {
            ruecken: Color::from_rgb(0.07, 0.27, 0.36),
            seite: Color::from_rgb(0.15, 0.45, 0.52),
            bauch: Color::from_rgb(0.72, 0.9, 0.82),
            flosse: Color::from_rgba(0.33, 0.68, 0.69, 0.75),
            punkt: Color::from_rgb(0.92, 0.97, 0.78),
        };
        let dick = |t: f32| 10.5 * (1.0 - t).powf(0.55) * (0.72 + 1.4 * t).min(1.0) + 0.8;
        let tempo = self.v.length();
        let mut ich: Gd<Node2D> = self.to_gd().upcast();
        self.leib.zeichnen(
            &mut ich,
            dick,
            &farben,
            lerp(7.0, 11.0, (tempo / SCHNELL).min(1.0)),
            lerp(3.2, 9.0, tempo / SCHNELL),
        );
        self.leib.kopf_zeichnen(&mut ich, 7.8, &farben, self.maul);
    }
}

#[godot_api]
impl LangerFisch {
    #[signal]
    pub fn erwischt(richtung: f32);

    fn tue(&mut self, was: Tut) {
        self.tut = was;
        self.seit = 0.0;
    }

    fn ton(&self, name: &str, db: f32, weite: f32) {
        let ich = self.to_gd().upcast::<Node2D>();
        klang::spiele_bei(&ich, name, db, weite, 0.06);
    }

    #[func]
    pub fn was_er_tut(&self) -> GString {
        format!("{:?}", self.tut).as_str().into()
    }

    #[func]
    pub fn wo_ist_er(&self) -> Vector2 {
        self.kopf
    }

    /// Hat er ihn im Sinn?
    #[func]
    pub fn will_ihn(&self) -> bool {
        self.ziel == Some(Ziel::Er)
    }

    #[func]
    pub fn gefahr(&self) -> f32 {
        if self.pause {
            return 0.0;
        }
        match (self.tut, self.ziel == Some(Ziel::Er)) {
            (Tut::Merkt, true) => 0.6,
            (Tut::Kommt | Tut::Schnappt, true) => 1.0,
            (Tut::Kommt | Tut::Schnappt | Tut::Merkt, false) if self.nass > 0.5 => 0.4,
            _ if self.nass > 2.5 => 0.25,
            _ => 0.0,
        }
    }

    /// Mitten in einem Schwarm findet er ihn nicht heraus. Wer dabei herausfällt, den sieht er sofort.
    fn einer_von_vielen(&self) -> bool {
        let er = self.mitte_von_ihm();
        self.base()
            .get_tree()
            .get_nodes_in_group("schwarm")
            .iter_shared()
            .any(|s| s.try_cast::<Schwarm>().is_ok_and(|s| s.bind().umgibt(er)))
    }

    /// Er selbst bleibt unter Wasser, aber was oben schwimmt, erreicht er auch.
    fn reicht_bis(&self, ort: Vector2) -> bool {
        let w = self.wo;
        ort.x > w.position.x && ort.x < w.end().x && ort.y > w.position.y - 34.0 && ort.y < w.end().y
    }

    fn mitte_von_ihm(&self) -> Vector2 {
        self.hauptperson.get_global_position() - Vector2::new(0.0, 12.0)
    }

    fn er_ist_drin(&self) -> bool {
        let er = self.mitte_von_ihm();
        self.hauptperson.bind().zustand == Zustand::Schwimmt
            && self.reicht_bis(er)
            && !self.schutz.iter_shared().any(|s| s.contains_point(er))
    }

    fn geduld(&self) -> f32 {
        GEDULD + 0.7 * self.erwischt_zahl.min(4) as f32
    }

    /// Alles, was gerade im Wasser ist, und seit wann.
    fn laengstes(&self) -> Option<Ziel> {
        let mut bestes = (self.nass > self.geduld()).then_some((self.nass, Ziel::Er));
        for d in self.base().get_tree().get_nodes_in_group("treibt").iter_shared() {
            let Ok(mut d) = d.try_cast::<Node2D>() else {
                continue;
            };
            let nass = hilfe::zahl(&d.call("wie_nass", &[]));
            if nass > GEDULD && self.reicht_bis(d.get_global_position()) && bestes.as_ref().is_none_or(|b| nass > b.0) {
                bestes = Some((nass, Ziel::Ding(d)));
            }
        }
        bestes.map(|b| b.1)
    }

    /// Wo das Ziel ist, solange es noch im Wasser ist.
    fn ziel_ort(&self) -> Option<Vector2> {
        match self.ziel.as_ref()? {
            Ziel::Er => (self.nass > 0.5).then(|| self.mitte_von_ihm()),
            Ziel::Ding(d) => {
                let mut d = d.is_instance_valid().then(|| d.clone())?;
                (hilfe::zahl(&d.call("wie_nass", &[])) > 0.0).then(|| d.get_global_position())
            }
        }
    }

    fn handeln(&mut self, delta: f32) {
        let auf = match self.tut {
            Tut::Kommt => {
                self.ziel_ort().map_or(0.0, |z| 1.0 - ((z - self.kopf).length() - 14.0) / 60.0).clamp(0.0, 1.0)
            }
            Tut::Schnappt => 1.0 - self.seit / 0.12,
            _ => 0.0,
        };
        self.maul = hin_zu(self.maul, auf.max(0.0), delta * 7.0);
        if self.pause {
            self.ziel = None;
            if self.tut != Tut::Kreist {
                self.tue(Tut::Kreist);
            }
            return;
        }
        match self.tut {
            Tut::Kreist => {
                self.ziel = self.laengstes();
                if self.ziel.is_some() {
                    self.ton("fisch_ruft", -7.0, 760.0);
                    self.tue(Tut::Merkt);
                }
            }
            Tut::Merkt => {
                if self.ziel_ort().is_none() {
                    self.tue(Tut::Kreist);
                } else if self.seit > 1.1 {
                    // Lang genug, dass man es noch herausschafft.
                    let weit = self.ziel_ort().map_or(0.0, |z| (z - self.kopf).length());
                    self.dauer = (weit / SCHNELL).max(KOMMT - 1.1);
                    self.ton("fisch_kommt", -5.0, 900.0);
                    self.tue(Tut::Kommt);
                }
            }
            Tut::Kommt => {
                let Some(z) = self.ziel_ort() else {
                    self.tue(Tut::Kreist);
                    return;
                };
                if (z - self.kopf).length() < 15.0 {
                    self.zuschnappen();
                } else if self.seit > 9.0 {
                    self.tue(Tut::Kreist);
                }
            }
            Tut::Schnappt => {
                if self.seit > 0.35 {
                    self.tue(Tut::Frisst);
                }
            }
            Tut::Frisst => {
                if self.seit > FRISST {
                    self.tue(Tut::Kreist);
                }
            }
        }
    }

    fn zuschnappen(&mut self) {
        self.ton("fisch_schnappt", -2.0, 700.0);
        let richtung = hilfe::vorzeichen(self.v.x);
        match self.ziel.take() {
            Some(Ziel::Er) => {
                self.erwischt_zahl += 1;
                self.nass = 0.0;
                self.signals().erwischt().emit(richtung);
            }
            Some(Ziel::Ding(mut d)) if d.is_instance_valid() => {
                d.call("verschluckt", &[]);
            }
            _ => {}
        }
        self.tue(Tut::Schnappt);
    }

    fn schwimmen(&mut self, delta: f32) {
        let mitte = self.wo.center();
        // Seine Runde liegt tief unten.
        let w = self.zeit * 0.21;
        let runde = Vector2::new(
            mitte.x + (self.wo.size.x / 2.0 - 90.0) * w.sin(),
            self.wo.end().y - 34.0 - 26.0 * (w * 2.0).cos().abs(),
        );
        let (ziel, tempo, wendig) = match self.tut {
            Tut::Kreist => (runde, RUNDE * 1.4, 90.0),
            Tut::Frisst => (Vector2::new(runde.x, self.wo.end().y - 30.0), RUNDE * 1.6, 150.0),
            Tut::Merkt => {
                let z = self.ziel_ort().unwrap_or(runde);
                (Vector2::new(z.x, z.y.max(self.kopf.y - 40.0)), RUNDE * 1.5, 240.0)
            }
            Tut::Kommt => {
                let z = self.ziel_ort().unwrap_or(runde);
                let rest = (self.dauer - self.seit).max(0.25);
                let tempo = ((z - self.kopf).length() / rest).clamp(70.0, SCHNELL);
                (z, tempo, 560.0)
            }
            Tut::Schnappt => (self.kopf + self.v, 60.0, 260.0),
        };
        let will = (ziel - self.kopf).try_normalized().unwrap_or(Vector2::RIGHT) * tempo;
        let fehlt = will - self.v;
        self.v += fehlt.limit_length(Some(wendig * delta));
        let mut kopf = self.kopf + self.v * delta;
        kopf.x = kopf.x.clamp(self.wo.position.x + 16.0, self.wo.end().x - 16.0);
        // Nur wenn er etwas holt, kommt er bis an die Oberfläche.
        let oben = if matches!(self.tut, Tut::Kommt | Tut::Schnappt) { -10.0 } else { 4.0 };
        kopf.y = kopf.y.clamp(self.wo.position.y + oben, self.wo.end().y - 12.0);
        self.kopf = kopf;
        self.leib.folgen(kopf, delta);
    }

    /// Die kleinen merken ihn zuerst.
    fn scheuchen(&mut self) {
        if !matches!(self.tut, Tut::Merkt | Tut::Kommt) && zufall(0.0, 1.0) > 0.1 {
            return;
        }
        let weit = if matches!(self.tut, Tut::Merkt | Tut::Kommt) { 150.0 } else { 60.0 };
        for s in self.base().get_tree().get_nodes_in_group("schwarm").iter_shared() {
            if let Ok(mut s) = s.try_cast::<Schwarm>() {
                s.bind_mut().erschrecken(self.kopf, weit);
            }
        }
    }
}
