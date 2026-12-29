//! Der Hund auf der Straße. Wirft man etwas, bringt er es zurück, so oft man will.

use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe::{self, vorzeichen};
use crate::spiel::klang;
use crate::ui::gedanken;

const RENNEN: f32 = 128.0;
const TRABEN: f32 = 74.0;
const GEHEN: f32 = 34.0;
/// Weiter läuft er für keinen Stock.
const WEITE: f32 = 460.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tut {
    #[default]
    Liegt,
    Steht,
    Rennt,
    NimmtAuf,
    Bringt,
    GehtHeim,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Stadthund {
    tut: Tut,
    zeit: f32,
    ding: Option<Gd<Wurfding>>,
    platz: f32,
    /// So oft hat er heute schon etwas gebracht.
    #[var]
    pub gebracht: i32,
    gebellt: bool,
    #[var]
    pub entdeckt: bool,

    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Stadthund {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.platz = self.base().get_global_position().x;
        self.koerper.set_flip_h(true);
        self.zeige("liegen", 1.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.wurf_sehen();
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        match self.tut {
            Tut::Liegt => self.liegen(weg),
            Tut::Steht => self.stehen(weg),
            Tut::Rennt => self.rennen(delta),
            Tut::NimmtAuf => {
                self.im_maul();
                if self.zeit > 0.45 {
                    self.weiter(Tut::Bringt);
                }
            }
            Tut::Bringt => self.bringen(weg, delta),
            Tut::GehtHeim => {
                if self.laufe(self.platz, GEHEN, "laufen", delta) {
                    self.koerper.set_flip_h(true);
                    self.weiter(Tut::Liegt);
                }
            }
        }
        let schritt = self.koerper.bind_mut().schritt();
        let laeuft = matches!(self.tut, Tut::Rennt | Tut::Bringt | Tut::GehtHeim);
        if laeuft && schritt.is_some() {
            klang::spiele_bei(&self.to_gd().upcast(), "schritt_erde", -27.0, 220.0, 0.12);
        }
    }
}

#[godot_api]
impl Stadthund {
    #[signal]
    fn bemerkt();

    #[func]
    fn bringt_gerade(&self) -> bool {
        matches!(self.tut, Tut::NimmtAuf | Tut::Bringt)
    }

    #[func]
    fn liegt(&self) -> bool {
        self.tut == Tut::Liegt
    }

    fn weiter(&mut self, tut: Tut) {
        self.tut = tut;
        self.zeit = 0.0;
        self.gebellt = false;
    }

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    /// Hat die Hauptperson gerade etwas geworfen, das er holen will?
    fn wurf_sehen(&mut self) {
        if matches!(self.tut, Tut::Rennt | Tut::NimmtAuf | Tut::Bringt) {
            return;
        }
        let hier = self.base().get_global_position();
        let gruppe = self.base().get_tree().get_nodes_in_group("wurfding");
        let geworfen = gruppe.iter_shared().filter_map(|d| d.try_cast::<Wurfding>().ok()).find(|d| {
            let weg = d.get_global_position() - hier;
            d.bind().fliegt() && d.bind().geworfen() && weg.x.abs() < 240.0 && weg.y.abs() < 60.0
        });
        if let Some(ding) = geworfen {
            self.ding = Some(ding);
            klang::spiele_bei(&self.to_gd().upcast(), "bellen_hell", -20.0, 420.0, 0.05);
            self.weiter(Tut::Rennt);
        }
    }

    /// Hat er etwas in der Hand, ist der Hund schon wach.
    fn liegen(&mut self, weg: Vector2) {
        let voll = self.hauptperson.bind().haende_voll;
        let nah = weg.x.abs() < 54.0 && weg.y.abs() < 14.0;
        if nah && !self.entdeckt {
            self.entdeckt = true;
            let _frei = self.base_mut();
            let ich = _frei.clone().cast::<Self>();
            ich.signals().bemerkt().emit();
        }
        if weg.x.abs() < 90.0 && weg.y.abs() < 14.0 && voll && self.zeit > 0.6 {
            self.weiter(Tut::Steht);
            return;
        }
        self.zeige(if nah { "wach" } else { "liegen" }, 1.0);
    }

    fn stehen(&mut self, weg: Vector2) {
        if weg.x.abs() > 6.0 {
            self.koerper.set_flip_h(weg.x < 0.0);
        }
        let voll = self.hauptperson.bind().haende_voll;
        if self.zeit > 2.6 && !self.gebellt && weg.x.abs() < 70.0 {
            self.gebellt = true;
            self.koerper.bind_mut().spiele_neu("bellen", 1.0);
            klang::spiele_bei(&self.to_gd().upcast(), "bellen_hell", -21.0, 380.0, 0.06);
        }
        if self.zeit < 2.6 || self.zeit > 3.3 {
            self.zeige(if voll { "ducken" } else { "stehen" }, 1.0);
        }
        if self.zeit > 11.0 || weg.x.abs() > 260.0 {
            self.weiter(Tut::GehtHeim);
        }
    }

    fn rennen(&mut self, delta: f32) {
        let Some(mut ding) = hilfe::lebt(&self.ding) else {
            return self.weiter(Tut::Steht);
        };
        let ort = ding.get_global_position();
        let hier = self.base().get_global_position();
        let (fliegt, liegt) = (ding.bind().fliegt(), ding.bind().liegt());
        // Es ist weg, hängt zu hoch, oder jemand hat es genommen.
        if !(fliegt || liegt) || (liegt && (ort.y - hier.y).abs() > 14.0) || (ort.x - self.platz).abs() > WEITE {
            self.ding = None;
            return self.weiter(Tut::Steht);
        }
        let da = self.laufe(ort.x - vorzeichen(ort.x - hier.x) * 9.0, RENNEN, "rennen", delta);
        if da && !liegt {
            self.zeige("stehen", 1.0);
        }
        if da && liegt {
            ding.bind_mut().gib_ab();
            self.koerper.bind_mut().spiele_neu("fressen", 1.4);
            klang::spiele_bei(&self.to_gd().upcast(), "greifen", -21.0, 300.0, 0.08);
            self.weiter(Tut::NimmtAuf);
        }
    }

    fn im_maul(&mut self) {
        let Some(mut ding) = hilfe::lebt(&self.ding) else {
            return;
        };
        let kopf = self.koerper.get_position() + self.koerper.bind().hand();
        let vorn = if self.koerper.is_flipped_h() { -4.0 } else { 4.0 };
        ding.set_global_position(self.base().get_global_position() + kopf + Vector2::new(vorn, 2.0));
    }

    /// Er legt es ihm vor die Füße und wartet auf das nächste Mal.
    fn bringen(&mut self, weg: Vector2, delta: f32) {
        self.im_maul();
        let von = -vorzeichen(weg.x);
        let ziel = self.hauptperson.get_global_position().x + von * 22.0;
        if !self.laufe(ziel, TRABEN, "laufen", delta) || weg.y.abs() > 14.0 {
            if weg.y.abs() > 14.0 && weg.x.abs() < 60.0 {
                self.zeige("stehen", 1.0);
            }
            return;
        }
        if let Some(mut ding) = hilfe::lebt(&self.ding) {
            ding.bind_mut().anstossen(Vector2::new(-von * 16.0, -26.0));
        }
        self.ding = None;
        self.gebracht += 1;
        self.weiter(Tut::Steht);
        if self.gebracht == 4 {
            gedanken::denke(&self.to_gd().upcast(), &"noch mal … der hört nie auf".into());
        }
    }

    fn laufe(&mut self, ziel: f32, tempo: f32, bewegung: &str, delta: f32) -> bool {
        let mut ort = self.base().get_global_position();
        let weg = ziel - ort.x;
        if weg.abs() < 2.0 {
            return true;
        }
        self.koerper.set_flip_h(weg < 0.0);
        self.zeige(bewegung, 1.0);
        ort.x += weg.clamp(-tempo * delta, tempo * delta);
        self.base_mut().set_global_position(ort);
        false
    }
}
