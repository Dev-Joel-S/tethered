//! Schwimmen und Tauchen. Wird das Wasser tiefer, als er groß ist, trägt es ihn. An der Oberfläche schaut der Kopf
//! heraus, mit Ducken geht es hinunter. Wie viel Luft er noch hat, steht nirgends: Man sieht es an den Blasen und
//! daran, dass er irgendwann von selbst nach oben will.

use godot::classes::{CpuParticles2D, Input, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::luftblase::Luftblase;
use crate::gebiete::wasser::Wasser;
use crate::hilfe::{hin_zu, lerp, vorzeichen};
use crate::spiel::klang;

/// So tief liegen seine Füße unter der Oberfläche, wenn er schwimmt.
pub const LIEGT: f32 = 19.0;
/// Ab hier trägt es ihn, und ab hier steht er wieder.
const TRAEGT_AB: f32 = 22.0;
const STEHT_AB: f32 = 16.5;
/// So tief sind die Füße, wenn auch der Kopf unter Wasser ist.
const UNTER: f32 = 27.0;
const TEMPO: f32 = 52.0;
const TAUCHT: f32 = 60.0;
/// Sekunden, bis die Luft knapp ist, und wie schnell sie wiederkommt.
const LUFT: f32 = 24.0;
pub(super) const ATMEN: f32 = 1.8;
/// So lange zieht es ihn danach noch von selbst nach oben.
const NOT: f32 = 4.0;

/// Wo über diesem Punkt das Wasser aufhört. Unter Wasser kann das auch eine Blase unter einer Zimmerdecke sein.
pub fn oberflaeche(knoten: &Gd<Node>, ort: Vector2) -> Option<f32> {
    let baum = knoten.get_tree();
    let see = baum.get_nodes_in_group("tief").iter_shared().find_map(|w| {
        let w = w.try_cast::<Wasser>().ok()?;
        let (von, groesse) = (w.get_global_position(), w.bind().groesse);
        let drin = ort.x > von.x && ort.x < von.x + groesse.x && ort.y > von.y && ort.y < von.y + groesse.y + 8.0;
        drin.then_some(von.y)
    })?;
    let blase = baum.get_nodes_in_group("luftblase").iter_shared().find_map(|l| {
        let l = l.try_cast::<Luftblase>().ok()?;
        l.bind().spiegel(ort)
    });
    Some(blase.unwrap_or(see))
}

pub fn blasen() -> Gd<CpuParticles2D> {
    let mut b = CpuParticles2D::new_alloc();
    b.set_emitting(false);
    b.set_use_local_coordinates(false);
    b.set_amount(10);
    b.set_lifetime(1.6);
    b.set_direction(Vector2::new(0.0, -1.0));
    b.set_spread(24.0);
    b.set_gravity(Vector2::new(0.0, -34.0));
    b.set_param_min(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 6.0);
    b.set_param_max(godot::classes::cpu_particles_2d::Parameter::INITIAL_LINEAR_VELOCITY, 16.0);
    b.set_color(Color::from_rgba(0.86, 0.95, 0.96, 0.75));
    b.set_z_index(12);
    if let Ok(t) = try_load::<Texture2D>("res://assets/grafik/sumpf/blase.png") {
        b.set_texture(&t);
    }
    b
}

impl Hauptperson {
    fn tiefe(&self) -> Option<f32> {
        let ort = self.base().get_global_position();
        oberflaeche(&self.to_gd().upcast(), ort - Vector2::new(0.0, 4.0)).map(|o| ort.y - o)
    }

    /// Trägt ihn das Wasser hier? Dann schwimmt er ab jetzt.
    pub fn ins_tiefe(&mut self) -> bool {
        let am_boden = self.base().is_on_floor();
        let Some(tiefe) = self.tiefe() else {
            return false;
        };
        let v = self.base().get_velocity();
        if tiefe < TRAEGT_AB || (!am_boden && v.y < -20.0) {
            return false;
        }
        if self.geduckt {
            self.ducken(false);
        }
        self.zustand = Zustand::Schwimmt;
        self.anlauf = 0.0;
        self.bremst = false;
        self.schiebt = false;
        self.geste = false;
        let mut v = v;
        if v.y > 90.0 {
            klang::spiele("platsch", -7.0, 0.85, 0.08);
            self.laut_sein(220.0);
        }
        v.y *= 0.42;
        self.base_mut().set_velocity(v);
        true
    }

    pub fn schwimmen(&mut self, delta: f32) {
        let Some(tiefe) = self.tiefe() else {
            self.auftauchen();
            self.freigeben();
            return;
        };
        let v = self.base().get_velocity();
        if tiefe < STEHT_AB && (self.base().is_on_floor() || tiefe < 6.0) {
            self.auftauchen();
            self.zustand = Zustand::Frei;
            self.war_am_boden = self.base().is_on_floor();
            self.hoechster = self.base().get_global_position().y;
            return;
        }
        let input = Input::singleton();
        let darf = self.steuerbar && !self.auswahl_offen;
        let not = self.luft <= 0.0;
        let x = if not { 0.0 } else { self.eingabe_x() };
        let hoch = not || darf && (input.is_action_pressed("springen") || input.is_action_pressed("hochziehen"));
        let runter = !not && darf && input.is_action_pressed("ducken") && !self.haende_voll;
        let unter = tiefe > UNTER;
        if unter != self.unter {
            self.unter = unter;
            klang::spiele(if unter { "abtauchen" } else { "auftauchen" }, if unter { -12.0 } else { -9.0 }, 1.0, 0.06);
            klang::unter_wasser(unter);
        }
        self.atmen(unter, delta);

        let mut v = v;
        let tempo = if unter { TAUCHT } else { TEMPO };
        v.x = hin_zu(v.x, x * tempo + self.stroemt, 210.0 * delta);
        if !unter && !runter {
            // An der Oberfläche hebt und senkt es ihn ein bisschen.
            self.wiegt += delta;
            let ziel = LIEGT + 0.9 * (self.wiegt * 2.3).sin();
            v.y = hin_zu(v.y, ((ziel - tiefe) * 6.0).clamp(-70.0, 46.0), 420.0 * delta);
            if darf && tiefe < LIEGT + 4.0 && self.wunsch.springt {
                v.y = -168.0;
                self.auftauchen();
                self.zustand = Zustand::Frei;
                self.war_am_boden = false;
                self.luftzeit = 1.0;
                klang::spiele("platsch", -16.0, 1.25, 0.1);
            }
        } else {
            let ziel = (runter as i32 - hoch as i32) as f32 * TAUCHT * 0.92;
            let ziel = if ziel == 0.0 { -7.0 } else { ziel };
            v.y = hin_zu(v.y, ziel, 230.0 * delta);
        }
        self.base_mut().set_velocity(v);
        self.base_mut().move_and_slide();
        self.hoechster = self.base().get_global_position().y;
        if x.abs() > 0.1 {
            self.blick = x.signum();
        }
        if self.zustand != Zustand::Schwimmt {
            return;
        }
        if !unter && darf && self.leiter_suchen(false) {
            self.auftauchen();
            return;
        }
        let v = self.base().get_velocity();
        if !unter && x * self.blick > 0.0 && darf && !self.haende_voll {
            self.kante_suchen();
            if self.zustand != Zustand::Schwimmt {
                self.auftauchen();
                return;
            }
        }
        let schnell = v.length();
        if unter {
            let tempo = lerp(0.6, 1.25, (schnell / TAUCHT).min(1.0));
            self.zeige(if schnell > 16.0 { "tauchen" } else { "treiben" }, if not { 1.6 } else { tempo });
        } else {
            self.zeige(if v.x.abs() > 14.0 { "schwimmen" } else { "wasser_treten" }, 1.0);
        }
    }

    fn atmen(&mut self, unter: bool, delta: f32) {
        let vorher = self.luft;
        if unter {
            self.luft -= delta / LUFT;
            if vorher > 0.0 && self.luft <= 0.0 {
                klang::spiele("luftnot", -8.0, 1.0, 0.0);
            }
            if self.luft < -NOT / LUFT {
                self.luft = -NOT / LUFT;
                if !self.gemeldet {
                    self.gemeldet = true;
                    self.signals().ausser_atem().emit();
                }
            }
        } else {
            if vorher < 0.3 && self.luft_vorher_unter {
                klang::spiele("luft_holen", -7.0, 1.0, 0.04);
            }
            self.luft = (self.luft.max(0.0) + delta / ATMEN).min(1.0);
            self.gemeldet = false;
        }
        self.luft_vorher_unter = unter;
        // Erst wenige Blasen, dann viele, zum Schluss kaum noch welche.
        let knapp = 1.0 - self.luft.clamp(0.0, 1.0);
        let kopf = self.koerper.get_position() + self.koerper.bind().kopf();
        let seite = Vector2::new(vorzeichen(self.blick) * 4.0, 3.0);
        if let Some(b) = &mut self.blasen {
            b.set_position(kopf + seite);
            b.set_emitting(unter);
            b.set_speed_scale(lerp(0.55, 1.5, knapp * knapp) as f64);
        }
    }

    /// Der Kopf ist wieder an der Luft, egal wie er dahin gekommen ist.
    pub fn auftauchen(&mut self) {
        if self.unter {
            klang::unter_wasser(false);
        }
        self.unter = false;
        self.gemeldet = false;
        self.luft = self.luft.max(0.35);
        if let Some(b) = &mut self.blasen {
            b.set_emitting(false);
        }
    }
}
