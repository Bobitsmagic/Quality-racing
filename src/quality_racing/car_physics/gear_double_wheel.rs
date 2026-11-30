//https://math.stackexchange.com/questions/3055263/path-of-a-simple-turning-car

use rkyv::{Archive, Deserialize, Serialize};

use crate::{
    algebra::vector::Vector2,
    quality_racing::{
        car::{self, CarState, WHEEL_RADIUS},
        car_physics::physic_variation::PhysicVariation,
        control_state::ControlState,
    },
};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct GearDoubleWheel {
    pub speed: f64,
    pub gear: i32,
    pub last_steering_angle: f64,
}

pub const BRAKE_ACCELERATION: f64 = 15.0; // m/s^2
const AIR_RESISTIANCE_FACTOR: f64 = 0.0005;
const ROLL_RESITANCE_FACTOR: f64 = 0.5; //m/s^2
pub const MAX_SPEED: f64 = 50.0; // m/s
pub const TURNING_RATE: f64 = 1.0; // radians per second

const GEAR_RATIO: f64 = 1.5;
const ACCELERATION_CONSTANT: f64 = 0.8;
const MAX_GEAR: i32 = 4;
const GEAR_UP_MARGIN: f64 = 1.1;
const RPM_CHANGE_SPEED: f64 = 10_000.0; //rpm/s

fn air_resitance(speed: f64) -> f64 {
    (speed * speed * AIR_RESISTIANCE_FACTOR + ROLL_RESITANCE_FACTOR) * speed.signum()
}

fn gear_value(gear: i32) -> f64 {
    GEAR_RATIO.powi(gear)
}

//Acceleration based on speed, assuming gear "0"
fn basic_speed_acc_curve(speed: f64) -> f64 {
    -speed * (speed - 8.0) * ACCELERATION_CONSTANT
}

//Acceleration curve of each gear based on speed
fn gear_speed_acc_curve(speed: f64, gear: i32) -> f64 {
    let v = basic_speed_acc_curve(speed / gear_value(gear)) / gear_value(gear);
    if speed < 1.0 {
        return 2.0_f64.max(v);
    }

    v
}

fn steer_angle_from_speed(speed: f64) -> f64 {
    // let angle = PI * (-speed * 0.4).exp() + 0.01;

    let mut angle = 1.0 / (speed - 3.0);
    if speed < 3.0 {
        angle = 0.35;
    }
    return (angle).min(0.35);
}

const STEER_SPEED: f64 = 100.0_f64.to_radians(); //degree per second

impl PhysicVariation for GearDoubleWheel {
    fn new() -> Self {
        GearDoubleWheel {
            speed: 0.0,
            last_steering_angle: 0.0,
            gear: 1,
        }
    }

    fn reset(&mut self, _: &CarState) {
        self.speed = 0.0;
        self.last_steering_angle = 0.0;
    }

    fn update(&mut self, mut car: CarState, dt: f64, input: &ControlState) -> CarState {
        let facing = Vector2::from_angle(car.rotation);

        let distance_traveled = self.speed * dt;
        let mut acc = gear_speed_acc_curve(self.speed, self.gear);

        let new_rpm = car::MIN_RPM
            + (car::MAX_RPM - car::MIN_RPM) * self.speed.abs() / gear_value(self.gear) / 8.0;

        if input.gas > 0.0
            && self.gear < MAX_GEAR
            && gear_speed_acc_curve(self.speed, self.gear + 1) > acc * GEAR_UP_MARGIN
        {
            self.gear += 1;
            // println!("Changed to gear: {}", self.gear);
        } else {
            if self.gear > 1
                && gear_speed_acc_curve(self.speed, self.gear - 1) > acc * GEAR_UP_MARGIN
            {
                self.gear -= 1;
                // println!("Changed to gear: {}", self.gear);
            }
        }

        let mut rpm_step_speed = (new_rpm - car.rpm) / dt;

        if rpm_step_speed.abs() > RPM_CHANGE_SPEED {
            // println!("Rpm step to big: {:.1}", rpm_step_speed);
            rpm_step_speed = rpm_step_speed.clamp(-RPM_CHANGE_SPEED, RPM_CHANGE_SPEED);
            acc = 0.0;
        }

        car.rpm += rpm_step_speed * dt;

        self.speed += input.gas * acc * dt;
        self.speed -= air_resitance(self.speed) * dt;
        self.speed -= input.brake * BRAKE_ACCELERATION * dt;

        self.speed = self.speed.clamp(-MAX_SPEED * 0.1, MAX_SPEED);

        let new_velo = facing * self.speed;
        car.acceleration = new_velo - car.velocity;
        car.pitch = car.pitch * 0.95 + car.acceleration * 0.05;

        car.velocity = new_velo;
        let target_steering_angle = input.steering * steer_angle_from_speed(self.speed.abs());

        let steer_dir = target_steering_angle - self.last_steering_angle;
        let steer_diff = steer_dir.signum() * steer_dir.abs().min(STEER_SPEED * dt);

        let steer_angle = self.last_steering_angle + steer_diff;
        self.last_steering_angle = steer_angle;

        // let steer_angle = target_steering_angle;

        if steer_angle.abs() < 0.001 {
            //if angle is too shallow, just move straight
            car.position += facing * distance_traveled;
            car.rotation_speed = 0.0;

            let extra_angle = distance_traveled / WHEEL_RADIUS;
            for i in 0..4 {
                car.wheel_rotation[i] += extra_angle;
            }

            return car;
        }
        car.wheel_angle = [steer_angle; 2];

        let alpha = steer_angle.tan() * distance_traveled / car::LENGTH_WHEEL;
        let orth = if steer_angle > 0.0 {
            facing.perp_right()
        } else {
            facing.perp_left()
        };
        let turn_radius = car::LENGTH_WHEEL / steer_angle.tan();
        let offset = turn_radius * ((1.0 - alpha.cos()) * orth + alpha.sin() * facing);

        let t = car.position - facing * car::HALF_LENGTH_WHEEL;
        let new_t = t + offset;

        let new_angle = car.rotation + alpha;
        let new_center = new_t + Vector2::from_angle(new_angle) * car::HALF_LENGTH_WHEEL;

        let prev_wheel_pos = car.get_wheel_positions();
        car.position = new_center;
        car.rotation = new_angle;
        car.rotation_speed = alpha / dt;

        let wheel_pos = car.get_wheel_positions();

        //Wheel travels (ugly)
        for i in 0..4 {
            car.wheel_rotation[i] += (prev_wheel_pos[i] - wheel_pos[i]).length() / WHEEL_RADIUS;
        }

        return car;
    }
}
