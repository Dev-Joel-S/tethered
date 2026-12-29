//! Kommt das alte Tier mit ihm auf dem Rücken, machen die anderen Platz. Sie schwimmen ihm entgegen, tauchen kurz ab,
//! kommen näher am Betrachter oder weiter hinten wieder hoch und ziehen dort an den beiden vorbei. Danach tauchen sie
//! noch einmal und liegen wieder in ihrem eigenen Streifen.

use godot::classes::{Shader, ShaderMaterial};
use godot::prelude::*;

use crate::figuren::brocken::Brocken;
use crate::gebiete::wasser::Wasser;
use crate::hilfe::{hin_zu, sanft};
use crate::spiel::klang;

/// So weit vor dem alten kommt eins hoch und schwimmt ihm entgegen.
const SIEHT_ES: f32 = 335.0;
/// So weit vor sich hat das alte freie Bahn. Näher taucht jedes gleich ab.
const PLATZ: f32 = 225.0;
/// So weit ist es vorbei, bis sie zurückdürfen.
const VORBEI: f32 = 165.0;
/// So tief geht es hinunter. Dann schaut auch der Kopf nicht mehr heraus.
const TIEFE: f32 = 40.0;
const TAUCHT: f32 = 0.95;
const UNTEN: f32 = 0.3;
/// So lange schwimmt es noch auf das alte zu.
const ENTGEGEN: f32 = 1.7;
const TEMPO: f32 = 15.0;
/// Die Wasserlinie davor und dahinter, vom eigenen Streifen aus.
const DAVOR: f32 = 13.0;
const DAHINTER: f32 = -5.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Gang {
    #[default]
    Nein,
    Kommt,
    Ab,
    Unten,
    Auf,
    Daneben,
    WiederAb,
    WiederUnten,
    WiederAuf,
}

#[derive(Default)]
pub struct Ausweichen {
    gang: Gang,
    seit: f32,
    /// 0 oben, 1 ganz unter Wasser.
    tief: f32,
    material: Option<Gd<ShaderMaterial>>,
}

impl Ausweichen {
    pub fn laeuft(&self) -> bool {
        self.gang != Gang::Nein
    }

    fn drueben(&self) -> bool {
        matches!(self.gang, Gang::Auf | Gang::Daneben | Gang::WiederAb)
    }

    pub fn wie(&self) -> String {
        format!("{:?}", self.gang)
    }
}

impl Brocken {
    /// Das alte, wenn es ihn gerade trägt und hierher unterwegs ist.
    fn kommt(&self) -> Option<(f32, f32, bool)> {
        let alle = self.base().get_tree().get_nodes_in_group("brocken");
        alle.iter_shared().filter_map(|b| b.try_cast::<Brocken>().ok()).find_map(|b| {
            if b.instance_id() == self.base().instance_id() {
                return None;
            }
            let b = b.bind();
            (b.traegt && b.unterwegs()).then(|| (b.base().get_global_position().x, b.schaut_nach(), b.haelt))
        })
    }

    /// Wahr heißt, es ist damit beschäftigt und tut sonst nichts.
    pub(super) fn platz_machen(&mut self, delta: f32) -> bool {
        if self.spur == 0 {
            return false;
        }
        self.platz.seit += delta;
        let hier = self.base().get_global_position().x;
        let (gang, seit) = (self.platz.gang, self.platz.seit);
        if gang == Gang::Nein {
            let Some((x, richtung, false)) = self.kommt() else {
                return false;
            };
            let vor_ihm = (hier - x) * richtung;
            if self.see_leer || !(0.0..SIEHT_ES).contains(&vor_ihm) {
                return false;
            }
            if vor_ihm < PLATZ {
                self.abtauchen(Gang::Ab);
            } else if self.liegt_unten() {
                // Es lag unter Wasser. Von dort kommt es hoch, noch im selben Streifen.
                self.gang(Gang::Kommt);
                self.platz.tief = 1.0;
                self.fest(false);
                self.streifen();
                self.schaue_nach(-richtung);
                self.koerper_zeigt("waten");
                self.wellen(0.3);
                self.eintauchen();
            } else {
                return false;
            }
            return true;
        }
        match gang {
            Gang::Kommt => {
                self.platz.tief = 1.0 - sanft(0.0, TAUCHT, seit);
                self.treiben(delta);
                if seit >= ENTGEGEN {
                    self.abtauchen(Gang::Ab);
                }
            }
            Gang::Ab | Gang::WiederAb => {
                self.platz.tief = sanft(0.0, TAUCHT, seit);
                if seit >= TAUCHT {
                    self.gang(if gang == Gang::Ab { Gang::Unten } else { Gang::WiederUnten });
                    self.streifen();
                }
            }
            Gang::Unten | Gang::WiederUnten => {
                if seit >= UNTEN {
                    let auf = if gang == Gang::Unten { Gang::Auf } else { Gang::WiederAuf };
                    self.gang(auf);
                    self.streifen();
                    if auf == Gang::Auf {
                        if let Some((_, richtung, _)) = self.kommt() {
                            self.schaue_nach(-richtung);
                        }
                        self.koerper_zeigt("waten");
                    } else {
                        self.koerper_zeigt("liegen");
                    }
                    self.wellen(0.06);
                    self.leise("brocken_atmet", -19.0);
                }
            }
            Gang::Auf => {
                self.platz.tief = 1.0 - sanft(0.0, TAUCHT, seit);
                self.treiben(delta);
                if seit >= TAUCHT {
                    self.gang(Gang::Daneben);
                }
            }
            Gang::Daneben => {
                self.treiben(delta);
                let vorbei = self.kommt().is_none_or(|(x, richtung, _)| (x - hier) * richtung > VORBEI);
                if (vorbei && seit > 1.5) || seit > 26.0 {
                    self.abtauchen(Gang::WiederAb);
                }
            }
            Gang::WiederAuf => {
                self.platz.tief = 1.0 - sanft(0.0, TAUCHT, seit);
                if seit >= TAUCHT {
                    self.ausweichen_fertig();
                }
            }
            Gang::Nein => {}
        }
        self.eintauchen();
        self.platz.laeuft()
    }

    fn gang(&mut self, was: Gang) {
        (self.platz.gang, self.platz.seit) = (was, 0.0);
    }

    fn abtauchen(&mut self, wie: Gang) {
        self.gang(wie);
        self.fest(false);
        self.wellen(0.06);
        self.leise("platsch", -25.0);
        self.streifen();
    }

    /// Alles wieder wie vorher, es liegt da wie ein Stein.
    pub(super) fn ausweichen_fertig(&mut self) {
        if !self.platz.laeuft() {
            return;
        }
        self.gang(Gang::Nein);
        self.platz.tief = 0.0;
        self.eintauchen();
        self.koerper_nackt();
        self.beruhigt();
    }

    /// In welchem Streifen es gerade schwimmt: davor, dahinter oder in seinem eigenen.
    fn streifen(&mut self) {
        let material = self.platz.material.get_or_insert_with(|| {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&load::<Shader>("res://gebiete/shader/schwimmt.gdshader"));
            m
        });
        let mut material = material.clone();
        let drueben = self.platz.drueben();
        let vorn = self.spur > 0;
        let fuss = self.base().get_global_position().y;
        let spiegel = self.spiegel().unwrap_or(fuss - 38.0);
        let neben = if !drueben {
            0.0
        } else if vorn {
            DAVOR
        } else {
            DAHINTER
        };
        for (name, wert) in [
            ("linie", spiegel + neben),
            ("grund", if drueben { spiegel + neben + 24.0 } else { fuss + 1.0 }),
            ("eigen", drueben as i32 as f32),
            ("dunstig", if drueben && !vorn { 0.34 } else { 0.0 }),
            ("hell", if drueben && vorn { 0.8 } else { 1.0 }),
        ] {
            material.set_shader_parameter(name, &wert.to_variant());
        }
        // Davor liegt es auf dem Wasser der Hauptperson, dahinter hinter dem alten Tier.
        let z = match (drueben, vorn) {
            (true, true) => 14,
            (true, false) => 4,
            _ => 5,
        };
        self.base_mut().set_z_index(z);
        self.koerper_malt(&material);
    }

    fn eintauchen(&mut self) {
        let neben = match (self.platz.drueben(), self.spur > 0) {
            (false, _) => 0.0,
            (_, true) => DAVOR,
            (_, false) => DAHINTER,
        };
        let y = (neben + TIEFE * self.platz.tief).round();
        self.koerper_tiefer(y);
        if let Some(m) = &mut self.platz.material {
            m.set_shader_parameter("oben", &(1.0 - self.platz.tief).to_variant());
        }
    }

    /// Ein paar Züge an den beiden vorbei.
    fn treiben(&mut self, delta: f32) {
        self.schwimme(TEMPO * delta);
    }

    /// So hoch steht hier das Wasser.
    fn spiegel(&self) -> Option<f32> {
        self.mein_wasser().map(|w| w.get_global_position().y)
    }

    fn mein_wasser(&self) -> Option<Gd<Wasser>> {
        let hier = self.base().get_global_position();
        let alle = self.base().get_tree().get_nodes_in_group("wasser");
        alle.iter_shared().filter_map(|w| w.try_cast::<Wasser>().ok()).find(|w| w.bind().drin(hier))
    }

    fn wellen(&mut self, staerke: f32) {
        let x = self.base().get_global_position().x;
        if let Some(mut w) = self.mein_wasser() {
            for neben in [-34.0, 0.0, 34.0] {
                w.bind_mut().kraeuseln_leise(x + neben, staerke);
            }
        }
    }

    /// Solange auf dem See das Stück läuft, hört man davon nichts.
    fn leise(&self, ton: &str, db: f32) {
        if !self.see_still {
            klang::spiele_bei(&self.to_gd().upcast::<Node2D>(), ton, db, 340.0, 0.1);
        }
    }

    /// Es soll hochschauen, aber das alte steht dicht davor. Dann kommt es gleich in seinem anderen Streifen hoch.
    pub(super) fn woanders_auftauchen(&mut self) -> bool {
        if self.platz.laeuft() {
            return true;
        }
        let hier = self.base().get_global_position().x;
        let nah = self.spur != 0
            && self.kommt().is_some_and(|(x, richtung, _)| (0.0..PLATZ).contains(&((hier - x) * richtung)));
        if nah {
            self.abtauchen(Gang::Ab);
        }
        nah
    }

    /// Weiter in die Richtung, in die es schaut, höchstens bis zum Rand seines Wassers.
    pub(super) fn schwimme(&mut self, schritt: f32) {
        let mut ort = self.base().get_global_position();
        let ziel = if self.schaut_nach() > 0.0 { self.wo.y } else { self.wo.x };
        ort.x = hin_zu(ort.x, ziel, schritt);
        self.base_mut().set_global_position(ort);
    }
}
