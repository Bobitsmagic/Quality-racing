use crate::{algebra::vector::Vector2, quality_racing::{car::{self, CarState}, car_physics::brrrrrr::Brrrrrr, input_state::InputState}};

pub struct HansPhys {
    pub speed: f64,
}

impl Default for HansPhys {
    fn default() -> Self {
        HansPhys {
            speed: 0.0,
        }
    }
}

impl  Brrrrrr for HansPhys {
    fn reset(&mut self, _: &CarState) {
        self.speed = 0.0;
    }

    fn update(&mut self, mut car: CarState, dt: f64, input: &InputState) -> CarState {
        
        car.velocity = Vector2::from_angle(car.roation) * self.speed;
        car.position = car.position + car.velocity * dt;
        car.roation += input.steering * car::TURNING_RATE * dt;

        self.speed += input.gas * car::ACCELERATION * dt;
        self.speed -= input.brake * car::BRAKE_ACCELERATION * dt;
        
        if self.speed < 0.0 {
            self.speed = 0.0;
        }

        return car;
    }
}