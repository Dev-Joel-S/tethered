//! Ein Bild einer Cutscene: Bild, Dauer, Fahrt, Ton und auf Wunsch der Faden darüber.

use godot::classes::{IResource, Resource, Texture2D};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, tool, base = Resource)]
pub struct Einstellung {
    #[export]
    pub bild: Option<Gd<Texture2D>>,
    #[export]
    #[init(val = 2.0)]
    pub dauer: f32,

    /// Lage der linken oberen Bildecke auf dem Schirm, am Anfang und am Ende.
    #[export_group(name = "Fahrt")]
    #[export]
    pub von: Vector2,
    #[export]
    pub bis: Vector2,
    /// 0 gleichmäßig, 1 läuft weich aus, -1 beschleunigt.
    #[export(range = (-1.0, 1.0))]
    pub auslaufen: f32,
    #[export]
    pub wackeln: f32,

    /// Zweite Ebene über dem Bild. Leer lassen, wenn alles in einem Bild gezeichnet ist.
    #[export_group(name = "Figur")]
    #[export]
    pub figur: Option<Gd<Texture2D>>,
    #[export]
    pub figur_von: Vector2,
    #[export]
    pub figur_bis: Vector2,
    #[export]
    pub figur_drehung_von: f32,
    #[export]
    pub figur_drehung_bis: f32,
    #[export]
    #[init(val = 1.0)]
    pub figur_groesse_von: f32,
    #[export]
    #[init(val = 1.0)]
    pub figur_groesse_bis: f32,

    /// Ausschalten, wenn der Faden schon im Bild gezeichnet ist.
    #[export_group(name = "Faden")]
    #[export]
    pub faden_zeigen: bool,
    /// Wo er sitzt, gemessen in der Figur (ohne Figur: im Bild).
    #[export]
    pub faden_kopf: Vector2,
    #[export]
    #[init(val = 1.0)]
    pub faden_sichtbar_von: f32,
    #[export]
    #[init(val = 1.0)]
    pub faden_sichtbar_bis: f32,
    #[export]
    #[init(val = 0.2)]
    pub faden_spannung_von: f32,
    #[export]
    #[init(val = 0.2)]
    pub faden_spannung_bis: f32,
    #[export]
    #[init(val = crate::faden::FEIN)]
    pub faden_dicke: f32,
    /// Zeigt den Faden formatfüllend aus der Nähe.
    #[export]
    pub faden_nah: bool,
    /// Sekunde, in der er reißt. Kleiner als 0: gar nicht.
    #[export]
    #[init(val = -1.0)]
    pub riss_bei: f32,

    #[export_group(name = "Ton und Blende")]
    #[export]
    pub ton: GString,
    #[export]
    pub ton_db: f32,
    #[export]
    pub ton_ab: f32,
    #[export]
    pub umgebung: GString,
    /// Blendet zu Beginn aus dieser Farbe ein.
    #[export]
    pub blende_dauer: f32,
    #[export]
    #[init(val = Color::BLACK)]
    pub blende_farbe: Color,

    base: Base<Resource>,
}

#[godot_api]
impl IResource for Einstellung {}
