//! Wer spielt womit? Allein gehört jede Taste und jeder Controller der Hauptperson. Zu zweit bekommt die Katze ein
//! eigenes Gerät, und alles andere bleibt bei der Hauptperson.
//!
//! Gespielt wird nach der Lage der Knöpfe. Bei Nintendo ist unten B und rechts A, deshalb gelten dort beide, und
//! ebenso X und Y. So passt es, egal ob jemand nach der Beschriftung oder nach der Lage greift.

use godot::classes::{
    INode, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key};
use godot::prelude::*;
use godot::tools::get_autoload_by_name;

/// Mehr Controller zählen nicht. Godot erlaubt höchstens 32 Tasten und Knöpfe für eine Aktion.
const PADS: usize = 6;
/// Diese Tasten gehen an die Katze, wenn sie mit der Tastatur gespielt wird.
const TASTEN_DER_KATZE: [Key; 6] = [Key::LEFT, Key::RIGHT, Key::UP, Key::DOWN, Key::ENTER, Key::KP_ENTER];

/// Ein Joy-Con-Paar lässt sich teilen. Jeder hält seine Hälfte quer, die Schiene mit SL und SR nach oben.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Teil {
    Ganz,
    Links,
    Rechts,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Womit {
    Tastatur,
    Pad(i32, Teil),
}

/// Was auf jedem Controller an derselben Stelle sitzt.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Griff {
    Links,
    Rechts,
    Hoch,
    Runter,
    KnopfUnten,
    KnopfRechts,
    KnopfLinks,
    KnopfOben,
}

#[derive(Clone, Copy)]
enum Druck {
    Knopf(JoyButton),
    Achse(JoyAxis, f32),
}

use Griff::*;

/// Aktion, dazu die Griffe, die immer gelten, und die, die bei Nintendo dazukommen.
type Zeile = (&'static str, &'static [Griff], &'static [Griff]);

const HAUPTPERSON: [Zeile; 8] = [
    ("links", &[Links], &[]),
    ("rechts", &[Rechts], &[]),
    ("springen", &[KnopfUnten], &[KnopfRechts]),
    ("ducken", &[Runter], &[]),
    ("hochziehen", &[Hoch, KnopfLinks], &[KnopfOben]),
    ("auswahl_hoch", &[Hoch], &[]),
    ("auswahl_runter", &[Runter], &[]),
    ("bestaetigen", &[KnopfUnten], &[KnopfRechts]),
];
const KATZE: [Zeile; 5] = [
    ("katze_links", &[Links], &[]),
    ("katze_rechts", &[Rechts], &[]),
    ("katze_springen", &[KnopfUnten], &[KnopfRechts]),
    ("katze_ducken", &[Runter], &[]),
    ("katze_machen", &[KnopfLinks], &[KnopfOben]),
];
/// Im Menü dürfen immer beide.
const MENUE: [Zeile; 5] = [
    ("menue_hoch", &[Hoch], &[]),
    ("menue_runter", &[Runter], &[]),
    ("menue_links", &[Links], &[]),
    ("menue_rechts", &[Rechts], &[]),
    ("menue_ok", &[KnopfUnten], &[KnopfRechts]),
];
const TASTEN_KATZE: [(&str, &[Key]); 5] = [
    ("katze_links", &[Key::LEFT]),
    ("katze_rechts", &[Key::RIGHT]),
    ("katze_springen", &[Key::UP]),
    ("katze_ducken", &[Key::DOWN]),
    ("katze_machen", &[Key::ENTER, Key::KP_ENTER]),
];

/// Autoload "Eingabe".
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct EingabeKnoten {
    /// Damit wird die Katze gespielt. Leer heißt, er spielt allein.
    katze: Option<Womit>,
    /// Die Tasten, wie sie im Projekt stehen.
    tasten: Vec<(&'static str, Vec<Gd<InputEvent>>)>,

    base: Base<Node>,
}

#[godot_api]
impl INode for EingabeKnoten {
    fn ready(&mut self) {
        let mut karte = InputMap::singleton();
        for (aktion, _, _) in HAUPTPERSON {
            let da = karte.action_get_events(aktion);
            let tasten = da.iter_shared().filter(|e| e.clone().try_cast::<InputEventKey>().is_ok()).collect();
            self.tasten.push((aktion, tasten));
        }
        for (aktion, griffe, _) in KATZE.iter().chain(&MENUE) {
            karte.add_action_ex(*aktion).deadzone(if matches!(griffe[0], Hoch | Runter) { 0.6 } else { 0.4 }).done();
        }
        // Im Menü gilt die ganze Tastatur, auch wenn sie gerade geteilt ist.
        for (aktion, von) in
            [("menue_links", 0), ("menue_rechts", 1), ("menue_hoch", 5), ("menue_runter", 6), ("menue_ok", 7)]
        {
            for taste in &self.tasten[von].1 {
                karte.action_add_event(aktion, taste);
            }
        }
        self.belegen();
        Input::singleton().signals().joy_connection_changed().connect_other(&*self, Self::angesteckt);
    }
}

#[godot_api]
impl EingabeKnoten {
    /// Jemand ist dazugekommen oder aufgestanden.
    #[signal]
    pub fn geaendert();
    /// Der Controller der Katze ist weg.
    #[signal]
    pub fn verloren();

    #[func]
    pub fn zu_zweit(&self) -> bool {
        self.katze.is_some()
    }

    /// Die Katze bekommt die Pfeiltasten.
    #[func]
    pub fn katze_an_tastatur(&mut self) {
        self.setze(Some(Womit::Tastatur));
    }

    /// Die Katze bekommt diesen Controller. `haelfte`: 0 ganz, -1 linker Joy-Con, 1 rechter Joy-Con.
    #[func]
    pub fn katze_an_pad(&mut self, nummer: i32, #[opt(default = 0)] haelfte: i32) {
        let teil = match haelfte {
            -1 => Teil::Links,
            1 => Teil::Rechts,
            _ => Teil::Ganz,
        };
        self.setze(Some(Womit::Pad(nummer, teil)));
    }

    #[func]
    pub fn allein(&mut self) {
        self.setze(None);
    }

    /// Wer im Menü nach der zweiten Person gefragt wird, meldet sich mit einem Druck auf dem Gerät, das die Katze
    /// spielen soll. Stimmt, wenn es geklappt hat.
    #[func]
    pub fn melden(&mut self, druck: Gd<InputEvent>) -> bool {
        if !druck.is_pressed() || druck.is_echo() {
            return false;
        }
        if let Ok(taste) = druck.clone().try_cast::<InputEventKey>() {
            if !TASTEN_DER_KATZE.contains(&taste.get_physical_keycode()) {
                return false;
            }
            self.setze(Some(Womit::Tastatur));
            return true;
        }
        let Ok(knopf) = druck.try_cast::<InputEventJoypadButton>() else {
            return false;
        };
        // SL und SR meldet ein Joy-Con-Paar als Paddel: rechts 1 und 3, links 2 und 4.
        let teil = match knopf.get_button_index() {
            JoyButton::PADDLE1 | JoyButton::PADDLE3 if ist_paar(knopf.get_device()) => Teil::Rechts,
            JoyButton::PADDLE2 | JoyButton::PADDLE4 if ist_paar(knopf.get_device()) => Teil::Links,
            _ => Teil::Ganz,
        };
        self.setze(Some(Womit::Pad(knopf.get_device(), teil)));
        true
    }

    /// Hängt ein Joy-Con-Paar dran, das sich zwei teilen könnten?
    #[func]
    pub fn paar_da(&self) -> bool {
        angeschlossen().into_iter().any(ist_paar)
    }

    fn setze(&mut self, katze: Option<Womit>) {
        if self.katze == katze {
            return;
        }
        self.katze = katze;
        self.belegen();
        self.signals().geaendert().emit();
    }

    fn angesteckt(&mut self, nummer: i64, da: bool) {
        self.belegen();
        if !da && matches!(self.katze, Some(Womit::Pad(nr, _)) if nr as i64 == nummer) {
            self.signals().verloren().emit();
        }
    }

    /// Verteilt alles neu.
    fn belegen(&self) {
        let mut karte = InputMap::singleton();
        let geteilte_tasten = self.katze == Some(Womit::Tastatur);
        for ((aktion, griffe, dazu), (_, tasten)) in HAUPTPERSON.iter().zip(&self.tasten) {
            karte.action_erase_events(*aktion);
            for taste in tasten {
                let von_der_katze = taste
                    .clone()
                    .try_cast::<InputEventKey>()
                    .is_ok_and(|t| TASTEN_DER_KATZE.contains(&t.get_physical_keycode()));
                if !(geteilte_tasten && von_der_katze) {
                    karte.action_add_event(*aktion, taste);
                }
            }
            for (pad, teil) in self.pads_der_hauptperson() {
                zuweisen(aktion, griffe, dazu, pad, teil);
            }
        }
        for (aktion, griffe, dazu) in KATZE {
            karte.action_erase_events(aktion);
            if let Some(Womit::Pad(pad, teil)) = self.katze {
                zuweisen(aktion, griffe, dazu, pad, teil);
            }
        }
        if geteilte_tasten {
            for (aktion, tasten) in TASTEN_KATZE {
                for t in tasten {
                    let mut taste = InputEventKey::new_gd();
                    taste.set_physical_keycode(*t);
                    karte.action_add_event(aktion, &taste);
                }
            }
        }
        for (aktion, griffe, dazu) in MENUE {
            knoepfe_weg(aktion);
            for (pad, teil) in self.pads_der_hauptperson() {
                zuweisen(aktion, griffe, dazu, pad, teil);
            }
            if let Some(Womit::Pad(pad, teil)) = self.katze {
                zuweisen(aktion, griffe, dazu, pad, teil);
            }
        }
        // Pause geht mit Plus und bei Nintendo auch mit Minus. Ein linker Joy-Con hat kein Plus.
        knoepfe_weg("pause");
        karte.action_add_event("pause", &ereignis(Druck::Knopf(JoyButton::START), -1));
        for pad in angeschlossen().into_iter().filter(|p| ist_nintendo(*p)) {
            karte.action_add_event("pause", &ereignis(Druck::Knopf(JoyButton::BACK), pad));
        }
    }

    /// Alles, was die Katze nicht hat. -1 steht für jeden Controller, auch für einen, der erst noch kommt.
    fn pads_der_hauptperson(&self) -> Vec<(i32, Teil)> {
        let Some(Womit::Pad(ihrs, teil)) = self.katze else {
            let mut alle = vec![(-1, Teil::Ganz)];
            alle.extend(angeschlossen().into_iter().filter(|p| ist_nintendo(*p)).map(|p| (p, Teil::Ganz)));
            return alle;
        };
        let mut rest: Vec<(i32, Teil)> =
            angeschlossen().into_iter().filter(|p| *p != ihrs).map(|p| (p, Teil::Ganz)).collect();
        match teil {
            Teil::Ganz => {}
            Teil::Links => rest.push((ihrs, Teil::Rechts)),
            Teil::Rechts => rest.push((ihrs, Teil::Links)),
        }
        rest
    }
}

fn angeschlossen() -> Vec<i32> {
    Input::singleton().get_connected_joypads().iter_shared().take(PADS).map(|p| p as i32).collect()
}

fn zuweisen(aktion: &str, griffe: &[Griff], dazu: &[Griff], pad: i32, teil: Teil) {
    let mut karte = InputMap::singleton();
    let dazu = if ist_nintendo(pad) { dazu } else { &[] };
    for griff in griffe.iter().chain(dazu) {
        for s in signale(*griff, teil) {
            karte.action_add_event(aktion, &ereignis(s, pad));
        }
    }
}

fn knoepfe_weg(aktion: &str) {
    let mut karte = InputMap::singleton();
    for e in karte.action_get_events(aktion).iter_shared() {
        if e.clone().try_cast::<InputEventKey>().is_err() {
            karte.action_erase_event(aktion, &e);
        }
    }
}

/// Welcher Knopf an dieser Stelle sitzt. Quer gehalten dreht sich ein Joy-Con: der linke gegen den Uhrzeigersinn,
/// der rechte mit ihm.
fn signale(griff: Griff, teil: Teil) -> Vec<Druck> {
    use Druck::{Achse, Knopf};
    match teil {
        Teil::Ganz => match griff {
            Links => vec![Knopf(JoyButton::DPAD_LEFT), Achse(JoyAxis::LEFT_X, -1.0)],
            Rechts => vec![Knopf(JoyButton::DPAD_RIGHT), Achse(JoyAxis::LEFT_X, 1.0)],
            Hoch => vec![Knopf(JoyButton::DPAD_UP), Achse(JoyAxis::LEFT_Y, -1.0)],
            Runter => vec![Knopf(JoyButton::DPAD_DOWN), Achse(JoyAxis::LEFT_Y, 1.0)],
            KnopfUnten => vec![Knopf(JoyButton::A)],
            KnopfRechts => vec![Knopf(JoyButton::B)],
            KnopfLinks => vec![Knopf(JoyButton::X)],
            KnopfOben => vec![Knopf(JoyButton::Y)],
        },
        Teil::Links => vec![match griff {
            Links => Achse(JoyAxis::LEFT_Y, -1.0),
            Rechts => Achse(JoyAxis::LEFT_Y, 1.0),
            Hoch => Achse(JoyAxis::LEFT_X, 1.0),
            Runter => Achse(JoyAxis::LEFT_X, -1.0),
            KnopfUnten => Knopf(JoyButton::DPAD_LEFT),
            KnopfRechts => Knopf(JoyButton::DPAD_DOWN),
            KnopfLinks => Knopf(JoyButton::DPAD_UP),
            KnopfOben => Knopf(JoyButton::DPAD_RIGHT),
        }],
        Teil::Rechts => vec![match griff {
            Links => Achse(JoyAxis::RIGHT_Y, 1.0),
            Rechts => Achse(JoyAxis::RIGHT_Y, -1.0),
            Hoch => Achse(JoyAxis::RIGHT_X, -1.0),
            Runter => Achse(JoyAxis::RIGHT_X, 1.0),
            KnopfUnten => Knopf(JoyButton::B),
            KnopfRechts => Knopf(JoyButton::Y),
            KnopfLinks => Knopf(JoyButton::A),
            KnopfOben => Knopf(JoyButton::X),
        }],
    }
}

fn ereignis(druck: Druck, pad: i32) -> Gd<InputEvent> {
    match druck {
        Druck::Knopf(k) => {
            let mut e = InputEventJoypadButton::new_gd();
            e.set_button_index(k);
            e.set_device(pad);
            e.upcast()
        }
        Druck::Achse(achse, wert) => {
            let mut e = InputEventJoypadMotion::new_gd();
            e.set_axis(achse);
            e.set_axis_value(wert);
            e.set_device(pad);
            e.upcast()
        }
    }
}

fn name(pad: i32) -> String {
    if pad < 0 { String::new() } else { Input::singleton().get_joy_name(pad).to_string() }
}

/// Pro Controller, Joy-Cons und alles, was sich als Switch-Controller meldet.
fn ist_nintendo(pad: i32) -> bool {
    let name = name(pad);
    ["Nintendo", "Joy-Con", "Switch", "Pro Controller"].iter().any(|n| name.contains(n))
}

/// Zwei Joy-Cons, die sich als ein Controller melden.
fn ist_paar(pad: i32) -> bool {
    let name = name(pad);
    name.contains("Joy-Con") && (name.contains("L/R") || name.contains("Combined"))
}

/// Ein einzelner linker Joy-Con meldet unter Linux elf Knöpfe. Godot erwartet dort achtzehn und findet deshalb keinen
/// wieder. Hier steht, welcher wo sitzt (Reihenfolge aus dem Treiber hid-nintendo). Das muss passieren, bevor Godot
/// die Controller sucht. Wer selbst schon etwas eingestellt hat, behält es.
pub fn linker_joycon() {
    const WO: &str = "SDL_GAMECONTROLLERCONFIG";
    const KNOEPFE: &str = "050000007e0500000620000001800000,Nintendo Switch Left Joy-Con,a:b9,b:b8,x:b7,y:b10,\
        start:b5,back:b0,leftshoulder:b2,rightshoulder:b4,leftstick:b6,leftx:a1,lefty:a0~,platform:Linux,";
    let eigene = std::env::var(WO).unwrap_or_default();
    // SAFETY: Beim Laden der Erweiterung liest noch niemand die Umgebung in einem anderen Faden.
    unsafe { std::env::set_var(WO, format!("{KNOEPFE}\n{eigene}")) };
}

pub fn eingabe() -> Gd<EingabeKnoten> {
    get_autoload_by_name("Eingabe")
}

pub fn zu_zweit() -> bool {
    eingabe().bind().zu_zweit()
}
