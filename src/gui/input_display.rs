use std::f64::consts::PI;

use crate::{algebra::vector::Vector2, gui::{colors::RenderColor, render_object::Object2D}, quality_racing::control_state::{self, ControlState}};

fn square_fill(center: Vector2, side_length: f64, rotation: f64, border_color: RenderColor, fill_color: RenderColor, fill_ratio: f64) -> Vec<Object2D> {
    let half_length = side_length / 2.0;
    
    let mut corners = [
        Vector2::new(-half_length, -half_length),
        Vector2::new(half_length, -half_length),
        Vector2::new(half_length, half_length),
        Vector2::new(-half_length, half_length),
    ];

    for i in 0..4 {
        corners[i] = corners[i].rotated(rotation) + center;
    }
    
    let mut list = Vec::new();
    
    list.push(Object2D::Polygon { pos: vec![
        corners[0],
        corners[0] * (1.0 - fill_ratio) + corners[1] * fill_ratio,
        corners[3] * (1.0 - fill_ratio) + corners[2] * fill_ratio,
        corners[3],
    ], color: fill_color });

    for i in 0..4 {
        list.push(Object2D::Line { start: corners[i], end: corners[(i + 1) % corners.len()], color: border_color });
    }

    return list;

}

pub fn input_display(center: Vector2, side_length: f64, border_color: RenderColor, fill_color: RenderColor, control_state: ControlState) -> Vec<Object2D> {

    let mut objs = Vec::new();
    let right_steering = (-control_state.steering).max(0.0);
    let left_steering = (control_state.steering).max(0.0);
    let gas = control_state.gas;
    let brake = control_state.brake;

    
    objs.append(&mut square_fill(center + Vector2::new(side_length, 0.0), side_length, 0.0, border_color, fill_color, right_steering));
    objs.append(&mut square_fill(center + Vector2::new(-side_length, 0.0), side_length, PI, border_color, fill_color, left_steering));
    objs.append(&mut square_fill(center + Vector2::new(0.0, side_length), side_length, PI * 0.5, border_color, fill_color, gas));
    objs.append(&mut square_fill(center + Vector2::new(0.0, 0.0), side_length, -PI * 0.5, border_color, fill_color, brake));

    return objs;
}