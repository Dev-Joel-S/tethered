//! Bewohner der Stadt. Geht einer Beschäftigung nach oder seines Wegs, grüßt oder spricht.
//! Bevor er etwas anderes tut, strafft sich kurz der Faden.

use godot::classes::Engine;
use godot::prelude::*;

use crate::faden::Faden;
use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, vorzeichen, zufall};
use crate::spiel::dialog;
use crate::spiel::klang;

/// Gemeinsamer Schritt aller Passanten, wenn im_takt() aufgerufen wurde.
const TAKT_TEMPO: f32 = 34.0;
const TAKT_BILDER: f64 = 8.5;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Npc {
    #[export]
    #[init(val = "junger_mann".into())]
    pub blattname: GString,
    #[export]
    pub spiegeln: bool,

    /// Bewegungen, zwischen denen die Figur wechselt.
    #[export_group(name = "Beschäftigung")]
    #[export]
    #[init(val = array![&StringName::from("stehen")])]
    pub bewegungen: Array<StringName>,
    #[export]
    #[init(val = 3.0)]
    pub wechsel_min: f32,
    #[export]
    #[init(val = 7.0)]
    pub wechsel_max: f32,

    /// Läuft zwischen diesen beiden Stellen hin und her (Weltkoordinaten). Gleich: bleibt stehen.
    #[export_group(name = "Weg")]
    #[export]
    pub weg_von: f32,
    #[export]
    pub weg_bis: f32,
    #[export]
    #[init(val = 30.0)]
    pub tempo: f32,
    #[export]
    #[init(val = 3.0)]
    pub pause_am_ende: f32,

    /// Name der Datei in daten/dialoge/ ohne Endung. Leer: sagt nichts.
    #[export_group(name = "Gespräch")]
    #[export]
    pub gespraech: GString,
    #[export]
    #[init(val = 64.0)]
    pub ansprechweite: f32,

    #[export_group(name = "Faden")]
    #[export]
    #[init(val = 230.0)]
    pub faden_laenge: f32,
    /// Sieht man ihn? Solange die Hauptperson an ihrem eigenen hängt, sieht sie die der anderen nicht.
    #[export]
    #[init(val = true)]
    pub faden_zu_sehen: bool,

    #[var]
    pub gesprochen: bool,
    /// Ein Ablauf bestimmt, wo die Figur ist und was sie tut (siehe fuehre). Der Faden rechnet weiter.
    #[var]
    pub gefuehrt: bool,

    #[var]
    #[init(node = "Koerper")]
    pub koerper: OnReady<Gd<Koerper>>,
    #[var]
    #[init(node = "Faden")]
    pub faden: OnReady<Gd<Faden>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    /// Namen aus `bewegungen`.
    tun: Vec<String>,
    nummer: usize,
    zeit: f32,
    bis: f32,
    #[init(val = 1.0)]
    richtung: f32,
    #[init(val = 0.73)]
    spannung: f32,
    im_gespraech: bool,
    redet: bool,
    /// Wie straff der Faden mindestens ist, 0 bis 1.
    pub straff: f32,
    ruck: f32,
    still: f32,
    takt: f32,
    abgewandt: bool,
    weicht: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Npc {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.tun = self.bewegungen.iter_shared().map(|b| b.to_string()).collect();
        if self.tun.is_empty() {
            self.tun.push("stehen".to_string());
        }
        let (blattname, spiegeln, laenge) = (self.blattname.clone(), self.spiegeln, self.faden_laenge);
        self.koerper.bind_mut().set_blattname(blattname);
        self.koerper.set_flip_h(spiegeln);
        self.zeige_tun(0);
        let zu_sehen = self.faden_zu_sehen;
        // Fast gerade. Ganz straff wird er erst, wenn etwas an ihm zieht.
        self.spannung = zufall(0.7, 0.75);
        let spannung = self.spannung;
        {
            let mut faden = self.faden.bind_mut();
            faden.set_laenge(laenge);
            faden.spannung = spannung;
            faden.sichtbarkeit = if zu_sehen { 1.0 } else { 0.0 };
        }
        self.bis = zufall(self.wechsel_min, self.wechsel_max);
        if self.geht() {
            self.richtung = if spiegeln { -1.0 } else { 1.0 };
        }
        self.base_mut().add_to_group("bewohner");
        let dialog = dialog::dialog();
        dialog.signals().beendet().connect_other(&*self, |ich: &mut Self, _| ich.gespraech_zu_ende());
        dialog.signals().abgebrochen().connect_other(&*self, |ich: &mut Self, _| ich.gespraech_abgebrochen());
        self.faden_setzen();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.still > 0.0 {
            self.still -= delta;
            if self.still <= 0.0 {
                self.koerper.play();
                self.faden.set_physics_process(true);
            }
            return;
        }
        self.takt = (self.takt - delta).max(0.0);
        self.ruck = (self.ruck - delta).max(0.0);
        if self.gefuehrt {
            // Ort und Bewegung kommen von außen.
        } else if self.im_gespraech {
            self.sprechen(delta);
        } else if self.will_reden() && self.ansprechen() {
            self.gesprochen = true;
            self.im_gespraech = true;
        } else if self.geht() {
            self.gehen(delta);
        } else {
            self.beschaeftigen(delta);
        }
        let soll = self.spannung.max(if self.ruck > 0.0 { 0.95 } else { self.straff });
        {
            let mut faden = self.faden.bind_mut();
            let schnell = if soll > faden.spannung { 3.2 } else { 0.9 };
            faden.spannung = hin_zu(faden.spannung, soll, delta * schnell);
        }
        self.faden_setzen();
    }
}

#[godot_api]
impl Npc {
    fn geht(&self) -> bool {
        (self.weg_bis - self.weg_von).abs() > 1.0
    }

    #[func]
    pub fn sprechpunkt(&self) -> Vector2 {
        let koerper = &self.koerper;
        let kopf = koerper.get_position() + koerper.bind().kopf();
        self.base().get_global_position() + kopf + Vector2::new(0.0, -1.0)
    }

    /// Aufruf aus dem Gespräch: Mund auf, Mund zu.
    #[func]
    pub fn rede(&mut self, an: bool) {
        self.redet = an;
    }

    /// Aufruf aus dem Gespräch: 1 zieht den Faden straff, 0 lässt ihn wieder locker.
    #[func]
    pub fn anspannen(&mut self, staerke: f32) {
        self.straff = staerke;
        if staerke > 0.5 {
            klang::spiele("faden_dehnen", -25.0, 1.5, 0.0);
        }
    }

    /// Aufruf aus dem Gespräch: geht ein paar Schritte weg von der Hauptperson und dreht ihr den Rücken zu.
    #[func]
    pub fn ausweichen(&mut self, #[opt(default = 24.0)] weite: f32) {
        self.weicht = weite;
        self.abgewandt = true;
    }

    /// Kurzer Zug am Faden, ohne dass die Figur etwas davon merkt.
    #[func]
    pub fn ruck(&mut self, #[opt(default = 0.7)] dauer: f32) {
        self.ruck = dauer;
    }

    /// Hält mitten in der Bewegung inne, samt Faden.
    #[func]
    pub fn stillstehen(&mut self, dauer: f32) {
        self.still = dauer;
        self.koerper.pause();
        self.faden.set_physics_process(false);
    }

    #[func]
    pub fn haelt_inne(&self) -> bool {
        self.still > 0.0
    }

    /// Zeigt eine Bewegung, solange die Figur geführt wird.
    pub fn fuehre(&mut self, bewegung: &str, tempo: f32) {
        self.zeige(bewegung, tempo);
    }

    /// Geht eine Weile im selben Schritt wie alle anderen.
    #[func]
    pub fn im_takt(&mut self, dauer: f32) {
        self.takt = dauer;
    }

    /// Ist gerade unterwegs, steht also nicht an einem Ende seines Wegs.
    #[func]
    pub fn unterwegs(&self) -> bool {
        self.geht() && !self.gefuehrt && !self.im_gespraech && (self.zeit >= 0.0 || self.takt > 0.0)
    }

    fn zeige(&mut self, bewegung: &str, tempo: f32) {
        self.koerper.bind_mut().zeige(bewegung, tempo);
    }

    fn zeige_tun(&mut self, nummer: usize) {
        self.koerper.bind_mut().zeige(&self.tun[nummer], 1.0);
    }

    fn will_reden(&self) -> bool {
        if self.gespraech.is_empty() || self.gesprochen {
            return false;
        }
        let weg = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        weg.abs() < self.ansprechweite && self.hauptperson.is_on_floor()
    }

    /// Das Gespräch ruft sofort zurück (rede, anspannen), deshalb gibt sich die Figur so lange frei.
    fn ansprechen(&mut self) -> bool {
        let name = self.gespraech.clone();
        let ich = self.to_gd();
        let _frei = self.base_mut();
        dialog::dialog().bind_mut().beginne(name, ich.upcast())
    }

    fn sprechen(&mut self, delta: f32) {
        let weg = self.hauptperson.get_global_position().x - self.base().get_global_position().x;
        let pausiert = dialog::pausiert();
        if self.abgewandt && !pausiert {
            if self.weicht > 0.0 {
                let schritt = self.weicht.min(26.0 * delta);
                self.weicht -= schritt;
                self.koerper.set_flip_h(weg > 0.0);
                self.zeige("laufen", 0.8);
                self.vor(-vorzeichen(weg) * schritt);
                return;
            }
        } else if weg.abs() > 6.0 && !pausiert {
            self.koerper.set_flip_h(weg < 0.0);
        }
        if pausiert {
            self.zeige_tun(0);
        } else {
            self.zeige(if self.redet { "reden" } else { "stehen" }, 1.0);
        }
    }

    /// Mitten im Gespräch kam etwas dazwischen: Beim nächsten Mal fängt es neu an.
    fn gespraech_abgebrochen(&mut self) {
        if self.im_gespraech {
            self.gesprochen = false;
            self.gespraech_zu_ende();
        }
    }

    fn gespraech_zu_ende(&mut self) {
        if !self.im_gespraech {
            return;
        }
        self.im_gespraech = false;
        self.weicht = 0.0;
        self.zeit = -0.8;
        if !self.geht() && !self.abgewandt {
            let spiegeln = self.spiegeln;
            self.koerper.set_flip_h(spiegeln);
        }
        self.zeige("stehen", 1.0);
    }

    fn beschaeftigen(&mut self, delta: f32) {
        self.zeit += delta;
        if self.tun.len() > 1 {
            self.straff = if self.zeit > self.bis - 0.45 { 0.85 } else { 0.0 };
        }
        if self.zeit < 0.0 {
            return;
        }
        if self.zeit > self.bis {
            self.zeit = 0.0;
            self.bis = zufall(self.wechsel_min, self.wechsel_max);
            self.nummer = (self.nummer + 1) % self.tun.len();
        }
        self.zeige_tun(self.nummer);
    }

    fn gehen(&mut self, delta: f32) {
        let im_takt = self.takt > 0.0;
        if im_takt {
            self.zeit = 0.0;
        }
        if self.zeit < 0.0 {
            self.zeit += delta;
            self.zeige_tun(0);
            // Der Zug am Faden kommt kurz vor dem ersten Schritt.
            self.straff = if self.zeit > -0.45 { 0.9 } else { 0.0 };
            return;
        }
        self.straff = 0.0;
        let links = self.richtung < 0.0;
        self.koerper.set_flip_h(links);
        if im_takt {
            self.zeige("laufen", 0.0);
            self.koerper.set_frame(taktbild());
        } else {
            self.zeige("laufen", self.tempo / 32.0);
        }
        self.vor(self.richtung * if im_takt { TAKT_TEMPO } else { self.tempo } * delta);
        let x = self.base().get_global_position().x;
        let am_ende = if links { x <= self.weg_von.min(self.weg_bis) } else { x >= self.weg_von.max(self.weg_bis) };
        if am_ende {
            self.richtung = -self.richtung;
            self.zeit = if im_takt { 0.0 } else { -(self.pause_am_ende * zufall(0.7, 1.4)).max(0.6) };
        }
    }

    /// Geht waagerecht ein Stück und bleibt dabei auf dem Boden.
    fn vor(&mut self, weite: f32) {
        let mut ort = self.base().get_global_position();
        ort.x += weite;
        if let Some(y) = hilfe::boden_unter(self.base().get_world_2d(), ort + Vector2::new(0.0, -14.0), 50.0) {
            ort.y = y;
        }
        self.base_mut().set_global_position(ort);
    }

    fn faden_setzen(&mut self) {
        let kopf = self.koerper.get_position() + self.koerper.bind().kopf();
        self.faden.set_position(kopf);
    }
}

/// Bild des Gehzyklus, das jetzt für alle gilt.
pub fn taktbild() -> i32 {
    let uhr = Engine::singleton();
    let sekunden = uhr.get_physics_frames() as f64 / uhr.get_physics_ticks_per_second() as f64;
    (sekunden * TAKT_BILDER) as i64 as i32 % 8
}
