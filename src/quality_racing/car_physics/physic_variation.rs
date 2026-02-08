use crate::quality_racing::{car::CarState, control_state::ControlState};

pub trait PhysicVariation {
    fn new() -> Self;
    fn reset(&mut self, car: &CarState);
    fn update(&mut self, car: CarState, dt: f64, input: &ControlState) -> CarState;
}
