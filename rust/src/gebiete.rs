//! Die Gebiete und alles, was in ihnen steht.
//!
//! Jedes Gebiet ist eine Szene, die von gebiete/gebiet.tscn erbt. Was nur dort passiert, steht in
//! einem eigenen Knoten "Ablauf" darin: Wald, Leere, Verfall, Haeuser, Stadt.

pub mod gebiet;

pub mod abendgang;
pub mod ballspiel;
pub mod haeuser;
pub mod leere;
pub mod stadt;
pub mod stoerungen;
pub mod verfall;
pub mod wald;

pub mod ball;
pub mod bewegt;
pub mod boden;
pub mod ebene;
pub mod hindernis;
pub mod kleinigkeit;
pub mod klippe;
pub mod licht;
pub mod nebel;
pub mod panorama;
pub mod schaukel;
pub mod schiebbar;
pub mod schwebeteilchen;
pub mod tonquelle;
pub mod treppe;
pub mod umstossbar;
pub mod vorderwand;
