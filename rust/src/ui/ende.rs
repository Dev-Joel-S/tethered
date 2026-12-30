//! Der Titel. Nach dem ersten Abend steht er nur kurz da, dann geht es weiter. Am Schluss kommen „Zum Startmenü“ und
//! „Beenden“ dazu, und der lose Buchstabe ist nicht mehr an seinem Platz.

use godot::classes::tween::TweenProcessMode;
use godot::classes::tween::{EaseType, TransitionType};
use godot::classes::{CanvasLayer, ColorRect, ICanvasLayer, Input, Label, Sprite2D, VBoxContainer};
use godot::prelude::*;

use crate::faden::Faden;
use crate::hilfe::{Weg, blende, warte};
use crate::spiel::klang;
use crate::ui::schriftzug;

/// Oberkante des Schriftzugs.
const OBEN: f32 = 84.0;
const HELL: Color = Color::from_rgb(0.92, 0.94, 0.93);
/// Am Schluss ist es Morgen, und die Schrift steht dunkel davor.
const MORGEN: Color = Color::from_rgb(0.9, 0.88, 0.78);
/// Ist er im Tal geblieben, ist es grün.
const GRUEN: Color = Color::from_rgb(0.82, 0.91, 0.77);
const DUNKEL: Color = Color::from_rgb(0.12, 0.16, 0.21);
const MATT: Color = Color::from_rgb(0.56, 0.58, 0.56);

#[derive(GodotClass)]
#[class(init, base = CanvasLayer)]
pub struct Ende {
    /// „mitte“ zeigt nur den Titel und geht dann weiter. „tal“ ist das Ende, wenn er geblieben ist.
    #[var]
    pub einstieg: GString,
    /// 0 = Zum Startmenü, 1 = Beenden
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
            self.base().get_node_as::<ColorRect>("Grund").set_color(if self.im_tal() { GRUEN } else { MORGEN });
        }
        if self.im_tal() {
            // Die Musik von eben spielt weiter, und die Vögel auch.
            klang::umgebung("tal_schleife", 3.0, -10.0);
        } else {
            klang::umgebung("wind_schleife", 5.0, -8.0);
            klang::musik("", 0.0, 0.0);
            klang::spiele("schluss", -6.0, 1.0, 0.0);
        }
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
        if input.is_action_just_pressed("menue_hoch") || input.is_action_just_pressed("menue_runter") {
            self.wahl = 1 - self.wahl;
            self.zeigen();
            klang::spiele("auswahl", -14.0, 1.0, 0.0);
        } else if input.is_action_just_pressed("menue_ok") {
            self.offen = false;
            klang::spiele("gewaehlt", -12.0, 1.0, 0.0);
            let wohin = if self.wahl == 0 { "titelbild" } else { "beenden" };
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

    fn im_tal(&self) -> bool {
        self.einstieg == "tal"
    }

    fn titel_bauen(&mut self) {
        let mitte = self.mitte();
        let lose = if mitte { None } else { Some(Vector2::new(434.0, 224.0)) };
        let farbe = if mitte { HELL } else { DUNKEL };
        let zug = schriftzug::baue(&self.titel, OBEN, farbe, lose);
        if self.im_tal() {
            // Hier ist er schon ab und liegt im Gras.
            if let Some((mut b, mut f)) = zug.lose {
                f.hide();
                let ort = b.get_position();
                b.set_position(ort + Vector2::new(0.0, 7.0));
                b.set_region_rect(zug.schief);
            }
            return;
        }
        if let Some((b, f)) = zug.lose {
            let ich = self.to_gd();
            godot::task::spawn(async move {
                let _ = Self::abreissen(ich, b, f, zug.schief).await;
            });
        }
    }

    /// Der Faden reißt, der Buchstabe rutscht ein Stück ab und bleibt schief stehen.
    async fn abreissen(ich: Gd<Self>, mut b: Gd<Sprite2D>, mut f: Gd<Faden>, schief: Rect2) -> Result<(), Weg> {
        warte(&ich, 2.4).await?;
        f.bind_mut().reissen();
        klang::spiele("faden_riss", -17.0, 1.2, 0.0);
        warte(&ich, 0.25).await?;
        f.bind_mut().loslassen();
        let unten = b.get_position().y + 7.0;
        let mut t = b.create_tween();
        t.set_process_mode(TweenProcessMode::PHYSICS);
        let mut fall = t.tween_property(&b, "position:y", &unten.to_variant(), 0.35);
        fall.set_trans(TransitionType::BOUNCE);
        fall.set_ease(EaseType::OUT);
        warte(&ich, 0.13).await?;
        b.set_region_rect(schief);
        Ok(())
    }

    fn zeigen(&mut self) {
        for (i, k) in self.auswahl.get_children().iter_shared().enumerate() {
            if let Ok(mut zeile) = k.try_cast::<Label>() {
                zeile.set_modulate(if i == self.wahl { DUNKEL } else { MATT });
            }
        }
    }
}
