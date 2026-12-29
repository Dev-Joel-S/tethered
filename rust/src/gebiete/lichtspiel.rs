//! Der Saal unter Wasser. Durch das kleine Loch, durch das früher der Film kam, fällt jetzt die Sonne und trifft die
//! Leinwand. Was davor schwimmt, wirft darauf einen Schatten, je näher am Loch, desto größer. Das Ungeheuer auf der
//! Leinwand ist ein Fisch, so lang wie ein Finger.
//!
//! Vor dem Ausgang sitzt ein Aal. Der hält einen großen Schatten auch für etwas Großes.

use godot::classes::control::MouseFilter;
use godot::classes::{CollisionShape2D, Control, IControl, Node2D, RectangleShape2D, StaticBody2D, Texture2D};
use godot::prelude::*;

use crate::figuren::hauptperson::{Hauptperson, Zustand};
use crate::figuren::leib::{Farben, Leib};
use crate::figuren::schwarm::Schwarm;
use crate::hilfe::{self, hin_zu, vorzeichen};
use crate::spiel::{klang, spielstand};

/// Ab so viel größer als er selbst fürchtet sich der Aal vor seinem Schatten, und so lange muss er zu sehen sein.
const GROSS: f32 = 4.2;
const SCHAUT: f32 = 0.7;

struct Schatten {
    /// Mitte auf der Leinwand.
    ort: Vector2,
    mal: f32,
    seite: f32,
    deckt: f32,
}

/// Die Leinwand. Was über den Rand geht, ist nicht zu sehen.
#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct Leinwand {
    fische: Vec<Schatten>,
    er: Option<(Schatten, Gd<Texture2D>, Vector2)>,
    zeit: f32,

    base: Base<Control>,
}

#[godot_api]
impl IControl for Leinwand {
    fn draw(&mut self) {
        let zeit = self.zeit;
        let mut formen: Vec<(PackedVector2Array, Color)> = Vec::new();
        for (i, s) in self.fische.iter().enumerate() {
            let farbe = Color::from_rgba(0.05, 0.17, 0.23, s.deckt);
            let wedel = (zeit * 6.0 + i as f32).sin() * 0.7;
            let p = |x: f32, y: f32| s.ort + Vector2::new(x * s.seite, y) * s.mal;
            // Leib, Maul, Stacheln, Schwanz: riesig sieht jede Flosse aus wie eine Klaue.
            formen.push((
                PackedVector2Array::from([
                    p(2.6, 0.0),
                    p(1.7, -0.9),
                    p(0.0, -1.25),
                    p(-1.6, -0.5),
                    p(-1.6, 0.4),
                    p(0.0, 1.0),
                    p(1.6, 0.8),
                ]),
                farbe,
            ));
            formen.push((PackedVector2Array::from([p(2.5, 0.2), p(3.1, 0.7), p(1.5, 0.8)]), farbe));
            for k in 0..3 {
                let x = 0.9 - k as f32 * 0.85;
                formen.push((
                    PackedVector2Array::from([p(x, -1.0), p(x - 0.9, -2.0 - 0.3 * k as f32), p(x - 0.75, -0.8)]),
                    farbe,
                ));
            }
            formen.push((PackedVector2Array::from([p(-1.5, 0.0), p(-3.0, -1.3 + wedel), p(-2.4, wedel * 0.5)]), farbe));
            formen.push((PackedVector2Array::from([p(-1.5, 0.0), p(-2.4, wedel * 0.5), p(-2.9, 1.2 + wedel)]), farbe));
        }
        let er = self.er.as_ref().map(|(s, t, g)| (s.ort, s.mal, s.seite, s.deckt, t.clone(), *g));
        let mut ich = self.base_mut();
        for (p, farbe) in formen {
            ich.draw_colored_polygon(&p, farbe);
        }
        if let Some((ort, mal, seite, deckt, bild, g)) = er {
            let groesse = Vector2::new(g.x * mal * seite, g.y * mal);
            let kasten = Rect2::new(ort - groesse.abs() / 2.0, groesse);
            ich.draw_texture_rect_ex(&bild, kasten, false).modulate(Color::from_rgba(0.0, 0.0, 0.0, deckt)).done();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Aal {
    #[default]
    Lauert,
    Droht,
    Stoesst,
    Flieht,
    Weg,
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Lichtspiel {
    /// Alles in Weltkoordinaten. Das Loch, durch das es hell wird:
    #[export]
    pub loch: Vector2,
    #[export]
    pub leinwand: Rect2,
    #[export]
    pub schwarm: NodePath,
    /// Wo der Aal wohnt, und wohin er verschwindet.
    #[export]
    pub hoehle: Vector2,
    #[export]
    pub flucht: PackedVector2Array,

    aal: Aal,
    seit: f32,
    zeit: f32,
    leib: Leib,
    kopf: Vector2,
    maul: f32,
    sieht: f32,
    etappe: usize,
    riegel: Option<Gd<StaticBody2D>>,
    wand: Option<Gd<Leinwand>>,
    /// So groß ist sein Schatten gerade, gemessen an ihm selbst. 0 heißt, er steht nicht im Licht.
    #[var]
    pub schatten: f32,
    #[init(val = OnReady::manual())]
    hauptperson: OnReady<Gd<Hauptperson>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Lichtspiel {
    fn ready(&mut self) {
        let hauptperson = hilfe::finde_hauptperson(&self.to_gd().upcast()).expect("Die Hauptperson fehlt im Gebiet.");
        self.hauptperson.init(hauptperson);
        let hier = self.base().get_global_position();
        let mut wand = Leinwand::new_alloc();
        wand.set_position(self.leinwand.position - hier);
        wand.set_size(self.leinwand.size);
        wand.set_clip_contents(true);
        wand.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&wand);
        self.wand = Some(wand);
        self.kopf = self.hoehle;
        self.leib = Leib::neu(self.hoehle, 14, 6.0, -1.0);
        if spielstand::gemerkt(&self.to_gd().upcast()).is_some() {
            self.aal = Aal::Weg;
            return;
        }
        let mut kasten = RectangleShape2D::new_gd();
        kasten.set_size(Vector2::new(12.0, 60.0));
        let mut form = CollisionShape2D::new_alloc();
        form.set_shape(&kasten);
        let mut riegel = StaticBody2D::new_alloc();
        riegel.set_collision_layer(1);
        riegel.set_collision_mask(0);
        riegel.set_position(self.hoehle - hier);
        riegel.add_child(&form);
        self.base_mut().add_child(&riegel);
        self.riegel = Some(riegel);
    }

    fn physics_process(&mut self, delta: f64) {
        let delta = delta as f32;
        let er = self.hauptperson.get_global_position();
        if (er.x - self.leinwand.center().x).abs() > 620.0 {
            return;
        }
        self.zeit += delta;
        self.werfen();
        if self.aal != Aal::Weg {
            self.aal_lebt(er - Vector2::new(0.0, 13.0), delta);
        }
        self.base_mut().queue_redraw();
    }

    /// Der Lichtkegel und der Aal.
    fn draw(&mut self) {
        let hier = self.base().get_global_position();
        let (l, w) = (self.loch - hier, Rect2::new(self.leinwand.position - hier, self.leinwand.size));
        let flackert = 0.014 * (self.zeit * 1.3).sin();
        for (k, a) in [(1.0, 0.1), (0.72, 0.09), (0.42, 0.08)] {
            let halb = w.size.y / 2.0 * k;
            let m = w.center().y;
            let hell = Color::from_rgba(0.95, 1.0, 0.86, a + flackert);
            let matt = Color::from_rgba(0.95, 1.0, 0.86, (a + flackert) * 0.55);
            let p = [
                l + Vector2::new(0.0, -3.0 * k),
                Vector2::new(w.position.x, m - halb),
                Vector2::new(w.position.x, m + halb),
                l + Vector2::new(0.0, 3.0 * k),
            ];
            let farben = PackedColorArray::from([hell, matt, matt, hell]);
            self.base_mut().draw_primitive(&PackedVector2Array::from(p), &farben, &PackedVector2Array::new());
        }
        if self.aal == Aal::Weg {
            return;
        }
        let farben = Farben {
            ruecken: Color::from_rgb(0.24, 0.35, 0.2),
            seite: Color::from_rgb(0.42, 0.5, 0.26),
            bauch: Color::from_rgb(0.76, 0.76, 0.5),
            flosse: Color::from_rgba(0.5, 0.58, 0.32, 0.8),
            punkt: Color::from_rgb(0.9, 0.9, 0.66),
        };
        let mut ich: Gd<Node2D> = self.to_gd().upcast();
        self.leib.zeichnen(&mut ich, |t| 6.0 * (1.0 - t * t) + 0.8, &farben, 3.0, 4.0);
        self.leib.kopf_zeichnen(&mut ich, 5.6, &farben, self.maul);
    }
}

#[godot_api]
impl Lichtspiel {
    #[func]
    pub fn aal_ist(&self) -> GString {
        format!("{:?}", self.aal).as_str().into()
    }

    /// Von einem Punkt im Kegel zu seinem Schatten: wie viel größer er wird, und in welcher Höhe er landet.
    fn wurf(&self, ort: Vector2) -> Option<(f32, f32)> {
        let l = self.loch;
        let w = self.leinwand;
        let ganz = w.position.x + 30.0 - l.x;
        let weg = ort.x - l.x;
        if weg < 5.0 || ort.x > w.end().x {
            return None;
        }
        let mal = (ganz / weg).max(1.0);
        let anteil = (weg / ganz).min(1.0);
        let strahl = l.y + (w.center().y - l.y) * anteil;
        let halb = 3.0 + (w.size.y / 2.0 - 3.0) * anteil;
        let quer = ort.y - strahl;
        (quer.abs() < halb + 15.0).then_some((mal, w.size.y / 2.0 + quer * mal))
    }

    fn werfen(&mut self) {
        let w = self.leinwand;
        let mut fische = Vec::new();
        if let Some(s) = self.base().try_get_node_as::<Schwarm>(&self.schwarm) {
            for (i, (ort, seite)) in s.bind().alle().into_iter().enumerate() {
                let Some((mal, y)) = self.wurf(ort) else {
                    continue;
                };
                // Jeder schwimmt etwas weiter vorn oder hinten im Saal, deshalb liegen die Schatten nebeneinander.
                let spur = 0.16 + 0.68 * ((i as f32 * 0.618).fract());
                let x = w.size.x * spur + (ort.x - self.loch.x) * 0.5;
                let gross = (mal * 1.35).min(24.0);
                fische.push(Schatten {
                    ort: Vector2::new(x, y),
                    mal: gross,
                    seite,
                    deckt: (0.62 - gross * 0.012).max(0.3),
                });
            }
        }
        let mitte = self.hauptperson.get_global_position() - Vector2::new(0.0, 14.0);
        let im_licht = (self.hauptperson.bind().zustand == Zustand::Schwimmt).then(|| self.wurf(mitte)).flatten();
        self.schatten = im_licht.map_or(0.0, |l| l.0);
        let er = im_licht.and_then(|(mal, y)| {
            let koerper = self.hauptperson.bind().koerper.clone();
            let bilder = koerper.get_sprite_frames()?;
            let bild = bilder.get_frame_texture(&koerper.get_animation(), koerper.get_frame())?;
            let mal = mal.min(9.0);
            let s = Schatten {
                ort: Vector2::new(w.size.x * 0.5, y),
                mal,
                seite: if koerper.is_flipped_h() { -1.0 } else { 1.0 },
                deckt: 0.7,
            };
            let g = bild.get_size();
            Some((s, bild, g))
        });
        let zeit = self.zeit;
        if let Some(wand) = &mut self.wand {
            {
                let mut b = wand.bind_mut();
                b.fische = fische;
                b.er = er;
                b.zeit = zeit;
            }
            wand.queue_redraw();
        }
    }

    fn tue(&mut self, was: Aal) {
        self.aal = was;
        self.seit = 0.0;
    }

    fn aal_lebt(&mut self, er: Vector2, delta: f32) {
        self.seit += delta;
        self.maul = hin_zu(self.maul, matches!(self.aal, Aal::Droht | Aal::Stoesst) as i32 as f32, delta * 5.0);
        if matches!(self.aal, Aal::Lauert | Aal::Droht) {
            let gross = self.schatten > GROSS && er.x < self.leinwand.end().x;
            self.sieht = if gross { self.sieht + delta } else { (self.sieht - delta).max(0.0) };
            if self.sieht > SCHAUT {
                klang::spiele("aal_flieht", -6.0, 1.0, 0.0);
                spielstand::merke(&self.to_gd().upcast(), true);
                spielstand::geschafft(&self.to_gd().upcast());
                if let Some(mut r) = self.riegel.take() {
                    r.queue_free();
                }
                self.tue(Aal::Flieht);
                return;
            }
        }
        let weg = er - self.hoehle;
        let nah = weg.length();
        let ruht = self.hoehle + Vector2::new(-7.0 + 2.0 * (self.zeit * 0.8).sin(), 2.0 * (self.zeit * 1.1).sin());
        let (ziel, tempo) = match self.aal {
            Aal::Lauert => {
                if nah < 105.0 && weg.x < 0.0 {
                    klang::spiele("aal_zischt", -9.0, 1.0, 0.06);
                    self.tue(Aal::Droht);
                }
                (ruht, 40.0)
            }
            Aal::Droht => {
                if nah > 135.0 {
                    self.tue(Aal::Lauert);
                } else if nah < 50.0 && self.seit > 0.35 && weg.x < 8.0 {
                    klang::spiele("aal_zischt", -4.0, 1.3, 0.06);
                    self.tue(Aal::Stoesst);
                }
                (self.hoehle + weg.limit_length(Some(24.0)), 70.0)
            }
            Aal::Stoesst => {
                if (self.kopf - er).length() < 16.0 && self.seit < 0.4 {
                    // Er beißt nicht, er rempelt.
                    let mut h = self.hauptperson.clone();
                    let raus = Vector2::new(-230.0 * vorzeichen(self.hoehle.x - er.x), -30.0);
                    h.set_velocity(raus);
                    klang::spiele("stoss", -7.0, 0.9, 0.08);
                    self.seit = 0.4;
                }
                if self.seit > 0.9 {
                    self.tue(Aal::Droht);
                }
                (if self.seit < 0.4 { er } else { ruht }, 260.0)
            }
            Aal::Flieht => {
                let ziel = self.flucht.get(self.etappe).unwrap_or(self.hoehle);
                if (ziel - self.kopf).length() < 8.0 {
                    self.etappe += 1;
                    if self.etappe >= self.flucht.len() {
                        self.tue(Aal::Weg);
                    }
                }
                (ziel, 170.0)
            }
            Aal::Weg => return,
        };
        let schritt = (ziel - self.kopf).limit_length(Some(tempo * delta));
        self.kopf += schritt;
        let kopf = self.kopf;
        self.leib.folgen(kopf, delta);
    }
}
