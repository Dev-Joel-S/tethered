//! Hinter einem Fenster redet jemand. Man hört nur, dass gesprochen wird, und sieht niemanden.

use godot::prelude::*;

use crate::hilfe::{zufall, zufallszahl};
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Gemurmel {
    /// Wer hier redet: "hoch", "mittel", "tief" oder "kind". Bei zweien wechseln sie sich ab.
    #[export]
    pub stimmen: PackedStringArray,
    #[export]
    #[init(val = -21.0)]
    pub laut: f32,
    /// Klappert zwischendurch, zum Beispiel Geschirr. Leer heißt, es bleibt beim Reden.
    #[export]
    pub geraeusch: GString,

    /// So viele Silben hat der Satz noch.
    silben: usize,
    #[init(val = 1.0)]
    bis: f32,
    dran: usize,
    hoehe: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Gemurmel {
    fn ready(&mut self) {
        self.bis = zufall(0.4, 2.5);
    }

    fn physics_process(&mut self, delta: f64) {
        self.bis -= delta as f32;
        if self.bis > 0.0 || self.stimmen.is_empty() {
            return;
        }
        let ort = self.to_gd().upcast::<Node2D>();
        if self.silben == 0 {
            // Der Nächste ist dran.
            self.dran = (self.dran + 1) % self.stimmen.len();
            self.silben = 3 + zufallszahl(8);
            self.hoehe = zufall(0.92, 1.0);
            self.bis = zufall(0.5, 2.6);
            if !self.geraeusch.is_empty() && zufallszahl(3) == 0 {
                klang::spiele_bei(&ort, &self.geraeusch.to_string(), self.laut - 2.0, 330.0, 0.15);
            }
            return;
        }
        self.silben -= 1;
        let stimme = format!("stimme_{}", self.stimmen[self.dran]);
        klang::spiele_bei(&ort, &stimme, self.laut, 330.0, 0.1 * self.hoehe);
        self.bis = zufall(0.1, 0.21);
    }
}
