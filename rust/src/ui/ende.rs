//! Der Titel. Nach dem ersten Abend steht er nur kurz da, dann geht es weiter. Am Schluss kommen „Von vorn“ und
//! „Beenden“ dazu, und der lose Buchstabe ist nicht mehr an seinem Platz.

use godot::classes::tween::TweenProcessMode;
use godot::classes::tween::{EaseType, TransitionType};
use godot::classes::{
    CanvasLayer, ColorRect, FileAccess, ICanvasLayer, Input, Json, Label, Sprite2D, Texture2D, VBoxContainer,
};
use godot::prelude::*;

use crate::faden::Faden;
use crate::hilfe::{Weg, blende, lade_szene, warte, zahl};
use crate::spiel::klang;

/// Oberkante und Höhe des Schriftzugs. Gezeichnet wird er von werkzeuge/schriftzug.py.
const OBEN: f32 = 84.0;
const HOCH: f32 = 33.0;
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
        klang::musik("", 0.0, 0.0);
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
        if input.is_action_just_pressed("menue_hoch") || input.is_action_just_pressed("menue_runter") {
            self.wahl = 1 - self.wahl;
            self.zeigen();
            klang::spiele("auswahl", -14.0, 1.0, 0.0);
        } else if input.is_action_just_pressed("menue_ok") {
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
        let mitte = self.mitte();
        let blatt: Gd<Texture2D> = load("res://assets/grafik/titel.png");
        let text = FileAccess::get_file_as_string("res://assets/grafik/titel.json");
        let glyphen: Vec<Glyphe> =
            Json::parse_string(&text).to::<VarArray>().iter_shared().map(|g| Glyphe::lies(&g)).collect();
        let (schief, wort) = glyphen.split_last().expect("titel.json ist leer.");
        let letzter = &wort[wort.len() - 1];
        let links = (240.0 - (letzter.x + letzter.breite) / 2.0).round();
        for (i, g) in wort.iter().enumerate() {
            let liegt = i == LOSE && !mitte;
            let mut b = Sprite2D::new_alloc();
            b.set_centered(false);
            b.set_texture(&blatt);
            b.set_region_enabled(true);
            b.set_region_rect(if liegt { schief.teil() } else { g.teil() });
            b.set_self_modulate(if mitte { HELL } else { DUNKEL });
            b.set_position(if liegt { Vector2::new(434.0, 224.0) } else { Vector2::new(links + g.x, OBEN + g.oben) });
            self.titel.add_child(&b);
            if liegt {
                continue;
            }
            let mut f = lade_szene("res://faden/faden.tscn").cast::<Faden>();
            {
                let mut faden = f.bind_mut();
                faden.set_laenge(160.0);
                faden.spannung = 0.35 + 0.08 * (i % 3) as f32;
                faden.verblassen_ab = 0.3;
                faden.riss = 0.7;
            }
            f.set_z_index(1);
            f.set_position(Vector2::new(g.haken + 0.5, 0.0));
            b.add_child(&f);
            if i == LOSE {
                let ich = self.to_gd();
                let teil = schief.teil();
                godot::task::spawn(async move {
                    let _ = Self::abreissen(ich, b, f, teil).await;
                });
            }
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

/// Wo ein Buchstabe im Schriftzug steht.
struct Glyphe {
    x: f32,
    breite: f32,
    oben: f32,
    /// Dort sitzt der Faden, von der linken Kante gemessen.
    haken: f32,
}

impl Glyphe {
    fn lies(roh: &Variant) -> Glyphe {
        let d: VarDictionary = roh.to();
        let z = |name: &str| zahl(&d.at(name));
        Glyphe { x: z("x"), breite: z("breite"), oben: z("oben"), haken: z("haken") }
    }

    fn teil(&self) -> Rect2 {
        Rect2::from_components(self.x, self.oben, self.breite, HOCH - self.oben)
    }
}
