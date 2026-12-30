//! Das Menü, am Anfang vor dem Titelbild und im Spiel als Pause. Hier steht auch die Steuerung, im Spiel selbst nicht.
//! Und hier kommt die zweite Person dazu: Sie meldet sich mit einem Druck auf ihrem Gerät und spielt von da an die Katze.
//! Oben rechts liegt ein Buch, in dem steht, woher die Ideen kommen.

use godot::classes::input::MouseMode;
use godot::classes::node::ProcessMode;
use godot::classes::{
    CanvasLayer, ColorRect, Control, GridContainer, ICanvasLayer, Input, InputEvent, InputEventMouseButton,
    InputEventMouseMotion, Label, Sprite2D, Time, VBoxContainer, control,
};
use godot::global::{HorizontalAlignment, MouseButton};
use godot::prelude::*;

use crate::spiel::einstellungen::{self, VOLL};
use crate::spiel::spielstand::{STAENDE, spielstand};
use crate::spiel::{eingabe, klang};
use crate::ui::quellen::Quellen;

const HELL: Color = Color::from_rgb(0.92, 0.95, 0.97);
const MATT: Color = Color::from_rgb(0.5, 0.55, 0.6);
/// Vor dem Titelbild ist es heller, da braucht es mehr.
const MATT_VORN: Color = Color::from_rgb(0.66, 0.72, 0.77);

/// Was man tut, dann Tastatur und Controller.
const STEUERUNG: [[&str; 3]; 14] = [
    ["", "Tastatur", "Controller"],
    ["Laufen", "A, D oder Pfeiltasten", "Stick"],
    ["Springen", "Leertaste", "A"],
    ["Ducken", "S", "Stick runter"],
    ["Benutzen, greifen, werfen", "E", "X"],
    ["Klettern, verstecken", "W oder E", "Stick hoch"],
    ["Pause", "Esc", "Start oder Plus"],
    ["Vollbild", "F11", ""],
    ["", "", ""],
    ["Die Katze, zu zweit", "", ""],
    ["Laufen, ducken", "Pfeiltasten", "Stick"],
    ["Springen", "Pfeil hoch", "A"],
    ["Maunzen, stupsen,", "Enter", "X"],
    ["auf die Schulter", "", ""],
];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Seite {
    #[default]
    Liste,
    /// Wer spielt die Katze?
    Frage,
    Steuerung,
    Einstellungen,
    /// Woher die Ideen kommen.
    Buch,
    /// Die Spielstände, und was man mit einem davon machen kann.
    Staende,
    Stand,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Punkt {
    Weiter,
    Neu,
    Staende,
    Platz(i32),
    Laden,
    Speichern,
    Ersetzen,
    Loeschen,
    Startmenue,
    ZuZweit,
    Steuerung,
    Einstellungen,
    Beenden,
    Vollbild,
    Lautstaerke,
    Musik,
    Zurueck,
}

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Menue {
    seite: Seite,
    wahl: usize,
    /// Vor dem Titelbild. Dann läuft noch kein Spiel, das man anhalten könnte.
    #[var]
    pub am_anfang: bool,
    /// Der Stand, bei dem es weitergeht. 0 heißt, es gibt keinen.
    letzter: i32,
    /// Welche Plätze belegt sind und was dann dort steht.
    plaetze: [Option<String>; STAENDE as usize],
    /// Der Stand, um den es gerade geht.
    platz: i32,
    /// Alle Plätze sind voll, und er sucht einen für ein neues Spiel.
    sucht: bool,
    /// Löschen fragt noch einmal nach.
    sicher: bool,
    #[init(node = "Dunkel")]
    dunkel: OnReady<Gd<ColorRect>>,
    #[init(node = "Liste")]
    liste: OnReady<Gd<VBoxContainer>>,
    #[init(node = "Frage")]
    frage: OnReady<Gd<VBoxContainer>>,
    #[init(node = "Frage/Paar")]
    paar: OnReady<Gd<Label>>,
    #[init(node = "Hinweis")]
    hinweis: OnReady<Gd<Label>>,
    #[init(node = "Steuerung")]
    steuerung: OnReady<Gd<GridContainer>>,
    #[init(node = "Buch")]
    buch: OnReady<Gd<Quellen>>,
    #[init(node = "Zeichen")]
    zeichen: OnReady<Gd<Sprite2D>>,
    #[init(node = "Zeichen/Name")]
    zeichenname: OnReady<Gd<Label>>,
    /// Die Zeile, von der aus er zum Buch gegangen ist.
    zuletzt: usize,

    base: Base<CanvasLayer>,
}

#[godot_api]
impl ICanvasLayer for Menue {
    fn ready(&mut self) {
        for (i, zeile) in STEUERUNG.iter().enumerate() {
            for (j, text) in zeile.iter().enumerate() {
                let mut feld = Label::new_alloc();
                feld.set_text(*text);
                feld.set_modulate(if j == 0 || i == 0 { MATT } else { HELL });
                feld.set_custom_minimum_size(Vector2::new(
                    [150.0, 130.0, 90.0][j],
                    if text.is_empty() { 6.0 } else { 0.0 },
                ));
                self.steuerung.add_child(&feld);
            }
        }
        let mut ich = self.base_mut();
        ich.set_process_mode(ProcessMode::ALWAYS);
        ich.hide();
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if !self.base().is_visible() || event.is_action("vollbild") {
            return;
        }
        if let Some(mut fenster) = self.base().get_viewport() {
            fenster.set_input_as_handled();
        }
        if event.is_action_pressed("pause") {
            match (self.seite, self.am_anfang) {
                (Seite::Liste, true) => {}
                (Seite::Liste, false) => self.schliessen(),
                (Seite::Stand, _) => self.blaettere_zu(Seite::Staende),
                _ => self.blaettere_zu(Seite::Liste),
            }
        } else if self.seite == Seite::Frage {
            if eingabe::eingabe().bind_mut().melden(event) {
                klang::spiele("gewaehlt", -12.0, 1.0, 0.0);
                self.nach_der_frage();
            }
        } else if let Ok(maus) = event.clone().try_cast::<InputEventMouseMotion>() {
            if let Some(i) = self.unter(maus.get_position())
                && i != self.wahl
            {
                self.waehle(i);
            }
        } else if let Ok(maus) = event.clone().try_cast::<InputEventMouseButton>() {
            if maus.is_pressed() && maus.get_button_index() == MouseButton::LEFT {
                let ort = maus.get_position();
                if let Some(i) = self.unter(ort) {
                    self.waehle(i);
                    self.nimm(1);
                } else if self.seite == Seite::Buch {
                    self.buch.bind_mut().blaettern(if ort.x < 240.0 { -1 } else { 1 });
                }
            }
        } else if event.is_action_pressed("menue_hoch") {
            self.blaettern(-1);
        } else if event.is_action_pressed("menue_runter") {
            self.blaettern(1);
        } else if event.is_action_pressed("menue_links") {
            self.quer(-1);
        } else if event.is_action_pressed("menue_rechts") {
            self.quer(1);
        } else if event.is_action_pressed("menue_ok") {
            self.nimm(1);
        }
    }
}

#[godot_api]
impl Menue {
    #[signal]
    pub fn beenden_gewaehlt();
    /// Bei diesem Stand weitermachen.
    #[signal]
    pub fn weiter_gewaehlt(stand: i32);
    /// Auf diesem Platz ein neues Spiel anfangen.
    #[signal]
    pub fn neu_gewaehlt(stand: i32);
    #[signal]
    pub fn startmenue_gewaehlt();

    /// Hält das Spiel an.
    #[func]
    pub fn oeffnen(&mut self) {
        self.am_anfang = false;
        self.aufmachen();
        self.base().get_tree().set_pause(true);
    }

    /// Vor dem Titelbild.
    #[func]
    pub fn oeffnen_am_anfang(&mut self) {
        self.am_anfang = true;
        self.aufmachen();
    }

    fn aufmachen(&mut self) {
        let (oben, unten) = if self.am_anfang { (132.0, 236.0) } else { (70.0, 200.0) };
        // Breit genug für die Spielstände.
        self.liste.set_position(Vector2::new(60.0, oben));
        self.liste.set_size(Vector2::new(360.0, unten - oben));
        self.nachsehen();
        self.blaettere_zu(Seite::Liste);
        self.base_mut().show();
        Input::singleton().set_mouse_mode(MouseMode::VISIBLE);
    }

    /// Liest, was auf den Plätzen steht.
    fn nachsehen(&mut self) {
        let stand = spielstand();
        let stand = stand.bind();
        self.letzter = stand.letzter();
        let zeit = Time::singleton();
        // Die Uhr hier, nicht die in Greenwich.
        let versatz = zeit.get_time_zone_from_system().get("bias").map_or(0.0, |b| crate::hilfe::zahl(&b)) as i64 * 60;
        for i in 0..STAENDE {
            self.plaetze[i as usize] = stand.eintrag(i + 1).map(|e| {
                let d = zeit.get_datetime_dict_from_unix_time(e.wann as i64 + versatz);
                let teil = |name: &str| d.get(name).map_or(0, |w| crate::hilfe::zahl(&w) as i32);
                let wann = format!("{}.{}. {:02}:{:02}", teil("day"), teil("month"), teil("hour"), teil("minute"));
                format!("{}, {wann}", ortsname(&e.szene, e.abende, e.tag))
            });
        }
    }

    #[func]
    pub fn schliessen(&mut self) {
        self.base_mut().hide();
        self.base().get_tree().set_pause(false);
        Input::singleton().set_mouse_mode(MouseMode::HIDDEN);
    }

    /// Was auf dieser Seite zur Wahl steht, als Text. Für die Prüfungen.
    #[func]
    fn zeilen(&self) -> PackedStringArray {
        self.punkte().into_iter().map(|p| GString::from(&self.text(p))).collect()
    }

    fn punkte(&self) -> Vec<Punkt> {
        use Punkt::*;
        match self.seite {
            Seite::Frage => vec![],
            Seite::Steuerung | Seite::Buch => vec![Zurueck],
            Seite::Einstellungen => vec![Vollbild, Lautstaerke, Musik, Zurueck],
            Seite::Liste if !self.am_anfang => {
                vec![Weiter, Staende, ZuZweit, Steuerung, Einstellungen, Startmenue, Beenden]
            }
            Seite::Liste if self.letzter > 0 => vec![Weiter, Neu, Staende, ZuZweit, Steuerung, Einstellungen, Beenden],
            Seite::Liste => vec![Neu, ZuZweit, Steuerung, Einstellungen, Beenden],
            Seite::Staende => (1..=STAENDE).map(Platz).chain([Zurueck]).collect(),
            Seite::Stand if self.sucht => vec![Ersetzen, Zurueck],
            Seite::Stand if self.am_anfang => vec![Laden, Loeschen, Zurueck],
            // Der laufende Stand schreibt sich von selbst, den gibt es nur zum Laden.
            Seite::Stand if self.laeuft(self.platz) => vec![Laden, Zurueck],
            Seite::Stand => vec![Speichern, Laden, Loeschen, Zurueck],
        }
    }

    fn text(&self, punkt: Punkt) -> String {
        let w = einstellungen::werte();
        match punkt {
            Punkt::Weiter => "Weiter".into(),
            Punkt::Neu => "Neues Spiel".into(),
            Punkt::Staende => "Spielstände".into(),
            Punkt::Platz(i) => {
                let was = self.plaetze[i as usize - 1].as_deref().unwrap_or("leer");
                format!("{i}:  {was}{}", if self.laeuft(i) { "  (läuft)" } else { "" })
            }
            Punkt::Laden => "Laden".into(),
            Punkt::Speichern => "Hier speichern".into(),
            Punkt::Ersetzen => "Ersetzen".into(),
            Punkt::Loeschen => if self.sicher { "Wirklich löschen" } else { "Löschen" }.into(),
            Punkt::Startmenue => "Zum Startmenü".into(),
            Punkt::ZuZweit => if eingabe::zu_zweit() { "Allein" } else { "Zu zweit" }.into(),
            Punkt::Steuerung => "Steuerung".into(),
            Punkt::Einstellungen => "Einstellungen".into(),
            Punkt::Beenden => "Beenden".into(),
            Punkt::Vollbild => format!("Vollbild: {}", if w.vollbild { "an" } else { "aus" }),
            Punkt::Lautstaerke => format!("Lautstärke: {}", w.laut),
            Punkt::Musik => format!("Musik: {}", w.musik),
            Punkt::Zurueck => "Zurück".into(),
        }
    }

    fn laeuft(&self, platz: i32) -> bool {
        !self.am_anfang && spielstand().bind().stand == platz
    }

    /// Einer der Plätze. Ein leerer wird gleich genommen, sonst kommt erst die Frage, was damit sein soll.
    fn nimm_platz(&mut self, i: i32) {
        self.platz = i;
        if self.plaetze[i as usize - 1].is_some() {
            self.blaettere_zu(Seite::Stand);
        } else if self.am_anfang {
            self.schliessen();
            self.signals().neu_gewaehlt().emit(i);
        } else {
            self.sichern();
        }
    }

    fn sichern(&mut self) {
        spielstand().bind_mut().schreiben(self.platz);
        self.nachsehen();
        self.blaettere_zu(Seite::Staende);
    }

    /// Das Buch oben rechts kommt nach der letzten Zeile.
    fn beim_buch(&self) -> bool {
        self.seite == Seite::Liste && self.wahl == self.punkte().len()
    }

    fn waehle(&mut self, i: usize) {
        if !self.beim_buch() {
            self.zuletzt = self.wahl;
        }
        self.wahl = i;
        self.sicher = false;
        self.zeigen();
    }

    /// Nach rechts geht es zum Buch und nach links zurück, im Buch wird geblättert, und sonst stellt man etwas ein.
    fn quer(&mut self, richtung: i32) {
        match self.seite {
            Seite::Buch => self.buch.bind_mut().blaettern(richtung),
            Seite::Liste if self.beim_buch() == (richtung < 0) => {
                let ziel = if richtung > 0 { self.punkte().len() } else { self.zuletzt };
                self.waehle(ziel);
                klang::spiele("auswahl", -14.0, 1.0, 0.0);
            }
            _ => self.verstellen(richtung),
        }
    }

    fn nimm(&mut self, richtung: i32) {
        if self.beim_buch() {
            self.blaettere_zu(Seite::Buch);
            return;
        }
        let Some(punkt) = self.punkte().get(self.wahl).copied() else {
            return;
        };
        klang::spiele("gewaehlt", -14.0, 1.0, 0.0);
        match punkt {
            Punkt::Weiter => {
                self.schliessen();
                if self.am_anfang {
                    let letzter = self.letzter;
                    self.signals().weiter_gewaehlt().emit(letzter);
                }
            }
            Punkt::Neu => {
                let leerer = spielstand().bind().leerer();
                if leerer > 0 {
                    self.nimm_platz(leerer);
                } else {
                    self.sucht = true;
                    self.blaettere_zu(Seite::Staende);
                }
            }
            Punkt::Staende => {
                self.sucht = false;
                self.blaettere_zu(Seite::Staende);
            }
            Punkt::Platz(i) => self.nimm_platz(i),
            Punkt::Laden => {
                let platz = self.platz;
                self.schliessen();
                self.signals().weiter_gewaehlt().emit(platz);
            }
            Punkt::Ersetzen => {
                let platz = self.platz;
                self.schliessen();
                self.signals().neu_gewaehlt().emit(platz);
            }
            Punkt::Speichern => self.sichern(),
            Punkt::Loeschen if !self.sicher => {
                self.sicher = true;
                self.zeigen();
            }
            Punkt::Loeschen => {
                spielstand().bind_mut().loeschen(self.platz);
                self.nachsehen();
                self.blaettere_zu(Seite::Staende);
            }
            Punkt::Startmenue => {
                self.schliessen();
                self.signals().startmenue_gewaehlt().emit();
            }
            Punkt::ZuZweit if eingabe::zu_zweit() => {
                eingabe::eingabe().bind_mut().allein();
                self.nach_der_frage();
            }
            Punkt::ZuZweit => self.blaettere_zu(Seite::Frage),
            Punkt::Steuerung => self.blaettere_zu(Seite::Steuerung),
            Punkt::Einstellungen => self.blaettere_zu(Seite::Einstellungen),
            Punkt::Beenden => self.signals().beenden_gewaehlt().emit(),
            Punkt::Zurueck if self.seite == Seite::Stand => self.blaettere_zu(Seite::Staende),
            Punkt::Zurueck => self.blaettere_zu(Seite::Liste),
            Punkt::Vollbild | Punkt::Lautstaerke | Punkt::Musik => self.verstellen(richtung),
        }
    }

    /// Lautstärke geht von 0 bis 10 und fängt danach wieder unten an. So reicht auch eine einzige Taste.
    fn verstellen(&mut self, richtung: i32) {
        let dreh = |wert: i32| (wert + richtung).rem_euclid(VOLL + 1);
        match self.punkte().get(self.wahl) {
            Some(Punkt::Vollbild) => einstellungen::aendern(|w| w.vollbild = !w.vollbild),
            Some(Punkt::Lautstaerke) => einstellungen::aendern(|w| w.laut = dreh(w.laut)),
            Some(Punkt::Musik) => einstellungen::aendern(|w| w.musik = dreh(w.musik)),
            _ => return,
        }
        klang::spiele("auswahl", -14.0, 1.0, 0.0);
        self.zeigen();
    }

    /// Am Anfang geht es zurück zur Liste, im Spiel gleich weiter.
    fn nach_der_frage(&mut self) {
        if self.am_anfang {
            self.blaettere_zu(Seite::Liste);
        } else {
            self.schliessen();
        }
    }

    fn blaettere_zu(&mut self, seite: Seite) {
        let von = self.seite;
        self.seite = seite;
        self.wahl = 0;
        self.sicher = false;
        // Zurück steht man wieder dort, wo man herkam.
        let da = match (seite, von) {
            (Seite::Liste, Seite::Frage) => Some(Punkt::ZuZweit),
            (Seite::Liste, Seite::Steuerung) => Some(Punkt::Steuerung),
            (Seite::Liste, Seite::Einstellungen) => Some(Punkt::Einstellungen),
            (Seite::Liste, Seite::Staende) if self.sucht => Some(Punkt::Neu),
            (Seite::Liste, Seite::Staende) => Some(Punkt::Staende),
            (Seite::Staende, Seite::Stand | Seite::Staende) => Some(Punkt::Platz(self.platz)),
            _ => None,
        };
        if let Some(i) = self.punkte().iter().position(|p| Some(*p) == da) {
            self.wahl = i;
        }
        if (seite, von) == (Seite::Liste, Seite::Buch) {
            self.wahl = self.punkte().len();
        }
        if seite == Seite::Buch {
            self.buch.bind_mut().aufschlagen();
        }
        self.buch.set_visible(seite == Seite::Buch);
        self.frage.set_visible(seite == Seite::Frage);
        self.steuerung.set_visible(seite == Seite::Steuerung);
        self.hinweis.set_visible(matches!(seite, Seite::Staende | Seite::Stand));
        let platz = (seite == Seite::Stand).then(|| self.text(Punkt::Platz(self.platz)));
        self.hinweis.set_text(&platz.unwrap_or_else(|| {
            if self.sucht {
                "Alles voll. Welcher soll weg?".into()
            } else {
                "Gespeichert wird von selbst: in jedem neuen Gebiet\nund immer, wenn er schläft.".into()
            }
        }));
        // Unter der Tabelle soll der Titel nicht mehr durchscheinen.
        let dicht = if self.am_anfang { 0.96 } else { 0.84 };
        self.dunkel.set_color(Color::from_rgba(0.02, 0.025, 0.035, dicht));
        self.dunkel.set_visible(
            !self.am_anfang || matches!(seite, Seite::Steuerung | Seite::Frage | Seite::Staende | Seite::Stand),
        );
        let paar = eingabe::eingabe().bind().paar_da();
        self.paar.set_visible(paar);
        self.zeigen();
    }

    fn blaettern(&mut self, weiter: i32) {
        let anzahl = self.punkte().len() + (self.seite == Seite::Liste) as usize;
        if anzahl > 1 {
            self.waehle((self.wahl as i32 + weiter).rem_euclid(anzahl as i32) as usize);
            klang::spiele("auswahl", -14.0, 1.0, 0.0);
        }
    }

    /// Die Zeile, über der die Maus steht.
    fn unter(&self, ort: Vector2) -> Option<usize> {
        let ums_buch = Rect2::new(self.zeichen.get_position() - Vector2::new(6.0, 6.0), Vector2::new(38.0, 32.0));
        if self.seite == Seite::Liste && ums_buch.contains_point(ort) {
            return Some(self.punkte().len());
        }
        self.liste.get_children().iter_shared().position(|k| {
            k.try_cast::<Control>().is_ok_and(|k| k.is_visible() && k.get_global_rect().contains_point(ort))
        })
    }

    fn zeigen(&mut self) {
        let punkte = self.punkte();
        let beim_buch = self.beim_buch();
        self.zeichen.set_visible(self.seite == Seite::Liste);
        self.zeichen.set_frame(beim_buch as i32);
        self.zeichenname.set_visible(beim_buch);
        // Auf der Seite mit der Steuerung und im Buch steht „Zurück“ ganz unten.
        let mut ort = self.liste.get_position();
        ort.y = match (self.seite, self.am_anfang) {
            (Seite::Steuerung, _) => 236.0,
            (Seite::Buch, _) => 251.0,
            (Seite::Staende | Seite::Stand, _) => 112.0,
            (_, true) => 132.0,
            _ => 84.0,
        };
        self.liste.set_position(ort);
        while (self.liste.get_child_count() as usize) < punkte.len() {
            let mut zeile = Label::new_alloc();
            zeile.set_horizontal_alignment(HorizontalAlignment::CENTER);
            zeile.set_h_size_flags(control::SizeFlags::SHRINK_CENTER);
            zeile.set_custom_minimum_size(Vector2::new(160.0, 0.0));
            self.liste.add_child(&zeile);
        }
        for (i, k) in self.liste.get_children().iter_shared().enumerate() {
            let Ok(mut zeile) = k.try_cast::<Label>() else {
                continue;
            };
            zeile.set_visible(i < punkte.len());
            if let Some(punkt) = punkte.get(i) {
                zeile.set_text(&self.text(*punkt));
                let matt = if self.am_anfang { MATT_VORN } else { MATT };
                zeile.set_modulate(if i == self.wahl { HELL } else { matt });
            }
        }
    }
}

/// Wie der Ort im Menü heißt, und der wievielte Abend oder Tag es ist.
fn ortsname(szene: &str, abende: i32, tag: i32) -> String {
    let name = match szene {
        "wald" | "klippe" | "sturz" => "Wald",
        "aufprall" | "leere" => "Unter der Klippe",
        "forst" => "Forst",
        "verfall" => "Verfallsviertel",
        "haeuser" => "Verlassene Häuser",
        "neubau" | "zurueck" | "wohnung" => "Neubau",
        "land" => "Offenes Land",
        "sumpf" => "Sumpf",
        "versunken" => "Versunkene Stadt",
        "gebirge" => "Gebirge",
        "tal" => "Tal",
        "aufbruch" => return "Ganz am Anfang".into(),
        // Beim Ankommen zählt der neue Abend erst.
        "wieder" | "daheim" | "treppe" => return format!("Stadt, Abend {}", abende + 2),
        _ => return format!("Stadt, Abend {}", abende + 1),
    };
    if matches!(name, "Wald" | "Unter der Klippe" | "Forst") { name.into() } else { format!("{name}, Tag {tag}") }
}
