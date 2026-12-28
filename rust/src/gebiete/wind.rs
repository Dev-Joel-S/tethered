//! Der Wind im offenen Land. Der Ablauf setzt ihn, Gras, Regen und die Hauptperson richten sich danach.

use std::cell::Cell;

use crate::hilfe::sanft;

#[derive(Clone, Copy, Default)]
pub struct Wind {
    /// Wie sehr es immer weht, 0 bis 1.
    pub ruhig: f32,
    /// Stärke der Böe, 0 bis 1.
    pub boe: f32,
    /// Bis hierhin (x) ist sie schon da. Sie kommt immer von rechts.
    pub front: f32,
}

thread_local! {
    static WIND: Cell<Wind> = const { Cell::new(Wind { ruhig: 0.4, boe: 0.0, front: 0.0 }) };
}

/// Breite der Welle, mit der die Böe durchs Gras läuft.
const FRONT: f32 = 46.0;

impl Wind {
    pub fn boe_bei(&self, x: f32) -> f32 {
        self.boe * sanft(self.front - FRONT, self.front + FRONT, x)
    }
}

pub fn wind() -> Wind {
    WIND.get()
}

pub fn setze(wind: Wind) {
    WIND.set(wind);
}
