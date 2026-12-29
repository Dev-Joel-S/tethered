//! Der große Vogel über dem Grat. Er hat Hunger und sieht alles, was sich auf dem offenen Schnee bewegt. Erst fällt sein
//! Schatten auf den Hang, dann ruft er, dann kommt er. Unter einem Fels findet er nichts, dort greift er ins Leere und
//! fliegt wieder hinauf.
//!
//! Er jagt Ziegen. Ihn nimmt er auch, wenn er zu lange draußen steht.

use godot::classes::Node2D;
use godot::prelude::*;

use crate::figuren::hauptperson::Hauptperson;
use crate::figuren::koerper::Koerper;
use crate::hilfe::{self, hin_zu, lerp, mit_alpha, sanft, zufall};
use crate::spiel::klang;

/// So lange darf er draußen sein, bevor der Vogel aufmerksam wird.
const GEDULD: f32 = 7.0;
/// Vom Schatten bis zum Sturz. So lange hat er Zeit, sich etwas zu suchen.
const SUCHT: f32 = 5.2;
const STURZ: f32 = 1.15;
/// Danach hat er erst einmal genug.
const RUHE: f32 = 15.0;
/// So hoch kreist er über dem Boden.
const HOCH: f32 = 158.0;
/// Und von so hoch stürzt er herunter. Das liegt über dem Bild.
const OBEN: f32 = 290.0;

#[derive(GodotConvert, Var, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Tut {
    #[default]
    Kreist,
    Sucht,
    Stuerzt,
    Greift,
    Steigt,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct GrosserVogel {
    /// Sein Grat, von hier bis dort (x).
    #[export]
    pub wo: Vector2,
    /// Hier drunter kommt er nicht, in Weltkoordinaten.
    #[export]
    pub deckung: Array<Rect2>,

    #[var]
    pub tut: Tut,
    /// So lange ist er schon draußen zu sehen.
    #[var]
    pub offen: f32,
    #[var]
    pub pause: bool,
    seit: f32,
    ruhe: f32,
    zeit: f32,
    ab: Vector2,
    ziel: Vector2,
    /// Beim ersten Mal hat er es auf die Ziegen abgesehen.
    #[var]
    pub ziegen_waren_dran: bool,
    auf_ihn: bool,
    trifft: bool,
    schatten: f32,
    boden: f32,
    schlag: f32,
    #[init(node = "Koerper")]
    koerper: OnReady<Gd<Koerper>>,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for GrosserVogel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let mut ich = self.base_mut();
        ich.add_to_group("jagt");
        ich.add_to_group("grosser_vogel");
        ich.set_physics_process_priority(20);
        drop(ich);
        self.gross(false);
        self.koerper.bind_mut().zeige("schweben", 1.0);
        self.ruhe = 2.0;
        self.schlag = 6.0;
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        self.zeit += delta;
        self.seit += delta;
        let er = self.hauptperson.get_global_position();
        let nah = er.x > self.wo.x - 700.0 && er.x < self.wo.y + 700.0;
        self.base_mut().set_visible(nah);
        if !nah {
            self.offen = 0.0;
            return;
        }
        let draussen = !self.pause && er.x > self.wo.x && er.x < self.wo.y && !self.unter_etwas(er);
        // Draußen zählt es, drunter ist es bald vergessen.
        self.offen = if draussen { self.offen + delta } else { (self.offen - 3.0 * delta).max(0.0) };
        self.ruhe = (self.ruhe - delta).max(0.0);
        if let Some(y) = hilfe::boden_unter(self.base().get_world_2d(), Vector2::new(er.x, er.y - 40.0), 400.0) {
            self.boden = if self.boden == 0.0 { y } else { hin_zu(self.boden, y, 90.0 * delta) };
        }
        match self.tut {
            Tut::Kreist => self.kreisen(er, delta),
            Tut::Sucht => self.suchen(er, delta),
            Tut::Stuerzt => self.stuerzen(er),
            Tut::Greift => self.greifen(),
            Tut::Steigt => self.steigen(er, delta),
        }
        let soll = if self.tut == Tut::Sucht { 1.0 } else { 0.0 };
        self.schatten = hin_zu(self.schatten, soll, 1.4 * delta);
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        if self.schatten <= 0.0 {
            return;
        }
        // Der Schatten liegt auf dem Schnee, ein paar Reihen in ganzen Pixeln.
        let hier = self.base().get_global_position();
        let x = self.schatten_x();
        let farbe = mit_alpha(Color::from_rgb(0.13, 0.2, 0.42), 0.4 * self.schatten);
        let welt = self.base().get_world_2d();
        let mut i = -48;
        while i <= 48 {
            let wx = (x + i as f32).round();
            if let Some(y) = hilfe::boden_unter(welt.clone(), Vector2::new(wx, self.boden - 70.0), 190.0) {
                let t = i as f32 / 48.0;
                // Flügel, in der Mitte der Rumpf
                let dick = (2.0 + 5.0 * (1.0 - t.abs()) + if t.abs() < 0.16 { 5.0 } else { 0.0 }).round();
                let flaeche = Rect2::from_components(wx - hier.x, y.round() + 1.0 - hier.y, 2.0, dick);
                self.base_mut().draw_rect(flaeche, farbe);
            }
            i += 2;
        }
    }
}

#[godot_api]
impl GrosserVogel {
    #[signal]
    pub fn erwischt(richtung: f32);

    fn tue(&mut self, was: Tut) {
        self.tut = was;
        self.seit = 0.0;
    }

    #[func]
    pub fn unter_etwas(&self, er: Vector2) -> bool {
        let mitte = er - Vector2::new(0.0, 10.0);
        self.deckung.iter_shared().any(|d| d.contains_point(mitte))
    }

    /// Hat er etwas im Auge? Dann rennen die Ziegen.
    pub fn sucht(&self) -> bool {
        matches!(self.tut, Tut::Sucht | Tut::Stuerzt | Tut::Greift)
    }

    /// Weit weg ist er ein eigenes, kleines Blatt. Verkleinert sähen die Pixel zerdrückt aus.
    fn gross(&mut self, an: bool) {
        let name = if an { "grosser_vogel" } else { "grosser_vogel_fern" };
        if self.koerper.bind().blattname != name {
            self.koerper.bind_mut().set_blattname(name.into());
        }
    }

    fn schatten_x(&self) -> f32 {
        // Er wandert über den Hang und bleibt dann über ihm.
        let t = sanft(0.0, SUCHT * 0.75, self.seit);
        lerp(self.ziel.x + 330.0, self.ziel.x, if self.tut == Tut::Sucht { t } else { 1.0 })
    }

    fn setze(&mut self, soll: Vector2, wie: f32, delta: f32) {
        let hier = self.base().get_global_position();
        let neu = hier.lerp(soll, 1.0 - (-wie * delta).exp());
        let links = (neu.x - hier.x) < 0.0;
        if (neu.x - hier.x).abs() > 0.15 {
            self.koerper.set_flip_h(links);
        }
        self.base_mut().set_global_position(neu);
    }

    fn kreisen(&mut self, er: Vector2, delta: f32) {
        // Weit oben, klein gegen den Himmel.
        self.gross(false);
        let w = self.zeit * 0.36;
        let soll = Vector2::new(er.x + 160.0 * w.cos(), self.boden - HOCH + 16.0 * (w * 2.0).sin());
        self.setze(soll, 1.1, delta);
        self.schlag -= delta;
        let schlaegt = self.schlag < 1.6;
        if self.schlag < 0.0 {
            self.schlag = zufall(5.0, 9.0);
        }
        self.koerper.bind_mut().zeige(if schlaegt { "schlagen" } else { "schweben" }, 1.0);
        if self.pause || self.ruhe > 0.0 {
            return;
        }
        if !self.ziegen_waren_dran {
            if let Some(z) = self.ziege_draussen(er) {
                self.ziegen_waren_dran = true;
                self.auf_ihn = false;
                self.ziel = z;
                self.bemerkt();
            }
            return;
        }
        if self.offen > GEDULD {
            self.auf_ihn = true;
            self.ziel = er;
            self.bemerkt();
        }
    }

    fn ziege_draussen(&self, er: Vector2) -> Option<Vector2> {
        if er.x < self.wo.x - 60.0 {
            return None;
        }
        let alle = self.base().get_tree().get_nodes_in_group("ziege");
        let orte = alle.iter_shared().filter_map(|z| z.try_cast::<Node2D>().ok()).map(|z| z.get_global_position());
        orte.filter(|z| z.x > er.x + 60.0 && z.x < er.x + 330.0 && z.x > self.wo.x).max_by(|a, b| a.x.total_cmp(&b.x))
    }

    fn bemerkt(&mut self) {
        self.tue(Tut::Sucht);
        self.ton("vogel_ruft", -7.0);
    }

    fn ton(&self, name: &str, db: f32) {
        klang::spiele_bei(&self.to_gd().upcast(), name, db, 760.0, 0.04);
    }

    fn suchen(&mut self, er: Vector2, delta: f32) {
        if self.auf_ihn {
            self.ziel = er;
        }
        // Er steigt aus dem Bild. Zu sehen ist nur noch sein Schatten.
        let soll = Vector2::new(self.schatten_x(), self.boden - OBEN);
        self.setze(soll, 2.4, delta);
        self.koerper.bind_mut().zeige("schweben", 1.2);
        if self.auf_ihn && self.pause {
            self.ab_nach_oben();
            return;
        }
        if self.seit > SUCHT {
            // Findet er ihn nicht mehr, kommt er trotzdem herunter, aber daneben.
            self.trifft = self.auf_ihn && !self.unter_etwas(er);
            self.gross(true);
            self.ab = self.base().get_global_position();
            self.tue(Tut::Stuerzt);
            self.ton("vogel_stuerzt", -5.0);
        }
    }

    fn stuerzen(&mut self, er: Vector2) {
        let t = (self.seit / STURZ).min(1.0);
        if self.auf_ihn {
            // Bis kurz vor dem Ende kann er noch unter einen Fels.
            if self.trifft && self.unter_etwas(er) {
                self.trifft = false;
            }
            if self.trifft {
                self.ziel = er;
            }
        }
        let drueber = if self.trifft { 32.0 } else { 74.0 };
        let ende = Vector2::new(self.ziel.x, self.ziel.y - drueber);
        let ort = Vector2::new(lerp(self.ab.x, ende.x, t), lerp(self.ab.y, ende.y, t * t));
        let links = ende.x < self.ab.x;
        self.koerper.set_flip_h(links);
        self.koerper.bind_mut().zeige(if t < 0.8 { "stuerzen" } else { "greifen" }, 1.0);
        self.base_mut().set_global_position(ort);
        if t >= 1.0 {
            self.ton("vogel_greift", -4.0);
            self.ab = ort;
            if self.trifft && !self.pause {
                self.tue(Tut::Greift);
                let richtung = if links { -1.0 } else { 1.0 };
                self.offen = 0.0;
                self.signals().erwischt().emit(richtung);
            } else {
                self.ab_nach_oben();
            }
        }
    }

    fn greifen(&mut self) {
        self.koerper.bind_mut().zeige("greifen", 1.0);
        if self.seit > 0.25 {
            self.ab_nach_oben();
        }
    }

    fn ab_nach_oben(&mut self) {
        self.tue(Tut::Steigt);
        self.ruhe = RUHE;
        self.offen = 0.0;
        self.auf_ihn = false;
        self.trifft = false;
        self.ton("fluegel", -9.0);
    }

    fn steigen(&mut self, er: Vector2, delta: f32) {
        self.koerper.bind_mut().zeige("schlagen", 1.25);
        let soll = Vector2::new(self.ab.x + 240.0, self.boden - OBEN - 60.0);
        self.setze(soll, 0.8, delta);
        if self.seit > 4.5 || (self.ab.x - er.x).abs() > 900.0 {
            self.tue(Tut::Kreist);
        }
    }

    /// Wie nah er dran ist, 0 bis 1.
    #[func]
    fn gefahr(&self) -> f32 {
        match self.tut {
            Tut::Sucht if self.auf_ihn => 0.4 + 0.3 * self.seit / SUCHT,
            Tut::Stuerzt | Tut::Greift => 0.8,
            _ => 0.0,
        }
    }

    #[func]
    fn neuer_tag(&mut self) {
        self.tue(Tut::Kreist);
        self.offen = 0.0;
        self.ruhe = 6.0;
        self.auf_ihn = false;
        self.schatten = 0.0;
        self.gross(false);
        let hoch = self.base().get_global_position() - Vector2::new(0.0, OBEN);
        self.base_mut().set_global_position(hoch);
    }
}
