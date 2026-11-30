use std::f64::consts::PI;

use crate::{
    algebra::vector::{Vector2, Vector3},
    quality_racing::{car::CarState, track::heightmap::HeightMap},
};

pub type CameraFunction = fn(&CarState, Vector2, bool, &HeightMap) -> [Vector3; 3];

pub const ALL_CAMS: [CameraFunction; 2] = [standard_cam, interior_cam];

pub fn standard_cam(
    car: &CarState,
    joystick: Vector2,
    backwards: bool,
    height_map: &HeightMap,
) -> [Vector3; 3] {
    let rot = if backwards {
        car.rotation + PI
    } else {
        car.rotation
    } + joystick.x();
    let look_at = car.position + Vector2::from_angle(rot);
    let pos = car.position - Vector2::from_angle(rot) * 2.5;

    let (_, car_height) = car.get_car_up(height_map);

    let cam_pos = Vector3::new(-pos.x(), 1.5 + car_height, pos.y());
    let look_at = Vector3::new(-look_at.x(), 0.1 + car_height, look_at.y());
    let up = Vector3::new(0.0, 1.0, 0.0);

    return [cam_pos, look_at, up];
}

pub fn interior_cam(
    car: &CarState,
    joystick: Vector2,
    backwards: bool,
    height_map: &HeightMap,
) -> [Vector3; 3] {
    let rot = if backwards {
        car.rotation + PI
    } else {
        car.rotation
    };
    let side_offset = Vector2::from_angle(rot + 0.5 * PI) * 0.2;
    let look_at = car.position + Vector2::from_angle(rot - joystick.x()) * 4.0 + side_offset;
    let pos = car.position + Vector2::from_angle(rot) * 0.1 + side_offset;

    let cam_pos = Vector3::new(-pos.x(), 0.7, pos.y());
    let look_at = Vector3::new(-look_at.x(), 0.7, look_at.y());
    let up = Vector3::new(0.0, 0.99, 0.0);

    return [cam_pos, look_at, up];
}
