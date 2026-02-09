use rkyv::{Archive, Deserialize, Serialize};

use crate::{
    algebra::vector::Vector2,
    quality_racing::{
        car::CarState,
        car_physics::physic_variation::PhysicVariation,
        control_state::ControlState,
    },
};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct WieselPhysics {
    pub speed: f64,
}

impl PhysicVariation for WieselPhysics {
    fn new() -> Self {
        WieselPhysics {
            speed: 0.0,
        }
    }

    //If reset to a checkpoint
    fn reset(&mut self, _: &CarState) {
        self.speed = 0.0;
    }

    fn update(&mut self, mut car: CarState, dt: f64, input: &ControlState) -> CarState {
        car.velocity = Vector2::from_angle(car.rotation) * self.speed;
        car.position = car.position + car.velocity * dt;

        self.speed += input.gas * 1.0 * dt;
        
        
        if self.speed < 0.0 {
            self.speed = 0.0;
        }

        return car;
    }
}
