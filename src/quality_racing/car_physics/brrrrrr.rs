use crate::quality_racing::{car::CarState, input_state::InputState};

pub trait Brrrrrr {
    fn new() -> Self;
    fn reset(&mut self, car: &CarState);
    fn update(&mut self, car: CarState, dt: f64, input: &InputState) -> CarState;    
} 