use piston_window::color::WHITE;

use crate::{algebra::vector2::Vector2, gui::{colors::{RED, VIOLET}, render_object::RenderObject}, quality_racing::polygon::Polygon};

pub const WIDTH: f64 = 10.0;
pub const LENGTH: f64 = 20.0;
pub const HALF_WIDTH: f64 = WIDTH / 2.0;
pub const HALF_LENGTH: f64 = LENGTH / 2.0;

pub const ACCELERATION: f64 = 500.0; // m/s^2
pub const MAX_SPEED: f64 = 500.0; // m/s
pub const TURNING_RATE: f64 = 10.0; // radians per second

pub struct Car {
    pub position: Vector2,
    pub velocity: Vector2,
    pub roation: f64,
    pub rotation_speed: f64,
}

impl Default for Car {
    fn default() -> Self {
        Car {
            position: Vector2::new(0.0, 0.0),
            velocity: Vector2::new(0.0, 0.0),
            roation: 0.0,
            rotation_speed: 0.0,
        }
    }
}

impl Car {
    pub fn get_corners(&self) -> [Vector2; 4] {
        let front_left = self.position + Vector2::new(HALF_WIDTH, HALF_LENGTH).rotated(self.roation);
        let front_right = self.position + Vector2::new(-HALF_WIDTH, HALF_LENGTH).rotated(self.roation);
        let back_left = self.position + Vector2::new(HALF_WIDTH, -HALF_LENGTH).rotated(self.roation);
        let back_right = self.position + Vector2::new(-HALF_WIDTH, -HALF_LENGTH).rotated(self.roation);

        [front_left, front_right, back_left, back_right]
    }

    pub fn render(&self) -> Vec<RenderObject> {
        let [front_left, front_right, back_left, back_right] = self.get_corners();
        let mut objects = Vec::new();

        let poly = Polygon::new(vec![front_left, front_right, back_right, back_left]);

        objects.append(&mut poly.render(0.0, WHITE, VIOLET));
        
        
        if self.velocity.length() > 0.0 {
            let end_point = self.position + self.velocity.normalized() * 20.0;
            objects.push(RenderObject::Line {
                start: self.position,
                end: end_point,
                color: RED,
            });
        }

        objects
    }
}