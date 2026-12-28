//! Die Klippe. Der Ursprung liegt genau auf der Kante.
//! Die Hauptperson rennt im Nebel darüber hinaus. Der Faden fängt sie auf und wirft sie zurück an die Wand. Dort hängt
//! sie, greift nach dem Ast, und der Ast bricht.

use godot::classes::tween::{EaseType, TransitionType, TweenProcessMode};
use godot::classes::{Area2D, CpuParticles2D, Input, Polygon2D, Sprite2D, Texture2D, Time};
use godot::prelude::*;

use crate::daten::Palette;
use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::hilfe::{self, Weg, mit_alpha, noch_da, sanft};
use crate::kamera::Kamera;
use crate::spiel::klang;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Lage {
    #[default]
    Ruhe,
    Rutscht,
    Haengt,
    AmAst,
    Vorbei,
}

/// Bei diesen Zugständen knarrt der Ast.
const KNARREN: [f32; 4] = [0.12, 0.4, 0.65, 0.85];

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Klippe {
    /// So lange muss man ziehen, bis der Ast nachgibt.
    #[export]
    #[init(val = 2.8)]
    pub ziehdauer: f32,

    #[var]
    pub lage: Lage,
    hauptperson: Option<Gd<Hauptperson>>,
    kamera: Option<Gd<Kamera>>,
    zug: f32,
    knarr: usize,
    haengezeit: f32,
    haengeplatz: Vector2,

    #[init(node = "Ast")]
    ast: OnReady<Gd<Node2D>>,
    #[init(node = "Ast/Bild")]
    ast_bild: OnReady<Gd<Sprite2D>>,
    #[init(node = "AstStueck")]
    ast_stueck: OnReady<Gd<Sprite2D>>,
    #[init(node = "Abgrund")]
    abgrund: OnReady<Gd<Polygon2D>>,
    #[init(node = "Tiefe")]
    tiefe: OnReady<Gd<Sprite2D>>,
    #[init(node = "Nebelbank")]
    nebelbank: OnReady<Gd<Node2D>>,
    #[init(node = "Steine")]
    steine: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "Laub")]
    laub: OnReady<Gd<CpuParticles2D>>,
    #[init(node = "Rutschstelle")]
    rutschstelle: OnReady<Gd<Area2D>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Klippe {
    fn ready(&mut self) {
        self.rutschstelle.signals().body_entered().connect_other(&*self, Self::bei_betreten);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let Some(hauptperson) = self.hauptperson.clone() else {
            return;
        };
        match self.lage {
            Lage::Haengt => {
                self.haengezeit += delta;
                zeige(&hauptperson, "haengen", 1.0);
                // Der Ast wippt über ihm, mehr Hinweis gibt es nicht.
                let wippen = (self.haengezeit * 2.4).sin() * 0.03;
                self.ast.set_rotation(wippen);
                if self.haengezeit % 3.0 < delta {
                    klang::spiele("ast_knarren", -20.0, 1.3, 0.1);
                }
                if self.haengezeit > 0.7 && zieht() {
                    self.lage = Lage::AmAst;
                    klang::spiele("greifen", -5.0, 1.0, 0.0);
                }
            }
            Lage::AmAst => self.am_ast(hauptperson, delta),
            _ => {}
        }
    }
}

#[godot_api]
impl Klippe {
    #[signal]
    pub fn abgestuerzt();

    #[func]
    pub fn einfaerben(&mut self, palette: Gd<Palette>) {
        let palette = palette.bind();
        let f = palette.nebel;
        let durchsichtig = mit_alpha(f, 0.0);
        self.abgrund.set_vertex_colors(&PackedColorArray::from([durchsichtig, f, f, f, f, durchsichtig]));
        self.tiefe.set_modulate(f.lerp(palette.fern, 0.6));
        for k in self.nebelbank.get_children().iter_shared() {
            if let Ok(mut bank) = k.try_cast::<Sprite2D>() {
                bank.set_self_modulate(mit_alpha(f, 0.92));
            }
        }
    }

    fn bei_betreten(&mut self, koerper: Gd<Node2D>) {
        if self.lage != Lage::Ruhe {
            return;
        }
        let Ok(hauptperson) = koerper.try_cast::<Hauptperson>() else {
            return;
        };
        self.lage = Lage::Rutscht;
        self.hauptperson = Some(hauptperson);
        let kamera = self.base().get_viewport().and_then(|v| v.get_camera_2d());
        self.kamera = kamera.and_then(|k| k.try_cast().ok());
        let ich = self.to_gd();
        let _frei = self.base_mut();
        godot::task::spawn(async move {
            let _ = Self::abrutschen(ich).await;
        });
    }

    fn wackeln(&mut self, staerke: f32, dauer: f32) {
        if let Some(kamera) = &mut self.kamera {
            kamera.bind_mut().wackeln(staerke, dauer);
        }
    }

    async fn abrutschen(mut ich: Gd<Self>) -> Result<(), Weg> {
        let kante = ich.get_global_position();
        let mut hauptperson = ich.bind().hauptperson.clone().ok_or(Weg)?;
        {
            let mut hauptperson = hauptperson.bind_mut();
            hauptperson.fuehren();
            hauptperson.blick = 1.0;
        }
        zeige(&hauptperson, "rennen", 1.0);
        klang::spiele("schritt_kies", -2.0, 0.8, 0.0);
        if let Some(mut kamera) = ich.bind().kamera.clone() {
            kamera.bind_mut().schaue_auf(kante + Vector2::new(28.0, 26.0), 1.0, 1.4);
        }
        ich.bind_mut().steine.restart();
        let nebelbank = ich.bind().nebelbank.clone();
        ich.create_tween().tween_property(&nebelbank, "modulate:a", &0.0.to_variant(), 2.2);
        // Noch ein, zwei Schritte, dann ist da nichts mehr.
        let weit = (kante.x + 5.0 - hauptperson.get_global_position().x).max(1.0);
        let am_rand = Vector2::new(kante.x + 5.0, kante.y.min(hauptperson.get_global_position().y));
        bewege(&ich, &hauptperson, am_rand, weit / 112.0, None).await?;
        zeige(&hauptperson, "fall", 1.0);
        klang::spiele("holz_splittern", -18.0, 0.6, 0.0);
        bewege(&ich, &hauptperson, kante + Vector2::new(31.0, 52.0), 0.4, Some(EaseType::IN)).await?;
        // Der Faden ist zu Ende. Er hält, und er reißt ihn zurück.
        if let Some(mut faden) = hauptperson.bind().faden.clone() {
            faden.bind_mut().spannung = 1.0;
        }
        klang::spiele("faden_dehnen", -5.0, 0.8, 0.0);
        ich.bind_mut().wackeln(4.0, 0.3);
        bewege(&ich, &hauptperson, kante + Vector2::new(9.0, 26.0), 0.3, Some(EaseType::OUT)).await?;
        {
            let mut hauptperson = hauptperson.bind_mut();
            hauptperson.haengen_an(kante, -1.0);
            hauptperson.zustand = Zustand::Gefuehrt;
        }
        klang::spiele("landung", -4.0, 0.8, 0.0);
        klang::umgebung("klippe_schleife", 1.5, 0.0);
        let mut klippe = ich.bind_mut();
        klippe.haengeplatz = hauptperson.get_global_position();
        klippe.wackeln(3.0, 0.35);
        klippe.lage = Lage::Haengt;
        Ok(())
    }

    fn am_ast(&mut self, mut hauptperson: Gd<Hauptperson>, delta: f32) {
        self.zug = if zieht() { self.zug + delta / self.ziehdauer } else { (self.zug - delta * 0.35).max(0.08) };
        let t = self.zug.clamp(0.0, 1.0);
        if t < 0.22 {
            zeige(&hauptperson, "ast", 1.0);
        } else {
            zeige(&hauptperson, "zug", 0.0);
            let bild = (((t - 0.22) / 0.78 * 6.0) as i32).clamp(0, 5);
            let mut koerper = hauptperson.bind().koerper.clone();
            koerper.set_frame(bild);
        }
        let uhr = Time::singleton().get_ticks_msec() as f64 * 0.05;
        let zittern = uhr.sin() as f32 * t * 0.6;
        let weg = Vector2::new(3.0 * sanft(0.0, 0.25, t) + zittern, -13.0 * sanft(0.05, 1.0, t));
        hauptperson.set_global_position(self.haengeplatz + weg);
        self.ast.set_rotation(0.02 + 0.2 * t + zittern * 0.01);
        if KNARREN.get(self.knarr).is_some_and(|ab| self.zug > *ab) {
            self.knarr += 1;
            let n = self.knarr as f32;
            klang::spiele("ast_knarren", -9.0 + 2.0 * n, 1.0 + 0.08 * n, 0.05);
            self.wackeln(0.6 * n, 0.25);
            self.laub.restart();
        }
        if self.zug >= 1.0 {
            self.brechen(hauptperson);
        }
    }

    fn brechen(&mut self, hauptperson: Gd<Hauptperson>) {
        self.lage = Lage::Vorbei;
        klang::spiele("ast_bruch", 0.0, 1.0, 0.0);
        self.wackeln(5.0, 0.4);
        self.ast_bild.set_texture(&load::<Texture2D>("res://assets/grafik/wald/ast_bruch.png"));
        self.ast.set_rotation(0.0);
        self.ast_stueck.show();
        zeige(&hauptperson, "fall", 1.0);
        let stueck = self.ast_stueck.clone();
        let tief = (hauptperson.get_global_position().y + 170.0).to_variant();
        let tiefer = (stueck.get_position().y + 190.0).to_variant();
        let ich = self.to_gd();
        let mut knoten = self.base_mut();
        let mut t = knoten.create_tween();
        t.set_process_mode(TweenProcessMode::PHYSICS);
        t.set_parallel();
        t.set_ease(EaseType::IN);
        t.set_trans(TransitionType::QUAD);
        t.tween_property(&hauptperson, "global_position:y", &tief, 0.62);
        t.tween_property(&stueck, "position:y", &tiefer, 0.62);
        t.tween_property(&stueck, "rotation", &1.1.to_variant(), 0.62);
        godot::task::spawn(async move {
            if hilfe::warte(&ich, 0.34).await.is_ok() {
                ich.signals().abgestuerzt().emit();
            }
        });
    }
}

/// Bringt ihn von hier nach dort. Fällt er, wird es nach unten schneller, zur Seite bleibt es gleich.
async fn bewege(
    ich: &Gd<Klippe>,
    hauptperson: &Gd<Hauptperson>,
    wohin: Vector2,
    dauer: f32,
    fall: Option<EaseType>,
) -> Result<(), Weg> {
    let mut knoten = ich.clone();
    let mut t = knoten.create_tween();
    t.set_process_mode(TweenProcessMode::PHYSICS);
    t.set_parallel();
    t.tween_property(hauptperson, "global_position:x", &wohin.x.to_variant(), dauer as f64);
    let mut y = t.tween_property(hauptperson, "global_position:y", &wohin.y.to_variant(), dauer as f64);
    if let Some(wie) = fall {
        y.set_trans(TransitionType::QUAD);
        y.set_ease(wie);
    }
    t.signals().finished().to_fallible_future().await.map_err(|_| Weg)?;
    noch_da(ich)
}

fn zeige(hauptperson: &Gd<Hauptperson>, bewegung: &str, tempo: f32) {
    let mut koerper = hauptperson.bind().koerper.clone();
    koerper.bind_mut().zeige(bewegung, tempo);
}

fn zieht() -> bool {
    let input = Input::singleton();
    input.is_action_pressed("hochziehen") || input.is_action_pressed("springen")
}
