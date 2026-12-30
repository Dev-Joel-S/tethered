//! Einstieg. Lädt Gebiete und Cutscenes, blendet dazwischen, kümmert sich um Fenster und Menü.

use godot::classes::input::MouseMode;
use godot::classes::{ColorRect, INode, Input, InputEvent, InputEventKey, Node, Os};
use godot::global::Key;
use godot::prelude::*;

use crate::hilfe::{self, Weg, blende, lade_szene, mit_alpha};
use crate::spiel::{eingabe, einstellungen, klang, spielstand};
use crate::ui::menue::Menue;

struct Eintrag {
    name: &'static str,
    pfad: &'static str,
    /// Springt mitten hinein, nur für Testsprünge.
    einstieg: &'static str,
}

const fn eintrag(name: &'static str, pfad: &'static str, einstieg: &'static str) -> Eintrag {
    Eintrag { name, pfad, einstieg }
}

/// Reihenfolge des Abschnitts. In Testversionen springen die Zifferntasten hierher.
const SZENEN: [Eintrag; 26] = [
    eintrag("aufbruch", "res://gebiete/aufbruch.tscn", ""),
    eintrag("wald", "res://gebiete/wald.tscn", ""),
    eintrag("klippe", "res://gebiete/wald.tscn", "klippe"),
    eintrag("sturz", "res://cutscenes/sturz.tscn", ""),
    eintrag("aufprall", "res://gebiete/leere.tscn", ""),
    eintrag("leere", "res://gebiete/leere.tscn", "leere"),
    eintrag("forst", "res://gebiete/forst.tscn", ""),
    eintrag("verfall", "res://gebiete/verfall.tscn", ""),
    eintrag("haeuser", "res://gebiete/haeuser.tscn", ""),
    eintrag("stadt", "res://gebiete/stadt.tscn", ""),
    eintrag("treppe", "res://gebiete/stadt.tscn", "treppe"),
    eintrag("titel", "res://ui/ende.tscn", "mitte"),
    eintrag("wieder", "res://gebiete/stadt.tscn", "wieder"),
    eintrag("neubau", "res://gebiete/neubau.tscn", ""),
    eintrag("land", "res://gebiete/land.tscn", ""),
    eintrag("sumpf", "res://gebiete/sumpf.tscn", ""),
    eintrag("gebirge", "res://gebiete/gebirge.tscn", ""),
    eintrag("versunken", "res://gebiete/versunken.tscn", ""),
    eintrag("tal", "res://gebiete/tal.tscn", ""),
    eintrag("ende", "res://ui/ende.tscn", ""),
    eintrag("bleiben", "res://ui/ende.tscn", "tal"),
    eintrag("terrasse", "res://gebiete/stadt.tscn", "terrasse"),
    eintrag("zurueck", "res://gebiete/neubau.tscn", "zurueck"),
    eintrag("daheim", "res://gebiete/stadt.tscn", "daheim"),
    eintrag("wohnung", "res://gebiete/neubau.tscn", "wohnung"),
    eintrag(TITELBILD, "res://ui/titelbild.tscn", ""),
];
/// Davor liegt das Menü.
const TITELBILD: &str = "titelbild";

/// Ab hier ist die Hauptperson frei und verletzt.
const NACH_DEM_STURZ: usize = 4;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct Haupt {
    /// Szene, mit der es losgeht.
    #[export]
    #[init(val = TITELBILD.into())]
    pub start: GString,

    #[var]
    pub aktuell: Option<Gd<Node>>,
    #[var]
    pub aktueller_name: GString,
    wechselt: bool,

    #[init(node = "Buehne")]
    buehne: OnReady<Gd<Node>>,
    #[init(node = "Blende/Flaeche")]
    blende: OnReady<Gd<ColorRect>>,
    #[init(node = "Menue")]
    menue: OnReady<Gd<Menue>>,

    base: Base<Node>,
}

#[godot_api]
impl INode for Haupt {
    fn ready(&mut self) {
        let mut baum = self.base().get_tree();
        baum.set_auto_accept_quit(false);
        // Nicht über on_notification: Beim Ändern des Fensters kämen die Nachrichten mitten in den
        // eigenen Funktionen an, und Rust erlaubt keinen doppelten Zugriff.
        let fenster = baum.get_root();
        fenster.signals().close_requested().connect_other(&*self, |ich: &mut Self| ich.beenden());
        self.menue.signals().beenden_gewaehlt().connect_other(&*self, |ich: &mut Self| ich.beenden());
        self.menue.signals().weiter_gewaehlt().connect_other(&*self, |ich: &mut Self, stand| ich.weiterspielen(stand));
        self.menue.signals().neu_gewaehlt().connect_other(&*self, |ich: &mut Self, stand| ich.neues_spiel(stand));
        self.menue.signals().startmenue_gewaehlt().connect_other(&*self, |ich: &mut Self| {
            if !ich.wechselt {
                ich.wechseln(TITELBILD.to_string(), Color::BLACK, 0.6, 2.5);
            }
        });
        // Ist der Controller der Katze weg, wartet das Spiel.
        eingabe::eingabe().signals().verloren().connect_other(&*self, |ich: &mut Self| {
            if !ich.wechselt && !ich.menue.is_visible() {
                ich.menue.bind_mut().oeffnen();
            }
        });
        einstellungen::laden();
        // Gespielt wird mit Tasten oder Gamepad, der Zeiger stünde nur im Bild. Im Menü ist er da.
        Input::singleton().set_mouse_mode(MouseMode::HIDDEN);
        self.blende.set_color(Color::BLACK);
        self.wechseln(self.start.to_string(), Color::BLACK, 0.0, 2.5);
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if event.is_action_pressed("vollbild") {
            einstellungen::aendern(|w| w.vollbild = !w.vollbild);
        } else if event.is_action_pressed("pause") && !self.wechselt {
            self.menue.bind_mut().oeffnen();
        } else if Os::singleton().is_debug_build()
            && event.is_pressed()
            && !event.is_echo()
            && let Ok(taste) = event.try_cast::<InputEventKey>()
        {
            // 1 bis 9, danach die Tasten rechts daneben: 0, ß, die nächste und die Rücktaste.
            let nummer = match taste.get_physical_keycode() {
                Key::KEY_0 => 9,
                Key::MINUS => 10,
                Key::EQUAL => 11,
                Key::BACKSPACE => 12,
                // Nur die Ziffern. Sonst zählen auch Buchstaben, und A springt auf die Terrasse, statt nach links zu laufen.
                t if (Key::KEY_1.ord()..=Key::KEY_9.ord()).contains(&t.ord()) => t.ord() - Key::KEY_1.ord(),
                _ => return,
            };
            if (0..SZENEN.len() as i32).contains(&nummer) {
                self.testsprung(nummer as usize);
            }
        }
    }
}

#[godot_api]
impl Haupt {
    /// Erst Ruhe, dann zu: So bleibt beim Beenden nichts offen.
    fn beenden(&mut self) {
        let mut baum = self.base().get_tree();
        let klang = klang::klang();
        klang.clone().bind_mut().still();
        godot::task::spawn(async move {
            if klang.signals().verstummt().to_fallible_future().await.is_ok() {
                baum.quit();
            }
        });
    }

    /// Dort weiter, wo dieser Stand aufgehört hat.
    fn weiterspielen(&mut self, nummer: i32) {
        if self.wechselt {
            return;
        }
        let mut stand = spielstand::spielstand();
        stand.bind_mut().stand = nummer;
        let da = stand.bind_mut().laden();
        let szene = stand.bind().weiter_bei().to_string();
        if da && SZENEN.iter().any(|s| s.name == szene) {
            self.wechseln(szene, Color::BLACK, 0.6, 0.1);
        } else {
            self.neues_spiel(nummer);
        }
    }

    /// Lag auf dem Platz schon etwas, bleibt es liegen, bis er im Wald ist.
    fn neues_spiel(&mut self, nummer: i32) {
        if self.wechselt {
            return;
        }
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            stand.stand = nummer;
            stand.neu_beginnen();
        }
        self.wechseln(SZENEN[0].name.to_string(), Color::BLACK, 0.6, 2.5);
    }

    fn testsprung(&mut self, nummer: usize) {
        if self.wechselt {
            return;
        }
        {
            let mut stand = spielstand::spielstand();
            let mut stand = stand.bind_mut();
            stand.neu_beginnen();
            if nummer >= NACH_DEM_STURZ {
                stand.frei = true;
                stand.verletzung = (1.0 - 0.3 * (nummer - NACH_DEM_STURZ) as f32).clamp(0.0, 1.0);
            }
        }
        self.wechseln(SZENEN[nummer].name.to_string(), Color::BLACK, 0.3, 0.6);
    }

    /// Wechselt mit einer Blende in der angegebenen Farbe zur nächsten Szene.
    fn wechseln(&mut self, name: String, farbe: Color, raus: f32, rein: f32) {
        let Some(eintrag) = SZENEN.iter().find(|s| s.name == name) else {
            godot_error!("Unbekannte Szene: {name}");
            return;
        };
        self.wechselt = true;
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::ueberblenden(ich, eintrag, farbe, raus, rein).await;
        });
    }

    async fn ueberblenden(mut ich: Gd<Self>, neu: &Eintrag, farbe: Color, raus: f32, rein: f32) -> Result<(), Weg> {
        let mut flaeche = ich.bind().blende.clone();
        if raus > 0.0 {
            let deckung = flaeche.get_color().a;
            flaeche.set_color(mit_alpha(farbe, deckung));
            blende(&ich, &flaeche, "color:a", 1.0.to_variant(), raus as f64).await?;
        } else {
            flaeche.set_color(mit_alpha(farbe, 1.0));
        }
        let alt = ich.bind_mut().aktuell.take();
        if let Some(mut alt) = alt {
            let weg = alt.signals().tree_exited().to_fallible_future();
            alt.queue_free();
            weg.await.map_err(|_| Weg)?;
            hilfe::noch_da(&ich)?;
        }

        spielstand::spielstand().bind_mut().ankommen(neu.name.into());
        let mut szene = lade_szene(neu.pfad);
        if !neu.einstieg.is_empty() {
            szene.set("einstieg", &neu.einstieg.to_variant());
        }
        if szene.has_signal("weiter") {
            szene.connect("weiter", &ich.callable("bei_weiter"));
        }
        let mut buehne = {
            let mut haupt = ich.bind_mut();
            haupt.aktuell = Some(szene.clone());
            haupt.aktueller_name = neu.name.into();
            haupt.buehne.clone()
        };
        buehne.add_child(&szene);
        ich.bind_mut().wechselt = false;
        if neu.name == TITELBILD {
            spielstand::spielstand().bind_mut().neu_beginnen();
            let mut menue = ich.bind().menue.clone();
            menue.bind_mut().oeffnen_am_anfang();
        }
        blende(&ich, &flaeche, "color:a", 0.0.to_variant(), rein as f64).await
    }

    /// Gebiete und Cutscenes melden sich hier, wenn sie fertig sind.
    #[func]
    fn bei_weiter(&mut self, name: String, farbe: Color, raus: f32, rein: f32) {
        if self.wechselt {
            return;
        }
        match name.as_str() {
            "beenden" => self.beenden(),
            _ => self.wechseln(name, farbe, raus, rein),
        }
    }
}
