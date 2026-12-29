//! Spielt Töne nach Dateinamen aus assets/sounds/.
//! Zum Austauschen legst du eine Datei mit gleichem Namen hin (.ogg, .wav oder .mp3).
//! Dateien, die auf "_schleife" enden, laufen endlos. Gibt es zu "stein" auch "stein_2" und "stein_3", kommt jedes
//! Mal eine andere Fassung.
//!
//! Vier Wege führen nach draußen: Effekte (mit Hall, je nach Raum), Umgebung (hinter Wänden dumpf), Musik und Bauch.
//! Die Musik gehört zum Ort. Sie läuft einmal durch, dann ist lange Ruhe, und wenn etwas nah ist, schweigt sie.

use std::collections::HashMap;

use godot::classes::audio_stream_wav::LoopMode;
use godot::classes::node::ProcessMode;
use godot::classes::{
    AudioEffectLowPassFilter, AudioEffectReverb, AudioServer, AudioStream, AudioStreamMp3, AudioStreamOggVorbis,
    AudioStreamPlayer, AudioStreamPlayer2D, AudioStreamWav, INode, Node, Os, Tween,
};
use godot::global::linear_to_db;
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

use crate::hilfe::{gibt_es, hin_zu, lerp, zufall, zufallszahl};

const ORDNER: &str = "res://assets/sounds/";
const ENDUNGEN: [&str; 3] = [".ogg", ".wav", ".mp3"];
const STIMMEN: usize = 12;
/// So lange ist es zwischen zwei Stücken still, mindestens und höchstens.
const RUHE: (f32, f32) = (38.0, 80.0);

/// Wo man gerade ist. Danach richten sich der Hall und wie viel von draußen hereinkommt.
#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Raum {
    #[default]
    Draussen,
    Strasse,
    Wald,
    Innen,
    Keller,
    Leere,
    Rohbau,
}

/// Hall, Größe, wie schnell das Helle verklingt, was von draußen noch durchkommt (Hz) und wie laut (dB).
type Klang = [f32; 5];

impl Raum {
    fn klang(self) -> Klang {
        match self {
            Raum::Draussen => [0.05, 0.25, 0.75, 20000.0, 0.0],
            Raum::Strasse => [0.10, 0.5, 0.6, 20000.0, 0.0],
            Raum::Wald => [0.08, 0.6, 0.85, 20000.0, 0.0],
            Raum::Innen => [0.16, 0.35, 0.55, 1500.0, -4.0],
            Raum::Keller => [0.30, 0.7, 0.35, 480.0, -8.0],
            Raum::Leere => [0.34, 0.95, 0.3, 20000.0, 0.0],
            Raum::Rohbau => [0.2, 0.75, 0.4, 20000.0, 0.0],
        }
    }
}

/// Autoload "Klang".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KlangKnoten {
    /// Alle Fassungen eines Tons.
    speicher: HashMap<String, Vec<Gd<AudioStream>>>,
    /// Welche Fassung zuletzt dran war.
    zuletzt: HashMap<String, usize>,
    stimmen: Vec<Gd<AudioStreamPlayer>>,
    naechste: usize,
    /// Diese Stimmen stehen irgendwo in der Welt und kommen von links oder rechts.
    orte: Vec<Gd<AudioStreamPlayer2D>>,
    naechster_ort: usize,
    umgebung: Vec<Gd<AudioStreamPlayer>>,
    umgebung_aktiv: usize,
    umgebung_name: String,
    blenden: [Option<Gd<Tween>>; 2],
    /// Der tiefe Ton, wenn etwas nah ist.
    spannung: Option<Gd<AudioStreamPlayer>>,
    /// Die dünnen Saiten darüber, erst wenn es ernst wird.
    gefahr: Option<Gd<AudioStreamPlayer>>,
    bang: f32,
    /// Im Traum ist alles, was draußen klingt, weit weg.
    fern: f32,

    musik: Option<Gd<AudioStreamPlayer>>,
    /// Welches Stück hierher gehört, und welches gerade läuft.
    musik_soll: String,
    musik_ist: String,
    musik_db: f32,
    /// 0 bis 1, wie weit sie eingeblendet ist.
    musik_an: f32,
    /// So lange dauert es noch, bis sie anfängt.
    musik_warte: f32,
    /// So lange hält sie den Mund, egal was ist.
    musik_weg: f32,
    /// Danach ist sie sofort wieder ganz da.
    musik_sofort: bool,

    #[init(val = Raum::Draussen.klang())]
    raum: Klang,
    raum_ziel: Raum,
    raum_steht: bool,
    /// Er ist mit dem Kopf unter Wasser, und wie sehr man das schon hört.
    unter: bool,
    nass: f32,
    /// Ab still() fängt kein Ton mehr an.
    aus: bool,

    base: Base<Node>,
}

#[godot_api]
impl INode for KlangKnoten {
    fn ready(&mut self) {
        self.base_mut().set_process_mode(ProcessMode::ALWAYS);
        self.stimmen = (0..STIMMEN).map(|_| self.spieler("Effekte")).collect();
        self.umgebung = (0..2).map(|_| self.spieler("Umgebung")).collect();
        self.spannung = Some(self.spieler("Bauch"));
        self.gefahr = Some(self.spieler("Bauch"));
        self.musik = Some(self.spieler("Musik"));
        for _ in 0..STIMMEN {
            let mut s = AudioStreamPlayer2D::new_alloc();
            s.set_bus("Effekte");
            // Wie laut es ist, rechnet spiele_bei aus. Hier zählt nur die Seite.
            s.set_attenuation(0.0);
            s.set_max_distance(9000.0);
            self.base_mut().add_child(&s);
            self.orte.push(s);
        }
    }

    fn process(&mut self, delta: f64) {
        if self.aus {
            return;
        }
        let delta = (delta as f32).min(0.1);
        self.raum_angleichen(delta);
        self.unter_wasser(delta);
        self.musizieren(delta);
    }
}

#[godot_api]
impl KlangKnoten {
    /// Nach still(): Jetzt ist wirklich alles losgelassen.
    #[signal]
    pub fn verstummt();

    fn spieler(&mut self, bus: &str) -> Gd<AudioStreamPlayer> {
        let mut s = AudioStreamPlayer::new_alloc();
        s.set_bus(bus);
        self.base_mut().add_child(&s);
        s
    }

    /// Eine Fassung davon, und nie zweimal hintereinander dieselbe.
    fn hole(&mut self, name: &str) -> Option<Gd<AudioStream>> {
        if self.aus {
            return None;
        }
        if !self.speicher.contains_key(name) {
            let mut alle: Vec<_> = lade(name).into_iter().collect();
            while !alle.is_empty()
                && !name.ends_with("_schleife")
                && let Some(weitere) = lade(&format!("{name}_{}", alle.len() + 1))
            {
                alle.push(weitere);
            }
            if alle.is_empty() {
                godot_warn!("Ton fehlt: {name}");
            }
            self.speicher.insert(name.to_string(), alle);
        }
        let alle = self.speicher.get(name)?;
        if alle.len() < 2 {
            return alle.first().cloned();
        }
        let vorher = self.zuletzt.get(name).copied().unwrap_or(0);
        let nun = (vorher + 1 + zufallszahl(alle.len() - 1)) % alle.len();
        self.zuletzt.insert(name.to_string(), nun);
        Some(alle[nun].clone())
    }

    /// Einmaliger Ton. streuung verändert die Tonhöhe leicht, damit Schritte nicht gleich klingen.
    fn spiele(&mut self, name: &str, lautstaerke_db: f32, hoehe: f32, streuung: f32) {
        let Some(ton) = self.hole(name) else {
            return;
        };
        let s = &mut self.stimmen[self.naechste];
        self.naechste = (self.naechste + 1) % STIMMEN;
        s.set_stream(&ton);
        s.set_volume_db(lautstaerke_db);
        s.set_pitch_scale((hoehe * (1.0 + zufall(-streuung, streuung))).max(0.05));
        s.play();
    }

    fn spiele_dort(&mut self, name: &str, ort: Vector2, lautstaerke_db: f32, streuung: f32) {
        if self.fern > 0.5 {
            return;
        }
        let Some(ton) = self.hole(name) else {
            return;
        };
        let s = &mut self.orte[self.naechster_ort];
        self.naechster_ort = (self.naechster_ort + 1) % STIMMEN;
        s.set_global_position(ort);
        s.set_stream(&ton);
        s.set_volume_db(lautstaerke_db);
        s.set_pitch_scale((1.0 + zufall(-streuung, streuung)).max(0.05));
        s.play();
    }

    // ------------------------------------------------------------ Raum

    fn raum(&mut self, wo: Raum, sofort: bool) {
        self.raum_steht = self.raum_steht && self.raum_ziel == wo && !sofort;
        self.raum_ziel = wo;
        if sofort {
            self.raum = wo.klang();
        }
    }

    /// Unter Wasser ist alles dumpf.
    fn unter_wasser(&mut self, delta: f32) {
        let ziel = self.unter as i32 as f32;
        if self.nass == ziel {
            return;
        }
        self.nass += (ziel - self.nass).clamp(-delta * 5.0, delta * 5.0);
        let mut server = AudioServer::singleton();
        let an = self.nass > 0.0;
        server.set_bus_effect_enabled(0, 0, an);
        if let Some(mut f) = server.get_bus_effect(0, 0).and_then(|e| e.try_cast::<AudioEffectLowPassFilter>().ok()) {
            f.set_cutoff(lerp(9000.0_f32.ln(), 620.0_f32.ln(), self.nass).exp());
        }
    }

    /// Geht in einer guten halben Sekunde in den neuen Raum über. Und je näher etwas ist, desto stiller wird alles andere.
    fn raum_angleichen(&mut self, delta: f32) {
        let mut server = AudioServer::singleton();
        let umgebung = server.get_bus_index("Umgebung");
        let stiller = 11.0 * self.bang.powf(1.4);
        server.set_bus_volume_db(umgebung, self.raum[4] - stiller - 50.0 * self.fern);
        if self.raum_steht {
            return;
        }
        let ziel = self.raum_ziel.klang();
        let mut steht = true;
        for (i, (ist, soll)) in self.raum.iter_mut().zip(ziel).enumerate() {
            let genau = if i == 3 { 20.0 } else { 0.004 };
            if (*ist - soll).abs() < genau {
                *ist = soll;
            } else {
                *ist = lerp(*ist, soll, (delta * 4.0).min(1.0));
                steht = false;
            }
        }
        self.raum_steht = steht;
        let [nass, gross, dumpf, durch, _] = self.raum;
        let effekte = server.get_bus_index("Effekte");
        if let Some(mut hall) = server.get_bus_effect(effekte, 0).and_then(|e| e.try_cast::<AudioEffectReverb>().ok()) {
            hall.set_wet(nass);
            hall.set_room_size(gross);
            hall.set_damping(dumpf);
        }
        if let Some(mut wand) =
            server.get_bus_effect(umgebung, 0).and_then(|e| e.try_cast::<AudioEffectLowPassFilter>().ok())
        {
            wand.set_cutoff(durch);
        }
    }

    // ------------------------------------------------------------ Musik

    /// Dieses Stück gehört ab jetzt hierher. Leer heißt, hier gehört keins hin.
    fn musik(&mut self, name: &str, lautstaerke_db: f32, erst_nach: f32) {
        self.musik_db = lautstaerke_db;
        if self.musik_soll != name {
            self.musik_soll = name.to_string();
            self.musik_warte = erst_nach;
        }
    }

    fn musizieren(&mut self, delta: f32) {
        let Some(mut s) = self.musik.clone() else {
            return;
        };
        self.musik_weg = (self.musik_weg - delta).max(0.0);
        let richtig = self.musik_ist == self.musik_soll;
        let darf = richtig && self.musik_weg <= 0.0 && self.bang < 0.22;
        if self.musik_ist.is_empty() {
            if self.musik_soll.is_empty() {
                return;
            }
            self.musik_warte -= delta;
            if self.musik_warte > 0.0 || self.musik_weg > 0.0 || self.bang > 0.05 {
                return;
            }
            let name = self.musik_soll.clone();
            let Some(ton) = self.hole(&name) else {
                self.musik_soll.clear();
                return;
            };
            self.musik_ist = name;
            self.musik_an = 1.0;
            s.set_stream(&ton);
            s.set_volume_db(self.musik_db);
            s.set_stream_paused(false);
            s.play();
            return;
        }
        self.musik_an = hin_zu(self.musik_an, if darf { 1.0 } else { 0.0 }, delta / if darf { 7.0 } else { 3.0 });
        if darf && self.musik_sofort {
            self.musik_an = 1.0;
            self.musik_sofort = false;
        }
        let stumm = self.musik_an <= 0.0;
        let zu_ende = !stumm && !s.get_stream_paused() && !s.is_playing();
        if zu_ende || (stumm && !richtig) {
            s.stop();
            s.set_stream(Gd::null_arg());
            self.musik_ist.clear();
            if zu_ende {
                self.musik_warte = zufall(RUHE.0, RUHE.1);
            }
            return;
        }
        s.set_stream_paused(stumm);
        s.set_volume_db(self.musik_db + linear_to_db(self.musik_an.max(0.001) as f64) as f32);
    }

    /// Welches Stück gerade zu hören ist, leer bei Stille.
    #[func]
    fn musik_laeuft(&self) -> GString {
        if self.musik_an > 0.0 { GString::from(&self.musik_ist) } else { GString::new() }
    }

    /// Blendet zur neuen Umgebung über. Leerer Name blendet nur aus.
    fn umgebung(&mut self, name: &str, dauer: f32, lautstaerke_db: f32) {
        if name == self.umgebung_name {
            self.blende(self.umgebung_aktiv, lautstaerke_db, dauer, false);
            return;
        }
        self.umgebung_name = name.to_string();
        self.blende(self.umgebung_aktiv, -60.0, dauer, true);
        self.umgebung_aktiv = 1 - self.umgebung_aktiv;
        if name.is_empty() {
            return;
        }
        let Some(ton) = self.hole(name) else {
            return;
        };
        let neu = &mut self.umgebung[self.umgebung_aktiv];
        neu.set_stream(&ton);
        neu.set_volume_db(-60.0);
        neu.play();
        self.blende(self.umgebung_aktiv, lautstaerke_db, dauer, false);
    }

    fn spannung(&mut self, wert: f32) {
        self.bang = wert.clamp(0.0, 1.0);
        let unten = self.spannung.clone();
        self.bauch(unten, "spannung_schleife", wert);
        let oben = self.gefahr.clone();
        self.bauch(oben, "gefahr_schleife", ((wert - 0.45) / 0.55).max(0.0));
    }

    fn bauch(&mut self, spieler: Option<Gd<AudioStreamPlayer>>, name: &str, wert: f32) {
        let ton = if wert > 0.01 { self.hole(name) } else { None };
        let Some(mut s) = spieler else {
            return;
        };
        match ton {
            Some(ton) => {
                if !s.is_playing() {
                    s.set_stream(&ton);
                    s.play();
                }
                s.set_volume_db(linear_to_db(wert.min(1.0) as f64) as f32 * 0.8 - 4.0);
            }
            None if s.is_playing() => s.stop(),
            None => {}
        }
    }

    fn blende(&mut self, nummer: usize, ziel_db: f32, dauer: f32, danach_aus: bool) {
        if let Some(mut alt) = self.blenden[nummer].take() {
            alt.kill();
        }
        let mut s = self.umgebung[nummer].clone();
        if dauer <= 0.0 {
            s.set_volume_db(ziel_db);
            if danach_aus {
                s.stop();
            }
            return;
        }
        let mut t = self.base_mut().create_tween();
        t.tween_property(&s, "volume_db", &ziel_db.to_variant(), dauer as f64);
        if danach_aus {
            t.tween_callback(&s.callable("stop"));
        }
        self.blenden[nummer] = Some(t);
    }

    /// Alles aus und Dateien loslassen, vor dem Beenden. Das Signal meldet, wann es so weit ist.
    #[func]
    pub fn still(&mut self) -> Signal {
        self.aus = true;
        for blende in &mut self.blenden {
            if let Some(mut t) = blende.take() {
                t.kill();
            }
        }
        let einzeln = self.spannung.iter_mut().chain(self.gefahr.iter_mut()).chain(self.musik.iter_mut());
        for s in self.stimmen.iter_mut().chain(self.umgebung.iter_mut()).chain(einzeln) {
            s.stop();
            s.set_stream(Gd::null_arg());
        }
        for s in &mut self.orte {
            s.stop();
            s.set_stream(Gd::null_arg());
        }
        self.musik_soll.clear();
        self.musik_ist.clear();
        self.umgebung_name.clear();
        self.speicher.clear();
        let mut baum = self.base().get_tree();
        baum.call_group("tonquelle", "still", &[]);
        let ich = self.to_gd();
        let fertig = Signal::from_object_signal(&ich, "verstummt");
        // Der Tonfaden braucht einen Moment, bis er alles losgelassen hat.
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            for _ in 0..8 {
                Os::singleton().delay_msec(15);
                if baum.signals().process_frame().to_fallible_future().await.is_err() {
                    return;
                }
            }
            ich.signals().verstummt().emit();
        });
        fertig
    }
}

fn lade(name: &str) -> Option<Gd<AudioStream>> {
    let pfad = ENDUNGEN.iter().map(|e| format!("{ORDNER}{name}{e}")).find(|p| gibt_es(p))?;
    let ton: Gd<AudioStream> = try_load(&pfad).ok()?;
    if name.ends_with("_schleife") {
        if let Ok(mut wav) = ton.clone().try_cast::<AudioStreamWav>() {
            wav.set_loop_mode(LoopMode::FORWARD);
            wav.set_loop_begin(0);
            let ende = wav.get_length() * wav.get_mix_rate() as f64;
            wav.set_loop_end(ende as i32);
        } else if let Ok(mut ogg) = ton.clone().try_cast::<AudioStreamOggVorbis>() {
            ogg.set_loop(true);
        } else if let Ok(mut mp3) = ton.clone().try_cast::<AudioStreamMp3>() {
            mp3.set_loop(true);
        }
    }
    Some(ton)
}

// ------------------------------------------------------------ Für alle anderen

pub fn klang() -> Gd<KlangKnoten> {
    get_autoload_by_name("Klang")
}

pub fn spiele(name: &str, lautstaerke_db: f32, hoehe: f32, streuung: f32) {
    klang().bind_mut().spiele(name, lautstaerke_db, hoehe, streuung);
}

/// Ton an einer Stelle der Welt: leiser, je weiter sie vom Bild weg ist, still ab reichweite, und er kommt von dort.
pub fn spiele_bei(ort: &Gd<Node2D>, name: &str, lautstaerke_db: f32, reichweite: f32, streuung: f32) {
    let Some(kamera) = ort.get_viewport().and_then(|v| v.get_camera_2d()) else {
        return;
    };
    let weg = (ort.get_global_position().x - kamera.get_global_position().x).abs() / reichweite;
    if weg < 1.0 {
        let wo = ort.get_global_position();
        klang().bind_mut().spiele_dort(name, wo, lautstaerke_db - 18.0 * weg * weg, streuung);
    }
}

pub fn umgebung(name: &str, dauer: f32, lautstaerke_db: f32) {
    klang().bind_mut().umgebung(name, dauer, lautstaerke_db);
}

/// Wie bedrohlich es gerade ist, 0 bis 1. Bei 0 ist nichts zu hören.
pub fn spannung(wert: f32) {
    klang().bind_mut().spannung(wert);
}

/// Dieses Stück gehört hierher. Es fängt erst nach einer Weile an.
pub fn musik(name: &str, lautstaerke_db: f32, erst_nach: f32) {
    klang().bind_mut().musik(name, lautstaerke_db, erst_nach);
}

/// So viele Sekunden lang ist keine Musik zu hören, danach geht sie weiter, wo sie war.
pub fn musik_schweigt(dauer: f32) {
    let mut klang = klang();
    let mut k = klang.bind_mut();
    k.musik_weg = k.musik_weg.max(dauer);
}

/// Mitten im Ton bleibt sie stehen und geht nach dauer Sekunden genau dort weiter.
pub fn musik_haelt_an(dauer: f32) {
    let mut klang = klang();
    let mut k = klang.bind_mut();
    k.musik_weg = k.musik_weg.max(dauer);
    k.musik_an = 0.0;
    k.musik_sofort = true;
}

/// Wo man jetzt ist.
pub fn unter_wasser(an: bool) {
    klang().bind_mut().unter = an;
}

pub fn raum(wo: Raum, sofort: bool) {
    klang().bind_mut().raum(wo, sofort);
}

/// Wie weit weg alles ist, was draußen klingt. 0 ist wach, 1 ist mitten im Traum.
pub fn entfernt(wert: f32) {
    klang().bind_mut().fern = wert;
}

pub fn hole(name: &str) -> Option<Gd<AudioStream>> {
    klang().bind_mut().hole(name)
}
