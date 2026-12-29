//! Das Spiel im Spielkasten. Ein Blechmann läuft auf einer Rolle nach Hause: springen, ducken, drei Runden. Zwei Hebel
//! und drei Lämpchen zeigen alles, was man wissen muss.
//!
//! Der Kasten in der Stadt spielt `von_allein`. Drückt man richtig, tut der Blechmann genau das. Drückt man nicht,
//! tut er es trotzdem, und drückt man falsch, passiert nichts. Verlieren kann man so nicht (Frankfurt 1969: Black
//! greift nur ein, wenn Jones es nicht von selbst tut).

use std::collections::HashMap;

use godot::classes::{AudioStreamPlayer, INode2D, Input, Node2D, Texture2D};
use godot::prelude::*;

use crate::hilfe::{hin_zu, lerp, wurf};
use crate::spiel::bild::raste;
use crate::spiel::klang;

/// Das Fenster in der Front, siehe werkzeuge/kasten.py.
const FENSTER: Rect2 = Rect2::new(Vector2::new(84.0, 40.0), Vector2::new(312.0, 144.0));
const BODEN: f32 = 158.0;
/// Hier läuft er, die Straße kommt ihm entgegen.
const MANN: f32 = 160.0;
const SPRUNG: f32 = 205.0;
const SCHWER: f32 = 600.0;
/// Tempo, Zahl der Hindernisse und Farbe des Himmels je Runde.
const RUNDEN: [(f32, usize, Color); 3] = [
    (82.0, 13, Color::from_rgb(0.79, 0.86, 0.84)),
    (96.0, 17, Color::from_rgb(0.91, 0.78, 0.47)),
    (110.0, 21, Color::from_rgb(0.15, 0.22, 0.33)),
];
/// So lange muss man zur Seite drücken, um wegzugehen.
const WEGGEHEN: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Art {
    Loch,
    Fass,
    Hund,
    Schild,
    Muenze,
}

struct Ding {
    art: Art,
    /// Auf der Straße, von ihrem Anfang aus.
    x: f32,
    hoch: f32,
    weg: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Lage {
    #[default]
    Laeuft,
    /// Umgekippt, der Motor läuft aus.
    Liegt,
    /// Vor der Haustür.
    Daheim,
    /// Nach der letzten Runde beugt er sich über einen kleinen Kasten.
    Schaut,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Kastenspiel {
    #[var]
    pub von_allein: bool,
    #[var]
    pub runde: i32,
    #[var]
    pub muenzen: i32,
    #[var]
    #[init(val = 3)]
    pub lampen: i32,
    lage: Lage,
    seit: f32,
    zeit: f32,
    /// So weit ist die Straße schon gelaufen.
    weit: f32,
    laenge: f32,
    tempo: f32,
    hoch: f32,
    v: f32,
    #[var]
    pub geduckt: bool,
    /// Solange stolpert er und kann nicht noch einmal anstoßen.
    stolpert: f32,
    seite: f32,
    /// Wo die Hebel gerade stehen, -1 bis 1.
    hebel: [f32; 2],
    zieht: [f32; 2],
    dinge: Vec<Ding>,
    #[init(val = 0.0)]
    auf: f32,
    #[init(val = OnReady::from_base_fn(|_| bilder()))]
    bilder: OnReady<HashMap<&'static str, Gd<Texture2D>>>,
    musik: Option<Gd<AudioStreamPlayer>>,

    base: Base<Node2D>,
}

fn bilder() -> HashMap<&'static str, Gd<Texture2D>> {
    let namen = [
        "front",
        "hebel",
        "mann",
        "fass",
        "blechhund",
        "schild",
        "muenze",
        "haus",
        "klein",
        "kulisse_fern",
        "kulisse_nah",
        "strasse",
        "ziffern",
    ];
    namen.into_iter().map(|n| (n, load(&format!("res://assets/grafik/kasten/{n}.png")))).collect()
}

#[godot_api]
impl INode2D for Kastenspiel {
    fn ready(&mut self) {
        let mut musik = AudioStreamPlayer::new_alloc();
        musik.set_bus("Effekte");
        musik.set_volume_db(-15.0);
        if let Some(stueck) = klang::hole("kasten_schleife") {
            musik.set_stream(&stueck);
        }
        self.base_mut().add_child(&musik);
        musik.play();
        self.musik = Some(musik);
        self.anfangen(0);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        self.auf = hin_zu(self.auf, 1.0, 3.0 * delta);
        for i in 0..2 {
            self.zieht[i] -= delta;
            let ziel = if self.zieht[i] > 0.0 { 1.0 } else { 0.0 };
            self.hebel[i] = hin_zu(self.hebel[i], ziel, 12.0 * delta);
        }
        self.gehen_wollen(delta);
        match self.lage {
            Lage::Laeuft => self.laufen(delta),
            Lage::Liegt => {
                self.tempo = hin_zu(self.tempo, 0.0, 130.0 * delta);
                self.weit += self.tempo * delta;
                if self.seit > 1.3 && (gedrueckt() || self.von_allein) {
                    self.anfangen(self.runde);
                }
            }
            Lage::Daheim => {
                if self.seit > 2.4 {
                    self.anfangen(self.runde + 1);
                }
            }
            Lage::Schaut => {
                if self.seit > 3.5 && gedrueckt() {
                    self.anfangen(0);
                }
            }
        }
        if let Some(musik) = &mut self.musik {
            // Mit der Straße wird auch die Musik langsamer.
            let soll = if self.lage == Lage::Liegt { (self.tempo / 80.0).max(0.02) } else { 1.0 };
            let hoehe = lerp(musik.get_pitch_scale(), soll, 1.0 - (-6.0 * delta).exp());
            musik.set_pitch_scale(hoehe.max(0.02));
            musik.set_stream_paused(hoehe < 0.05);
        }
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let a = self.auf;
        self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, a));
        let dunkel = Color::from_rgb(0.02, 0.025, 0.03);
        self.base_mut().draw_rect(Rect2::from_components(0.0, 0.0, 480.0, 270.0), dunkel);
        self.fenster();
        for x in [0.0, 432.0] {
            self.base_mut().draw_rect(Rect2::from_components(x, 0.0, 48.0, 270.0), dunkel);
        }
        self.stueck("front", 1, 0, Vector2::ZERO, Color::WHITE);
        self.davor();
    }
}

/// Springen oder nach oben, beides geht.
fn gedrueckt() -> bool {
    let input = Input::singleton();
    input.is_action_just_pressed("springen") || input.is_action_just_pressed("hochziehen")
}

#[godot_api]
impl Kastenspiel {
    #[signal]
    pub fn verlassen();
    #[signal]
    pub fn gewonnen();

    /// Für die Prüfungen: läuft, liegt, ist daheim oder schaut.
    #[func]
    fn was(&self) -> GString {
        GString::from(&format!("{:?}", self.lage))
    }

    /// Für die Prüfungen: x ist 0 zum Springen und 1 zum Ducken, y die Sekunden bis dahin.
    #[func]
    fn gleich(&self) -> Vector2 {
        let (art, noch) = self.naechstes().unwrap_or((Art::Loch, 99.0));
        Vector2::new((art == Art::Schild) as i32 as f32, noch)
    }

    fn anfangen(&mut self, runde: i32) {
        if self.lampen == 0 || runde == 0 {
            self.lampen = 3;
        }
        if runde == 0 && self.lage == Lage::Schaut {
            self.muenzen = 0;
        }
        self.runde = runde.clamp(0, 2);
        self.wechsle(Lage::Laeuft);
        self.weit = 0.0;
        (self.hoch, self.v, self.stolpert) = (0.0, 0.0, 0.0);
        self.tempo = RUNDEN[self.runde as usize].0;
        self.strecke_bauen();
    }

    fn wechsle(&mut self, lage: Lage) {
        self.lage = lage;
        self.seit = 0.0;
    }

    /// Zwischen zwei Hindernissen ist immer Zeit für einen ganzen Sprung und einen Atemzug.
    fn strecke_bauen(&mut self) {
        let (tempo, anzahl, _) = RUNDEN[self.runde as usize];
        self.dinge.clear();
        let mut x = 330.0;
        let mut zuletzt = Art::Muenze;
        for _ in 0..anzahl {
            let mut art = self.irgendein();
            if art == zuletzt {
                art = self.irgendein();
            }
            zuletzt = art;
            self.dinge.push(Ding { art, x, hoch: 0.0, weg: false });
            let drueber = if art == Art::Schild { [6.0; 3] } else { [34.0, 42.0, 34.0] };
            for (i, hoch) in drueber.into_iter().enumerate() {
                let x = x + (i as f32 - 1.0) * 17.0;
                self.dinge.push(Ding { art: Art::Muenze, x, hoch, weg: false });
            }
            x += tempo * lerp(1.35, 2.1, wurf());
        }
        self.laenge = x + 60.0;
    }

    fn irgendein(&self) -> Art {
        let zur_wahl: &[Art] = match self.runde {
            0 => &[Art::Loch, Art::Fass],
            1 => &[Art::Loch, Art::Fass, Art::Schild],
            _ => &[Art::Loch, Art::Fass, Art::Schild, Art::Hund],
        };
        zur_wahl[((wurf() * zur_wahl.len() as f32) as usize).min(zur_wahl.len() - 1)]
    }

    fn gehen_wollen(&mut self, delta: f32) {
        let quer = Input::singleton().get_axis("links", "rechts");
        self.seite = if quer.abs() > 0.5 { self.seite + delta } else { 0.0 };
        if self.seite > WEGGEHEN {
            self.seite = f32::NEG_INFINITY;
            self.signals().verlassen().emit();
        }
    }

    fn laufen(&mut self, delta: f32) {
        self.stolpert = (self.stolpert - delta).max(0.0);
        let langsam = if self.stolpert > 0.6 { 0.35 } else { 1.0 };
        self.weit += self.tempo * langsam * delta;
        for d in &mut self.dinge {
            // Fässer und Hunde kommen ihm entgegen, sobald sie im Bild sind.
            if d.x - self.weit < 260.0 {
                d.x -= match d.art {
                    Art::Fass => 26.0,
                    Art::Hund => 40.0,
                    _ => 0.0,
                } * delta;
            }
        }
        self.steuern();
        if self.hoch > 0.0 || self.v > 0.0 {
            self.v -= SCHWER * delta;
            self.hoch = (self.hoch + self.v * delta).max(0.0);
            if self.hoch == 0.0 {
                self.v = 0.0;
                klang::spiele("schritt_stein", -20.0, 1.7, 0.1);
            }
        }
        self.anstossen();
        if self.weit >= self.laenge {
            self.ankommen();
        }
    }

    /// Das nächste Hindernis: was es ist und in wie vielen Sekunden er dran ist.
    fn naechstes(&self) -> Option<(Art, f32)> {
        self.dinge
            .iter()
            .filter(|d| d.art != Art::Muenze && d.x - self.weit > -22.0)
            .map(|d| {
                let entgegen = match d.art {
                    Art::Fass => 26.0,
                    Art::Hund => 40.0,
                    _ => 0.0,
                };
                (d.art, (d.x - self.weit - breite(d.art) - 5.0) / (self.tempo + entgegen))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn steuern(&mut self) {
        let mut springt = gedrueckt();
        let mut duckt = Input::singleton().is_action_pressed("ducken");
        if self.von_allein
            && let Some((art, noch)) = self.naechstes()
        {
            if art == Art::Schild {
                springt &= noch > 0.75;
                duckt |= noch < 0.12;
            } else {
                // Wer zu früh drückt, wird überhört. Wer gar nicht drückt, springt trotzdem.
                springt &= noch < 0.2 || noch > 0.9;
                springt |= noch < 0.1;
                duckt &= noch > 0.3;
            }
        }
        let am_boden = self.hoch == 0.0;
        if springt && am_boden {
            self.v = SPRUNG;
            self.zieht[0] = 0.16;
            klang::spiele("speiche", -16.0, 1.2, 0.03);
        }
        if duckt && !self.geduckt {
            klang::spiele("speiche", -18.0, 0.9, 0.03);
        }
        self.geduckt = duckt && am_boden && self.v <= 0.0;
        if duckt {
            self.zieht[1] = 0.05;
            // In der Luft geht es damit schneller nach unten.
            if !am_boden {
                self.v = self.v.min(-160.0);
            }
        }
    }

    fn anstossen(&mut self) {
        let (weit, hoch) = (self.weit, self.hoch);
        let kopf = if self.geduckt { 23.0 } else { 34.0 };
        let mut getroffen = false;
        let mut geklingelt = false;
        for d in &mut self.dinge {
            let neben = (d.x - weit).abs();
            if d.weg || neben > breite(d.art) + 5.0 {
                continue;
            }
            match d.art {
                Art::Muenze => {
                    if hoch < d.hoch + 11.0 && hoch + kopf > d.hoch {
                        d.weg = true;
                        geklingelt = true;
                        self.muenzen += 1;
                    }
                }
                Art::Schild => getroffen |= hoch + kopf > 26.0,
                // Am Rand des Lochs findet der Fuß noch Halt.
                Art::Loch => getroffen |= hoch <= 0.0 && neben < breite(d.art) - 3.0,
                Art::Fass | Art::Hund => getroffen |= hoch < 11.0,
            }
        }
        if geklingelt {
            klang::spiele("gloeckchen", -21.0, 1.5 + 0.1 * (self.muenzen % 5) as f32, 0.0);
        }
        if getroffen && self.stolpert == 0.0 && !self.von_allein {
            self.lampen -= 1;
            self.stolpert = 1.5;
            klang::spiele("blech", -12.0, 1.1, 0.06);
            if self.lampen <= 0 {
                self.wechsle(Lage::Liegt);
                klang::spiele("aufprall_blech", -16.0, 1.3, 0.0);
            }
        }
    }

    fn ankommen(&mut self) {
        self.geduckt = false;
        (self.hoch, self.v) = (0.0, 0.0);
        if self.runde < 2 {
            self.wechsle(Lage::Daheim);
            klang::spiele("tuer_auf", -14.0, 1.4, 0.0);
            klang::spiele("klingel", -18.0, 1.2, 0.0);
        } else {
            self.wechsle(Lage::Schaut);
            klang::spiele("klingel", -16.0, 1.0, 0.0);
            self.signals().gewonnen().emit();
        }
    }

    // ------------------------------------------------------------ Zeichnen

    /// Ein Bild aus einem Streifen, `ort` ist die linke obere Ecke. Was über das Fenster ragt, deckt die Front zu.
    fn stueck(&mut self, name: &str, bilder: i32, bild: i32, ort: Vector2, farbe: Color) {
        let textur = self.bilder[name].clone();
        let groesse = textur.get_size();
        let b = groesse.x / bilder as f32;
        let teil = Rect2::from_components(b * bild as f32, 0.0, b, groesse.y);
        let ziel = Rect2::new(raste(ort), teil.size);
        self.base_mut().draw_texture_rect_region_ex(&textur, ziel, teil).modulate(farbe).done();
    }

    fn fenster(&mut self) {
        let (_, _, himmel) = RUNDEN[self.runde as usize];
        self.base_mut().draw_rect(FENSTER, himmel);
        let ton =
            [Color::WHITE, Color::from_rgb(0.98, 0.84, 0.66), Color::from_rgb(0.42, 0.5, 0.66)][self.runde as usize];
        for (name, teil, y) in [("kulisse_fern", 0.18, 38.0), ("kulisse_nah", 0.45, 48.0)] {
            let mut x = FENSTER.position.x - (self.weit * teil) % 400.0;
            while x < FENSTER.end().x {
                self.stueck(name, 1, 0, Vector2::new(x, y), ton);
                x += 400.0;
            }
        }
        let mut x = FENSTER.position.x - self.weit % 48.0;
        while x < FENSTER.end().x {
            self.stueck("strasse", 1, 0, Vector2::new(x, BODEN), ton);
            x += 48.0;
        }
        // Am Ende der Runde steht das Haus, in der letzten davor noch etwas anderes.
        let ende = MANN + self.laenge - self.weit;
        let licht = (self.lage == Lage::Daheim) as i32;
        self.stueck("haus", 2, licht, Vector2::new(ende + 4.0, BODEN - 90.0), ton);
        if self.runde == 2 {
            self.stueck("klein", 1, 0, Vector2::new(ende + 9.0, BODEN - 28.0), Color::WHITE);
        }
        let dinge: Vec<_> = self.dinge.iter().filter(|d| !d.weg).map(|d| (d.art, d.x, d.hoch)).collect();
        for (art, x, hoch) in dinge {
            let x = MANN + x - self.weit;
            if !(FENSTER.position.x - 30.0..FENSTER.end().x + 30.0).contains(&x) {
                continue;
            }
            self.zeichne_ding(art, x, hoch, ton);
        }
        self.zeichne_mann();
        // Die Scheibe spiegelt ein wenig.
        let glanz = Color::from_rgba(1.0, 1.0, 1.0, 0.05);
        for (x, b) in [(120.0, 26.0), (156.0, 8.0)] {
            let ecken = [(x + 60.0, 40.0), (x + 60.0 + b, 40.0), (x + b - 20.0, 184.0), (x - 20.0, 184.0)];
            let ecken: PackedVector2Array = ecken.into_iter().map(|(x, y)| Vector2::new(x, y)).collect();
            self.base_mut().draw_colored_polygon(&ecken, glanz);
        }
    }

    fn zeichne_ding(&mut self, art: Art, x: f32, hoch: f32, ton: Color) {
        let bild = |schnell: f32| (self.zeit * schnell) as i32 % 4;
        match art {
            Art::Loch => {
                let b = breite(art);
                let loch = Rect2::new(raste(Vector2::new(x - b, BODEN)), Vector2::new(2.0 * b, 26.0));
                self.base_mut().draw_rect(loch, Color::from_rgb(0.05, 0.07, 0.08));
                let kante = Rect2::new(loch.position, Vector2::new(2.0 * b, 2.0));
                self.base_mut().draw_rect(kante, Color::from_rgb(0.02, 0.03, 0.04));
            }
            // Das Fass rollt ihm entgegen, also gegen den Uhrzeigersinn.
            Art::Fass => self.stueck("fass", 4, 3 - bild(10.0), Vector2::new(x - 10.0, BODEN - 19.0), ton),
            Art::Hund => self.stueck("blechhund", 4, bild(12.0), Vector2::new(x - 15.0, BODEN - 19.0), ton),
            Art::Schild => {
                self.stueck("schild", 1, 0, Vector2::new(x - 15.0, BODEN - 26.0 - 77.0), Color::WHITE);
                for dx in [-10.0, 9.0] {
                    let kette = Rect2::new(raste(Vector2::new(x + dx, 40.0)), Vector2::new(1.0, 15.0));
                    self.base_mut().draw_rect(kette, Color::from_rgb(0.35, 0.42, 0.44));
                }
            }
            Art::Muenze => {
                self.stueck("muenze", 4, bild(8.0), Vector2::new(x - 6.0, BODEN - hoch - 14.0), Color::WHITE)
            }
        }
    }

    fn zeichne_mann(&mut self) {
        let bild = match self.lage {
            Lage::Liegt => 12,
            Lage::Daheim => 10,
            Lage::Schaut => 11,
            Lage::Laeuft if self.hoch > 0.0 => 8,
            Lage::Laeuft if self.geduckt => 9,
            Lage::Laeuft => (self.weit / 5.6) as i32 % 8,
        };
        if self.lage == Lage::Daheim && self.seit > 0.9 {
            return;
        }
        // Nach einem Stoß flackert er kurz.
        if self.stolpert > 0.0 && self.lage == Lage::Laeuft && (self.stolpert * 14.0) as i32 % 2 == 1 {
            return;
        }
        let fuss = BODEN + 1.0 - self.hoch;
        let stab = Rect2::new(raste(Vector2::new(MANN - 0.5, fuss - 14.0)), Vector2::new(1.0, self.hoch + 27.0));
        self.base_mut().draw_rect(stab, Color::from_rgb(0.62, 0.68, 0.66));
        self.stueck("mann", 13, bild, Vector2::new(MANN - 14.5, fuss - 36.0), Color::WHITE);
    }

    /// Was vorn am Kasten sitzt: Hebel, Zählwerk, Lämpchen und oben das Zeichen, das mitwandert.
    fn davor(&mut self) {
        for (i, x) in [126.0, 354.0].into_iter().enumerate() {
            // Links geht es hoch, rechts runter.
            let weg = self.hebel[i] * if i == 0 { -1.0 } else { 1.0 };
            let bild = if weg < -0.5 {
                0
            } else if weg > 0.5 {
                2
            } else {
                1
            };
            self.stueck("hebel", 3, bild, Vector2::new(x - 10.0, 202.0), Color::WHITE);
        }
        let mut rest = self.muenzen;
        for stelle in (0..4).rev() {
            self.stueck("ziffern", 10, rest % 10, Vector2::new(205.0 + stelle as f32 * 18.0, 208.0), Color::WHITE);
            rest /= 10;
        }
        for i in 0..3 {
            let blinkt = self.lage == Lage::Schaut && (self.zeit * 5.0 + i as f32) as i32 % 3 != 0;
            let an = if self.lage == Lage::Schaut { !blinkt } else { i < self.lampen };
            let ort = Vector2::new(226.0 + i as f32 * 14.0, 196.0);
            let (rand, licht) = (Color::from_rgb(0.32, 0.26, 0.12), if an { "#ffe9a0" } else { "#39453f" });
            self.base_mut().draw_circle(ort, 4.0, rand);
            self.base_mut().draw_circle(ort, 3.0, Color::from_html(licht).unwrap_or(Color::WHITE));
        }
        let anteil = ((self.runde as f32 + (self.weit / self.laenge).min(1.0)) / 3.0).min(1.0);
        let ort = raste(Vector2::new(lerp(118.0, 356.0, anteil), 17.0));
        self.base_mut().draw_rect(Rect2::new(ort, Vector2::new(6.0, 8.0)), Color::from_rgb(0.9, 0.78, 0.45));
        self.base_mut().draw_rect(Rect2::new(ort, Vector2::new(6.0, 2.0)), Color::from_rgb(0.18, 0.49, 0.52));
    }
}

/// Halbe Breite dessen, woran er stößt.
fn breite(art: Art) -> f32 {
    match art {
        Art::Loch => 14.0,
        Art::Fass => 8.0,
        Art::Hund => 12.0,
        Art::Schild => 13.0,
        Art::Muenze => 5.0,
    }
}
