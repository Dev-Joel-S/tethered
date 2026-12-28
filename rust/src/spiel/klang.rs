//! Spielt Töne nach Dateinamen aus assets/sounds/.
//! Zum Austauschen legst du eine Datei mit gleichem Namen hin (.ogg, .wav oder .mp3).
//! Dateien, die auf "_schleife" enden, laufen endlos.

use std::collections::HashMap;

use godot::classes::audio_stream_wav::LoopMode;
use godot::classes::node::ProcessMode;
use godot::classes::{
    AudioStream, AudioStreamMp3, AudioStreamOggVorbis, AudioStreamPlayer, AudioStreamWav, INode, Node, Os, Tween,
};
use godot::global::linear_to_db;
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

use crate::hilfe::{gibt_es, zufall};

const ORDNER: &str = "res://assets/sounds/";
const ENDUNGEN: [&str; 3] = [".ogg", ".wav", ".mp3"];
const STIMMEN: usize = 12;

/// Autoload "Klang".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KlangKnoten {
    speicher: HashMap<String, Option<Gd<AudioStream>>>,
    stimmen: Vec<Gd<AudioStreamPlayer>>,
    naechste: usize,
    umgebung: Vec<Gd<AudioStreamPlayer>>,
    umgebung_aktiv: usize,
    umgebung_name: String,
    blenden: [Option<Gd<Tween>>; 2],
    /// Der tiefe Ton, wenn etwas nah ist.
    spannung: Option<Gd<AudioStreamPlayer>>,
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
        self.spannung = Some(self.spieler("Umgebung"));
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

    fn hole(&mut self, name: &str) -> Option<Gd<AudioStream>> {
        if self.aus {
            return None;
        }
        if let Some(da) = self.speicher.get(name) {
            return da.clone();
        }
        let ton = lade(name);
        if ton.is_none() {
            godot_warn!("Ton fehlt: {name}");
        }
        self.speicher.insert(name.to_string(), ton.clone());
        ton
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
        let ton = if wert > 0.01 { self.hole("spannung_schleife") } else { None };
        let Some(s) = &mut self.spannung else {
            return;
        };
        match ton {
            Some(ton) => {
                if !s.is_playing() {
                    s.set_stream(&ton);
                    s.play();
                }
                s.set_volume_db(linear_to_db(wert.min(1.0) as f64) as f32 * 0.8);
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
        for s in self.stimmen.iter_mut().chain(self.umgebung.iter_mut()).chain(self.spannung.iter_mut()) {
            s.stop();
            s.set_stream(Gd::null_arg());
        }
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

/// Ton an einer Stelle der Welt: leiser, je weiter sie vom Bild weg ist, und still ab reichweite.
pub fn spiele_bei(ort: &Gd<Node2D>, name: &str, lautstaerke_db: f32, reichweite: f32, streuung: f32) {
    let Some(kamera) = ort.get_viewport().and_then(|v| v.get_camera_2d()) else {
        return;
    };
    let weg = (ort.get_global_position().x - kamera.get_global_position().x).abs() / reichweite;
    if weg < 1.0 {
        spiele(name, lautstaerke_db - 18.0 * weg * weg, 1.0, streuung);
    }
}

pub fn umgebung(name: &str, dauer: f32, lautstaerke_db: f32) {
    klang().bind_mut().umgebung(name, dauer, lautstaerke_db);
}

/// Wie bedrohlich es gerade ist, 0 bis 1. Bei 0 ist nichts zu hören.
pub fn spannung(wert: f32) {
    klang().bind_mut().spannung(wert);
}

pub fn hole(name: &str) -> Option<Gd<AudioStream>> {
    klang().bind_mut().hole(name)
}
