//! Folgt der Hauptperson mit Vorausblick und bleibt in den Grenzen des Gebiets.

use godot::classes::camera_2d::Camera2DProcessCallback;
use godot::classes::{Camera2D, CharacterBody2D, ICamera2D, Node2D};
use godot::prelude::*;

use crate::hilfe::{hin_zu, lebt, lerp, sanft};

/// So stark und so weit zieht ein Begleiter das Bild zu sich.
const ZUG: f32 = 0.35;
const ZUG_WEITE: f32 = 48.0;

#[derive(GodotClass)]
#[class(init, base = Camera2D)]
pub struct Kamera {
    /// So weit schaut die Kamera in Laufrichtung voraus.
    #[export]
    #[init(val = 46.0)]
    pub vorausblick: f32,
    /// Abstand der Bildmitte über den Füßen des Ziels.
    #[export]
    #[init(val = 62.0)]
    pub hoehe: f32,
    #[export]
    #[init(val = 2.6)]
    pub traegheit_x: f32,
    #[export]
    #[init(val = 3.4)]
    pub traegheit_y: f32,
    #[export]
    pub grenze_links: f32,
    #[export]
    #[init(val = 2000.0)]
    pub grenze_rechts: f32,
    #[export]
    #[init(val = -400.0)]
    pub grenze_oben: f32,
    #[export]
    #[init(val = 400.0)]
    pub grenze_unten: f32,

    /// Bis zu dieser Stelle (x) bleibt der Boden (y) im Bild, auch wenn er oben auf den Dächern ist.
    #[var]
    pub strasse: Vector2,

    #[var]
    pub ziel: Option<Gd<Node2D>>,

    /// Wer noch dabei ist. Zu ihm rückt das Bild nur ein kleines Stück.
    pub begleiter: Option<Gd<Node2D>>,
    neben: f32,

    lage: Vector2,
    voraus: f32,
    boden_y: f32,
    fokus: Vector2,
    blick: Blende,
    /// Wie weit das Bild höchstens ausschlägt.
    staerke: f32,
    /// Klingt von 1 auf 0 ab. Im Quadrat, damit es stark beginnt und leise ausläuft.
    unruhe: f32,
    #[init(val = 1.0)]
    abklingen: f32,
    zeit: f32,
    fahrt: Option<Fahrt>,

    base: Base<Camera2D>,
}

/// Die Kamera fährt zurück und zeigt dabei immer mehr.
struct Fahrt {
    von: Vector2,
    nach: Vector2,
    zoom: f32,
    zeit: f32,
    dauer: f32,
    /// Es geht wieder heran, dorthin, wo sie losgefahren ist.
    heran: bool,
}

/// Weicher Übergang eines Werts, der sich jederzeit umlenken lässt.
#[derive(Default)]
struct Blende {
    wert: f32,
    von: f32,
    nach: f32,
    zeit: f32,
    dauer: f32,
}

impl Blende {
    fn richte(&mut self, nach: f32, dauer: f32) {
        if (nach - self.nach).abs() < 0.001 {
            return;
        }
        (self.von, self.nach, self.zeit, self.dauer) = (self.wert, nach, 0.0, dauer.max(0.01));
    }

    fn weiter(&mut self, delta: f32) {
        if self.zeit < self.dauer {
            self.zeit += delta;
            let t = (self.zeit / self.dauer).min(1.0);
            self.wert = lerp(self.von, self.nach, 0.5 - 0.5 * (std::f32::consts::PI * t).cos());
        }
    }
}

/// Nähert sich an und kommt am Ende wirklich an, statt ewig zu kriechen.
fn folge(jetzt: f32, soll: f32, schritt: f32) -> f32 {
    if (soll - jetzt).abs() < 0.04 { soll } else { lerp(jetzt, soll, 1.0 - (-schritt).exp()) }
}

#[godot_api]
impl ICamera2D for Kamera {
    fn ready(&mut self) {
        let mut ich = self.base_mut();
        ich.set_process_callback(Camera2DProcessCallback::PHYSICS);
        ich.set_physics_process_priority(100);
        ich.set_position_smoothing_enabled(false);
        ich.make_current();
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        if self.fahrt.is_some() {
            self.fahren(delta);
            return;
        }
        self.blick.weiter(delta);
        let Some(ziel) = lebt(&self.ziel) else {
            return;
        };
        let ort = ziel.get_global_position();
        let (tempo, am_boden) = match ziel.try_cast::<CharacterBody2D>() {
            Ok(koerper) => ((koerper.get_velocity().x / 60.0).clamp(-1.0, 1.0), koerper.is_on_floor()),
            Err(_) => (0.0, true),
        };
        self.voraus = lerp(self.voraus, tempo * self.vorausblick, 1.0 - (-1.6 * delta).exp());
        // Beim Springen bleibt das Bild ruhig, erst bei großem Höhenunterschied geht es mit.
        if am_boden || ort.y > self.boden_y || ort.y < self.boden_y - 46.0 {
            self.boden_y = ort.y;
        }
        let neben = lebt(&self.begleiter).map_or(0.0, |b| (b.get_global_position().x - ort.x) * ZUG);
        self.neben = lerp(self.neben, neben.clamp(-ZUG_WEITE, ZUG_WEITE), 1.0 - (-1.8 * delta).exp());
        let soll = Vector2::new(ort.x + self.voraus + self.neben, self.mitte(ort.x));
        let soll = self.begrenzt(soll.lerp(self.fokus, self.blick.wert));
        self.lage.x = folge(self.lage.x, soll.x, self.traegheit_x * delta);
        self.lage.y = folge(self.lage.y, soll.y, self.traegheit_y * delta);
        let mut aus = self.lage;
        if self.unruhe > 0.0 {
            self.zeit += delta;
            let t = self.zeit;
            let zittern = Vector2::new((t * 61.0).sin() + (t * 37.0).cos(), (t * 53.0).cos() + (t * 29.0).sin());
            aus += zittern * 0.62 * self.staerke * self.unruhe * self.unruhe;
            self.unruhe = hin_zu(self.unruhe, 0.0, delta * self.abklingen);
        }
        self.setzen(aus);
    }
}

#[godot_api]
impl Kamera {
    /// Springt sofort zum Ziel, zum Beispiel nach einem Gebietswechsel.
    #[func]
    pub fn springen(&mut self) {
        let Some(ziel) = lebt(&self.ziel) else {
            return;
        };
        let ort = ziel.get_global_position();
        self.boden_y = ort.y;
        self.voraus = 0.0;
        self.neben = 0.0;
        self.lage = self.begrenzt(Vector2::new(ort.x, self.mitte(ort.x)));
        self.setzen(self.lage);
        // Nach einem Sprung soll nichts dorthin gleiten, wo es schon ist.
        if let Some(mut gebiet) = self.base().get_parent() {
            gebiet.reset_physics_interpolation();
        }
    }

    /// Rückt mit ihm an eine Stelle, die genauso aussieht. Niemand merkt es.
    #[func]
    pub fn versetze(&mut self, um: Vector2) {
        self.lage += um;
        self.boden_y += um.y;
        self.setzen(self.lage);
        if let Some(mut gebiet) = self.base().get_parent() {
            gebiet.reset_physics_interpolation();
        }
    }

    /// Zieht den Blick zu einem Punkt. staerke 0 bis 1.
    #[func]
    pub fn schaue_auf(&mut self, punkt: Vector2, #[opt(default = 0.6)] staerke: f32, #[opt(default = 1.5)] dauer: f32) {
        self.fokus = punkt;
        self.blick.richte(staerke, dauer);
    }

    #[func]
    pub fn schaue_zurueck(&mut self, #[opt(default = 1.5)] dauer: f32) {
        self.blick.richte(0.0, dauer);
    }

    #[func]
    pub fn wackeln(&mut self, staerke: f32, #[opt(default = 0.4)] dauer: f32) {
        self.staerke = staerke;
        self.unruhe = 1.0;
        self.abklingen = 0.7 / dauer.max(0.05);
    }

    /// Doppelt so nah, für stille Momente. Ganzzahlig, damit die Pixel sauber bleiben.
    #[func]
    pub fn nah(&mut self, an: bool) {
        self.base_mut().set_zoom(if an { Vector2::new(2.0, 2.0) } else { Vector2::ONE });
        self.hoehe = if an { 26.0 } else { 62.0 };
        self.springen();
    }

    /// Fährt langsam zurück, bis `mitte` in der Bildmitte liegt und alles nur noch `zoom` mal so groß ist.
    /// Danach bleibt sie dort stehen.
    #[func]
    pub fn fahre_zurueck(&mut self, mitte: Vector2, zoom: f32, dauer: f32) {
        let von = self.base().get_global_position();
        self.fahrt = Some(Fahrt {
            von,
            nach: mitte,
            zoom: zoom.clamp(0.05, 0.95),
            zeit: 0.0,
            dauer: dauer.max(0.1),
            heran: false,
        });
    }

    /// Fährt den Weg der letzten Fahrt wieder zurück und folgt danach wie sonst dem Ziel.
    #[func]
    pub fn fahre_heran(&mut self, dauer: f32) {
        if let Some(f) = &mut self.fahrt {
            (f.zeit, f.dauer, f.heran) = (0.0, dauer.max(0.1), true);
        }
    }

    /// Zoom, bei dem die laufende Fahrt endet.
    pub fn zoom_am_ende(&self) -> f32 {
        self.fahrt.as_ref().map_or(0.5, |f| f.zoom)
    }

    fn fahren(&mut self, delta: f32) {
        let Some(f) = &mut self.fahrt else {
            return;
        };
        f.zeit += delta;
        let weit = sanft(0.0, f.dauer, f.zeit);
        if f.heran && f.zeit >= f.dauer {
            self.lage = f.von;
            self.fahrt = None;
            self.base_mut().set_zoom(Vector2::ONE);
            self.setzen(self.lage);
            return;
        }
        let zoom = (f.zoom.ln() * if f.heran { 1.0 - weit } else { weit }).exp();
        // So bleibt während der Fahrt immer derselbe Punkt an seiner Stelle.
        let ort = f.von.lerp(f.nach, (1.0 / zoom - 1.0) / (1.0 / f.zoom - 1.0));
        let mut ich = self.base_mut();
        ich.set_zoom(Vector2::splat(zoom));
        ich.set_global_position(ort);
        ich.force_update_scroll();
    }

    fn mitte(&self, x: f32) -> f32 {
        let hoch = self.boden_y - self.hoehe;
        if x < self.strasse.x { hoch.max(self.strasse.y - 116.0) } else { hoch }
    }

    fn setzen(&mut self, punkt: Vector2) {
        let mut ich = self.base_mut();
        ich.set_global_position(punkt);
        ich.force_update_scroll();
    }

    fn begrenzt(&self, p: Vector2) -> Vector2 {
        let halb = self.base().get_viewport_rect().size / 2.0 / self.base().get_zoom();
        let rechts = (self.grenze_links + halb.x).max(self.grenze_rechts - halb.x);
        let unten = (self.grenze_oben + halb.y).max(self.grenze_unten - halb.y);
        Vector2::new(p.x.clamp(self.grenze_links + halb.x, rechts), p.y.clamp(self.grenze_oben + halb.y, unten))
    }
}
