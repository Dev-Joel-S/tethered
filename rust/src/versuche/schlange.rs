//! Vor dem Amt stehen Leute an. Jeder rüttelt an der Tür, sie ist zu, und er stellt sich wieder hinten an. Bei Asch haben
//! viele etwas Falsches gesagt, weil alle anderen es sagten, und bei Kafka wartet einer sein Leben lang vor einer Tür.
//! Er kann sich dazustellen. An ihm gehen sie vorbei, er kommt nie dran. An die Tür kann er trotzdem jederzeit.

use godot::classes::Input;
use godot::prelude::*;

use super::{denke_einmal, hat_frei};
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::npc::Npc;
use crate::hilfe::{self, hin_zu};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

/// So weit stehen sie auseinander. Der Erste steht an der Tür.
const ABSTAND: f32 = 21.0;
const GEHEN: f32 = 27.0;
const WARTET: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tut {
    Wartet,
    Ruettelt,
    /// Er geht hinter den anderen vorbei nach hinten.
    Zurueck,
}

struct Einer {
    wer: Gd<Npc>,
    platz: usize,
    tut: Tut,
    zeit: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Schlange {
    leute: Vec<Einer>,
    zeit: f32,
    /// So lange steht er schon mit an, und wie viele seitdem vor ihm dran waren.
    #[var]
    pub steht_an: f32,
    #[var]
    pub vorgelassen: i32,
    /// So oft hat heute schon jemand an der Tür gerüttelt.
    #[var]
    pub geruettelt: i32,
    #[init(val = 9.0)]
    selbst: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Schlange {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let hier = self.base().get_global_position();
        let leute: Vec<_> = self.base().get_children().iter_shared().filter_map(|k| k.try_cast::<Npc>().ok()).collect();
        for (platz, mut wer) in leute.into_iter().enumerate() {
            wer.bind_mut().gefuehrt = true;
            wer.bind_mut().fuehre("stehen", 1.0);
            wer.set_global_position(Vector2::new(hier.x - platz as f32 * ABSTAND, hier.y));
            self.leute.push(Einer { wer, platz, tut: Tut::Wartet, zeit: 0.0 });
        }
        self.base_mut().add_to_group("schlange");
    }

    fn physics_process(&mut self, delta: f64) {
        if self.leute.iter().any(|l| l.wer.bind().haelt_inne()) {
            return;
        }
        let delta = delta as f32;
        self.zeit += delta;
        self.selbst += delta;
        self.anstehen(delta);
        self.weiterruecken(delta);
        self.er_ruettelt();
    }
}

#[godot_api]
impl Schlange {
    /// Er stellt sich zu ihnen, irgendwo zwischen der Tür und dem Letzten.
    fn anstehen(&mut self, delta: f32) {
        let weg = self.base().get_global_position() - self.hauptperson.get_global_position();
        let lang = self.leute.len() as f32 * ABSTAND + 16.0;
        let ruhig = self.hauptperson.get_velocity().length() < 4.0;
        if weg.x > 6.0 && weg.x < lang && weg.y.abs() < 10.0 && ruhig && hat_frei(&self.hauptperson) {
            self.steht_an += delta;
        } else if weg.x.abs() > lang + 20.0 || self.hauptperson.get_velocity().length() > 20.0 {
            self.steht_an = 0.0;
            self.vorgelassen = 0;
        }
        let ich = self.to_gd().upcast();
        if self.steht_an > 6.0 && self.vorgelassen == 0 {
            denke_einmal(&ich, "schlange_wofuer", "wofür … stehn wir hier");
        }
        if self.vorgelassen >= 4 {
            denke_einmal(&ich, "schlange_dran", "bin ich … nicht mal dran");
        }
    }

    fn weiterruecken(&mut self, delta: f32) {
        let hier = self.base().get_global_position();
        let hinten = self.leute.len();
        let mut fertig = false;
        for l in &mut self.leute {
            l.zeit += delta;
            let mut ort = l.wer.get_global_position();
            match l.tut {
                Tut::Wartet => {
                    let ziel = hier.x - l.platz as f32 * ABSTAND;
                    // Der Reihe nach, der Vorderste zuerst.
                    if (ort.x - ziel).abs() > 0.5 && l.zeit > l.platz as f32 * 0.35 {
                        l.wer.bind().koerper.clone().set_flip_h(false);
                        l.wer.bind_mut().fuehre("laufen", 0.8);
                        ort.x = hin_zu(ort.x, ziel, GEHEN * delta);
                    } else if (ort.x - ziel).abs() <= 0.5 {
                        l.wer.bind_mut().fuehre("stehen", 1.0);
                        if l.platz == 0 && l.zeit > WARTET {
                            l.tut = Tut::Ruettelt;
                            l.zeit = 0.0;
                            l.wer.bind().koerper.clone().bind_mut().spiele_neu("ruetteln", 1.0);
                            klang::spiele_bei(&l.wer.clone().upcast(), "klappe", -20.0, 260.0, 0.1);
                        }
                    }
                }
                Tut::Ruettelt => {
                    if l.zeit > 2.6 {
                        l.tut = Tut::Zurueck;
                        l.zeit = 0.0;
                        fertig = true;
                    }
                }
                Tut::Zurueck => {
                    let ziel = hier.x - (hinten - 1) as f32 * ABSTAND;
                    l.wer.bind().koerper.clone().set_flip_h(true);
                    l.wer.bind_mut().fuehre("laufen", 1.0);
                    ort.x = hin_zu(ort.x, ziel, GEHEN * 1.25 * delta);
                    // Hinter den anderen entlang
                    l.wer.set_z_index(-1);
                    if ort.x == ziel {
                        l.tut = Tut::Wartet;
                        l.platz = hinten - 1;
                        l.zeit = 0.0;
                        l.wer.set_z_index(0);
                        l.wer.bind().koerper.clone().set_flip_h(false);
                    }
                }
            }
            l.wer.set_global_position(ort);
        }
        if fertig {
            self.geruettelt += 1;
            if self.steht_an > 0.0 {
                self.vorgelassen += 1;
            }
            for l in &mut self.leute {
                if l.tut == Tut::Wartet {
                    l.platz = l.platz.saturating_sub(1);
                    l.zeit = 0.0;
                }
            }
        }
    }

    /// Mit E drückt er selbst die Klinke. Sie ist zu, für ihn wie für alle.
    fn er_ruettelt(&mut self) {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if self.selbst < 1.0
            || (weg.x - 8.0).abs() > 9.0
            || weg.y.abs() > 10.0
            || !Input::singleton().is_action_just_pressed("hochziehen")
            || !hat_frei(&self.hauptperson)
        {
            return;
        }
        self.selbst = 0.0;
        let tuer = self.base().get_global_position().x + 8.0;
        self.hauptperson.bind_mut().greife("greifen", tuer);
        klang::spiele("klappe", -14.0, 0.9, 0.05);
        let ich = self.to_gd().upcast();
        if denke_einmal(&ich, "schlange_zu", "zu. … und die stehn trotzdem") {
            return;
        }
        if spielstand::spielstand().bind().abende > 0 && !spielstand::war_heute("schlange_morgen") {
            spielstand::heute("schlange_morgen");
            gedanken::denke(&ich, &"morgen wieder … steht da. morgen".into());
        }
    }
}
