//! Etwas trägt ihn. Er geht mit jedem Schritt mit, setzt sich nach einer Weile hin und sieht hoch, wenn über ihm etwas
//! ist, das man nicht übersehen kann. Das alles ist nur Haltung: Sobald der Spieler irgendetwas tut, ist es vorbei.

use crate::figuren::hauptperson::Hauptperson;

/// So lange steht er noch, dann setzt er sich.
const SETZT_SICH: f32 = 8.0;
/// So viele Bilder hat das Mitgehen, genauso viele wie die Schritte des Tiers.
const BILDER: i32 = 12;
/// Um so viele Bilder kommt seine Bewegung nach der des Tiers.
const HINTERHER: i32 = 1;
/// So schnell ist er wieder auf den Beinen, wenn der Spieler loswill.
const SPRINGT_AUF: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Haltung {
    #[default]
    Steht,
    StehtSiehtHoch,
    Sitzt,
    SitztSiehtHoch,
}

use Haltung::{Sitzt, SitztSiehtHoch, Steht, StehtSiehtHoch};

#[derive(Default)]
pub struct Mitfahrt {
    /// So lange gilt noch, dass ihn etwas trägt.
    frisch: f32,
    /// Das Bild des Tiers. Steht es still, gibt es keins.
    bild: Option<i32>,
    /// So lange fährt er schon mit, ohne selbst etwas zu tun.
    seit: f32,
    hoch: bool,
    haltung: Haltung,
    /// Er wechselt gerade hierhin.
    wechselt: Option<Haltung>,
    /// So lange rappelt er sich noch auf.
    auf: f32,
}

impl Mitfahrt {
    pub fn laeuft(&self) -> bool {
        self.frisch > 0.0 || self.wechselt.is_some()
    }

    pub fn sitzt(&self) -> bool {
        matches!(self.haltung, Sitzt | SitztSiehtHoch) || self.wechselt == Some(Sitzt)
    }

    /// Welche Bewegung von hier nach dort führt, und ob sie rückwärts läuft.
    fn weg(von: Haltung, nach: Haltung) -> (&'static str, bool) {
        match (von, nach) {
            (Steht, StehtSiehtHoch) => ("steh_aufblicken", false),
            (StehtSiehtHoch, _) => ("steh_aufblicken", true),
            (Steht, _) => ("hinhocken", false),
            (Sitzt, SitztSiehtHoch) => ("aufblicken", false),
            (Sitzt, _) => ("hinhocken", true),
            (SitztSiehtHoch, _) => ("aufblicken", true),
        }
    }

    /// Wohin er als Nächstes will. Zwischen Sitzen und Hochsehen liegt immer nur ein Schritt.
    fn naechste(&self) -> Haltung {
        let faehrt = self.frisch > 0.0;
        match self.haltung {
            Steht if faehrt && self.hoch => StehtSiehtHoch,
            Steht if faehrt && self.seit > SETZT_SICH => Sitzt,
            StehtSiehtHoch if !faehrt || !self.hoch => Steht,
            Sitzt if !faehrt => Steht,
            Sitzt if self.hoch => SitztSiehtHoch,
            SitztSiehtHoch if !faehrt || !self.hoch => Sitzt,
            bleibt => bleibt,
        }
    }
}

impl Hauptperson {
    /// Das Tier unter ihm meldet sich in jedem Bild. `bild` ist das seines Schritts.
    pub fn mitfahren(&mut self, bild: Option<i32>) {
        self.mitfahrt.frisch = 0.1;
        self.mitfahrt.bild = bild;
    }

    /// Über ihm ist etwas Großes.
    pub fn sieht_hoch(&mut self, an: bool) {
        self.mitfahrt.hoch = an;
    }

    /// Sucht das Bild aus, solange ihn etwas trägt. Falsch heißt, er bewegt sich wie immer.
    pub(super) fn haltung(&mut self, ruhig: bool, delta: f32) -> bool {
        self.mitfahrt.frisch -= delta;
        if self.mitfahrt.frisch <= 0.0 {
            self.mitfahrt.hoch = false;
        }
        if !ruhig {
            // Er springt auf und ist dabei schon unterwegs. Nur das Bild braucht einen Moment.
            if self.mitfahrt.sitzt() {
                self.mitfahrt.auf = SPRINGT_AUF;
                self.koerper.bind_mut().rueckwaerts("hinhocken");
                self.koerper.set_speed_scale(1.0 / SPRINGT_AUF);
            }
            (self.mitfahrt.haltung, self.mitfahrt.wechselt, self.mitfahrt.seit) = (Steht, None, 0.0);
            self.mitfahrt.auf -= delta;
            return self.mitfahrt.auf > 0.0 && !self.geduckt && self.steht_auf_boden();
        }
        self.mitfahrt.auf = 0.0;
        if !self.mitfahrt.laeuft() && self.mitfahrt.haltung == Steht {
            self.mitfahrt.seit = 0.0;
            return false;
        }
        self.mitfahrt.seit += delta;
        if let Some(nach) = self.mitfahrt.wechselt {
            if self.koerper.is_playing() {
                return true;
            }
            self.mitfahrt.haltung = nach;
            self.mitfahrt.wechselt = None;
        }
        let nach = self.mitfahrt.naechste();
        if nach != self.mitfahrt.haltung {
            let (bewegung, zurueck) = Mitfahrt::weg(self.mitfahrt.haltung, nach);
            self.mitfahrt.wechselt = Some(nach);
            let mut koerper = self.koerper.bind_mut();
            if zurueck {
                koerper.rueckwaerts(bewegung);
            } else {
                koerper.spiele_neu(bewegung, 1.0);
            }
            return true;
        }
        if self.mitfahrt.frisch <= 0.0 {
            return false;
        }
        let bewegung = match nach {
            Steht => "schwanken",
            StehtSiehtHoch => "steh_hochsehen",
            Sitzt => "sitzfahrt",
            SitztSiehtHoch => "hochsehen",
        };
        // Steht das Tier still, atmet er nur.
        let bild = self.mitfahrt.bild;
        self.koerper.bind_mut().zeige(bewegung, if bild.is_some() { 1.0 } else { 0.3 });
        if let Some(b) = bild {
            let b = (b + BILDER - HINTERHER) % BILDER;
            if self.koerper.get_frame() != b {
                self.koerper.set_frame(b);
            }
        }
        true
    }
}
