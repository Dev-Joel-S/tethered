//! Begehbarer Boden. Die Oberkante ist eine Linie von links nach rechts.

use godot::classes::{CollisionPolygon2D, IStaticBody2D, RandomNumberGenerator, StaticBody2D};
use godot::prelude::*;

use crate::hilfe::lerp;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Kante {
    #[default]
    Glatt,
    Gras,
    Schutt,
    Pflaster,
}

#[derive(GodotClass)]
#[class(init, tool, base = StaticBody2D)]
pub struct Boden {
    #[export]
    #[var(set = set_profil)]
    #[init(val = PackedVector2Array::from([Vector2::ZERO, Vector2::new(480.0, 0.0)]))]
    pub profil: PackedVector2Array,
    #[export]
    #[var(set = set_tiefe)]
    #[init(val = 260.0)]
    pub tiefe: f32,
    #[export]
    #[var(set = set_farbe)]
    #[init(val = Color::from_rgb(0.06, 0.075, 0.095))]
    pub farbe: Color,
    #[export]
    #[var(set = set_licht)]
    #[init(val = Color::from_rgb(0.2, 0.24, 0.28))]
    pub licht: Color,
    #[export]
    #[var(set = set_kante)]
    pub kante: Kante,
    #[export]
    #[var(set = set_saat)]
    #[init(val = 1)]
    pub saat: i64,

    form: Option<Gd<CollisionPolygon2D>>,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Boden {
    fn ready(&mut self) {
        {
            let mut ich = self.base_mut();
            ich.set_collision_layer(1);
            ich.set_collision_mask(0);
        }
        self.neu();
    }

    fn draw(&mut self) {
        if self.profil.len() < 2 {
            return;
        }
        let (umriss, farbe) = (self.umriss(), self.farbe);
        self.base_mut().draw_colored_polygon(&umriss, farbe);
        let mut striche = Striche { zufall: RandomNumberGenerator::new_gd(), linien: Vec::new(), farben: Vec::new() };
        striche.zufall.set_seed(self.saat as u64);
        for (a, b) in self.stuecke() {
            if b.x - a.x < 1.0 {
                continue;
            }
            let mut x = a.x.ceil();
            while x < b.x {
                let y = lerp(a.y, b.y, (x - a.x) / (b.x - a.x)).round();
                self.spalte(x, y, &mut striche);
                x += 1.0;
            }
        }
        if !striche.linien.is_empty() {
            let linien = PackedVector2Array::from(striche.linien);
            let farben = PackedColorArray::from(striche.farben);
            self.base_mut().draw_multiline_colors(&linien, &farben);
        }
    }
}

/// Alle senkrechten Striche der Kante, auf einmal gezeichnet.
struct Striche {
    zufall: Gd<RandomNumberGenerator>,
    linien: Vec<Vector2>,
    farben: Vec<Color>,
}

impl Striche {
    fn wurf(&mut self) -> f32 {
        self.zufall.randf()
    }

    fn strich(&mut self, von: Vector2, nach: Vector2, farbe: Color) {
        self.linien.extend([von, nach]);
        self.farben.push(farbe);
    }
}

#[godot_api]
impl Boden {
    #[func]
    fn set_profil(&mut self, wert: PackedVector2Array) {
        self.profil = wert;
        self.neu();
    }

    #[func]
    fn set_tiefe(&mut self, wert: f32) {
        self.tiefe = wert;
        self.neu();
    }

    #[func]
    fn set_farbe(&mut self, wert: Color) {
        self.farbe = wert;
        self.base_mut().queue_redraw();
    }

    #[func]
    fn set_licht(&mut self, wert: Color) {
        self.licht = wert;
        self.base_mut().queue_redraw();
    }

    #[func]
    fn set_kante(&mut self, wert: Kante) {
        self.kante = wert;
        self.base_mut().queue_redraw();
    }

    #[func]
    fn set_saat(&mut self, wert: i64) {
        self.saat = wert;
        self.base_mut().queue_redraw();
    }

    fn umriss(&self) -> PackedVector2Array {
        let mut p = self.profil.to_vec();
        let unten = p.iter().map(|q| q.y).fold(f32::NEG_INFINITY, f32::max) + self.tiefe;
        let (links, rechts) = (p[0].x, p[p.len() - 1].x);
        p.extend([Vector2::new(rechts, unten), Vector2::new(links, unten)]);
        p.into()
    }

    /// Die Oberkante, Stück für Stück.
    fn stuecke(&self) -> Vec<(Vector2, Vector2)> {
        self.profil.as_slice().windows(2).map(|w| (w[0], w[1])).collect()
    }

    fn neu(&mut self) {
        self.base_mut().queue_redraw();
        if !self.base().is_inside_tree() || self.profil.len() < 2 {
            return;
        }
        let umriss = self.umriss();
        let mut form = match self.form.clone() {
            Some(form) => form,
            None => {
                let form = CollisionPolygon2D::new_alloc();
                self.base_mut().add_child(&form);
                self.form = Some(form.clone());
                form
            }
        };
        form.set_polygon(&umriss);
    }

    fn spalte(&self, x: f32, y: f32, s: &mut Striche) {
        let px = x + 0.5;
        let hell = |anteil: f32| self.farbe.lerp(self.licht, anteil as f64);
        let nr = x as i64;
        match self.kante {
            Kante::Gras => {
                let welle = ((x * 0.37 + self.saat as f32).sin() * 1.6 + (x * 0.11).sin() * 1.4).abs();
                let mut h = 1.0 + welle + s.wurf() * 2.2;
                if s.wurf() < 0.035 {
                    h += s.zufall.randf_range(3.0, 7.0);
                }
                let ton = hell(s.wurf() * 0.28);
                s.strich(Vector2::new(px, y + 1.0), Vector2::new(px, y - h), ton);
            }
            Kante::Schutt => {
                let h = if s.wurf() < 0.7 { 0.0 } else { s.zufall.randf_range(1.0, 2.6) };
                let ton = hell(0.2 + s.wurf() * 0.4);
                s.strich(Vector2::new(px, y + 1.0), Vector2::new(px, y - h), ton);
            }
            Kante::Pflaster => {
                let fuge = nr % 14 == 0;
                let (oben, ton) = if fuge { (1.0, self.farbe) } else { (0.0, hell(0.55)) };
                s.strich(Vector2::new(px, y + oben), Vector2::new(px, y + 2.0), ton);
                if (nr + 7) % 14 == 0 {
                    s.strich(Vector2::new(px, y + 7.0), Vector2::new(px, y + 12.0), self.farbe.darkened(0.25));
                }
            }
            Kante::Glatt => s.strich(Vector2::new(px, y), Vector2::new(px, y + 1.0), hell(0.55)),
        }
        if s.wurf() < 0.05 {
            let t = s.zufall.randf_range(5.0, 60.0);
            let weit = s.zufall.randf_range(1.0, 5.0);
            s.strich(Vector2::new(px, y + t), Vector2::new(px + weit, y + t), hell(0.12));
        }
    }
}
