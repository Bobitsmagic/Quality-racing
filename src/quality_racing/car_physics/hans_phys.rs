use crate::{
    algebra::vector::Vector2,
    quality_racing::{
        car::CarState, car_physics::physic_variation::PhysicVariation, control_state::ControlState,
    },
};

pub const ACCELERATION: f64 = 5.0; // m/s^2
pub const BRAKE_ACCELERATION: f64 = 20.0; // m/s^2
pub const MAX_SPEED: f64 = 27.0; // m/s
pub const TURNING_RATE: f64 = 1.0; // radians per second

pub struct HansPhys {
    pub speed: f64,
}

impl PhysicVariation for HansPhys {
    fn new() -> Self {
        HansPhys { speed: 0.0 }
    }

    fn reset(&mut self, _: &CarState) {
        self.speed = 0.0;
    }

    fn update(&mut self, mut car: CarState, dt: f64, input: &ControlState) -> CarState {
        car.velocity = Vector2::from_angle(car.rotation) * self.speed;
        car.position = car.position + car.velocity * dt;
        car.rotation += input.steering * TURNING_RATE * dt;

        self.speed += input.gas * ACCELERATION * dt;
        self.speed -= input.brake * BRAKE_ACCELERATION * dt;

        if self.speed < 0.0 {
            self.speed = 0.0;
        }

        return car;
    }
}
