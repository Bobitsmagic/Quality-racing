use core::f64;
use graphics::types::Color;
use piston_window::color::WHITE;
use rkyv::{Archive, Deserialize, Serialize};
use std::f64::consts::PI;

use crate::{
    algebra::{
        matrix::{Matrix3, Matrix4},
        vector::{self, Vector2, Vector3},
    },
    gui::{
        colors::{RED, VIOLET},
        render_object::{Object2D, Object3D},
        Vertex,
    },
    quality_racing::{
        track::{heightmap::HeightMap, polygon::Polygon},
        user_settings::ColorSettings,
    },
};

pub const WIDTH_WHEEL: f64 = 0.8;
pub const LENGTH_WHEEL: f64 = 1.4;
pub const HALF_WIDTH_WHEEL: f64 = WIDTH_WHEEL / 2.0;
pub const HALF_LENGTH_WHEEL: f64 = LENGTH_WHEEL / 2.0;

pub const HB_WIDTH: f64 = 0.9;
pub const HB_LENGTH: f64 = 2.25;

pub const WHEEL_DIAMETER: f64 = 0.38159353;
pub const WHEEL_RADIUS: f64 = WHEEL_DIAMETER / 2.0;

const CAR_HOVER_DISTANCE: f64 = 0.02;

pub const MIN_RPM: f64 = 1800.0;
pub const MAX_RPM: f64 = 7200.0;

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct CarState {
    pub position: Vector2,
    pub velocity: Vector2,
    pub acceleration: Vector2,
    pub pitch: Vector2,
    pub rotation: f64,
    pub rpm: f64,
    pub rotation_speed: f64,
    pub wheel_rotation: [f64; 4],
    pub wheel_angle: [f64; 2], //Front left, front right
}

impl Default for CarState {
    fn default() -> Self {
        CarState {
            position: Vector2::zero(),
            velocity: Vector2::zero(),
            acceleration: Vector2::zero(),
            pitch: Vector2::zero(),
            rpm: 1.0,
            rotation: 0.0,
            rotation_speed: 0.0,
            wheel_rotation: [0.0; 4],
            wheel_angle: [0.0; 2],
        }
    }
}

impl CarState {
    pub fn get_wheel_positions(&self) -> [Vector2; 4] {
        let rot = self.rotation;
        let front_left =
            self.position + Vector2::new(HALF_LENGTH_WHEEL, HALF_WIDTH_WHEEL).rotated(rot);
        let front_right =
            self.position + Vector2::new(HALF_LENGTH_WHEEL, -HALF_WIDTH_WHEEL).rotated(rot);
        let back_left =
            self.position + Vector2::new(-HALF_LENGTH_WHEEL, HALF_WIDTH_WHEEL).rotated(rot);
        let back_right =
            self.position + Vector2::new(-HALF_LENGTH_WHEEL, -HALF_WIDTH_WHEEL).rotated(rot);

        [front_left, front_right, back_left, back_right]
    }

    pub fn estimate_current_turn_radius(&self) -> f64 {
        if self.rotation_speed == 0.0 {
            return f64::INFINITY;
        }

        //2 pi / rot_speed * speed / 2pi
        let turn_radius = self.velocity.length() / self.rotation_speed;

        return turn_radius;
    }

    pub fn get_hitbox(&self) -> [Vector2; 4] {
        let length = HB_LENGTH / 2.0;
        let width = HB_WIDTH / 2.0;

        let rot = self.rotation;
        let front_left = self.position + Vector2::new(length, width).rotated(rot);
        let front_right = self.position + Vector2::new(length, -width).rotated(rot);
        let back_left = self.position + Vector2::new(-length, width).rotated(rot);
        let back_right = self.position + Vector2::new(-length, -width).rotated(rot);

        [front_left, front_right, back_left, back_right]
    }

    pub fn render_2d(&self) -> Vec<Object2D> {
        let [front_left, front_right, back_left, back_right] = self.get_wheel_positions();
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

    pub fn render_3d(&self, color_settings: &ColorSettings) -> [Object3D; 5] {
        let [front_left, front_right, back_left, back_right] = self.get_wheel_positions();

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let corners = [
            front_left - self.position,
            front_right - self.position,
            back_left - self.position,
            back_right - self.position,
        ];

        Polygon::new(vec![corners[0], corners[1], corners[3], corners[2]]).add_line_data(
            color_settings.main_color,
            &mut vertices,
            &mut indices,
        );
        Polygon::new(vec![corners[0], corners[3], corners[2], corners[1]]).add_line_data(
            color_settings.main_color,
            &mut vertices,
            &mut indices,
        );

        // let turnradius = 0.17;
        // let v1 = Vector2::new(-HALF_LENGTH, turnradius);
        // let v2 = Vector2::new(-HALF_LENGTH, 0.0);
        // Polygon::new(vec![v1, v2]).add_line_data(WHITE, &mut vertices, &mut indices);

        // return Object3D::new(vertices, indices, gfx::Primitive::LineList);

        return [
            Object3D::load_obj_file("assets/meshes/car_cool.obj", color_settings),
            Object3D::load_obj_file("assets/meshes/wheel.obj", color_settings),
            Object3D::load_obj_file("assets/meshes/wheel.obj", color_settings),
            Object3D::load_obj_file("assets/meshes/wheel.obj", color_settings),
            Object3D::load_obj_file("assets/meshes/wheel.obj", color_settings),
        ];
    }

    pub fn render_minimap_circle(&self, color: Color) -> Object3D {
        let n = 10;
        let poly = Polygon::regular(n, 10.0, Vector2::new(0.0, 0.0));

        let mut vertices = Vec::new();

        vertices.push(Vertex::new([0.0, 0.0, 0.0], color));
        for &v in poly.vertices.iter() {
            vertices.push(Vertex::new(v.into::<3>().to_array_f32(), color));
        }

        let mut indices = Vec::new();

        for i in 0..n {
            indices.push(0);
            indices.push(i as u32 + 1);
            indices.push(((i + 1) % n) as u32 + 1);
        }

        let mut obj = Object3D::new(vertices, indices, gfx::Primitive::TriangleList);

        obj.draw_2d = true;

        return obj;
    }

    pub fn get_car_up(&self, height_map: &HeightMap) -> (Vector3, f64) {
        let wheel_pos = self
            .get_wheel_positions()
            .map(|p| p.vector3(height_map.evaluate(p)));
        let front_left_diagonal = wheel_pos[0].z() + wheel_pos[3].z();
        let front_right_diagonal = wheel_pos[1].z() + wheel_pos[2].z();

        let car_up = -if front_left_diagonal > front_right_diagonal {
            Vector3::normal_from_triangle(wheel_pos[0], wheel_pos[3], wheel_pos[2])
        } else {
            Vector3::normal_from_triangle(wheel_pos[1], wheel_pos[3], wheel_pos[2])
        };

        return (car_up, front_left_diagonal.max(front_right_diagonal) / 2.0);
    }

    pub fn get_model_matrix(&self, height_map: &HeightMap) -> [[f32; 4]; 4] {
        let rm = Matrix4::from_m3(Matrix3::rotate_axis(
            Vector3::new(0.0, 0.0, 1.0),
            self.rotation,
        ));

        let pitch_axis =
            Vector3::new(self.pitch.x(), self.pitch.y(), 1.0).cross(Vector3::new(0.0, 0.0, 1.0));
        let pitch_matrix =
            Matrix4::from_m3(Matrix3::rotate_axis(pitch_axis, self.pitch.length() * 0.2));

        let wheel_pos = self
            .get_wheel_positions()
            .map(|p| p.vector3(height_map.evaluate(p)));
        let front_left_diagonal = wheel_pos[0].z() + wheel_pos[3].z();
        let front_right_diagonal = wheel_pos[1].z() + wheel_pos[2].z();

        let car_up = -if front_left_diagonal > front_right_diagonal {
            Vector3::normal_from_triangle(wheel_pos[0], wheel_pos[3], wheel_pos[2])
        } else {
            Vector3::normal_from_triangle(wheel_pos[1], wheel_pos[3], wheel_pos[2])
        };

        let axis = car_up.cross(Vector3::new(0.0, 0.0, 1.0));
        let angle = -car_up.angle_between(Vector3::new(0.0, 0.0, 1.0));
        let floor_angle_matrix = Matrix4::from_m3(Matrix3::rotate_axis(axis, angle));

        let trans = Matrix4::translation(
            -self.position.x() as f64,
            CAR_HOVER_DISTANCE + front_left_diagonal.max(front_right_diagonal) / 2.0,
            self.position.y() as f64,
        );

        let sm = Matrix4::permutation(&[0, 2, 1, 3]) * Matrix4::scale_dims(-1.0, 1.0, 1.0);

        return (trans * sm * floor_angle_matrix * pitch_matrix * rm).to_opengl_matrix();
    }

    pub fn get_wheel_matrices(&self, height_map: &HeightMap) -> [[[f32; 4]; 4]; 4] {
        let wheel_pos = self
            .get_wheel_positions()
            .map(|p| p.vector3(height_map.evaluate(p)));
        let front_left_diagonal = wheel_pos[0].z() + wheel_pos[3].z();
        let front_right_diagonal = wheel_pos[1].z() + wheel_pos[2].z();

        let car_up = -if front_left_diagonal > front_right_diagonal {
            Vector3::normal_from_triangle(wheel_pos[0], wheel_pos[3], wheel_pos[2])
        } else {
            Vector3::normal_from_triangle(wheel_pos[1], wheel_pos[3], wheel_pos[2])
        };

        let axis = car_up.cross(Vector3::new(0.0, 0.0, 1.0));
        let angle = -car_up.angle_between(Vector3::new(0.0, 0.0, 1.0));
        let floor_angle_matrix = Matrix4::from_m3(Matrix3::rotate_axis(axis, angle));

        let mut mats = [[[0.0; 4]; 4]; 4];
        for i in 0..4 {
            let is_right_wheel = i % 2 == 1;
            let rm = Matrix4::from_m3(Matrix3::rotate_axis(
                Vector3::new(0.0, 0.0, 1.0),
                self.rotation
                    + if i <= 1 { self.wheel_angle[i] } else { 0.0 }
                    + if is_right_wheel { PI } else { 0.0 },
            )) * Matrix4::from_m3(Matrix3::rotate_axis(
                Vector3::new(0.0, 1.0, 0.0),
                self.wheel_rotation[i] * if is_right_wheel { -1.0 } else { 1.0 },
            ));

            let trans = Matrix4::translation(
                -wheel_pos[i].x(),
                CAR_HOVER_DISTANCE
                    + WHEEL_RADIUS
                    + height_map.evaluate(Vector2::new(wheel_pos[i].x(), wheel_pos[i].y())),
                wheel_pos[i].y(),
            );

            let sm = Matrix4::permutation(&[0, 2, 1, 3]) * Matrix4::scale_dims(-1.0, 1.0, 1.0);

            mats[i] = (trans * sm * floor_angle_matrix.clone() * rm).to_opengl_matrix();
        }

        return mats;
    }
}
