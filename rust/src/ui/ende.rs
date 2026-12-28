//! Der Titel. Nach dem ersten Abend steht er nur kurz da, dann geht es weiter. Am Schluss kommen „Von vorn“ und
//! „Beenden“ dazu, und der lose Buchstabe ist nicht mehr an seinem Platz.

use godot::classes::tween::{EaseType, TransitionType};
use godot::classes::{CanvasLayer, ColorRect, ICanvasLayer, Input, Label, VBoxContainer};
use godot::prelude::*;

use crate::faden::Faden;
use crate::hilfe::{Weg, blende, lade_szene, warte};
use crate::spiel::klang;
use crate::ui::{schrift, textbreite};

const TITEL: &str = "Tethered";
const GROSS: i32 = 40;
const HELL: Color = Color::from_rgb(0.92, 0.94, 0.93);
/// Am Schluss ist es Morgen, und die Schrift steht dunkel davor.
const MORGEN: Color = Color::from_rgb(0.9, 0.88, 0.78);
const DUNKEL: Color = Color::from_rgb(0.12, 0.16, 0.21);
const MATT: Color = Color::from_rgb(0.56, 0.58, 0.56);
/// Dieser Buchstabe hängt an nichts.
const LOSE: usize = 4;

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Ende {
    /// „mitte“ zeigt nur den Titel und geht dann weiter.
    #[var]
    pub einstieg: GString,
    /// 0 = Von vorn, 1 = Beenden
    wahl: usize,
    offen: bool,
    #[init(node = "Auswahl")]
    auswahl: OnReady<Gd<VBoxContainer>>,
    #[init(node = "Titel")]
    titel: OnReady<Gd<Node2D>>,

    base: Base<CanvasLayer>,
}

#[godot_api]
impl ICanvasLayer for Ende {
    fn ready(&mut self) {
        if !self.mitte() {
            self.base().get_node_as::<ColorRect>("Grund").set_color(MORGEN);
        }
        klang::umgebung("wind_schleife", 5.0, -8.0);
        klang::spiele("schluss", -6.0, 1.0, 0.0);
        self.titel_bauen();
        self.auswahl.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
        self.zeigen();
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::oeffnen(ich).await;
        });
    }

    fn process(&mut self, _delta: f64) {
        if !self.offen || self.base().get_tree().is_paused() {
            return;
        }
        let input = Input::singleton();
        if input.is_action_just_pressed("auswahl_hoch") || input.is_action_just_pressed("auswahl_runter") {
            self.wahl = 1 - self.wahl;
            self.zeigen();
            klang::spiele("auswahl", -14.0, 1.0, 0.0);
        } else if input.is_action_just_pressed("bestaetigen") {
            self.offen = false;
            klang::spiele("gewaehlt", -12.0, 1.0, 0.0);
            let wohin = if self.wahl == 0 { "anfang" } else { "beenden" };
            self.signals().weiter().emit(wohin, Color::BLACK, 1.2, 2.5);
        }
    }
}

#[godot_api]
impl Ende {
    #[signal]
    fn weiter(szenenname: GString, farbe: Color, raus: f32, rein: f32);

    async fn oeffnen(mut ich: Gd<Self>) -> Result<(), Weg> {
        if ich.bind().mitte() {
            warte(&ich, 7.5).await?;
            ich.signals().weiter().emit("wieder", Color::BLACK, 2.2, 3.0);
            return Ok(());
        }
        warte(&ich, 4.0).await?;
        ich.bind_mut().offen = true;
        let auswahl = ich.bind().auswahl.clone();
        blende(&ich, &auswahl, "modulate:a", 1.0.to_variant(), 1.2).await
    }

    fn mitte(&self) -> bool {
        self.einstieg == "mitte"
    }

    fn titel_bauen(&mut self) {
        let farbe = if self.mitte() { HELL } else { DUNKEL };
        let schrift = schrift();
        let mut x = (240.0 - textbreite(&schrift, TITEL, GROSS) / 2.0).round();
        for (i, zeichen) in TITEL.chars().enumerate() {
            let text = zeichen.to_string();
            let mut b = Label::new_alloc();
            b.set_text(&text);
            b.add_theme_font_override("font", &schrift);
            b.add_theme_font_size_override("font_size", GROSS);
            b.add_theme_color_override("font_color", farbe);
            b.set_position(Vector2::new(x, 84.0));
            self.titel.add_child(&b);
            if i == LOSE && self.mitte() {
                self.fallen(&b);
            } else if i == LOSE {
                b.set_position(Vector2::new(434.0, 214.0));
            } else {
                let mut f = lade_szene("res://faden/faden.tscn").cast::<Faden>();
                {
                    let mut faden = f.bind_mut();
                    faden.set_laenge(160.0);
                    faden.spannung = 0.35 + 0.08 * (i % 3) as f32;
                    faden.verblassen_ab = 0.3;
                }
                f.set_z_index(1);
                // Oberkante des Buchstabens: Kleine beginnen tiefer als große.
                let oben = if "Tthd".contains(zeichen) { 92.0 } else { 100.0 };
                f.set_position(Vector2::new(x + aufhaengung(zeichen), oben));
                self.titel.add_child(&f);
            }
            x += textbreite(&schrift, &text, GROSS);
        }
    }

    /// Der lose Buchstabe rutscht ein Stück ab und bleibt schief stehen.
    fn fallen(&mut self, b: &Gd<Label>) {
        let unten = b.get_position().y + 8.0;
        let mut t = self.base_mut().create_tween();
        t.tween_interval(1.9);
        let mut fall = t.tween_property(b, "position:y", &unten.to_variant(), 0.35);
        fall.set_trans(TransitionType::BOUNCE);
        fall.set_ease(EaseType::OUT);
    }

    fn zeigen(&mut self) {
        for (i, k) in self.auswahl.get_children().iter_shared().enumerate() {
            if let Ok(mut zeile) = k.try_cast::<Label>() {
                zeile.set_modulate(if i == self.wahl { DUNKEL } else { MATT });
            }
        }
    }
}

/// Dort sitzt der Faden, gemessen von der linken Kante des Buchstabens.
fn aufhaengung(zeichen: char) -> f32 {
    match zeichen {
        'T' => 10.0,
        'h' => 2.0,
        't' | 'r' => 6.0,
        'd' => 14.0,
        _ => 8.0,
    }
}
