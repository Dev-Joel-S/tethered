//! Das Gebirge über der versunkenen Stadt. Es geht den ganzen Tag bergauf: Vormittag zwischen den letzten Bäumen, Mittag
//! im Schneesturm, Abend auf dem Gipfel, und in der Dämmerung drüben wieder hinunter.
//!
//! Im Sturm sieht er nichts mehr und kommt an seinen eigenen Tritten wieder vorbei. Wer dort weiterläuft, läuft im Kreis.
//! Bleibt er stehen, reißt es auf. Und solange er nichts sieht, hört er neben sich noch jemanden gehen. Da ist niemand.

use godot::classes::{CanvasLayer, ColorRect, INode, Node, Node2D, Shader, ShaderMaterial, control};
use godot::prelude::*;

use crate::gebiete::ebene::Ebene;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::kaelte::Kaelte;
use crate::gebiete::schneespuren::Schneespuren;
use crate::gebiete::stock::Stock;
use crate::gebiete::sumpf::beleuchten;
use crate::gebiete::tageslauf::Tageslauf;
use crate::gebiete::wind::{self, Wind};
use crate::hilfe::{self, hin_zu, lerp, mit_alpha, sanft, zufall};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

/// So lange muss er im Sturm stehen bleiben, bis es aufreißt.
const STEHT: f32 = 3.0;
/// Nach so vielen Runden reißt es von allein auf.
const RUNDEN: i32 = 3;
/// So schnell geht die Uhr höchstens (Anteil eines Tages je Sekunde).
const UHR: f32 = 0.006;
const BOE_DAUER: f32 = 2.0;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Gebirge {
    /// Stellen (x) und Tageszeit dort.
    #[export]
    pub zeiten: PackedVector2Array,
    /// Wo der Sturm anfängt, ganz da ist, nachlässt und vorbei ist (x).
    #[export]
    pub sturm: Vector4,
    /// In diesem Stück (x) kommt er im Kreis.
    #[export]
    pub irre: Vector2,
    /// Hier weht es auch sonst in Böen (x).
    #[export]
    pub boeen: PackedVector2Array,
    /// Von hier an sieht er zurück (x), bis dort.
    #[export]
    pub aussicht: Vector2,
    /// Wo Fels unter den Füßen ist statt Schnee (x).
    #[export]
    pub fels: PackedVector2Array,

    /// Wo es im Berg dunkel ist (x): Anfang, ganz, bis, Ende.
    #[export]
    pub dunkel: Vector4,

    #[var]
    pub dicht: f32,
    #[var]
    pub runde: i32,
    #[var]
    pub gefunden: bool,
    begonnen: bool,
    still: f32,
    zeit: f32,
    boe: Option<f32>,
    #[init(val = 4.0)]
    boe_pause: f32,
    /// Die Schritte neben ihm: wie weit er seit dem letzten gegangen ist, und wann der nächste zu hören ist.
    gegangen: f32,
    nachhall: Vec<f32>,
    letztes_x: f32,
    ging: bool,
    ton: String,
    tritte_gesehen: bool,
    groesse: f32,
    schnee: Option<Gd<ShaderMaterial>>,
    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Welt/Kaelte")]
    kaelte: OnReady<Gd<Kaelte>>,
    #[init(node = "../Welt/Spuren")]
    spuren: OnReady<Gd<Schneespuren>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Gebirge {
    fn ready(&mut self) {
        self.base_mut().set_physics_process_priority(110);
        let mut lage = CanvasLayer::new_alloc();
        lage.set_layer(19);
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://gebiete/shader/schnee.gdshader"));
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_material(&stoff);
        flaeche.set_anchors_preset(control::LayoutPreset::FULL_RECT);
        flaeche.set_mouse_filter(control::MouseFilter::IGNORE);
        lage.add_child(&flaeche);
        self.base_mut().add_child(&lage);
        self.schnee = Some(stoff);
    }

    fn exit_tree(&mut self) {
        wind::setze(Wind { ruhig: 0.4, ..Wind::default() });
        let mut er = self.gebiet.bind().hauptperson.clone();
        if er.is_instance_valid() {
            er.bind_mut().gegenwind = 0.0;
            er.bind_mut().glatt = false;
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        if !self.begonnen {
            self.beginnen();
        }
        let mut er = self.gebiet.bind().hauptperson.clone();
        let schlaeft = self.tageslauf.bind().schlaeft;
        self.kaelte.bind_mut().pause = schlaeft;
        let ort = er.get_global_position();
        self.vergehen(ort.x, delta);
        self.wetter(ort, delta);
        let mitte = ort - Vector2::new(0.0, 12.0);
        let drinnen = self.kaelte.bind().in_hoehle(mitte);
        let auf_fels = drinnen || self.fels.as_slice().iter().any(|f| ort.x > f.x && ort.x < f.y);
        {
            let mut e = er.bind_mut();
            e.glatt = !auf_fels;
            e.schritt_ton = if auf_fels { "schritt_stein" } else { "schritt_schnee" }.into();
        }
        if !schlaeft {
            self.irren(ort, delta);
            self.unterkommen(ort);
            self.neben_ihm(ort, delta);
        }
        self.klingen(drinnen);
        self.aussehen(ort, delta);
        self.im_berg(ort.x);
        beleuchten(&self.gebiet);
    }
}

#[godot_api]
impl Gebirge {
    /// Erst im ersten Bild sind Kamera und Hauptperson so weit.
    fn beginnen(&mut self) {
        self.begonnen = true;
        self.ton = self.gebiet.bind().umgebungston.to_string();
        self.groesse = 1.0;
        self.gebiet.bind().kamera.clone().bind_mut().grenze_oben = -1500.0;
        let x = self.gebiet.bind().hauptperson.get_global_position().x;
        let mut stand = spielstand::spielstand();
        let mut stand = stand.bind_mut();
        self.gefunden = stand.welt.contains_key("berg/durch_den_sturm");
        if !stand.welt.contains_key("im_gebirge") {
            stand.welt.set("im_gebirge", true);
            stand.uhr = self.uhr_bei(x).rem_euclid(1.0);
        }
    }

    /// In der Eishalle sieht man nur, was die Fackel hergibt. Ist sie heruntergebrannt, liegt im Schnee wieder etwas.
    fn im_berg(&mut self, x: f32) {
        let d = self.dunkel;
        self.tageslauf.bind_mut().schatten = 0.8 * sanft(d.x, d.y, x) * (1.0 - sanft(d.z, d.w, x));
        let baum = self.base().get_tree();
        for n in baum.get_nodes_in_group("stock").iter_shared() {
            let Ok(mut s) = n.try_cast::<Stock>() else {
                continue;
            };
            if s.bind().ist_weg() {
                s.bind_mut().neuer_tag();
                baum.clone().call_group("feuerplatz", "nachlegen", &[]);
            }
        }
    }

    // ------------------------------------------------------------ Tag

    fn uhr_bei(&self, x: f32) -> f32 {
        let z = self.zeiten.as_slice();
        let bis = z.iter().position(|p| p.x > x).unwrap_or(z.len() - 1).max(1);
        let (a, b) = (z[bis - 1], z[bis]);
        lerp(a.y, b.y, ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0))
    }

    /// Er muss nicht schlafen, damit er dort wieder aufwacht. Es reicht, wenn er in einer der Höhlen war.
    fn unterkommen(&self, ort: Vector2) {
        let alle = self.base().get_tree().get_nodes_in_group("schlafplatz");
        let nah = alle
            .iter_shared()
            .filter_map(|p| p.try_cast::<Node2D>().ok())
            .find(|p| (p.get_global_position() - ort).length() < 50.0);
        if let Some(p) = nah {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            stand.schlaf_szene = "gebirge".into();
            stand.schlaf_platz = p.get_name().to_string().as_str().into();
        }
    }

    /// Es wird Abend, während er steigt. Zurück geht die Uhr nie.
    fn vergehen(&mut self, x: f32, delta: f32) {
        let soll = self.uhr_bei(x);
        let jetzt = spielstand::spielstand().bind().uhr;
        // Nach Mitternacht der Uhr (das ist der Abend) zählt sie bei 0 weiter.
        let glatt = if jetzt < 0.5 { jetzt + 1.0 } else { jetzt };
        if soll <= glatt {
            return;
        }
        let neu = hin_zu(glatt, soll, UHR * delta);
        if glatt < 1.0 && neu >= 1.0 {
            self.tageslauf.bind_mut().glocke();
        }
        spielstand::spielstand().bind_mut().uhr = if neu >= 1.0 { neu - 1.0 } else { neu };
    }

    // ------------------------------------------------------------ Wetter

    fn wetter(&mut self, ort: Vector2, delta: f32) {
        let s = self.sturm;
        let mut soll = sanft(s.x, s.y, ort.x) * (1.0 - sanft(s.z, s.w, ort.x));
        if self.gefunden {
            soll = soll.min(0.34);
        }
        self.dicht = hin_zu(self.dicht, soll, 0.3 * delta);
        let windig = self.dicht > 0.3 || self.boeen.as_slice().iter().any(|b| ort.x > b.x && ort.x < b.y);
        let mut staerke = 0.0;
        if let Some(seit) = &mut self.boe {
            *seit += delta;
            staerke = sanft(0.0, 0.5, *seit) * (1.0 - sanft(BOE_DAUER, BOE_DAUER + 0.8, *seit));
            if *seit > BOE_DAUER + 0.8 {
                self.boe = None;
                self.boe_pause = zufall(5.5, 9.0);
            }
        } else if windig {
            self.boe_pause -= delta;
            if self.boe_pause < 0.0 {
                self.boe = Some(0.0);
                klang::spiele("boe", -8.0, 1.1, 0.06);
            }
        }
        let mitte = ort - Vector2::new(0.0, 12.0);
        let k = self.kaelte.bind();
        let geschuetzt = k.in_hoehle(mitte) || k.geschuetzt(mitte);
        drop(k);
        let grund = 0.18 + 0.72 * self.dicht + if windig { 0.15 } else { 0.0 };
        self.kaelte.bind_mut().wind = (grund + 0.5 * staerke).min(1.0);
        wind::setze(Wind { ruhig: 0.4 + 0.6 * self.dicht, boe: staerke, front: -1.0e6 });
        let mut er = self.gebiet.bind().hauptperson.clone();
        er.bind_mut().gegenwind = if geschuetzt { 0.0 } else { 0.62 * staerke };
        let ecke = self.gebiet.bind().kamera.get_screen_center_position();
        let drin = if self.kaelte.bind().in_hoehle(mitte) {
            0.0
        } else if geschuetzt {
            0.6
        } else {
            1.0
        };
        let (dicht, staerke) = (self.dicht * drin, 0.16 + 0.84 * self.dicht);
        if let Some(m) = &mut self.schnee {
            m.set_shader_parameter("dicht", &dicht.to_variant());
            m.set_shader_parameter("menge", &(staerke * drin).to_variant());
            m.set_shader_parameter("ecke", &ecke.to_variant());
        }
    }

    // ------------------------------------------------------------ Im Kreis

    fn irren(&mut self, ort: Vector2, delta: f32) {
        let (von, bis) = (self.irre.x, self.irre.y);
        // Wer schon dahinter anfängt, war da.
        self.gefunden |= ort.x > bis + 90.0;
        if self.gefunden || ort.x < von {
            self.still = 0.0;
            return;
        }
        let mut er = self.gebiet.bind().hauptperson.clone();
        let ruhig = er.get_velocity().length() < 5.0 && er.is_on_floor();
        self.still = if ruhig && self.dicht > 0.5 { self.still + delta } else { 0.0 };
        if self.still > STEHT || self.runde >= RUNDEN && ort.x > (von + bis) / 2.0 {
            self.gefunden = true;
            spielstand::spielstand().bind_mut().welt.set("berg/durch_den_sturm", true);
            spielstand::geschafft(&self.to_gd().upcast());
            klang::musik_haelt_an(2.0);
            self.denke("da. da ist … oben");
            return;
        }
        if self.runde > 0 && !self.tritte_gesehen && self.spuren.bind().alte_bei(ort.x, 8.0) {
            self.tritte_gesehen = true;
            self.denke("da war schon jemand … ich");
        }
        if ort.x > bis {
            // Beide Enden sehen gleich aus, und zu sehen ist ohnehin nichts.
            self.runde += 1;
            let neu = ort - Vector2::new(bis - von, 0.0);
            er.set_global_position(neu);
            er.reset_physics_interpolation();
            self.letztes_x = neu.x;
            self.gebiet.bind().kamera.clone().bind_mut().versetze(Vector2::new(von - bis, 0.0));
        }
    }

    fn denke(&self, text: &str) {
        gedanken::denke(&self.to_gd().upcast(), &text.into());
    }

    /// Einen halben Schritt nach seinem noch einer. Bleibt er stehen, kommt noch einer nach.
    fn neben_ihm(&mut self, ort: Vector2, delta: f32) {
        let er = self.gebiet.bind().hauptperson.clone();
        let weg = (ort.x - self.letztes_x).abs().min(8.0);
        self.letztes_x = ort.x;
        let geht = weg > 0.3 && er.is_on_floor();
        if self.dicht > 0.55 && !self.gefunden && ort.x > self.irre.x - 200.0 {
            self.gegangen += weg;
            if self.gegangen > 21.0 {
                self.gegangen = 0.0;
                self.nachhall.push(zufall(0.2, 0.28));
            }
            if self.ging && !geht {
                self.nachhall.push(0.5);
                self.nachhall.push(1.05);
            }
        }
        self.ging = geht;
        let mut klingt = false;
        self.nachhall.retain_mut(|t| {
            *t -= delta;
            klingt |= *t <= 0.0;
            *t > 0.0
        });
        if klingt {
            klang::spiele("schritt_schnee", -17.0, 0.86, 0.05);
        }
    }

    // ------------------------------------------------------------ Bild und Ton

    fn klingen(&mut self, drinnen: bool) {
        let ton = if drinnen {
            "tropfen_schleife"
        } else if self.dicht > 0.4 {
            "sturm_schleife"
        } else {
            "gebirge_schleife"
        };
        if self.ton != ton {
            self.ton = ton.to_string();
            klang::umgebung(ton, 1.6, if drinnen { -9.0 } else { -5.0 });
        }
    }

    fn aussehen(&mut self, ort: Vector2, delta: f32) {
        let gebiet = self.gebiet.clone();
        // Wer friert und müde ist, dem kommt der Berg höher vor.
        let soll = 1.0 + 0.17 * self.kaelte.bind().wert;
        self.groesse = hin_zu(self.groesse, soll, 0.02 * delta);
        let g = self.groesse;
        if let Some(mut gipfel) = gebiet.try_get_node_as::<Ebene>("Hintergrund/Gipfel") {
            gipfel.set_scale(Vector2::new(1.0, g));
            let versatz = gipfel.get_scroll_offset();
            gipfel.set_scroll_offset(Vector2::new(versatz.x, -200.0 * (g - 1.0)));
        }
        // Oben sieht er zurück auf alles, wo er war.
        let a = self.aussicht;
        let da = sanft(a.x, a.x + 240.0, ort.x) * (1.0 - sanft(a.y - 240.0, a.y, ort.x));
        if let Some(mut p) = gebiet.try_get_node_as::<Node2D>("Hintergrund/Panorama") {
            p.set_visible(da > 0.0);
            p.set_modulate(mit_alpha(Color::WHITE, da));
        }
        for name in ["Wolkenmeer", "Zaehne"] {
            if let Some(mut w) = gebiet.try_get_node_as::<Node2D>(&format!("Hintergrund/{name}")) {
                w.set_modulate(mit_alpha(Color::WHITE, 1.0 - da));
            }
        }
    }

    /// Nur für Prüfungen.
    #[func]
    fn uhr(&self) -> f32 {
        hilfe::zahl(&spielstand::spielstand().bind().uhr.to_variant())
    }
}
