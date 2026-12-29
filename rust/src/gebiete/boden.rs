//! Begehbarer Boden. Die Oberkante ist eine Linie von links nach rechts.

use godot::classes::image::Format;
use godot::classes::{CollisionPolygon2D, IStaticBody2D, Image, ImageTexture, Sprite2D, StaticBody2D};
use godot::prelude::*;

use crate::hilfe::{lerp, sanft};

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Kante {
    #[default]
    Glatt,
    Gras,
    Schutt,
    Pflaster,
    Schnee,
}

/// Auf dieser Ebene laufen die Hunde. Kisten und Dächer sind nicht dabei, denn klettern können sie nicht.
pub const PFOTEN: u32 = 1 << 5;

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
    /// Nach rechts wird er zu diesen Farben. Durchsichtig heißt, er bleibt, wie er ist.
    #[export]
    #[init(val = Color::TRANSPARENT_BLACK)]
    pub farbe_rechts: Color,
    #[export]
    #[init(val = Color::TRANSPARENT_BLACK)]
    pub licht_rechts: Color,
    /// Von hier bis dort (x) wandelt er sich.
    #[export]
    pub wandel: Vector2,
    #[export]
    #[var(set = set_kante)]
    pub kante: Kante,
    #[export]
    #[var(set = set_saat)]
    #[init(val = 1)]
    pub saat: i64,
    /// So weit franst der linke Rand aus, wo der Boden in einen anderen übergeht.
    #[export]
    pub fransen: f32,
    /// Hier (x) liegt kein Schnee, zum Beispiel in einer Höhle.
    #[export]
    pub kahl: PackedVector2Array,

    form: Option<Gd<CollisionPolygon2D>>,
    /// Die gemalte Oberfläche in Stücken, eins je Bildbreite.
    bilder: Vec<Gd<Sprite2D>>,

    base: Base<StaticBody2D>,
}

#[godot_api]
impl IStaticBody2D for Boden {
    fn ready(&mut self) {
        {
            let mut ich = self.base_mut();
            ich.set_collision_layer(1 | PFOTEN);
            ich.set_collision_mask(0);
            ich.add_to_group("boden");
        }
        self.neu();
    }

    fn draw(&mut self) {
        if self.profil.len() < 2 {
            return;
        }
        let mut umriss = self.umriss();
        let ecken = umriss.as_mut_slice();
        if self.kante == Kante::Schnee {
            // Die Fläche liegt etwas tiefer, sonst schaut sie an Hängen über den gemalten Schnee.
            let n = ecken.len() - 2;
            ecken[..n].iter_mut().for_each(|e| e.y += 4.0);
        }
        ecken[0].x += self.fransen;
        ecken[ecken.len() - 1].x += self.fransen;
        if self.farbe_rechts.a == 0.0 {
            let farbe = self.tief(self.farbe);
            self.base_mut().draw_colored_polygon(&umriss, farbe);
            return;
        }
        // In Streifen, sonst liefe die Farbe quer durch die Fläche.
        let p = self.profil.to_vec();
        let unten = umriss.as_slice()[p.len()].y;
        let wo = |x: f32| {
            let i = p.iter().rposition(|q| q.x <= x).unwrap_or(0).min(p.len() - 2);
            lerp(p[i].y, p[i + 1].y, ((x - p[i].x) / (p[i + 1].x - p[i].x).max(0.001)).clamp(0.0, 1.0))
        };
        let (mut x, rechts) = (p[0].x, p[p.len() - 1].x);
        while x < rechts {
            let bis = (x + STREIFEN).min(rechts);
            // Unter der gemalten Oberfläche, dort sieht man die Stufen nicht.
            let oben = wo(x).max(wo(bis)) + TIEFE as f32 * 0.5;
            let anteil = sanft(self.wandel.x, self.wandel.y, (x + bis) / 2.0);
            let farbe = self.tief(self.farbe.lerp(self.farbe_rechts, anteil as f64));
            self.base_mut().draw_rect(Rect2::from_components(x, oben, bis - x, (unten - oben).max(0.0)), farbe);
            x = bis;
        }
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
        self.malen();
    }

    #[func]
    fn set_licht(&mut self, wert: Color) {
        self.licht = wert;
        self.malen();
    }

    #[func]
    fn set_kante(&mut self, wert: Kante) {
        self.kante = wert;
        self.malen();
    }

    #[func]
    fn set_saat(&mut self, wert: i64) {
        self.saat = wert;
        self.malen();
    }

    fn umriss(&self) -> PackedVector2Array {
        let mut p = self.profil.to_vec();
        let unten = p.iter().map(|q| q.y).fold(f32::NEG_INFINITY, f32::max) + self.tiefe;
        let (links, rechts) = (p[0].x, p[p.len() - 1].x);
        p.extend([Vector2::new(rechts, unten), Vector2::new(links, unten)]);
        p.into()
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
        self.malen();
    }

    /// Höhe der Oberkante an dieser Stelle (Weltkoordinaten).
    pub fn hoehe_bei(&self, x: f32) -> Option<f32> {
        let hier = self.base().get_global_position();
        let x = x - hier.x;
        let p = self.profil.as_slice();
        let (a, b) = p.windows(2).map(|w| (w[0], w[1])).find(|(a, b)| a.x <= x && x < b.x)?;
        Some(hier.y + lerp(a.y, b.y, (x - a.x) / (b.x - a.x)))
    }

    /// So dunkel ist er ganz unten.
    fn tief(&self, farbe: Color) -> Color {
        farbe.darkened(1.0 - abdunkeln(self.kante, TIEFE as f32) as f64)
    }

    /// Malt die Oberfläche Pixel für Pixel. Linien würden bei feinerem Bild dünner als ein Spielpixel.
    fn malen(&mut self) {
        self.base_mut().queue_redraw();
        if !self.base().is_inside_tree() || self.profil.len() < 2 {
            return;
        }
        for mut b in self.bilder.drain(..) {
            b.queue_free();
        }
        let maler = Maler::neu(self);
        let breit = maler.hoehen.len() as i32;
        let mut von = 0;
        while von < breit {
            let bis = (von + STUECK).min(breit);
            let (ort, bild) = maler.stueck(von, bis);
            let mut b = Sprite2D::new_alloc();
            b.set_centered(false);
            b.set_position(ort);
            if let Some(textur) = bild.and_then(|b| ImageTexture::create_from_image(&b)) {
                b.set_texture(&textur);
            }
            self.base_mut().add_child(&b);
            self.bilder.push(b);
            von = bis;
        }
    }
}

// ------------------------------------------------------------ Malen

/// Breite eines Stücks. Was außerhalb des Bildes liegt, zeichnet Godot dann nicht mit.
const STUECK: i32 = 512;
/// Breite der Streifen darunter, wenn sich die Farbe wandelt.
const STREIFEN: f32 = 32.0;
/// So weit reichen Steine, Wurzeln und Pflaster nach unten, und so hoch wird das Gras.
const TIEFE: i32 = 92;
const HALM: i32 = 12;
/// Zeilen des Pflasters, jede etwas höher als die davor. Vorn ist die Straße näher.
const REIHEN: [i32; 12] = [4, 4, 5, 5, 6, 6, 7, 7, 8, 9, 10, 11];
const BORDSTEIN: i32 = 9;

struct Maler {
    links: i32,
    /// Oberkante je Spalte.
    hoehen: Vec<i32>,
    tiefe: i32,
    farbe: Color,
    licht: Color,
    farbe_rechts: Color,
    licht_rechts: Color,
    wandel: Vector2,
    kante: Kante,
    saat: i32,
    fransen: f32,
    kahl: Vec<Vector2>,
    strasse: i32,
}

/// Fester Zufall für eine Stelle, 0 bis 1.
fn streu(x: i32, y: i32, saat: i32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add((saat as u32).wrapping_mul(0xC2B2_AE3D));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// Dasselbe Punktmuster wie in den Shadern.
fn muster(x: i32, y: i32) -> f32 {
    let (a, b) = (x.rem_euclid(4), y.rem_euclid(4));
    let klein = (a % 2) * 2 + (b % 2) * 3 - 4 * (a % 2) * (b % 2);
    let gross = (a / 2) * 2 + (b / 2) * 3 - 4 * (a / 2) * (b / 2);
    ((klein * 4 + gross) as f32 + 0.5) / 16.0
}

/// Nach unten wird es dunkler, damit der Blick oben bleibt.
fn abdunkeln(kante: Kante, tief: f32) -> f32 {
    let wie_sehr = if kante == Kante::Glatt { 0.16 } else { 0.42 };
    1.0 - wie_sehr * sanft(6.0, TIEFE as f32, tief)
}

impl Maler {
    fn neu(boden: &Boden) -> Self {
        let p = boden.profil.as_slice();
        let links = p[0].x.ceil() as i32;
        let mut hoehen = vec![p[0].y.round() as i32; (p[p.len() - 1].x.ceil() as i32 - links).max(0) as usize];
        for w in p.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.x - a.x < 1.0 {
                continue;
            }
            let mut x = a.x.ceil();
            while x < b.x {
                hoehen[(x as i32 - links) as usize] = lerp(a.y, b.y, (x - a.x) / (b.x - a.x)).round() as i32;
                x += 1.0;
            }
        }
        Self {
            links,
            hoehen,
            tiefe: (boden.tiefe as i32).min(TIEFE),
            farbe: boden.farbe,
            licht: boden.licht,
            farbe_rechts: boden.farbe_rechts,
            licht_rechts: boden.licht_rechts,
            wandel: boden.wandel,
            kante: boden.kante,
            saat: boden.saat as i32,
            fransen: boden.fransen,
            kahl: boden.kahl.to_vec(),
            strasse: p[0].y.round() as i32,
        }
    }

    /// Bodenfarbe und Licht an dieser Stelle.
    fn farben(&self, x: i32) -> (Color, Color) {
        if self.farbe_rechts.a == 0.0 {
            return (self.farbe, self.licht);
        }
        let t = sanft(self.wandel.x, self.wandel.y, x.div_euclid(STREIFEN as i32) as f32 * STREIFEN) as f64;
        (self.farbe.lerp(self.farbe_rechts, t), self.licht.lerp(self.licht_rechts, t))
    }

    fn oben(&self, i: i32) -> i32 {
        self.hoehen[i.clamp(0, self.hoehen.len() as i32 - 1) as usize]
    }

    /// Ein Stück der Oberfläche als Bild und wo es hingehört.
    fn stueck(&self, von: i32, bis: i32) -> (Vector2, Option<Gd<Image>>) {
        let spalten = &self.hoehen[von as usize..bis as usize];
        let hoch = spalten.iter().min().copied().unwrap_or(0) - HALM;
        let unten = spalten.iter().max().copied().unwrap_or(0) + self.tiefe;
        let (b, h) = (bis - von, unten - hoch);
        let mut punkte = vec![0u8; (b * h * 4) as usize];
        let mut setze = |i: i32, y: i32, f: Color| {
            let stelle = (((y - hoch) * b + i - von) * 4) as usize;
            if (von..bis).contains(&i) && (hoch..unten).contains(&y) {
                punkte[stelle..stelle + 4].copy_from_slice(&[f.r8(), f.g8(), f.b8(), 255]);
            }
        };
        for i in von..bis {
            let oben = self.oben(i);
            for tief in 0..self.tiefe {
                if self.fehlt(i, tief) {
                    continue;
                }
                setze(i, oben + tief, self.punkt(i, oben + tief, tief));
            }
        }
        // Halme und Wurzeln beginnen auch knapp daneben.
        for i in von - HALM..bis + HALM {
            if i >= 0 && i < self.hoehen.len() as i32 && !self.fehlt(i, 0) {
                self.halm(i, &mut setze);
                self.wurzel(i, &mut setze);
            }
        }
        let bild = Image::create_from_data(b, h, false, Format::RGBA8, &PackedByteArray::from(punkte));
        (Vector2::new((self.links + von) as f32, hoch as f32), bild)
    }

    /// Lücken am ausgefransten Rand, zum Boden hin immer weniger.
    fn fehlt(&self, i: i32, tief: i32) -> bool {
        if i as f32 >= self.fransen {
            return false;
        }
        let rand = 0.45 + 0.17 * (tief as f32 * 0.11).sin() + 0.1 * (tief as f32 * 0.31 + 1.0).sin();
        i as f32 / self.fransen < rand + (streu(i, tief, self.saat + 5) - 0.5) * 0.36
    }

    /// Ton zwischen Bodenfarbe und Licht, dunkler mit der Tiefe.
    fn ton(&self, x: i32, y: i32, tief: i32, anteil: f32) -> Color {
        let dunkel = abdunkeln(self.kante, tief as f32 + (muster(x, y) - 0.5) * 14.0);
        let stufe = (dunkel * 16.0).round() / 16.0;
        let (farbe, licht) = self.farben(x);
        let f = farbe.lerp(licht, anteil.max(0.0) as f64);
        let f = if anteil < 0.0 { f.darkened(-anteil as f64) } else { f };
        f.darkened(1.0 - stufe as f64)
    }

    fn punkt(&self, i: i32, y: i32, tief: i32) -> Color {
        let x = self.links + i;
        // Senkrechte Wände von Gruben und Stufen bekommen eine helle Kante.
        let wand = self.oben(i - 1) > y || self.oben(i + 1) > y;
        if wand && tief > 1 && self.kante != Kante::Schnee {
            return self.ton(x, y, tief, if self.kante == Kante::Gras { 0.1 } else { 0.22 });
        }
        let anteil = match self.kante {
            Kante::Pflaster if (self.oben(i) - self.strasse).abs() < 12 => self.pflaster(x, tief),
            Kante::Gras => self.erde(x, y, tief, 0.3),
            Kante::Schutt => self.erde(x, y, tief, 0.55),
            Kante::Schnee => return self.schnee(x, y, tief),
            _ => self.glatt(x, y, tief),
        };
        self.ton(x, y, tief, anteil)
    }

    fn glatt(&self, x: i32, y: i32, tief: i32) -> f32 {
        if tief == 0 {
            return 0.55;
        }
        // Lange, flache Schlieren.
        let lang = streu(x.div_euclid(9), y, self.saat);
        if lang > 0.988 { 0.12 } else { 0.0 }
    }

    /// Erde: oben heller, darin Steine, nach unten immer weniger.
    fn erde(&self, x: i32, y: i32, tief: i32, dicht: f32) -> f32 {
        if tief == 0 {
            return 0.12 + 0.14 * streu(x, 1, self.saat);
        }
        let mut hell = if tief < 3 + (streu(x.div_euclid(5), 2, self.saat) * 3.0) as i32 { 0.07 } else { 0.0 };
        let (cx, cy) = (x.div_euclid(24), y.div_euclid(15));
        for (zx, zy) in [(cx, cy), (cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)] {
            let wurf = |n: i32| streu(zx * 7 + n, zy * 13 + n, self.saat + 40);
            if wurf(0) > dicht {
                continue;
            }
            let (rx, ry) = (2.0 + wurf(1) * 5.5, 1.5 + wurf(2) * 2.8);
            let mx = zx as f32 * 24.0 + 5.0 + wurf(3) * 14.0;
            let my = zy as f32 * 15.0 + 4.0 + wurf(4) * 7.0;
            // Zu nah an der Oberfläche läge er halb im Gras.
            let ueber = my as i32 - self.oben(mx as i32 - self.links);
            if ueber < 9 || ueber > TIEFE - 16 {
                continue;
            }
            let (dx, dy) = ((x as f32 + 0.5 - mx) / rx, (y as f32 + 0.5 - my) / ry);
            let kante = 1.0 + 0.16 * (streu(x.div_euclid(3), zy, self.saat + 9) - 0.5);
            let weg = dx * dx + dy * dy;
            if weg > kante {
                continue;
            }
            let verblasst = 1.0 - sanft(30.0, TIEFE as f32 - 14.0, tief as f32);
            hell = if dy < -0.35 && weg > 0.3 {
                0.2 * verblasst
            } else if dy > 0.5 {
                -0.12 * verblasst
            } else {
                0.1 * verblasst
            };
        }
        if hell == 0.0 && streu(x, y, self.saat + 3) > 0.993 {
            hell = 0.16;
        }
        hell
    }

    /// Zu welchem Brocken ein Pixel gehört und wie weit es bis zum Riss daneben ist.
    fn brocken(&self, x: i32, y: i32) -> ((i32, i32), f32) {
        const BREIT: i32 = 30;
        const HOCH: i32 = 21;
        let (zx, zy) = (x.div_euclid(BREIT), y.div_euclid(HOCH));
        let (mut nah, mut zweit, mut wer) = (f32::MAX, f32::MAX, (0, 0));
        for i in zx - 1..=zx + 1 {
            for j in zy - 1..=zy + 1 {
                let mx = (i as f32 + 0.1 + 0.8 * streu(i, j, self.saat + 11)) * BREIT as f32;
                let my = (j as f32 + 0.1 + 0.8 * streu(i, j, self.saat + 23)) * HOCH as f32;
                let (dx, dy) = (x as f32 - mx, (y as f32 - my) * 1.35);
                let weit = (dx * dx + dy * dy).sqrt();
                if weit < nah {
                    (zweit, nah, wer) = (nah, weit, (i, j));
                } else {
                    zweit = zweit.min(weit);
                }
            }
        }
        (wer, zweit - nah)
    }

    /// Oben Schnee, dick in den Mulden, dann Fels mit Bruchkanten.
    fn schnee(&self, x: i32, y: i32, tief: i32) -> Color {
        const LICHT: Color = Color::from_rgb(0.965, 0.973, 0.957);
        const HALB: Color = Color::from_rgb(0.827, 0.902, 0.949);
        const SCHATTEN: Color = Color::from_rgb(0.651, 0.796, 0.902);
        const TIEF: Color = Color::from_rgb(0.498, 0.671, 0.839);
        let i = x - self.links;
        let steil = (self.oben(i + 6) - self.oben(i - 6)).abs() as f32 / 12.0;
        let welle = (x as f32 * 0.037).sin() + 0.6 * (x as f32 * 0.093 + 1.7).sin();
        let dick = (13.0 + 3.6 * welle) * (1.0 - 0.55 * steil.min(1.0)) + 2.6 * streu(x.div_euclid(3), 7, self.saat);
        let t = tief as f32 + (muster(x, y) - 0.5) * 2.6;
        let kahl = self.kahl.iter().any(|k| {
            let franse = 5.0 * streu(y.div_euclid(3), 5, self.saat);
            x as f32 > k.x + franse && (x as f32) < k.y - franse
        });
        if kahl && tief < 3 {
            return self.ton(x, y, tief, 0.34 - 0.06 * tief as f32);
        }
        if t < dick && !kahl {
            // Zum Fels hin wird er blau. Dazwischen liegen Wehen wie flache Schichten.
            let wehe = (y as f32 * 0.9 + 2.2 * (x as f32 * 0.05).sin()).sin() > 0.86 && tief > 3;
            return match t / dick {
                a if a < 0.34 && !wehe => LICHT,
                a if a < 0.66 => HALB,
                a if a < 0.88 => SCHATTEN,
                _ => TIEF,
            };
        }
        // Der Fels ist in ungleiche Brocken gesprungen, jeder mit eigenem Ton. Die obere Kante fängt Licht.
        let (nummer, rand) = self.brocken(x, y);
        let (drueber, _) = self.brocken(x, y - 2);
        let platte = streu(nummer.0, nummer.1, self.saat + 60);
        let hell = if rand < 1.5 {
            -0.2
        } else if drueber != nummer {
            0.26
        } else {
            0.24 * platte - 0.07
        };
        self.ton(x, y, tief, hell)
    }

    /// Gehwegplatten, Bordstein und davor die Straße aus kleinen Steinen.
    fn pflaster(&self, x: i32, tief: i32) -> f32 {
        if tief < BORDSTEIN {
            let nr = x.div_euclid(14);
            let platte = 0.09 * streu(nr, 5, self.saat);
            let fuge = x.rem_euclid(14) == 0;
            return match tief {
                0 if fuge => 0.12,
                0 => 0.5 + platte,
                _ if fuge => -0.12,
                1 => 0.2 + platte,
                _ => 0.08 + platte,
            };
        }
        match tief - BORDSTEIN {
            0 => return if x.rem_euclid(42) == 3 { 0.1 } else { 0.3 },
            1..=3 => return if x.rem_euclid(42) == 3 { -0.2 } else { 0.04 },
            4 => return -0.32,
            _ => {}
        }
        let mut y = tief - BORDSTEIN - 5;
        for (r, hoch) in REIHEN.iter().enumerate() {
            if y >= *hoch {
                y -= hoch;
                continue;
            }
            let r = r as i32;
            let breit = hoch * 2 + 1;
            let versetzt = x + r * 5 + (streu(r, 8, self.saat) * 9.0) as i32;
            let (nr, sx) = (versetzt.div_euclid(breit), versetzt.rem_euclid(breit));
            let ecke = (sx == 1 || sx == breit - 1) && (y == 0 || y == hoch - 2);
            if sx == 0 || y == hoch - 1 || ecke {
                return -0.16;
            }
            let stein = 0.1 * streu(nr, r, self.saat + 70);
            return if y == 0 { 0.13 + stein } else { 0.02 + stein * 0.8 };
        }
        0.0
    }

    /// Ein Halm über der Kante, die langen neigen sich.
    fn halm(&self, i: i32, setze: &mut impl FnMut(i32, i32, Color)) {
        let x = self.links + i;
        let wurf = |n: i32| streu(x, n, self.saat + 20);
        let oben = self.oben(i);
        if (self.oben(i - 1) - oben).abs() > 3 || (self.oben(i + 1) - oben).abs() > 3 {
            return;
        }
        let hoch = match self.kante {
            Kante::Gras => {
                let welle = ((x as f32 * 0.09 + self.saat as f32).sin() + (x as f32 * 0.031).sin()) * 1.1;
                let lang = if wurf(1) < 0.06 { 4.0 + wurf(2) * 4.0 } else { 0.0 };
                if wurf(0) < 0.62 { (1.6 + welle + wurf(3) * 2.4 + lang).max(1.0) as i32 } else { 1 }
            }
            Kante::Schutt if wurf(0) < 0.2 => 1 + (wurf(2) * 2.4) as i32,
            _ => return,
        };
        let neigung = if wurf(5) < 0.5 { -1 } else { 1 };
        for h in 1..=hoch.min(HALM - 1) {
            let zur_seite = if h > 4 { neigung * ((h - 2) / 3) } else { 0 };
            let hell = 0.04 + 0.2 * wurf(4) + 0.012 * h as f32;
            let (farbe, licht) = self.farben(x);
            setze(i + zur_seite, oben - h, farbe.lerp(licht, hell as f64));
        }
    }

    /// Hin und wieder hängt eine Wurzel in die Erde.
    fn wurzel(&self, i: i32, setze: &mut impl FnMut(i32, i32, Color)) {
        let x = self.links + i;
        if self.kante != Kante::Gras || streu(x, 30, self.saat) > 0.016 {
            return;
        }
        let lang = 9 + (streu(x, 31, self.saat) * 22.0) as i32;
        let oben = self.oben(i);
        let mut seite: i32 = 0;
        for tief in 1..lang {
            let w = streu(x, 100 + tief, self.saat);
            if w < 0.3 {
                seite += if streu(x, 33, self.saat) < 0.5 { -1 } else { 1 };
            } else if w > 0.9 {
                seite -= if streu(x, 33, self.saat) < 0.5 { -1 } else { 1 };
            }
            if seite.abs() >= HALM || self.oben(i + seite) > oben + tief {
                return;
            }
            let hell = 0.13 * (1.0 - tief as f32 / lang as f32) + 0.03;
            setze(i + seite, oben + tief, self.ton(x, oben + tief, tief, hell));
        }
    }
}
