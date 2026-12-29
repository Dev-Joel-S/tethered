//! Mitten auf dem tiefen Wasser, auf dem Rücken des alten Tiers. Der Nebel wird immer dichter, bis nur noch er und das
//! Tier zu sehen sind. Es bleibt stehen, alles ist still. Dann geht der Nebel auf, und was er für den Wald am anderen
//! Ufer gehalten hat, geht vorbei. Das gibt es ein einziges Mal.
//!
//! Alles richtet sich nach dem Stück (assets/sounds/frisson.mp3): Anlauf bis 19,4 s, Stille, Akkord bei 23,9 s. Es läuft
//! unbearbeitet, denn es lebt davon, wie leise der Anlauf und wie laut der Akkord ist. Deshalb macht ihm alles andere Platz.

use godot::classes::{AudioStreamPlayer, INode, Node, Node2D, Sprite2D};
use godot::prelude::*;

use crate::figuren::brocken::Brocken;
use crate::figuren::ente::Ente;
use crate::gebiete::gebiet::Gebiet;
use crate::gebiete::nebel::Nebel;
use crate::gebiete::tageslauf::Tageslauf;
use crate::hilfe::{lerp, sanft, vorzeichen};
use crate::spiel::{klang, spielstand};

const STILLE: f32 = 19.4;
const AKKORD: f32 = 23.9;
/// Der Nebel zieht wieder zu, dahinter stehen danach die Bäume wie vorher.
const ZU: f32 = 44.0;
const VORBEI: f32 = 62.0;
/// Ab hier ist im Stück etwas zu hören. Davor ist es fast stumm.
const AB: f32 = 24.0;
/// Für das ganze Stück gleich. Mehr als das, und der Akkord stößt oben an.
const LAUT: f32 = 3.0;
/// Danach verklingt der Akkord, und man darf die Schritte hören.
const VERKLINGT: f32 = 37.0;

/// Eins von den ganz alten: wo es losgeht (von der Bildmitte aus), wie weit weg es ist (1 ganz weit) und wie schnell es geht.
struct Riese {
    bild: Gd<Sprite2D>,
    x: f32,
    fern: f32,
    tempo: f32,
    schritt: i32,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct AufDemSee {
    /// Seit wann es läuft.
    #[var]
    pub seit: f32,
    laeuft: bool,
    /// So lange ist er schon nicht mehr oben.
    weg: f32,
    mitte: f32,
    geschaut: usize,
    /// Der Größte ist über ihm.
    darunter: bool,
    riesen: Vec<Riese>,
    spieler: Option<Gd<AudioStreamPlayer>>,

    #[init(node = "..")]
    gebiet: OnReady<Gd<Gebiet>>,
    #[init(node = "../Tageslauf")]
    tageslauf: OnReady<Gd<Tageslauf>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for AufDemSee {
    fn ready(&mut self) {
        self.base_mut().set_physics_process_priority(105);
        let mut s = AudioStreamPlayer::new_alloc();
        s.set_bus("Musik");
        self.base_mut().add_child(&s);
        self.spieler = Some(s);
        for gruppe in ["Riesen3", "Riesen2", "Riesen1"] {
            let Some(g) = self.gebiet.try_get_node_as::<Node2D>(&format!("Hintergrund/{gruppe}")) else {
                continue;
            };
            let (fern, tempo) = match gruppe {
                "Riesen3" => (0.92, 5.0),
                "Riesen2" => (0.8, 9.0),
                _ => (0.62, 15.0),
            };
            for (i, k) in g.get_children().iter_shared().enumerate() {
                if let Ok(mut bild) = k.try_cast::<Sprite2D>() {
                    bild.set_visible(false);
                    let x = bild.get_position().x;
                    self.riesen.push(Riese { bild, x, fern, tempo, schritt: 3 * i as i32 });
                }
            }
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let schlaeft = self.tageslauf.bind().schlaeft;
        if self.laeuft {
            self.seit += delta;
            klang::musik_schweigt(9.0);
            let oben = self.traeger().is_some_and(|b| b.bind().auf_dem_ruecken());
            self.weg = if oben { 0.0 } else { self.weg + delta };
            if self.seit > VORBEI {
                self.ende(false);
            } else if schlaeft || (self.weg > 2.5 && self.seit < STILLE + 1.0) {
                self.ende(true);
            } else {
                self.zeigen(delta);
            }
        } else if !schlaeft && !gesehen() && self.traeger().is_some_and(|b| b.bind().unterwegs()) {
            self.anfangen();
        }
    }
}

fn gesehen() -> bool {
    spielstand::spielstand().bind().welt.contains_key("auf_dem_see")
}

#[godot_api]
impl AufDemSee {
    /// Von hier bis dort rührt sich fast nichts.
    #[func]
    pub fn alles_still(&self) -> bool {
        self.laeuft && self.seit > 13.0 && self.seit < 40.0
    }

    /// Solange das Stück läuft, schweigt der Sumpf.
    pub fn stueck_laeuft(&self) -> bool {
        self.laeuft && self.seit > 0.3 && self.seit < ZU
    }

    /// Von hier bis dort ist nichts zu sehen als er und das Tier. Bis dahin rührt sich ringsum auch nichts.
    fn alles_leer(&self) -> bool {
        self.laeuft && self.seit > 12.0 && self.seit < AKKORD + 1.1
    }

    #[func]
    pub fn im_gange(&self) -> bool {
        self.laeuft
    }

    fn alle(&self) -> Vec<Gd<Brocken>> {
        let alle = self.base().get_tree().get_nodes_in_group("brocken");
        alle.iter_shared().filter_map(|b| b.try_cast::<Brocken>().ok()).collect()
    }

    fn traeger(&self) -> Option<Gd<Brocken>> {
        self.alle().into_iter().find(|b| b.bind().traegt)
    }

    /// Solange das Stück läuft, sind die anderen Tiere leise, und in der leeren Stelle liegen sie still.
    fn ringsum(&self, still: bool, leer: bool) {
        for mut b in self.alle() {
            let mut b = b.bind_mut();
            (b.see_still, b.see_leer) = (still, leer && !b.traegt);
        }
    }

    fn anfangen(&mut self) {
        (self.laeuft, self.seit, self.weg, self.geschaut) = (true, 0.0, 0.0, 0);
        if let (Some(s), Some(ton)) = (&mut self.spieler, klang::hole("frisson")) {
            s.set_stream(&ton);
            s.set_volume_db(LAUT);
            s.play_ex().from_position(AB).done();
        }
    }

    /// Springt er vorher ab, war es nichts. Dann kommt es beim nächsten Mal.
    fn ende(&mut self, abgebrochen: bool) {
        self.laeuft = false;
        for r in &mut self.riesen {
            r.bild.set_visible(false);
        }
        self.verdichten(0.0);
        self.baeume(true);
        self.darunter = false;
        self.ringsum(false, false);
        if let Some(mut t) = self.traeger() {
            t.bind_mut().haelt = false;
        }
        if abgebrochen && let Some(s) = self.spieler.clone() {
            let mut t = self.base_mut().create_tween();
            t.tween_property(&s, "volume_db", &(-60.0).to_variant(), 1.6);
            t.tween_callback(&s.callable("stop"));
        }
    }

    fn verdichten(&self, zu: f32) {
        for name in ["Dunst1", "Dunst2", "Dunst3"] {
            if let Some(mut n) = self.gebiet.try_get_node_as::<Nebel>(&format!("Hintergrund/{name}")) {
                n.bind_mut().zu = zu;
            }
        }
    }

    fn baeume(&self, da: bool) {
        for name in ["Fern", "Mitte", "Nah"] {
            if let Some(mut n) = self.gebiet.try_get_node_as::<Node2D>(&format!("Hintergrund/{name}")) {
                n.set_visible(da);
            }
        }
    }

    fn zeigen(&mut self, delta: f32) {
        let t = self.seit;
        let vorher = t - delta;
        let jetzt = |wann: f32| vorher < wann && t >= wann;
        let auf = sanft(1.0, STILLE - 1.0, t) * (1.0 - sanft(AKKORD, AKKORD + 6.5, t));
        let wieder = sanft(ZU, ZU + 6.0, t) * (1.0 - sanft(ZU + 7.0, VORBEI, t));
        self.verdichten(auf.max(wieder));
        self.ringsum(true, self.alles_leer());
        self.baeume(!(STILLE..ZU + 6.0).contains(&t));

        if let Some(mut b) = self.traeger() {
            b.bind_mut().haelt = (STILLE - 1.2..AKKORD + 3.0).contains(&t);
        }
        if jetzt(AKKORD) {
            spielstand::spielstand().bind_mut().welt.set("auf_dem_see", true);
            self.mitte = self.bildmitte();
            for e in self.base().get_tree().get_nodes_in_group("ente").iter_shared() {
                if let Ok(mut e) = e.try_cast::<Ente>() {
                    let weg = e.get_global_position().x - self.mitte;
                    if weg.abs() < 700.0 {
                        e.bind_mut().auffliegen(vorzeichen(weg));
                    }
                }
            }
        }
        // Einer nach dem anderen heben auch die Steine ringsum die Köpfe.
        if t > AKKORD + 1.2 + 0.7 * self.geschaut as f32 {
            let mitte = self.bildmitte();
            let mut nah: Vec<_> = self.alle().into_iter().filter(|b| !b.bind().traegt).collect();
            nah.sort_by(|a, b| {
                let weit = |k: &Gd<Brocken>| (k.get_global_position().x - mitte).abs();
                weit(a).total_cmp(&weit(b))
            });
            if let Some(b) = nah.get_mut(self.geschaut)
                && (b.get_global_position().x - mitte).abs() < 900.0
            {
                b.bind_mut().aufschauen(ZU - t);
            }
            self.geschaut += 1;
        }
        self.gehen(t);
    }

    fn bildmitte(&self) -> f32 {
        self.gebiet.bind().kamera.get_screen_center_position().x
    }

    fn gehen(&mut self, t: f32) {
        let da = (AKKORD..ZU + 6.0).contains(&t);
        let mitte = self.bildmitte();
        let gefahren = mitte - self.mitte;
        let seit = t - AKKORD;
        let mut tritt = false;
        let alle = self.riesen.len();
        let er = self.gebiet.bind().hauptperson.clone();
        self.darunter = false;
        for (i, r) in self.riesen.iter_mut().enumerate() {
            r.bild.set_visible(da);
            if !da {
                continue;
            }
            // Weit weg zieht alles fast mit der Kamera mit.
            let x = self.mitte + r.x + gefahren * r.fern + r.tempo * seit;
            let y = r.bild.get_position().y;
            r.bild.set_position(Vector2::new(x.round(), y));
            let bilder = r.bild.get_hframes();
            let bild = ((seit * lerp(4.4, 3.2, r.fern)) as i32 + r.schritt) % bilder;
            // Der nächste ist so groß, dass er ganz über ihm steht. Sobald man ihn im Nebel sieht, schaut er hoch.
            if i + 1 == alle && seit > 1.6 && t < ZU + 3.0 {
                let halb = 0.36 * r.bild.get_texture().map_or(0.0, |b| b.get_width() as f32) / bilder.max(1) as f32;
                let weg = r.bild.get_global_position().x - er.get_global_position().x;
                self.darunter = weg.abs() < halb;
            }
            // Beim nächsten hört man, wie er auftritt.
            tritt |= i + 1 == alle && bild % 5 == 0 && r.bild.get_frame() != bild;
            r.bild.set_frame(bild);
        }
        er.clone().bind_mut().sieht_hoch(self.darunter);
        if tritt && seit > 1.0 {
            if t > VERKLINGT {
                klang::spiele("brocken_schritt", -13.0, 0.45, 0.05);
            }
            self.gebiet.bind().kamera.clone().bind_mut().wackeln(0.7, 0.5);
        }
    }
}
