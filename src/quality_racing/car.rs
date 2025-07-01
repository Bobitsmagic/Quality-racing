use piston_window::color::WHITE;

use crate::{algebra::vector2::Vector2, gui::{colors::{RED, VIOLET}, render_object::{Object2D, Object3D}}, quality_racing::polygon::Polygon};

pub const WIDTH: f64 = 10.0;
pub const LENGTH: f64 = 20.0;
pub const HALF_WIDTH: f64 = WIDTH / 2.0;
pub const HALF_LENGTH: f64 = LENGTH / 2.0;

pub const ACCELERATION: f64 = 20.0; // m/s^2
pub const MAX_SPEED: f64 = 50.0; // m/s
pub const TURNING_RATE: f64 = 1.0; // radians per second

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
        let rot = 0.0;
        let front_left = self.position + Vector2::new(HALF_LENGTH, HALF_WIDTH).rotated(rot);
        let front_right = self.position + Vector2::new(-HALF_LENGTH, HALF_WIDTH).rotated(rot);
        let back_left = self.position + Vector2::new(HALF_LENGTH, -HALF_WIDTH).rotated(rot);
        let back_right = self.position + Vector2::new(-HALF_LENGTH, -HALF_WIDTH).rotated(rot);

        [front_left, front_right, back_left, back_right]
    }

    pub fn render_2d(&self) -> Vec<Object2D> {
        let [front_left, front_right, back_left, back_right] = self.get_corners();
        let mut objects = Vec::new();

        let poly = Polygon::new(vec![front_left, front_right, back_right, back_left]);

        objects.append(&mut poly.render(0.0, WHITE, VIOLET));
        
        
        if self.velocity.length() > 0.0 {
            let end_point = self.position + self.velocity.normalized() * 20.0;
            objects.push(Object2D::Line {
                start: self.position,
                end: end_point,
                color: RED,
            });
        }

        objects
    }

    pub fn render_3d(&self) -> Object3D {
        let [front_left, front_right, back_left, back_right] = self.get_corners();
        
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let corners = [
            front_left - self.position,
            front_right - self.position,
            back_left - self.position,
            back_right - self.position,
        ];

        Polygon::new(vec![corners[0], corners[1], corners[3], corners[2]]).add_line_data(VIOLET, &mut vertices, &mut indices);
        Polygon::new(vec![corners[0], corners[3], corners[2], corners[1]]).add_line_data(VIOLET, &mut vertices, &mut indices);

        for i in 0..vertices.len() {
            vertices[i].a_pos[2] = 0.2;
        }

        return Object3D::new(vertices, indices, gfx::Primitive::LineList);
    }

    pub fn get_model_matrix(&self) -> [[f32; 4]; 4] {
        let scale = 0.01;
        let cos = self.roation.cos() as f32;
        let sin = self.roation.sin() as f32;

        let rotation = [
            [cos, sin, 0.0, 0.0],
            [-sin, cos, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ];

        let transl = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [self.position.x as f32 * scale , 0.00001, self.position.y as f32 * scale, 1.0]
        ];

        let sm = [
            [scale, 0.0, 0.0, 0.0],
            [0.0, 0.0, scale, 0.0],
            [0.0, scale, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ];

        return vecmath::col_mat4_mul(vecmath::col_mat4_mul(transl, sm), rotation);
    }
}