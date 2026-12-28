//! Das Rudel im Verfallsviertel. Sagt jedem Hund, was er gerade wissen kann, und kümmert sich um alles, was mehr als
//! einen betrifft: Alarm, Streit, Angst voreinander und Futter. Die Hunde sind seine Kinder, siehe rudelhund.rs.

use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::rudelhund::{Anderer, Art, HOCH, Lage, Rudelhund, SATT, Tun};
use crate::figuren::spielkatze::sie;
use crate::figuren::vogel::Vogel;
use crate::gebiete::boden::PFOTEN;
use crate::gebiete::stock::Stock;
use crate::gebiete::wurfding::Wurfding;
use crate::hilfe::{self, lerp, vorzeichen, wurf, zufall};
use crate::spiel::klang;

/// So weit sehen sie am Tag und in der Nacht.
const SICHT: [f32; 2] = [165.0, 115.0];
/// So nah muss einer kommen, dann hat er ihn.
const BISS: Vector2 = Vector2::new(11.0, 16.0);

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Rudel {
    /// Von hier bis dort (x) gehört ihnen alles.
    #[export]
    pub revier: Vector2,
    #[export]
    pub fressplatz: f32,
    #[export]
    pub lager: PackedFloat32Array,

    /// Gleich kommen die Losen.
    #[var]
    pub verkriechen: bool,
    /// 0 ist Tag, 1 ist Nacht.
    #[var]
    pub dunkel: f32,
    /// Niemand rührt sich, solange es schwarz ist.
    #[var]
    pub pause: bool,
    /// So oft haben sie ihn schon erwischt.
    #[var]
    pub erwischt_zahl: i32,

    hunde: Vec<Gd<Rudelhund>>,
    alarm_pause: f32,
    ruf: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Rudel {
    fn ready(&mut self) {
        let ich = self.to_gd().upcast::<Node>();
        self.hauptperson.init(hilfe::finde_hauptperson(&ich).expect("Die Hauptperson fehlt im Gebiet."));
        for k in ich.get_children().iter_shared() {
            if let Ok(mut h) = k.try_cast::<Rudelhund>() {
                h.bind_mut().nummer = self.hunde.len();
                self.hunde.push(h);
            }
        }
        let mut ich = self.base_mut();
        ich.add_to_group("rudel");
        ich.add_to_group("lauscher");
        // Nach der Hauptperson, damit ihr Ort stimmt.
        ich.set_physics_process_priority(5);
    }

    fn physics_process(&mut self, delta: f64) {
        if self.pause || self.hunde.is_empty() {
            return;
        }
        let delta = delta as f32;
        self.alarm_pause -= delta;
        self.ruf -= delta;
        let lage = self.lage();
        for h in &mut self.hunde {
            h.bind_mut().schritt(delta, &lage);
        }
        self.kraehen(&lage);
        self.anschlagen(&lage);
        self.streiten();
        self.angst_steckt_an();
        self.futter_weg(delta);
        self.zubeissen(&lage);
    }
}

#[godot_api]
impl Rudel {
    /// Einer hat ihn.
    #[signal]
    pub fn erwischt(richtung: f32);

    #[func]
    pub fn hunde(&self) -> Array<Gd<Rudelhund>> {
        self.hunde.iter().cloned().collect()
    }

    /// Jagt ihn gerade einer?
    #[func]
    pub fn hinter_ihm_her(&self) -> bool {
        self.hunde.iter().any(|h| matches!(h.bind().tun, Tun::Droht | Tun::Jagt))
    }

    fn lage(&self) -> Lage {
        let er = self.hauptperson.bind();
        let da = !matches!(er.zustand, Zustand::Gefuehrt | Zustand::Gestossen) && er.steuerbar;
        let ort = self.hauptperson.get_global_position();
        let tempo = self.hauptperson.get_velocity().x.abs();
        let baum = self.base().get_tree();
        let futter = baum
            .get_nodes_in_group("wurfding")
            .iter_shared()
            .filter_map(|n| n.try_cast::<Wurfding>().ok())
            .filter(|w| w.bind().futter && w.bind().liegt())
            .map(|w| w.get_global_position() + Vector2::new(0.0, w.bind().halb))
            .collect();
        let kraehen = baum
            .get_nodes_in_group("vogel")
            .iter_shared()
            .filter_map(|n| n.try_cast::<Vogel>().ok())
            .filter(|v| !v.bind().fliegt && v.is_visible())
            .map(|v| v.get_global_position())
            .filter(|v| v.x > self.revier.x && v.x < self.revier.y && v.y > 185.0)
            .collect();
        Lage {
            er: da.then_some(ort),
            geduckt: er.geduckt,
            stock: er.haelt_stock.then_some(er.blick),
            feuer: self.feuer(),
            drunter: ort.y > 210.0 && {
                let kopf = ort + Vector2::new(0.0, -30.0);
                hilfe::strahl(self.base().get_world_2d(), ort - Vector2::new(0.0, 4.0), kopf, 1, None).is_some()
            },
            laut: !er.geduckt && tempo > 18.0 && self.hauptperson.is_on_floor(),
            verborgen: self.hunde.iter().map(|h| self.verborgen_vor(h, &er, ort)).collect(),
            revier: (self.revier.x, self.revier.y),
            sicht: lerp(SICHT[0], SICHT[1], self.dunkel),
            rudel: self.hunde.iter().map(|h| Anderer { ort: h.get_global_position(), tun: h.bind().tun }).collect(),
            futter,
            fressplatz: self.fressplatz,
            lager: self.lager.to_vec(),
            kraehen,
            verkriechen: self.verkriechen,
            katze: sie(),
            katze_ruft: self.ruf > 0.0,
        }
    }

    /// Wo gerade etwas brennt, vor dem sie sich fürchten.
    fn feuer(&self) -> Vec<(Vector2, f32)> {
        let alle = self.base().get_tree().get_nodes_in_group("stock");
        alle.iter_shared()
            .filter_map(|s| s.try_cast::<Stock>().ok())
            .map(|s| (s.get_global_position(), s.bind().haelt_ab()))
            .filter(|(_, weit)| *weit > 0.0)
            .collect()
    }

    /// Hockt er sich vor ihren Augen hin, hilft das nichts. In einer Tür ist er immer sicher.
    fn verborgen_vor(&self, hund: &Gd<Rudelhund>, er: &Hauptperson, ort: Vector2) -> bool {
        let hier = hund.get_global_position();
        let h = hund.bind();
        let gesehen = h.tun == Tun::Jagt && h.gewahr > 0.8 && (hier.x - ort.x).abs() < 45.0;
        er.verborgen(hier.x) && (er.zustand == Zustand::Versteckt || !gesehen)
    }

    /// Etwas hat Lärm gemacht.
    #[func]
    fn hoeren(&mut self, x: f32, weite: f32) {
        if self.verkriechen || self.pause {
            return;
        }
        // Die Katze miaut. Das ist etwas anderes als eine Dose.
        if sie().is_some_and(|k| (k.ort.x - x).abs() < 3.0) {
            self.ruf = 0.8;
            return;
        }
        for h in &mut self.hunde {
            let weit = (h.get_global_position().x - x).abs();
            if weit < weite {
                h.bind_mut().horcht(x);
            }
        }
    }

    /// Wer ihn verbellt, weckt die anderen.
    fn anschlagen(&mut self, lage: &Lage) {
        if self.alarm_pause > 0.0 {
            return;
        }
        let Some(er) = lage.er else {
            return;
        };
        let wer = self.hunde.iter().position(|h| {
            let h = h.bind();
            matches!(h.tun, Tun::Verbellt | Tun::Jagt) && h.gewahr > 0.6
        });
        let Some(wer) = wer else {
            return;
        };
        self.alarm_pause = zufall(1.6, 2.6);
        let hier = self.hunde[wer].get_global_position().x;
        for (i, h) in self.hunde.iter_mut().enumerate() {
            if i != wer && (h.get_global_position().x - hier).abs() < 260.0 && h.bind().art != Art::Alt {
                h.bind_mut().alarm(er.x);
            }
        }
    }

    /// Kommen sich zwei beim Fressen zu nah oder sind schlecht gelaunt, wird gerauft. Der Schwächere zieht ab.
    fn streiten(&mut self) {
        for i in 0..self.hunde.len() {
            for j in i + 1..self.hunde.len() {
                let (mut a, mut b) = (self.hunde[i].clone(), self.hunde[j].clone());
                let (hier, dort) = (a.get_global_position(), b.get_global_position());
                if (hier.x - dort.x).abs() > 30.0 || (hier.y - dort.y).abs() > 14.0 {
                    continue;
                }
                let kann = |h: &Gd<Rudelhund>| {
                    let h = h.bind();
                    h.streit_pause <= 0.0 && matches!(h.tun, Tun::Steht | Tun::Streunt | Tun::Frisst)
                };
                if !kann(&a) || !kann(&b) {
                    continue;
                }
                let beim_fressen = a.bind().tun == Tun::Frisst || b.bind().tun == Tun::Frisst;
                if wurf() > if beim_fressen { 0.03 } else { 0.006 } {
                    continue;
                }
                klang::spiele_bei(&a.clone().upcast(), "raufen", -9.0, 520.0, 0.08);
                let dauer = zufall(1.1, 1.7);
                for (h, zu) in [(&mut a, dort.x), (&mut b, hier.x)] {
                    let hx = h.get_global_position().x;
                    let mut h = h.bind_mut();
                    h.blick = vorzeichen(zu - hx + 0.01);
                    h.streiten(dauer);
                }
                let (ra, rb) = (a.bind().rang(), b.bind().rang());
                let (mut verlierer, von) =
                    if ra < rb || (ra == rb && wurf() < 0.5) { (a, dort.x) } else { (b, hier.x) };
                verlierer.bind_mut().unterlegen(von);
                return;
            }
        }
    }

    /// Weicht der Große zurück, weichen alle.
    fn angst_steckt_an(&mut self) {
        let grosser = self.hunde.iter().find(|h| h.bind().art == Art::Gross && h.bind().tun == Tun::Flieht).cloned();
        let Some(g) = grosser.filter(|g| g.bind().angst > 0.55) else {
            return;
        };
        let hier = g.get_global_position().x;
        for h in &mut self.hunde {
            let nah = (h.get_global_position().x - hier).abs() < 330.0;
            if nah && matches!(h.bind().tun, Tun::Droht | Tun::Jagt | Tun::Verbellt | Tun::Schaut | Tun::Sucht) {
                let von = self.hauptperson.get_global_position().x;
                h.bind_mut().erschrecken(0.75, von);
            }
        }
    }

    /// Was gefressen wird, ist irgendwann weg.
    fn futter_weg(&mut self, delta: f32) {
        let gruppe = self.base().get_tree().get_nodes_in_group("wurfding");
        for w in gruppe.iter_shared() {
            let Ok(mut w) = w.try_cast::<Wurfding>() else {
                continue;
            };
            if !w.bind().futter || !w.bind().liegt() {
                continue;
            }
            let x = w.get_global_position().x;
            let y = w.get_global_position().y;
            let fressen = self.hunde.iter().filter(|h| {
                (h.get_global_position().y - y).abs() < 14.0
                    && h.bind().frisst_bei.is_some_and(|f| (f - x).abs() < 12.0)
            });
            let fressen = fressen.count();
            if fressen > 0 {
                w.bind_mut().angefressen(delta * fressen as f32);
            }
        }
    }

    /// Ein Hund rennt auf eine Krähe zu, und sie fliegt auf.
    fn kraehen(&mut self, lage: &Lage) {
        if lage.kraehen.is_empty() {
            return;
        }
        let voegel = self.base().get_tree().get_nodes_in_group("vogel");
        for v in voegel.iter_shared() {
            let Ok(mut v) = v.try_cast::<Vogel>() else {
                continue;
            };
            let hier = v.get_global_position();
            if v.bind().fliegt || hier.y < 180.0 {
                continue;
            }
            let naechster = self.hunde.iter().map(|h| h.get_global_position().x - hier.x).find(|w| w.abs() < 34.0);
            if let Some(weg) = naechster {
                v.bind_mut().auffliegen(-vorzeichen(weg));
            }
        }
    }

    fn zubeissen(&mut self, lage: &Lage) {
        let Some(er) = lage.er else {
            return;
        };
        for i in 0..self.hunde.len() {
            let h = &self.hunde[i];
            let weg = er - h.get_global_position();
            // Am Stock vorbei kommt keiner.
            let gehalten = lage.stock.is_some_and(|blick| weg.x * blick < 0.0);
            let will = h.bind().tun == Tun::Jagt && !lage.verborgen[i] && !gehalten;
            if !will || weg.x.abs() > BISS.x || weg.y.abs() > BISS.y || weg.y < -HOCH {
                continue;
            }
            // Durch Bretter hindurch geht es nicht, und darunter passt er nicht.
            let von = h.get_global_position() + Vector2::new(0.0, -8.0);
            if hilfe::strahl(self.base().get_world_2d(), von, er + Vector2::new(0.0, -8.0), 1 | PFOTEN, None).is_some()
            {
                continue;
            }
            let richtung = vorzeichen(weg.x + 0.01);
            self.erwischt_zahl += 1;
            klang::spiele("raufen", -7.0, 0.9, 0.0);
            self.signals().erwischt().emit(richtung);
            return;
        }
    }

    /// Eine Nacht ist vergangen. Je öfter sie ihn schon hatten, desto eher sind sie morgens satt.
    #[func]
    pub fn neuer_tag(&mut self) {
        self.verkriechen = false;
        let satter = 0.18 * self.erwischt_zahl as f32;
        let plaetze: Vec<f32> = self.lager.to_vec();
        for (i, h) in self.hunde.iter_mut().enumerate() {
            let platz = plaetze[(i + self.erwischt_zahl as usize) % plaetze.len().max(1)] + zufall(-50.0, 50.0);
            let x = platz.clamp(self.revier.x + 20.0, self.revier.y - 20.0);
            let hunger = (zufall(0.32, 0.58) - satter).max(SATT * 0.4);
            h.bind_mut().neuer_tag(x, hunger);
        }
    }
}
