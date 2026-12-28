//! Station auf einem Weg, zum Beispiel dem der Katze.

use godot::classes::{IMarker2D, Marker2D};
use godot::prelude::*;

#[derive(GodotConvert, Var, Export, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[godot(via = i32)]
pub enum Art {
    #[default]
    Laufen,
    Springen,
    Schleichen,
    Rennen,
}

#[derive(GodotClass)]
#[class(init, base = Marker2D)]
pub struct Wegpunkt {
    /// So kommt die Figur hierher.
    #[export]
    pub art: Art,
    /// Hier wartet sie, bis die Hauptperson nah genug ist.
    #[export]
    pub warten: bool,
    #[export]
    #[init(val = 120.0)]
    pub naehe: f32,

    base: Base<Marker2D>,
}

#[godot_api]
impl IMarker2D for Wegpunkt {}
