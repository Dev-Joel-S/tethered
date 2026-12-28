//! Das offene Land hinter dem Neubauviertel. Hier hat noch nie jemand etwas gebaut. Während er hindurchgeht, vergeht
//! ein ganzer Tag: Morgen in der Wiese, ein Gewitter auf dem Höhenrücken, Abend am See. Setzt er sich dort hin, wird
//! es Nacht und wieder Morgen.

use godot::classes::{ColorRect, INode, Input, Node, Node2D, ShaderMaterial, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::pferd::Pferd;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::tageszeit::{AUFGANG, Stimmung, stimmung_um};
use crate::gebiete::wind::{self, Wind};
use crate::hilfe::{self, Weg, blende, hin_zu, lerp, mit_alpha, sanft, vorzeichen, warte, zufall};
use crate::spiel::{klang, spielstand};

/// So spät ist es, wenn die Nacht am See vorbei ist.
const NAECHSTER_MORGEN: f32 = 1.775;
/// Hinter diesen Hügeln geht die Sonne unter (Zeile im Bild).
const HORIZONT: f32 = 178.0;
/// So schnell läuft eine Böe durchs Gras (Bildpunkte je Sekunde).
const BOE_TEMPO: f32 = 250.0;
/// So lange hält sie an.
const BOE_DAUER: f32 = 2.6;

const GEWITTER: Stimmung = Stimmung {
    oben: Color::from_rgb(0.17, 0.21, 0.27),
    unten: Color::from_rgb(0.45, 0.5, 0.52),
    licht: Color::from_rgb(0.62, 0.68, 0.68),
    ton: Color::from_rgb(0.66, 0.72, 0.79),
    sterne: 0.0,
};
const BLITZ: Stimmung = Stimmung {
    oben: Color::from_rgb(0.5, 0.56, 0.64),
    unten: Color::from_rgb(0.82, 0.87, 0.9),
    licht: Color::from_rgb(0.92, 0.95, 0.96),
    ton: Color::from_rgb(1.0, 1.04, 1.1),
    sterne: 0.0,
};

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Land {
    /// Stellen (x) und Tageszeit dort. Dazwischen geht es gleichmäßig weiter.
    #[export]
    #[init(val = PackedVector2Array::from([
        Vector2::new(0.0, 0.775), Vector2::new(1000.0, 0.85), Vector2::new(2000.0, 0.89), Vector2::new(2900.0, 0.93),
        Vector2::new(3650.0, 0.995),
    ]))]
    pub zeiten: PackedVector2Array,
    /// Wo das Gewitter anfängt, ganz da ist, nachlässt und vorbei ist (x).
    #[export]
    #[init(val = Vector4::new(1960.0, 2240.0, 2820.0, 3080.0))]
    pub gewitter: Vector4,
    /// Wartet er es ab, ist es nach so vielen Sekunden auch vorbei.
    #[export]
    #[init(val = 80.0)]
    pub gewitter_dauer: f32,
    /// Hier fängt der See an (x).
    #[export]
    #[init(val = 3420.0)]
    pub see: f32,
    /// Sekunden für die Dämmerung, die Nacht und den Morgen am See.
    #[export]
    #[init(val = Vector3::new(15.0, 13.0, 15.0))]
    pub nacht: Vector3,

    weit: f32,
    zeit: f32,
    laeuft: bool,
    sturm: f32,
    sturm_seit: f32,
    boe: Option<f32>,
    #[init(val = 3.0)]
    boe_pause: f32,
    front: f32,
    blitz: f32,
    #[init(val = 7.0)]
    blitz_pause: f32,
    donner: Option<f32>,
    still: f32,
    sitzt: Option<f32>,
    unterwegs: bool,
    ton: String,
    besuch: bool,
    am_ende: f32,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Sitzstein")]
    stein: OnReady<Gd<Sprite2D>>,
    #[init(node = "../Regen/Flaeche")]
    regen: OnReady<Gd<ColorRect>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Land {
    fn ready(&mut self) {
        self.zeit = self.zeiten[0].y;
        if let Some(stand) = spielstand::spielstand().bind().im_land {
            (self.weit, self.zeit, self.laeuft) = (stand.weit, stand.zeit, stand.laeuft);
        }
        self.ton = self.gebiet.bind().umgebungston.to_string();
        self.gebiet.signals().bereit().connect_other(&*self, |ich: &mut Self| ich.licht(0.0));
        self.base_mut().set_physics_process_priority(110);
    }

    fn exit_tree(&mut self) {
        wind::setze(Wind { ruhig: 0.4, ..Wind::default() });
        let stand = spielstand::ImLand { weit: self.weit, zeit: self.zeit, laeuft: self.laeuft };
        spielstand::spielstand().bind_mut().im_land = Some(stand);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let ort = self.gebiet.bind().hauptperson.get_global_position();
        self.weit = self.weit.max(ort.x);
        self.wetter(ort, delta);
        self.licht(delta);
        self.klingen(ort.x);
        self.am_see(ort, delta);
    }
}

#[godot_api]
impl Land {
    // ------------------------------------------------------------ Licht

    fn licht(&mut self, delta: f32) {
        if self.laeuft {
            let (von, bis, dauer) = match self.zeit {
                z if z < 1.26 => (0.995, 1.26, self.nacht.x),
                z if z < 1.56 => (1.26, 1.56, self.nacht.y),
                _ => (1.56, NAECHSTER_MORGEN, self.nacht.z),
            };
            self.zeit = (self.zeit + (bis - von) / dauer * delta).min(NAECHSTER_MORGEN);
        } else {
            let z = self.zeiten.as_slice();
            let bis = z.iter().position(|p| p.x > self.weit).unwrap_or(z.len() - 1).max(1);
            let (a, b) = (z[bis - 1], z[bis]);
            self.zeit = lerp(a.y, b.y, ((self.weit - a.x) / (b.x - a.x)).clamp(0.0, 1.0));
        }
        let mut s = stimmung_um(self.uhr());
        s = s.misch(&GEWITTER, self.sturm).misch(&BLITZ, self.blitz * 0.75);
        // Ohne Straßen und Häuser ist die Nacht heller, der ganze Himmel ist offen.
        let offen = 1.0 + 0.3 * s.sterne;
        s.ton = Color::from_rgb(s.ton.r * offen, s.ton.g * offen, s.ton.b * offen);
        let sonne = self.sonne();
        let mut gebiet = self.gebiet.bind_mut();
        gebiet.stimme(&s, if self.sturm > 0.5 { Vector3::ZERO } else { sonne });
        gebiet.lichtfleck(Vector2::new(sonne.x, sonne.y));
        // Hier gibt es keine Laternen und keine Fenster, nachts leuchtet nichts.
        gebiet.lampen(&[]);
    }

    /// Tageszeit ohne die Tage davor.
    fn uhr(&self) -> f32 {
        if self.zeit > 1.0 { self.zeit - 1.0 } else { self.zeit }
    }

    /// Sie geht rechts auf, wie am Ende der Baustelle, und links unter.
    fn sonne(&self) -> Vector3 {
        let auf = if self.zeit > 1.0 + AUFGANG { AUFGANG + 1.0 } else { AUFGANG };
        let weg = ((self.zeit - auf) / 0.34).min(1.2);
        let ort = Vector2::new(lerp(360.0, 118.0, weg), HORIZONT + 14.0 - (weg * std::f32::consts::PI).sin() * 150.0);
        Vector3::new(ort.x, ort.y, if weg < 1.1 { 13.0 } else { 0.0 })
    }

    // ------------------------------------------------------------ Wetter

    fn wetter(&mut self, ort: Vector2, delta: f32) {
        let g = self.gewitter;
        if self.weit > g.x {
            self.sturm_seit += delta;
        }
        let gewartet = 1.0 - sanft(self.gewitter_dauer - 12.0, self.gewitter_dauer, self.sturm_seit);
        let ziel = sanft(g.x, g.y, self.weit) * (1.0 - sanft(g.z, g.w, self.weit)) * gewartet;
        self.sturm = hin_zu(self.sturm, ziel, 0.25 * delta);

        let mitte = self.gebiet.bind().kamera.get_screen_center_position().x;
        let mut staerke = 0.0;
        if let Some(seit) = &mut self.boe {
            *seit += delta;
            self.front -= BOE_TEMPO * delta;
            let da = (mitte + 300.0 - ort.x) / BOE_TEMPO;
            staerke = 1.0 - sanft(da + BOE_DAUER, da + BOE_DAUER + 0.9, *seit);
            if staerke == 0.0 {
                self.boe = None;
                self.boe_pause = zufall(3.2, 5.6);
            }
        } else if self.sturm > 0.55 {
            self.boe_pause -= delta;
            if self.boe_pause < 0.0 {
                self.boe = Some(0.0);
                self.front = mitte + 300.0;
                klang::spiele("boe", -5.0, 1.0, 0.06);
            }
        }
        let w = Wind { ruhig: 0.4 + 0.75 * self.sturm, boe: staerke, front: self.front };
        wind::setze(w);
        let mut hauptperson = self.gebiet.bind().hauptperson.clone();
        let gegen = w.boe_bei(ort.x);
        let gegen = if gegen > 0.0 && self.geschuetzt(ort) { 0.0 } else { gegen };
        hauptperson.bind_mut().gegenwind = gegen;

        self.blitz = (self.blitz - 1.5 * delta).max(0.0);
        if self.sturm > 0.6 {
            self.blitz_pause -= delta;
            if self.blitz_pause < 0.0 {
                self.blitz_pause = zufall(11.0, 18.0);
                self.blitz = 1.0;
                self.donner = Some(zufall(0.8, 2.6));
            }
        }
        if let Some(noch) = &mut self.donner {
            *noch -= delta;
            if *noch < 0.0 {
                self.donner = None;
                let fern = hilfe::wurf() < 0.5;
                klang::spiele(if fern { "donner2" } else { "donner1" }, -7.0, 1.0, 0.08);
            }
        }

        let regen = sanft(0.25, 0.9, self.sturm);
        self.regen.set_visible(regen > 0.0);
        if let Some(mut m) = self.regen.get_material().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
            m.set_shader_parameter("staerke", &(regen * 0.34).to_variant());
            m.set_shader_parameter("schraeg", &(-0.22 - 0.3 * self.sturm).to_variant());
            m.set_shader_parameter("kamera", &mitte.to_variant());
        }
        for (name, a) in [
            ("Hintergrund/Wolken", (1.0 - self.sturm) * (1.0 - 0.65 * stimmung_um(self.uhr()).sterne)),
            ("Hintergrund/Gewitter", self.sturm),
        ] {
            let mut ebene = self.gebiet.get_node_as::<Node2D>(name);
            ebene.set_visible(a > 0.0);
            ebene.set_modulate(mit_alpha(Color::WHITE, a));
        }
        // Weit weg nimmt der Regen das Licht, und nachts ist dort gar keins.
        let nacht = stimmung_um(self.uhr()).sterne;
        for (name, regen, nachts) in
            [("Hintergrund/Berge", 0.52, 0.72), ("Hintergrund/Huegel", 0.3, 0.5), ("Hintergrund/Wiesen", 0.12, 0.3)]
        {
            let dunkel = (regen * self.sturm).max(nachts * nacht);
            let ton = Color::WHITE.lerp(Color::from_rgb(0.22, 0.27, 0.34), dunkel as f64);
            self.gebiet.get_node_as::<Node2D>(name).set_modulate(ton);
        }
    }

    /// Steht rechts von ihm ein Felsen, kommt die Böe nicht bis zu ihm.
    fn geschuetzt(&self, ort: Vector2) -> bool {
        let von = ort + Vector2::new(0.0, -13.0);
        hilfe::strahl(self.gebiet.get_world_2d(), von, von + Vector2::new(44.0, 0.0), 1, None).is_some()
    }

    fn klingen(&mut self, x: f32) {
        let (ton, laut) = if self.sturm > 0.3 {
            ("regen_schleife", -6.0)
        } else if x > self.see - 160.0 && self.zeit < 1.66 {
            ("see_schleife", -7.0)
        } else {
            ("land_schleife", -6.0)
        };
        if ton == "regen_schleife" {
            klang::musik_schweigt(12.0);
        }
        if self.ton != ton {
            self.ton = ton.to_string();
            klang::umgebung(ton, 4.0, laut);
        }
    }

    // ------------------------------------------------------------ Am See

    fn am_see(&mut self, ort: Vector2, delta: f32) {
        // Hat ihm unterwegs ein Pferd vertraut, steht es am Morgen da.
        if self.laeuft && !self.besuch && self.zeit > 1.6 {
            self.besuch = true;
            self.pferd_kommt();
        }
        if self.zeit >= NAECHSTER_MORGEN && ort.x > self.see && !self.gebiet.bind().verlassen {
            self.am_ende += delta;
            if self.am_ende > if self.sitzt.is_some() { 6.0 } else { 14.0 } {
                self.gebiet.bind_mut().verlassen = true;
                self.gebiet.signals().weiter().emit("ende", Color::from_rgb(0.9, 0.88, 0.78), 4.0, 2.0);
                klang::umgebung("", 5.0, 0.0);
                klang::musik("", 0.0, 0.0);
            }
        }
        if self.unterwegs {
            return;
        }
        let input = Input::singleton();
        let ich = self.to_gd();
        if let Some(seit) = &mut self.sitzt {
            *seit += delta;
            let will = ["links", "rechts", "springen", "hochziehen"].iter().any(|a| input.is_action_just_pressed(*a));
            if *seit > 1.0 && will && !self.gebiet.bind().verlassen {
                self.sitzt = None;
                self.unterwegs = true;
                let _frei = self.base_mut();
                godot::task::spawn(async move {
                    let _ = Self::aufstehen(ich).await;
                });
            }
            return;
        }
        let hauptperson = self.gebiet.bind().hauptperson.clone();
        let weg = (self.stein.get_global_position().x - ort.x).abs();
        let steht = hauptperson.get_velocity().length() < 4.0 && hauptperson.bind().zustand == Zustand::Frei;
        self.still = if steht && weg < 70.0 { self.still + delta } else { 0.0 };
        let greift = weg < 16.0 && input.is_action_just_pressed("hochziehen");
        if steht && (greift || self.still > 7.0) {
            self.unterwegs = true;
            let _frei = self.base_mut();
            godot::task::spawn(async move {
                let _ = Self::hinsetzen(ich, hauptperson).await;
            });
        }
    }

    fn pferd_kommt(&mut self) {
        let mitte = self.gebiet.bind().kamera.get_screen_center_position().x;
        let ziel = self.stein.get_global_position().x - 92.0;
        for p in self.base().get_tree().get_nodes_in_group("pferd").iter_shared() {
            if let Ok(mut p) = p.try_cast::<Pferd>()
                && p.bind().vertraut
            {
                p.bind_mut().kommt_nach(Vector2::new(mitte - 290.0, 190.0), ziel);
                return;
            }
        }
    }

    /// Geht zum Stein und setzt sich, mit dem Rücken zu uns.
    async fn hinsetzen(mut ich: Gd<Self>, mut hauptperson: Gd<Hauptperson>) -> Result<(), Weg> {
        hauptperson.bind_mut().fuehren();
        let stein = ich.bind().stein.get_global_position();
        let weg = stein.x - hauptperson.get_global_position().x;
        let mut koerper = hauptperson.bind().koerper.clone();
        if weg.abs() > 1.0 {
            hauptperson.bind_mut().blick = vorzeichen(weg);
            koerper.bind_mut().zeige("laufen", 0.7);
            blende(&ich, &hauptperson, "position:x", stein.x.to_variant(), (weg.abs() / 42.0) as f64).await?;
        }
        hauptperson.bind_mut().blick = 1.0;
        koerper.bind_mut().zeige("stehen", 1.0);
        warte(&ich, 0.4).await?;
        koerper.bind_mut().spiele_neu("hinsetzen", 1.0);
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(&ich)?;
        klang::spiele("landung", -26.0, 1.4, 0.0);
        koerper.bind_mut().zeige("sitzen", 1.0);
        let mut land = ich.bind_mut();
        land.unterwegs = false;
        land.sitzt = Some(0.0);
        land.laeuft = true;
        Ok(())
    }

    async fn aufstehen(mut ich: Gd<Self>) -> Result<(), Weg> {
        let mut hauptperson = ich.bind().gebiet.bind().hauptperson.clone();
        let mut koerper = hauptperson.bind().koerper.clone();
        koerper.bind_mut().rueckwaerts("hinsetzen");
        koerper.signals().animation_finished().to_fallible_future().await.map_err(|_| Weg)?;
        hilfe::noch_da(&ich)?;
        hauptperson.bind_mut().freigeben();
        let mut land = ich.bind_mut();
        land.unterwegs = false;
        land.still = 0.0;
        Ok(())
    }

    // ------------------------------------------------------------ Für die Prüfungen

    #[func]
    fn tageszeit(&self) -> f32 {
        self.zeit
    }

    #[func]
    fn sturm(&self) -> f32 {
        self.sturm
    }

    #[func]
    fn sitzt(&self) -> bool {
        self.sitzt.is_some()
    }

    /// Kommt gleich eine Böe, oder ist sie schon da?
    #[func]
    fn boe(&self) -> bool {
        self.boe.is_some()
    }
}
