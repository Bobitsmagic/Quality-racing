//https://math.stackexchange.com/questions/3055263/path-of-a-simple-turning-car

use crate::{algebra::vector::Vector2, quality_racing::{car::{self, CarState}, car_physics::brrrrrr::Brrrrrr, control_state::ControlState}};

pub struct AxisTurning {
    pub speed: f64,
    pub last_steering_angle: f64,
}

fn steer_angle_from_speed(speed: f64) -> f64 {
    let percent = speed / car::MAX_SPEED;

    // let ratio = 1.0 - percent * 0.8; //Linear scaling from 1.0 to 0.2

    let a = 5.0; //Minimum angle
    let m = 0.10;
    // let ratio = a / (percent + a); //1/x
    let ratio = (1.0 - m) * (-a * percent).exp() + m;

    // println!("Steer angle ratio: {}", ratio);
    
    return 40.0_f64.to_radians() * ratio;
}

const STEER_SPEED: f64 = 100.0_f64.to_radians(); //degree per second

impl Brrrrrr for AxisTurning {
    fn new() -> Self {
        AxisTurning { speed: 0.0, last_steering_angle: 0.0 }
    }

    fn reset(&mut self, _: &CarState) {
        self.speed = 0.0;
        self.last_steering_angle = 0.0;
    }

    fn update(&mut self, mut car: CarState, dt: f64, input: &ControlState) -> CarState {
        
        let facing = Vector2::from_angle(car.rotation);
        
        let distance_traveled = self.speed * dt;
        self.speed += input.gas * car::ACCELERATION * dt;
        self.speed -= input.brake * car::BRAKE_ACCELERATION * dt;
        
        self.speed = self.speed.clamp(-car::MAX_SPEED * 0.1, car::MAX_SPEED);
        
        car.velocity = facing * self.speed;
        let target_steering_angle = input.steering * steer_angle_from_speed(self.speed.abs());

        let steer_dir = target_steering_angle - self.last_steering_angle;
        let steer_diff = steer_dir.signum() * steer_dir.abs().min(STEER_SPEED * dt);

        let steer_angle = self.last_steering_angle + steer_diff;
        self.last_steering_angle = steer_angle;

        // let steer_angle = target_steering_angle;

        if steer_angle.abs() < 0.001 { //if angle is too shallow, just move straight
            car.position += facing * distance_traveled;
            return car;
        }

        let alpha = steer_angle.tan() * distance_traveled / car::LENGTH;
        let orth = if steer_angle > 0.0 {
            facing.perp_right()
        } else {
            facing.perp_left()
        };
        let turn_radius = car::LENGTH / steer_angle.tan();
        let offset = turn_radius * ((1.0 - alpha.cos()) * orth + alpha.sin() * facing);

        let t = car.position - facing * car::HALF_LENGTH;
        let new_t = t + offset;


        let new_angle = car.rotation + alpha;
        let new_center = new_t + Vector2::from_angle(new_angle) * car::HALF_LENGTH;

        car.position = new_center;
        car.rotation = new_angle;

        return car;
    }
}