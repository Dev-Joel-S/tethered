//! Ein paar neue Möbel, die noch keiner benutzt hat, und eine leere Wohnung. Mit E hebt er etwas hoch und stellt es
//! wieder hin, wo er will. Niemand sagt, wohin es gehört, und nichts passiert, wenn man es lässt.

use godot::classes::{AudioStreamPlayer2D, ISprite2D, Input, Sprite2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::gebiete::wurfding::Wurfding;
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
    /// Ein Wecker. In der Stadt zuckt der Zeiger nur, hinter der Grenze geht er.
    Uhr,
    /// Ausgebreitet kann er darauf schlafen.
    Decke,
}

/// Steht am Boden, der Ursprung ist unten in der Mitte.
#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct Moebel {
    #[export]
    pub sorte: Sorte,
    /// Gehört in die Stadt. Am nächsten Abend steht es wieder da, wo es immer steht.
    #[export]
    pub jeden_abend: bool,
    /// So sieht es aus, wenn es in der neuen Wohnung liegt.
    #[export]
    pub ausgebreitet: Option<Gd<Texture2D>>,
    zusammen: Option<Gd<Texture2D>>,
    takt: f32,
    ticks: i32,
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
        self.zusammen = self.base().get_texture();
        if self.jeden_abend && spielstand::war_heute(&format!("weg/{}", self.base().get_name())) {
            // Das hat er heute schon nach drüben getragen.
            self.base_mut().queue_free();
        }
        let groesse = self.groesse();
        self.boden = self.base().get_position().y;
        let gemerkt = spielstand::gemerkt(&self.to_gd().upcast()).filter(|_| !self.jeden_abend);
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

    fn physics_process(&mut self, delta: f64) {
        if self.sorte == Sorte::Uhr {
            self.ticken(delta as f32);
        }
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
            let hoch = self.groesse().y;
            let ort = hier + Vector2::new(blick * 6.0, hand.y + (hoch * 0.45).min(10.0));
            self.base_mut().set_global_position(ort);
            // Vor der Tür geht erst die Tür auf.
            let tuer_zuerst = self.wohnung().is_some_and(|w| w.bind().an_der_tuer());
            if drueckt && !std::mem::take(&mut self.gerade) && !tuer_zuerst {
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
            && (!self.drin || self.wohnung().is_some_and(|w| w.bind().ganz_offen()))
            && self.bin_der_naechste(hier.x)
        {
            self.heben();
        }
    }
}

#[godot_api]
impl Moebel {
    fn groesse(&self) -> Vector2 {
        let ganz = self.base().get_texture().map_or(Vector2::ONE, |t| t.get_size());
        Vector2::new(ganz.x / self.base().get_hframes() as f32, ganz.y)
    }

    fn wohnung(&self) -> Option<Gd<Wohnung>> {
        self.base().get_tree().get_first_node_in_group("wohnung").and_then(|w| w.try_cast::<Wohnung>().ok())
    }

    /// Jede Sekunde ein Tick. Wo der Abend nicht vergeht, springt der Zeiger vor und gleich wieder zurück.
    fn ticken(&mut self, delta: f32) {
        self.takt += delta;
        if self.takt < 1.0 {
            return;
        }
        self.takt -= 1.0;
        self.ticks += 1;
        let bilder = self.base().get_hframes();
        let bild = if self.jeden_abend { self.ticks % 2 } else { (self.ticks / 20 + 1) % bilder };
        self.base_mut().set_frame(bild);
        klang::spiele_bei(&self.to_gd().upcast(), "uhr", -27.0, 90.0, 0.02);
    }

    /// Was man braucht, um es woanders wieder hinzustellen, siehe mitbringen().
    pub fn beschreibung(&self) -> VarDictionary {
        let mut d = VarDictionary::new();
        d.set("bild", &self.zusammen.as_ref().map(|t| t.get_path()).unwrap_or_default());
        d.set("bilder", self.base().get_hframes());
        d.set("sorte", self.sorte as i32);
        if let Some(a) = &self.ausgebreitet {
            d.set("ausgebreitet", &a.get_path());
        }
        d
    }

    fn bin_der_naechste(&self, x: f32) -> bool {
        let mein = (self.base().get_global_position().x - x).abs();
        let ich = self.to_gd();
        alle(&ich.clone().upcast()).into_iter().all(|m| {
            // Was auf dem Tisch steht, nimmt man vor dem Tisch.
            let sein = (m.get_global_position().x - x).abs();
            m == ich || sein > mein || (sein == mein && m.instance_id() > ich.instance_id())
        })
    }

    pub fn heben(&mut self) {
        self.getragen = true;
        self.gerade = true;
        self.ausbreiten(false);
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
        if !self.jeden_abend {
            spielstand::merke(&self.to_gd().upcast(), x as f64);
        }
        self.hinstellen();
        if self.drin && !self.jeden_abend {
            spielstand::geschafft(&self.to_gd().upcast());
        }
    }

    /// Sucht sich die Höhe: am Boden, auf dem Tisch oder an der Wand.
    #[func]
    fn hinstellen(&mut self) {
        if self.getragen {
            return;
        }
        let x = self.base().get_global_position().x;
        self.drin = self.wohnung().is_some_and(|w| w.bind().innen(x));
        let mut hoch = 0.0;
        if self.drin {
            let klein = matches!(self.sorte, Sorte::Radio | Sorte::Ding | Sorte::Uhr);
            let auf_tisch = klein
                && alle(&self.to_gd().upcast()).into_iter().any(|m| {
                    m != self.to_gd()
                        && m.bind().sorte == Sorte::Tisch
                        && !m.bind().getragen
                        && (m.get_global_position().x - x).abs() < 14.0
                });
            hoch = if self.sorte == Sorte::Bild { 30.0 } else { auf_tisch as i32 as f32 * 15.0 };
            // Was zum Zimmer gehört, trägt auch etwas.
            let feste = self.base().get_tree().get_nodes_in_group("ablage");
            if let Some(a) = feste
                .iter_shared()
                .filter_map(|a| a.try_cast::<Node2D>().ok())
                .find(|a| (a.get_global_position().x - x).abs() < 11.0)
            {
                hoch = self.boden - a.get_position().y;
            }
        }
        let flach = self.drin && !self.jeden_abend;
        self.ausbreiten(flach);
        let boden = self.boden;
        let z = if self.sorte == Sorte::Bild && self.drin { -3 } else { 1 + (hoch > 0.0) as i32 };
        let da = self.base().get_position().x;
        let mut ich = self.base_mut();
        ich.set_position(Vector2::new(da, boden - hoch));
        ich.set_z_index(z);
        drop(ich);
        self.wirken(self.drin);
    }

    fn ausbreiten(&mut self, flach: bool) {
        let Some(weit) = self.ausgebreitet.clone() else {
            return;
        };
        let bild = if flach { Some(weit) } else { self.zusammen.clone() };
        if let Some(bild) = bild {
            let groesse = bild.get_size();
            self.base_mut().set_texture(&bild);
            self.base_mut().set_offset(Vector2::new(-(groesse.x / 2.0).floor(), -groesse.y));
        }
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

/// Trägt er beim Weggehen etwas aus der Stadt? Dann hat er es auf der anderen Seite noch in der Hand.
pub fn einpacken(knoten: &Gd<Node>) {
    let moebel = alle(knoten).into_iter().find(|m| m.bind().getragen);
    if let Some(m) = &moebel {
        spielstand::heute(&format!("weg/{}", m.get_name()));
    }
    let mut was = moebel.map(|m| m.bind().beschreibung());
    if was.is_none() {
        let gruppe = knoten.get_tree().get_nodes_in_group("wurfding");
        let ding = gruppe.iter_shared().filter_map(|d| d.try_cast::<Wurfding>().ok()).find(|d| d.bind().getragen());
        was = ding.and_then(|d| d.bind().textur.clone()).map(|t| {
            let mut d = VarDictionary::new();
            d.set("bild", &t.get_path());
            d.set("bilder", 1);
            d.set("sorte", Sorte::Ding as i32);
            d
        });
    }
    let Some(mut was) = was else {
        return;
    };
    was.set("in_der_hand", true);
    let mut stand = spielstand::spielstand();
    let mut stand = stand.bind_mut();
    let mut alles: VarArray = stand.welt.get(MITGEBRACHT).and_then(|w| w.try_to().ok()).unwrap_or_default();
    alles.push(&was.to_variant());
    stand.welt.set(MITGEBRACHT, &alles);
}

/// Was er schon alles herübergetragen hat. Es bleibt, wo er es hingestellt hat.
pub fn auspacken(welt: &Gd<Node2D>, boden: f32) {
    let alles: VarArray =
        spielstand::spielstand().bind().welt.get(MITGEBRACHT).and_then(|w| w.try_to().ok()).unwrap_or_default();
    for (nr, was) in alles.iter_shared().enumerate() {
        let Ok(mut was) = was.try_to::<VarDictionary>() else {
            continue;
        };
        let wort = |name: &str| was.get(name).map(|w| w.to_string()).unwrap_or_default();
        let bild = wort("bild");
        if !hilfe::gibt_es(&bild) {
            continue;
        }
        let mut m = Moebel::new_alloc();
        m.set_name(&format!("Mitgebracht{nr}"));
        m.set_texture(&load::<Texture2D>(&bild));
        m.set_hframes(was.get("bilder").map_or(1, |b| hilfe::zahl(&b) as i32).max(1));
        {
            let mut m = m.bind_mut();
            m.sorte = match was.get("sorte").map_or(0, |s| hilfe::zahl(&s) as i32) {
                s if s == Sorte::Uhr as i32 => Sorte::Uhr,
                s if s == Sorte::Decke as i32 => Sorte::Decke,
                _ => Sorte::Ding,
            };
            let weit = wort("ausgebreitet");
            m.ausgebreitet = hilfe::gibt_es(&weit).then(|| load::<Texture2D>(&weit));
        }
        m.set_z_index(1);
        // Wo er es zuletzt hatte, falls er es nie abgestellt hat.
        m.set_position(Vector2::new(60.0 + 12.0 * nr as f32, boden));
        welt.clone().add_child(&m);
        if was.get("in_der_hand").is_some_and(|w| w.booleanize()) {
            was.set("in_der_hand", false);
            m.bind_mut().heben();
        }
    }
}

/// Liegt die Decke dort, wo daheim das Bett steht, und steht der Wecker dort, wo er immer steht?
pub fn wie_daheim(knoten: &Gd<Node>, mitte: f32) -> bool {
    let da = |sorte: Sorte, wo: f32| {
        alle(knoten).iter().any(|m| {
            let m_ = m.bind();
            m_.sorte == sorte && m_.drin && !m_.getragen && (m.get_global_position().x - mitte - wo).abs() < 17.0
        })
    };
    da(Sorte::Decke, 38.0) && da(Sorte::Uhr, 4.0)
}

/// Unter diesem Namen steht es im Spielstand.
const MITGEBRACHT: &str = "mitgebracht";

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
    /// Wo die Tür ist, von der Mitte aus.
    #[export]
    pub tuer: f32,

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
        } else if self.vor_der_tuer() && Input::singleton().is_action_just_pressed("hochziehen") {
            let kann = {
                let er = self.hauptperson.bind();
                er.steuerbar && er.zustand == Zustand::Frei && self.hauptperson.is_on_floor()
            };
            if kann {
                self.drin = true;
                klang::spiele("tuer_auf", -11.0, 1.0, 0.03);
                self.signals().betreten().emit();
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
    /// Er will auf der Decke schlafen (x).
    #[signal]
    pub fn hingelegt(x: f32);
    #[signal]
    pub fn betreten();

    /// Erst wenn man alles sieht, kann er drinnen etwas anfassen.
    #[func]
    pub fn ganz_offen(&self) -> bool {
        self.drin && self.offen >= 1.0
    }

    fn vor_der_tuer(&self) -> bool {
        let weg = self.hauptperson.get_global_position() - self.base().get_global_position();
        (weg.x - self.tuer).abs() < 13.0 && weg.y.abs() < 12.0
    }

    /// Hier heißt E noch: hinein.
    fn an_der_tuer(&self) -> bool {
        self.offen < 1.0 && self.vor_der_tuer()
    }

    #[func]
    pub fn wie_offen(&self) -> f32 {
        self.offen
    }

    /// Er ist schon drin, zum Beispiel weil er hier aufwacht.
    pub fn gleich_offen(&mut self) {
        self.drin = true;
        self.offen = 1.0;
        self.zeigen();
    }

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
            let decke = alle(&self.to_gd().upcast()).into_iter().find(|m| {
                let m_ = m.bind();
                m_.sorte == Sorte::Decke && m_.drin && !m_.getragen && (m.get_global_position().x - hier).abs() < 18.0
            });
            if let Some(decke) = decke
                && self.ganz_offen()
            {
                self.signals().hingelegt().emit(decke.get_global_position().x);
            }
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
