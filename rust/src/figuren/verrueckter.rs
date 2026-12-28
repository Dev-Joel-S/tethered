//! Trägt als einziger Mensch außer dem Helden keinen Faden. Taucht auf, schlägt auf alles ein,
//! haut wieder ab. Wen und was er wann trifft, ist jedes Mal anders.
//!
//! Manchmal lauert er auch nur. Dann sieht er, wohin er schaut, und hört, wer nicht schleicht. Bevor er losrennt,
//! horcht er eine Weile, und wer sich in der Zeit versteckt, den findet er nicht.

use godot::prelude::*;

use crate::figuren::held::{Held, Zustand};
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, lebt, vorzeichen, wurf, zufall, zufallszahl};
use crate::kamera::Kamera;
use crate::spiel::klang;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tun {
    #[default]
    Kommt,
    Sucht,
    Rennt,
    Schlaegt,
    Zuckt,
    Flieht,
    Lauert,
    Horcht,
    ZumKrach,
}

const TEMPO: f32 = 158.0;
/// Länger bleibt er nie.
const HOECHSTENS: f32 = 15.0;
/// So weit sieht er, und so weit, wenn der Held geduckt ist.
const SIEHT: f32 = 160.0;
const SIEHT_GEDUCKT: f32 = 62.0;
/// So weit hört er Schritte, und so weit, wenn jemand rennt.
const HOERT: f32 = 56.0;
const HOERT_RENNEN: f32 = 115.0;
/// So lange horcht er, bevor er losrennt.
const HORCHT: f32 = 2.1;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Verrueckter {
    /// Kommt aus einer dunklen Tür statt vom Bildrand.
    #[var]
    pub aus_tuer: bool,
    /// Er lauert zwischen diesen beiden Stellen (x), statt gleich loszurennen.
    #[var]
    pub lauert: bool,
    #[var]
    pub revier: Vector2,

    /// Nach so vielen Sekunden hat er keine Lust mehr.
    geduld: f32,
    pause: f32,
    geht_nach: Option<f32>,
    krach: f32,
    erwischt: bool,
    tun: Tun,
    zeit: f32,
    gesamt: f32,
    #[init(val = 0.4)]
    dauer: f32,
    ziel: Option<Gd<Node2D>>,
    /// Das Ziel ist der Held.
    ziel_held: bool,
    #[init(val = 1.0)]
    richtung: f32,
    vor_held: usize,
    nach_held: usize,
    held_dran: bool,
    versuche: u32,
    getroffen: bool,
    geschlagen: Vec<InstanceId>,
    #[init(val = TEMPO)]
    tempo: f32,

    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    held: OnReady<Gd<Held>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Verrueckter {
    fn ready(&mut self) {
        let held = hilfe::finde_held(&self.to_gd().upcast()).expect("Der Held fehlt im Gebiet.");
        self.held.init(held);
        self.base_mut().add_to_group("verrueckter");
        self.vor_held = 1 + zufallszahl(3);
        self.nach_held = zufallszahl(3);
        self.richtung = vorzeichen(self.held.get_global_position().x - self.base().get_global_position().x);
        if self.aus_tuer {
            let ich = self.to_gd();
            let mut knoten = self.base_mut();
            knoten.set_modulate(Color::from_rgba(0.0, 0.0, 0.0, 0.0));
            knoten.create_tween().tween_property(&ich, "modulate", &Color::WHITE.to_variant(), 0.3);
            drop(knoten);
            self.koerper.bind_mut().zeige("kauern", 1.0);
            self.dauer = zufall(0.35, 0.9);
        } else {
            self.dauer = 0.05;
        }
        if self.lauert {
            self.base_mut().add_to_group("lauscher");
            self.tun = Tun::Lauert;
            self.richtung = 1.0;
            self.geduld = zufall(60.0, 85.0);
            self.pause = zufall(3.0, 5.0);
            self.vor_held = 0;
            self.nach_held = 0;
            return;
        }
        let laut = if self.aus_tuer { "verrueckter_atem" } else { "verrueckter_schrei" };
        klang::spiele(laut, -5.0, zufall(0.92, 1.1), 0.0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.gesamt += delta;
        let genug = if self.lauert { self.geduld } else { HOECHSTENS };
        if self.gesamt > genug && self.tun != Tun::Flieht {
            self.fliehen(false);
        }
        match self.tun {
            Tun::Kommt | Tun::Zuckt => {
                if self.tun == Tun::Zuckt {
                    self.koerper.bind_mut().zeige("zucken", zufall(0.7, 1.8));
                }
                if self.zeit >= self.dauer {
                    self.tun = Tun::Sucht;
                }
            }
            Tun::Sucht => self.suchen(),
            Tun::Rennt => self.rennen(delta),
            Tun::Schlaegt => self.schlagen(delta),
            Tun::Flieht => self.wegrennen(delta),
            Tun::Lauert => self.lauern(delta),
            Tun::Horcht => self.horchen(),
            Tun::ZumKrach => self.zum_krach(delta),
        }
        let links = self.richtung < 0.0;
        self.koerper.set_flip_h(links);
    }
}

#[godot_api]
impl Verrueckter {
    #[signal]
    fn weg();

    /// Wie bedrohlich er gerade ist, 0 bis 1.
    #[func]
    pub fn gefahr(&self) -> f32 {
        let weg = (self.held.get_global_position().x - self.base().get_global_position().x).abs();
        let nah = 1.0 - (weg / 420.0).clamp(0.0, 1.0);
        match self.tun {
            Tun::Horcht => 0.85,
            Tun::Rennt | Tun::Schlaegt if self.ziel_held => 1.0,
            Tun::Flieht => 0.3 * nah,
            _ => 0.15 + 0.5 * nah,
        }
    }

    /// Horcht er, oder rennt er schon auf den Helden zu?
    #[func]
    pub fn hat_ihn_bemerkt(&self) -> bool {
        self.tun == Tun::Horcht || (matches!(self.tun, Tun::Rennt | Tun::Schlaegt) && self.ziel_held)
    }

    /// Wohin er schaut, 1 nach rechts und -1 nach links.
    #[func]
    pub fn schaut(&self) -> f32 {
        self.richtung
    }

    // ------------------------------------------------------------ Lauern

    fn lauern(&mut self, delta: f32) {
        if self.merkt_ihn() {
            self.tun = Tun::Horcht;
            self.zeit = 0.0;
            klang::spiele("verrueckter_atem", -5.0, zufall(0.85, 1.0), 0.0);
            return;
        }
        let hier = self.base().get_global_position().x;
        if let Some(x) = self.geht_nach {
            let weg = x - hier;
            if weg.abs() > 2.0 {
                self.schlurfen(weg.signum(), 23.0 * delta);
                return;
            }
            self.geht_nach = None;
            self.zeit = 0.0;
        }
        self.koerper.bind_mut().zeige("kauern", 1.0);
        if self.zeit < self.pause {
            return;
        }
        self.zeit = 0.0;
        match zufallszahl(5) {
            0 | 1 => self.geht_nach = Some(zufall(self.revier.x, self.revier.y)),
            // Ab und zu überkommt es ihn, und er schlägt auf irgendetwas ein.
            2 if self.naechstes().is_some() => {
                self.nach_held = 1;
                self.tun = Tun::Sucht;
            }
            _ => self.richtung = -self.richtung,
        }
        // Weg vom Helden schaut er länger als zu ihm hin.
        let zu_ihm = (self.held.get_global_position().x - hier) * self.richtung > 0.0;
        self.pause = if zu_ihm { zufall(1.6, 2.6) } else { zufall(3.6, 6.0) };
    }

    fn merkt_ihn(&self) -> bool {
        let (hier, held) = (self.base().get_global_position(), self.held.get_global_position());
        let weg = held - hier;
        let er = self.held.bind();
        let greifbar = matches!(er.zustand, Zustand::Frei | Zustand::Haengt | Zustand::ZiehtHoch);
        if !greifbar || weg.y.abs() > 40.0 || er.verborgen(hier.x) {
            return false;
        }
        let laeuft = !er.geduckt && self.held.is_on_floor() && self.held.get_velocity().x.abs() > 20.0;
        if laeuft && weg.x.abs() < if er.rennt() { HOERT_RENNEN } else { HOERT } {
            return true;
        }
        let weit = if er.geduckt { SIEHT_GEDUCKT } else { SIEHT };
        let hoch = if er.geduckt { -9.0 } else { -22.0 };
        weg.x * self.richtung > 0.0
            && weg.x.abs() < weit
            && hilfe::strahl(
                self.base().get_world_2d(),
                hier + Vector2::new(0.0, -26.0),
                held + Vector2::new(0.0, hoch),
                1,
                Some(self.held.get_rid()),
            )
            .is_none()
    }

    /// Er hat etwas bemerkt und dreht den Kopf. Noch ist Zeit.
    fn horchen(&mut self) {
        self.koerper.bind_mut().zeige("zucken", 1.0);
        let (hier, held) = (self.base().get_global_position(), self.held.get_global_position());
        if self.held.bind().verborgen(hier.x) {
            // Eben war da noch jemand.
            if self.zeit > HORCHT {
                let wohin = held.x + if hier.x > held.x { 26.0 } else { -26.0 };
                self.geht_nach = Some(wohin.clamp(self.revier.x - 120.0, self.revier.y));
                self.pause = zufall(2.0, 3.5);
                self.tun = Tun::Lauert;
                self.zeit = 0.0;
            }
            return;
        }
        self.richtung = vorzeichen(held.x - hier.x);
        if self.zeit > HORCHT {
            if (held.x - hier.x).abs() > 270.0 || (held.y - hier.y).abs() > 60.0 {
                self.tun = Tun::Lauert;
            } else {
                self.tun = Tun::Rennt;
                self.ziel = Some(self.held.clone().upcast());
                self.ziel_held = true;
                self.tempo = 112.0;
                klang::spiele("verrueckter_schrei", -3.0, zufall(0.9, 1.15), 0.0);
            }
            self.zeit = 0.0;
        }
    }

    fn schlurfen(&mut self, richtung: f32, weite: f32) {
        self.richtung = richtung;
        let mut ort = self.base().get_global_position();
        ort.x += richtung * weite;
        let von = ort + Vector2::new(0.0, -40.0);
        ort.y = hilfe::boden_unter(self.base().get_world_2d(), von, 80.0).unwrap_or(ort.y);
        self.base_mut().set_global_position(ort);
        self.koerper.bind_mut().zeige("schlurfen", 1.0);
    }

    /// Irgendwo hat es gescheppert, siehe wurfding.rs.
    #[func]
    pub fn hoeren(&mut self, x: f32, weite: f32) {
        let hier = self.base().get_global_position().x;
        let hoert = matches!(self.tun, Tun::Lauert | Tun::Horcht | Tun::Zuckt);
        if !self.lauert || !hoert || (x - hier).abs() > weite {
            return;
        }
        self.krach = x.clamp(self.revier.x - 300.0, self.revier.y + 250.0);
        self.tun = Tun::ZumKrach;
        self.zeit = -0.45;
        self.richtung = vorzeichen(x - hier);
        self.koerper.bind_mut().zeige("zucken", 1.6);
        klang::spiele("verrueckter_lachen", -6.0, zufall(0.85, 1.1), 0.0);
    }

    fn zum_krach(&mut self, delta: f32) {
        if self.zeit < 0.0 {
            return;
        }
        self.tempo = 128.0;
        let weg = self.krach - self.base().get_global_position().x;
        if weg.abs() > 12.0 && self.zeit < 5.0 {
            self.schritt(weg.signum(), self.tempo * delta);
            return;
        }
        // Dort tobt er sich aus und bleibt erst einmal da.
        self.revier = Vector2::new(self.krach - 40.0, self.krach + 40.0);
        self.nach_held = 1 + zufallszahl(2);
        self.tun = Tun::Zuckt;
        self.zeit = 0.0;
        self.dauer = zufall(1.6, 2.4);
        self.richtung = vorzeichen(self.base().get_global_position().x - self.held.get_global_position().x);
    }

    fn suchen(&mut self) {
        if self.lauert && (self.erwischt || self.nach_held == 0) {
            if self.erwischt {
                self.fliehen(false);
            } else {
                self.tun = Tun::Lauert;
                self.zeit = 0.0;
                self.pause = zufall(3.0, 5.0);
            }
            return;
        }
        self.held_dran |= self.lauert;
        if self.vor_held > 0 {
            self.vor_held -= 1;
            self.ziel = self.naechstes();
            self.ziel_held = false;
        } else if !self.held_dran {
            self.held_dran = true;
            self.ziel = Some(self.held.clone().upcast());
            self.ziel_held = true;
            klang::spiele("verrueckter_schrei", -3.0, zufall(0.9, 1.15), 0.0);
        } else if self.nach_held > 0 {
            self.nach_held -= 1;
            self.ziel = self.naechstes();
            self.ziel_held = false;
        } else {
            self.fliehen(false);
            return;
        }
        if self.ziel.is_none() {
            return;
        }
        self.tun = Tun::Rennt;
        self.zeit = 0.0;
        self.tempo = TEMPO * zufall(0.8, 1.2);
    }

    /// Irgendetwas in der Nähe, das er noch nicht getroffen hat.
    fn naechstes(&self) -> Option<Gd<Node2D>> {
        let hier = self.base().get_global_position().x;
        let held = self.held.get_global_position().x;
        let mut da: Vec<(f32, Gd<Node2D>)> = Vec::new();
        for z in self.base().get_tree().get_nodes_in_group("schlagziel").iter_shared() {
            let Ok(z) = z.try_cast::<Node2D>() else {
                continue;
            };
            let x = z.get_global_position().x;
            // Lauert er, bleibt er in seiner Ecke. Sonst liefe er quer am Versteck vorbei.
            if self.lauert && (x < self.revier.x - 120.0 || x > self.revier.y + 120.0) {
                continue;
            }
            if (x - held).abs() < 230.0 && !self.geschlagen.contains(&z.instance_id()) {
                da.push(((x - hier).abs(), z));
            }
        }
        if da.is_empty() {
            return None;
        }
        da.sort_by(|a, b| a.0.total_cmp(&b.0));
        let nummer = zufallszahl(da.len().min(2));
        Some(da.swap_remove(nummer).1)
    }

    fn rennen(&mut self, delta: f32) {
        let Some(ziel) = lebt(&self.ziel) else {
            self.tun = Tun::Sucht;
            return;
        };
        let hier = self.base().get_global_position().x;
        let strecke = ziel.get_global_position().x - hier;
        if self.lauert && self.ziel_held && self.held.bind().verborgen(hier) {
            // Weg ist er. Der Verrückte steht noch eine Weile herum und atmet.
            self.ziel_held = false;
            self.tun = Tun::Zuckt;
            self.zeit = 0.0;
            self.dauer = zufall(1.5, 2.5);
            klang::spiele("verrueckter_atem", -6.0, zufall(0.9, 1.1), 0.0);
            return;
        }
        if strecke.abs() < 17.0 {
            if strecke != 0.0 {
                self.richtung = strecke.signum();
            }
            self.tun = Tun::Schlaegt;
            self.zeit = 0.0;
            self.getroffen = false;
            let tritt = wurf() < 0.45 && !self.ziel_held;
            self.koerper.bind_mut().spiele_neu(if tritt { "treten" } else { "schlagen" }, 1.0);
            klang::spiele("schwung", -7.0, 1.0, 0.15);
            return;
        }
        self.schritt(strecke.signum(), self.tempo * delta);
        if self.zeit > 5.0 {
            self.tun = Tun::Sucht;
        }
    }

    fn schritt(&mut self, richtung: f32, weite: f32) {
        self.richtung = richtung;
        let mut ort = self.base().get_global_position();
        ort.x += richtung * weite;
        let von = ort + Vector2::new(0.0, -60.0);
        let boden = hilfe::boden_unter(self.base().get_world_2d(), von, 160.0).unwrap_or(ort.y);
        let hoch = boden - ort.y;
        // Über Hindernisse setzt er einfach hinweg.
        ort.y = hin_zu(ort.y, boden, weite * 1.6);
        self.base_mut().set_global_position(ort);
        if hoch.abs() > 5.0 {
            self.koerper.bind_mut().zeige("sprung", 1.0);
        } else {
            self.koerper.bind_mut().zeige("rennen", self.tempo / 130.0);
            let bild = self.koerper.get_frame();
            if (bild == 1 || bild == 5) && self.koerper.get_frame_progress() < 0.2 && self.zeit > 0.1 {
                klang::spiele("schritt_stein", -15.0, 1.1, 0.1);
            }
        }
    }

    fn schlagen(&mut self, delta: f32) {
        // Beim Helden springt er in den Schlag hinein, sonst liefe der einfach davon.
        if self.ziel_held && !self.getroffen {
            let mut ort = self.base().get_global_position();
            let strecke = self.held.get_global_position().x - ort.x;
            if strecke.abs() > 12.0 {
                ort.x += strecke.signum() * (strecke.abs() - 12.0).min(130.0 * delta);
                self.base_mut().set_global_position(ort);
            }
        }
        let trifft = if self.koerper.bind().bewegung() == "treten" { 2 } else { 3 };
        if !self.getroffen && self.koerper.get_frame() >= trifft {
            self.getroffen = true;
            self.treffen();
        }
        if !self.koerper.is_playing() {
            self.tun = Tun::Zuckt;
            self.zeit = 0.0;
            self.dauer = if self.ziel_held { zufall(0.8, 1.5) } else { zufall(0.1, 0.7) };
            if wurf() < 0.5 {
                let laut = if wurf() < 0.4 { "verrueckter_lachen" } else { "verrueckter_atem" };
                klang::spiele(laut, -7.0, zufall(0.9, 1.15), 0.0);
            }
        }
    }

    fn treffen(&mut self) {
        let Some(mut ziel) = lebt(&self.ziel) else {
            return;
        };
        if self.ziel_held {
            let weg = self.held.get_global_position() - self.base().get_global_position();
            if weg.x.abs() < 30.0 && weg.y.abs() < 26.0 {
                let richtung = self.richtung;
                self.held.bind_mut().stossen(richtung, 130.0);
                self.erwischt = true;
                self.wackeln(3.0, 0.35);
            } else if self.versuche < 2 {
                // Daneben. Er lässt nicht gleich locker.
                self.versuche += 1;
                self.held_dran = false;
            }
        } else {
            self.geschlagen.push(ziel.instance_id());
            ziel.call("umstossen", &[self.richtung.to_variant(), zufall(0.8, 1.25).to_variant()]);
            self.wackeln(1.4, 0.2);
        }
    }

    fn wackeln(&self, staerke: f32, dauer: f32) {
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        if let Some(mut kamera) = kamera.and_then(|k| k.try_cast::<Kamera>().ok()) {
            kamera.bind_mut().wackeln(staerke, dauer);
        }
    }

    #[func]
    pub fn fliehen(&mut self, #[opt(default = false)] zurueck: bool) {
        if self.tun == Tun::Flieht {
            return;
        }
        self.tun = Tun::Flieht;
        self.zeit = 0.0;
        self.tempo = TEMPO * 1.25;
        self.richtung = if wurf() < 0.5 && !zurueck { 1.0 } else { -1.0 };
        klang::spiele("verrueckter_lachen", -8.0, zufall(0.9, 1.1), 0.0);
    }

    fn wegrennen(&mut self, delta: f32) {
        self.schritt(self.richtung, self.tempo * delta);
        let hier = self.base().get_global_position();
        let x = self.base().get_viewport().map_or(0.0, |v| (v.get_canvas_transform() * hier).x);
        if !(-40.0..=520.0).contains(&x) || self.zeit > 5.0 {
            self.signals().weg().emit();
            self.base_mut().queue_free();
        }
    }
}
