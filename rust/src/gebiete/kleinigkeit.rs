//! Etwas Kleines am Wegrand, das auf die Hauptperson reagiert. Kein Licht und kein Text weist darauf hin.
//!
//! Bild 0 zeigt es in Ruhe, die übrigen Bilder zeigen, was dann passiert.

use godot::classes::{ISprite2D, Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::spielkatze;
use crate::hilfe;
use crate::spiel::klang;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Anlass {
    /// Er läuft daran vorbei.
    #[default]
    Vorbei,
    /// Er bleibt eine Weile ruhig davor stehen.
    Stehen,
    /// Er drückt davor nach oben.
    Greifen,
}

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Kleinigkeit {
    #[export]
    pub anlass: Anlass,
    /// So nah muss er sein, gemessen von `stelle`.
    #[export]
    #[init(val = 12.0)]
    pub weite: f32,
    /// Wo er dafür stehen muss, vom Bild aus gesehen. Eine Klingel hängt zum Beispiel unter dem Fenster.
    #[export]
    pub stelle: Vector2,
    /// Sekunden, die er bei „Stehen“ davor bleiben muss.
    #[export]
    #[init(val = 1.6)]
    pub geduld: f32,

    #[export_group(name = "Bewegung")]
    /// Bilder je Sekunde.
    #[export]
    #[init(val = 8.0)]
    pub tempo: f32,
    /// So weit rückt es vom ersten bis zum letzten Bild.
    #[export]
    pub weg: Vector2,
    /// Rückt und fliegt in die Richtung, in die er gerade läuft.
    #[export]
    pub mit_ihm: bool,
    /// Läuft im Kreis, solange er in der Nähe ist.
    #[export]
    pub schleife: bool,
    /// Hält das letzte Bild und läuft erst rückwärts, wenn er weit genug weg ist.
    #[export]
    pub bleibt: bool,
    #[export]
    #[init(val = 70.0)]
    pub fern: f32,

    #[export_group(name = "Ton")]
    #[export]
    pub ton: GString,
    #[export]
    #[init(val = -20.0)]
    pub ton_db: f32,
    #[export]
    #[init(val = 1.0)]
    pub ton_hoehe: f32,

    /// Ist es der Hauptperson schon einmal begegnet?
    #[var]
    pub entdeckt: bool,
    an: bool,
    /// Bild, mit Nachkommastellen.
    lauf: f32,
    steht: f32,
    /// Er war seit dem letzten Mal weg.
    #[init(val = true)]
    bereit: bool,
    heim: Vector2,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Kleinigkeit {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.heim = self.base().get_position();
        self.base_mut().add_to_group("entdeckung");
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let abstand = self.abstand();
        if self.an {
            self.weiter(delta, abstand.x.abs());
        } else {
            if self.lauf > 0.0 {
                self.lauf = (self.lauf - self.tempo * delta).max(0.0);
                self.zeigen();
            }
            if self.passiert(delta, abstand) {
                self.anfangen();
            }
        }
        let sie = self.katze_dran();
        if !self.an && self.bereit && sie {
            self.anfangen();
        }
        if abstand.x.abs() > self.weite + 4.0 && !sie {
            self.bereit = true;
        }
    }
}

#[godot_api]
impl Kleinigkeit {
    #[signal]
    pub fn bemerkt();

    /// Von der Hauptperson bis zu der Stelle, an der es passiert.
    #[func]
    pub fn abstand(&self) -> Vector2 {
        self.stelle_in_der_welt() - self.hauptperson.get_global_position()
    }

    fn stelle_in_der_welt(&self) -> Vector2 {
        let hier = self.base().get_parent().and_then(|p| p.try_cast::<Node2D>().ok());
        hier.map_or(self.heim, |p| p.to_global(self.heim)) + self.stelle
    }

    /// Läuft gerade die gespielte Katze daran vorbei?
    fn katze_dran(&self) -> bool {
        self.anlass == Anlass::Vorbei
            && spielkatze::sie().is_some_and(|s| {
                let weg = self.stelle_in_der_welt() - s.ort;
                s.am_boden && weg.x.abs() < self.weite && weg.y.abs() < 24.0
            })
    }

    fn passiert(&mut self, delta: f32, abstand: Vector2) -> bool {
        let hauptperson = self.hauptperson.bind();
        let da =
            abstand.x.abs() < self.weite && abstand.y.abs() < if self.anlass == Anlass::Vorbei { 40.0 } else { 24.0 };
        // Woran er nur vorbeikommt, das merkt ihn auch im Sprung.
        let springt = !self.hauptperson.is_on_floor() && self.anlass != Anlass::Vorbei;
        // Was unter Wasser lebt, merkt ihn auch beim Schwimmen.
        let schwimmt = self.anlass == Anlass::Vorbei && hauptperson.zustand == Zustand::Schwimmt;
        if !da || !(hauptperson.zustand == Zustand::Frei || schwimmt) || springt {
            self.steht = 0.0;
            return false;
        }
        match self.anlass {
            Anlass::Vorbei => self.bereit,
            Anlass::Stehen => {
                let ruhig = self.hauptperson.get_velocity().x.abs() < 2.0;
                self.steht = if ruhig { self.steht + delta } else { 0.0 };
                self.steht > self.geduld
            }
            Anlass::Greifen => {
                hauptperson.steuerbar
                    && !hauptperson.auswahl_offen
                    && Input::singleton().is_action_just_pressed("hochziehen")
            }
        }
    }

    fn anfangen(&mut self) {
        self.an = true;
        self.bereit = false;
        self.steht = 0.0;
        self.entdeckt = true;
        if self.mit_ihm {
            let tempo = match spielkatze::sie() {
                Some(s) if self.katze_dran() => s.tempo.x,
                _ => self.hauptperson.get_velocity().x,
            };
            self.wenden(tempo < 0.0);
        }
        if !self.ton.is_empty() {
            klang::spiele(&self.ton.to_string(), self.ton_db, self.ton_hoehe, 0.02);
        }
        if self.anlass == Anlass::Greifen {
            let wo = self.base().get_global_position().x;
            self.hauptperson.bind_mut().greife("greifen", wo);
        }
        self.signals().bemerkt().emit();
    }

    /// Spiegelt Bild und Weg um den Ursprung.
    fn wenden(&mut self, links: bool) {
        if self.base().is_flipped_h() == links {
            return;
        }
        self.weg.x = -self.weg.x;
        let breite = self.base().get_texture().map_or(0, |t| t.get_width() / self.base().get_hframes()) as f32;
        let mut ich = self.base_mut();
        let versatz = ich.get_offset();
        ich.set_flip_h(links);
        ich.set_offset(Vector2::new(-breite - versatz.x, versatz.y));
    }

    fn weiter(&mut self, delta: f32, abstand: f32) {
        let letztes = (self.base().get_hframes() - 1).max(0) as f32;
        self.lauf += self.tempo * delta;
        if self.schleife {
            self.lauf %= letztes + 1.0;
            if abstand > self.fern {
                self.an = false;
            }
        } else if self.bleibt {
            self.lauf = self.lauf.min(letztes);
            if self.lauf >= letztes && abstand > self.fern {
                self.an = false;
            }
        } else if self.lauf >= letztes + 1.0 {
            self.lauf = 0.0;
            self.an = false;
        }
        self.zeigen();
    }

    fn zeigen(&mut self) {
        let letztes = (self.base().get_hframes() - 1).max(0);
        let bild = (self.lauf as i32).min(letztes);
        let teil = if letztes > 0 { (self.lauf / letztes as f32).min(1.0) } else { 0.0 };
        let ort = self.heim + self.weg * teil;
        let mut ich = self.base_mut();
        ich.set_frame(bild);
        ich.set_position(ort);
    }
}
