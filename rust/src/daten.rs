//! Farbpaletten der Gebiete, liegen als .tres in daten/farben/.

use godot::classes::{IResource, Resource};
use godot::prelude::*;

/// Farben eines Gebiets. Rot gehört dem Faden und kommt hier nicht vor.
#[derive(GodotClass)]
#[class(init, tool, base = Resource)]
pub struct Palette {
    #[export]
    #[init(val = Color::from_rgb(0.4, 0.45, 0.5))]
    pub himmel_oben: Color,
    #[export]
    #[init(val = Color::from_rgb(0.62, 0.67, 0.7))]
    pub himmel_unten: Color,
    #[export]
    #[init(val = Color::from_rgb(0.8, 0.84, 0.86))]
    pub licht: Color,
    #[export]
    #[init(val = Color::from_rgb(0.5, 0.56, 0.6))]
    pub fern: Color,
    #[export]
    #[init(val = Color::from_rgb(0.36, 0.42, 0.46))]
    pub mittel: Color,
    #[export]
    #[init(val = Color::from_rgb(0.2, 0.25, 0.29))]
    pub nah: Color,
    #[export]
    #[init(val = Color::from_rgb(0.05, 0.06, 0.08))]
    pub vordergrund: Color,
    #[export]
    #[init(val = Color::from_rgb(0.62, 0.67, 0.7))]
    pub nebel: Color,

    /// Wie kräftig die Farben sind: am Anfang und am Ende des Gebiets.
    #[export(range = (0.0, 1.2))]
    #[init(val = 0.2)]
    pub farbkraft_anfang: f32,
    #[export(range = (0.0, 1.2))]
    #[init(val = 0.2)]
    pub farbkraft_ende: f32,
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.5)]
    pub vignette: f32,

    base: Base<Resource>,
}

#[godot_api]
impl IResource for Palette {}
