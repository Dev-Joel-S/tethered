//! Dampf über warmem Wasser. Daneben wird ihm warm, siehe gebiete/kaelte.rs.

use godot::classes::cpu_particles_2d::{EmissionShape, Parameter};
use godot::classes::{CpuParticles2D, Curve, Gradient, INode2D, Node2D};
use godot::prelude::*;

use crate::hilfe;
use crate::spiel::klang;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Dampf {
    #[export]
    #[init(val = 80.0)]
    pub breite: f32,
    #[init(val = 0.3)]
    pause: f32,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Dampf {
    fn ready(&mut self) {
        self.base_mut().add_to_group("waerme");
        let mut p = CpuParticles2D::new_alloc();
        p.set_amount(26);
        p.set_lifetime(3.4);
        p.set_pre_process_time(4.0);
        p.set_emission_shape(EmissionShape::RECTANGLE);
        p.set_emission_rect_extents(Vector2::new(self.breite / 2.0 - 6.0, 1.0));
        p.set_direction(Vector2::new(0.1, -1.0));
        p.set_spread(14.0);
        p.set_gravity(Vector2::new(2.0, -3.0));
        p.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 5.0);
        p.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 12.0);
        p.set_param_min(Parameter::SCALE, 2.0);
        p.set_param_max(Parameter::SCALE, 6.0);
        let mut groesser = Curve::new_gd();
        groesser.add_point(Vector2::new(0.0, 0.4));
        groesser.add_point(Vector2::new(1.0, 1.0));
        p.set_param_curve(Parameter::SCALE, &groesser);
        let mut verlauf = Gradient::new_gd();
        let farbe = |a: f32| Color::from_rgba(0.88, 0.95, 0.97, a);
        verlauf.set_offsets(&PackedFloat32Array::from([0.0, 0.2, 1.0]));
        verlauf.set_colors(&PackedColorArray::from([farbe(0.0), farbe(0.2), farbe(0.0)]));
        p.set_color_ramp(&verlauf);
        self.base_mut().add_child(&p);
    }

    fn physics_process(&mut self, delta: f64) {
        self.pause -= delta as f32;
        if self.pause < 0.0 {
            self.pause = hilfe::zufall(1.5, 1.9);
            klang::spiele_bei(&self.to_gd().upcast(), "quelle", -16.0, 260.0, 0.1);
        }
    }
}

#[godot_api]
impl Dampf {
    #[func]
    fn wie_warm(&self) -> f32 {
        1.0
    }
}
