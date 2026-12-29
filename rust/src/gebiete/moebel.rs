//! Ein paar neue Möbel, die noch keiner benutzt hat, und eine leere Wohnung. Mit E hebt er etwas hoch und stellt es
//! wieder hin, wo er will. Niemand sagt, wohin es gehört, und nichts passiert, wenn man es lässt.

use godot::classes::{AudioStreamPlayer2D, ISprite2D, Input, Sprite2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, hin_zu, mit_alpha, vorzeichen};
use crate::spiel::{klang, spielstand};
use crate::ui::gedanken;

const GREIFWEITE: f32 = 13.0;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Sorte {
    #[default]
    Ding,
    /// Darauf kann er sich setzen.
    Stuhl,
    /// Darauf kann etwas stehen.
    Tisch,
    /// Leuchtet, sobald sie in der Wohnung steht.
    Lampe,
    /// Spielt dort leise.
    Radio,
    /// Hängt dort an der Wand.
    Bild,
}

/// Steht am Boden, der Ursprung ist unten in der Mitte.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Moebel {
    #[export]
    pub sorte: Sorte,
    #[var]
    pub getragen: bool,
    /// Es steht in der Wohnung.
    #[var]
    pub drin: bool,
    /// Wo der Boden ist.
    boden: f32,
    gerade: bool,
    musik: Option<Gd<AudioStreamPlayer2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Moebel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let groesse = self.base().get_texture().map_or(Vector2::ONE, |t| t.get_size());
        self.boden = self.base().get_position().y;
        let gemerkt = spielstand::gemerkt(&self.to_gd().upcast());
        let mut ich = self.base_mut();
        ich.set_centered(false);
        ich.set_offset(Vector2::new(-(groesse.x / 2.0).floor(), -groesse.y));
        ich.add_to_group("moebel");
        ich.set_physics_process_priority(20);
        drop(ich);
        if let Some(Ok(x)) = gemerkt.map(|g| g.try_to::<f64>()) {
            let mut ort = self.base().get_position();
            ort.x = x as f32;
            self.base_mut().set_position(ort);
        }
        // Erst wenn alle da sind, weiß es, ob es in der Wohnung steht und worauf.
        self.base_mut().call_deferred("hinstellen", &[]);
    }

    fn physics_process(&mut self, _delta: f64) {
        let (hier, drueckt, voll) = {
            let er = self.hauptperson.bind();
            let kann = er.steuerbar && er.zustand == Zustand::Frei && self.hauptperson.is_on_floor();
            let drueckt = kann && Input::singleton().is_action_just_pressed("hochziehen");
            (self.hauptperson.get_global_position(), drueckt, er.haende_voll)
        };
        if self.getragen {
            let (hand, blick) = {
                let er = self.hauptperson.bind();
                (er.koerper.get_position() + er.koerper.bind().hand(), er.blick)
            };
            let hoch = self.base().get_texture().map_or(0, |t| t.get_height()) as f32;
            let ort = hier + Vector2::new(blick * 6.0, hand.y + (hoch * 0.45).min(10.0));
            self.base_mut().set_global_position(ort);
            if drueckt && !std::mem::take(&mut self.gerade) {
                self.abstellen(hier.x + blick * 7.0);
            }
            self.gerade = false;
            return;
        }
        let weg = self.base().get_global_position().x - hier.x;
        if drueckt
            && !voll
            && weg.abs() < GREIFWEITE
            && (self.boden - hier.y).abs() < 12.0
            && self.bin_der_naechste(hier.x)
        {
            self.heben();
        }
    }
}

#[godot_api]
impl Moebel {
    fn bin_der_naechste(&self, x: f32) -> bool {
        let mein = (self.base().get_global_position().x - x).abs();
        let ich = self.to_gd();
        alle(&ich.clone().upcast()).into_iter().all(|m| {
            // Was auf dem Tisch steht, nimmt man vor dem Tisch.
            let sein = (m.get_global_position().x - x).abs();
            m == ich || sein > mein || (sein == mein && m.instance_id() > ich.instance_id())
        })
    }

    fn heben(&mut self) {
        self.getragen = true;
        self.gerade = true;
        self.wirken(false);
        self.base_mut().set_z_index(12);
        let mut er = self.hauptperson.bind_mut();
        er.haende_voll = true;
        er.traegt_schwer = true;
        drop(er);
        klang::spiele("greifen", -14.0, 0.8, 0.05);
        // Was darauf stand, steht danach am Boden.
        for mut m in alle(&self.to_gd().upcast()) {
            if m != self.to_gd() && !m.bind().getragen {
                m.call_deferred("hinstellen", &[]);
            }
        }
    }

    fn abstellen(&mut self, x: f32) {
        self.getragen = false;
        self.hauptperson.set_deferred("haende_voll", &false.to_variant());
        self.hauptperson.bind_mut().traegt_schwer = false;
        let mut ort = self.base().get_global_position();
        ort.x = x.round();
        self.base_mut().set_global_position(ort);
        klang::spiele("landung", -17.0, 1.2, 0.05);
        let x = self.base().get_position().x;
        spielstand::merke(&self.to_gd().upcast(), x as f64);
        self.hinstellen();
        if self.drin {
            spielstand::geschafft(&self.to_gd().upcast());
        }
    }

    /// Sucht sich die Höhe: am Boden, auf dem Tisch oder an der Wand.
    #[func]
    fn hinstellen(&mut self) {
        let x = self.base().get_global_position().x;
        let wohnung = self.base().get_tree().get_first_node_in_group("wohnung");
        let wohnung = wohnung.and_then(|w| w.try_cast::<Wohnung>().ok());
        self.drin = wohnung.is_some_and(|w| w.bind().innen(x));
        let mut hoch = 0.0;
        if self.drin {
            let klein = matches!(self.sorte, Sorte::Radio | Sorte::Ding);
            let auf_tisch = klein
                && alle(&self.to_gd().upcast()).into_iter().any(|m| {
                    m != self.to_gd()
                        && m.bind().sorte == Sorte::Tisch
                        && !m.bind().getragen
                        && (m.get_global_position().x - x).abs() < 14.0
                });
            hoch = if self.sorte == Sorte::Bild { 30.0 } else { auf_tisch as i32 as f32 * 15.0 };
        }
        let boden = self.boden;
        let z = if self.sorte == Sorte::Bild && self.drin { -3 } else { 1 + (hoch > 0.0) as i32 };
        let da = self.base().get_position().x;
        let mut ich = self.base_mut();
        ich.set_position(Vector2::new(da, boden - hoch));
        ich.set_z_index(z);
        drop(ich);
        self.wirken(self.drin);
    }

    /// Die Lampe leuchtet, das Radio spielt.
    fn wirken(&mut self, an: bool) {
        if let Some(mut licht) = self.base().try_get_node_as::<Node2D>("Licht") {
            licht.set_visible(an);
        }
        if self.sorte == Sorte::Radio {
            if let Some(mut alt) = self.musik.take() {
                alt.queue_free();
            }
            if an {
                let mut neu = AudioStreamPlayer2D::new_alloc();
                neu.set_bus("Effekte");
                neu.set_volume_db(-17.0);
                neu.set_max_distance(260.0);
                if let Some(stueck) = klang::hole("radio_schleife") {
                    neu.set_stream(&stueck);
                }
                neu.set_autoplay(true);
                self.base_mut().add_child(&neu);
                self.musik = Some(neu);
            }
        }
    }
}

fn alle(knoten: &Gd<Node>) -> Vec<Gd<Moebel>> {
    let gruppe = knoten.get_tree().get_nodes_in_group("moebel");
    gruppe.iter_shared().filter_map(|m| m.try_cast::<Moebel>().ok()).collect()
}

/// Die Wohnung hinter einer Tür. Drückt er davor E, geht das Haus auf wie ein Schnitt. Geht er zur Seite hinaus, ist es
/// wieder zu.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Wohnung {
    /// So weit reicht sie nach beiden Seiten.
    #[export]
    #[init(val = 59.0)]
    pub halb: f32,
    /// Wo vorn die Fenster sind. Brennt drinnen Licht, sieht man es von der Straße.
    #[export]
    pub fenster: Array<Rect2>,
    #[export]
    pub gedanke: GString,

    #[var]
    pub drin: bool,
    #[var]
    pub sitzt: bool,
    offen: f32,
    seit: f32,
    schein: Vec<Gd<Node2D>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Sprite2D>,
}

#[godot_api]
impl ISprite2D for Wohnung {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        self.base_mut().add_to_group("wohnung");
        self.zeigen();
        for r in self.fenster.clone().iter_shared() {
            let mut bild = godot::classes::ColorRect::new_alloc();
            bild.set_position(r.position);
            bild.set_size(r.size);
            bild.set_color(Color::from_rgba(1.0, 0.86, 0.5, 0.85));
            let mut halter = Node2D::new_alloc();
            halter.set_z_index(-1);
            halter.add_child(&bild);
            self.base_mut().add_child(&halter);
            self.schein.push(halter);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.seit += delta;
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        if self.sitzt {
            self.sitzen();
        } else if self.drin {
            self.drin = weg.x.abs() < self.halb + 4.0;
            if !self.drin {
                klang::spiele("tuer_zu", -14.0, 1.0, 0.03);
            } else {
                self.stuhl_suchen();
            }
        } else if weg.x.abs() < 13.0 && weg.y.abs() < 12.0 && Input::singleton().is_action_just_pressed("hochziehen") {
            let kann = {
                let er = self.hauptperson.bind();
                er.steuerbar && er.zustand == Zustand::Frei && self.hauptperson.is_on_floor()
            };
            if kann {
                self.drin = true;
                klang::spiele("tuer_auf", -11.0, 1.0, 0.03);
            }
        }
        let vorher = self.offen;
        self.offen = hin_zu(self.offen, self.drin as i32 as f32, delta / 0.5);
        if self.offen != vorher || self.seit < 1.0 || self.sitzt {
            self.zeigen();
        }
    }
}

#[godot_api]
impl Wohnung {
    #[signal]
    pub fn hingesetzt();

    pub fn innen(&self, x: f32) -> bool {
        (x - self.base().get_global_position().x).abs() < self.halb - 4.0
    }

    /// Was in der Wohnung steht, sieht man nur, wenn sie offen ist.
    fn zeigen(&mut self) {
        let offen = self.offen;
        self.base_mut().set_self_modulate(mit_alpha(Color::WHITE, offen));
        let mut licht = false;
        for mut m in alle(&self.to_gd().upcast()) {
            if m.bind().drin {
                m.set_modulate(mit_alpha(Color::WHITE, offen));
                licht |= m.bind().sorte == Sorte::Lampe;
            } else {
                m.set_modulate(Color::WHITE);
            }
        }
        for s in &mut self.schein {
            s.set_modulate(mit_alpha(Color::WHITE, 1.0 - offen));
            s.set_visible(licht && offen < 1.0);
        }
    }

    /// Auf den Stuhl setzt er sich mit der Taste nach unten.
    fn stuhl_suchen(&mut self) {
        let hier = self.hauptperson.get_global_position().x;
        let kann = {
            let er = self.hauptperson.bind();
            er.steuerbar && !er.haende_voll && er.zustand == Zustand::Frei
        };
        if !kann || !Input::singleton().is_action_just_pressed("ducken") {
            return;
        }
        let stuhl = alle(&self.to_gd().upcast()).into_iter().find(|m| {
            m.bind().sorte == Sorte::Stuhl && m.bind().drin && (m.get_global_position().x - hier).abs() < 14.0
        });
        let Some(stuhl) = stuhl else {
            return;
        };
        self.sitzt = true;
        self.seit = 0.0;
        let ort = stuhl.get_global_position();
        self.hauptperson.bind_mut().fuehren();
        self.hauptperson.set_global_position(Vector2::new(ort.x, ort.y - 3.0));
        // Er schaut in das Zimmer hinein.
        let mitte = self.base().get_global_position().x;
        let mut er = self.hauptperson.bind_mut();
        er.blick = vorzeichen(mitte - ort.x);
        er.koerper.bind_mut().zeige("am_feuer", 1.0);
        drop(er);
        klang::spiele("knarren_brett", -20.0, 1.4, 0.05);
        self.signals().hingesetzt().emit();
        spielstand::staerken(0.2);
        let zahl = alle(&self.to_gd().upcast()).iter().filter(|m| m.bind().drin).count();
        if zahl >= 4 && !self.gedanke.is_empty() {
            gedanken::denke(&self.to_gd().upcast(), &std::mem::take(&mut self.gedanke));
        }
    }

    fn sitzen(&mut self) {
        let input = Input::singleton();
        let will = ["links", "rechts", "springen", "hochziehen"].iter().any(|a| input.is_action_just_pressed(*a));
        if will && self.seit > 0.4 {
            self.sitzt = false;
            let mut ort = self.hauptperson.get_global_position();
            ort.y += 3.0;
            self.hauptperson.set_global_position(ort);
            self.hauptperson.bind_mut().freigeben();
        }
    }
}

/// Was die Stehlampe hell macht: Ort in der Welt, Umkreis und wie stark. Ist das Haus zu, sind es die Fenster.
pub fn lampenlicht(knoten: &Gd<Node>) -> Vec<(Vector2, f32, f32)> {
    let wohnung = knoten.get_tree().get_first_node_in_group("wohnung").and_then(|w| w.try_cast::<Wohnung>().ok());
    let lampe = alle(knoten).into_iter().find(|m| m.bind().sorte == Sorte::Lampe && m.bind().drin);
    let (Some(wohnung), Some(lampe)) = (wohnung, lampe) else {
        return Vec::new();
    };
    let offen = wohnung.bind().offen;
    let mut aus = vec![(lampe.get_global_position() + Vector2::new(0.0, -30.0), 74.0, offen)];
    for f in wohnung.bind().fenster.iter_shared() {
        aus.push((wohnung.get_global_position() + f.position + f.size / 2.0, 17.0, 1.0 - offen));
    }
    aus.retain(|l| l.2 > 0.0);
    aus
}
