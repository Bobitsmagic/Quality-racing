use crate::{
    algebra::vector::Vector2,
    quality_racing::{
        car::CarState,
        car_physics::axis_turning,
        control_state::ControlState,
        track::{polygon::Polygon, race_track::RaceTrack},
    },
};

pub const MIN_TURN_RADIUS: f64 = 3.83531;

fn _turn_radius_from_speed(speed: f64) -> f64 {
    (1.38 * speed - 4.4).max(MIN_TURN_RADIUS)
}

pub fn speed_from_turn_radius(mut radius: f64) -> f64 {
    // assert!(radius >= MIN_TURN_RADIUS);

    radius = radius.max(MIN_TURN_RADIUS);

    (radius / 1.38 + 4.4 / 1.38).min(axis_turning::MAX_SPEED)
}

pub fn estimate_speeds(radii: &Vec<f64>, points: &Vec<Vector2>) -> Vec<f64> {
    let min_speed = speed_from_turn_radius(MIN_TURN_RADIUS);

    let mut speeds = radii
        .iter()
        .map(|&r| speed_from_turn_radius(r))
        .collect::<Vec<_>>();

    for i in (0..speeds.len()).rev() {
        let v0 = speeds[(i + points.len() - 1) % points.len()];
        let v1 = speeds[i];

        if v1 >= v0 {
            continue;
        }

        let prev_p = points[(i + points.len() - 1) % points.len()];
        let current_p = points[i];
        let distance = (prev_p - current_p).length();

        let a = axis_turning::BRAKE_ACCELERATION;
        let dis = (v1 * v1 + 4.0 * a * distance).sqrt();

        let times = [(-v1 + dis) / (2.0 * a), (-v1 - dis) / (2.0 * a)];

        let t = times[0].max(times[1]);

        let max_prev_speed = v1 + a * t;

        if v0 > max_prev_speed {
            // dbg!(times);
            speeds[(i + points.len() - 1) % points.len()] = max_prev_speed;
        }
    }

    return speeds;
}

pub fn drive(
    car: CarState,
    next_cp: Vector2,
    ahead_cp: Vector2,
    target_speed: f64,
    ideal_distance: f64,
) -> ControlState {
    let target_dir = next_cp - car.position;
    let car_dir = Vector2::from_angle(car.rotation);
    let mut input = ControlState::default();
    let angle_scale = car_dir.angle_between(target_dir)
        * if car_dir.perp_left().dot(target_dir) > 0.0 {
            1.0
        } else {
            -1.0
        };

    let target_angle = ahead_cp - next_cp;
    let signed_target_angle = target_angle.angle_between(car_dir)
        * if car_dir.perp_left().dot(target_angle) > 0.0 {
            1.0
        } else {
            -1.0
        };

    let distance_scale = target_dir.length() * 0.2;

    input.steering = angle_scale * distance_scale + signed_target_angle * 5.0;

    if car.velocity.length() > target_speed {
        input.brake = 1.0;
    } else {
        input.gas = 1.0;
    }

    input
}
