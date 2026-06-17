use bezier_rs::Bezier;
use rand::Rng;

use crate::{algebra::vector::{Vector, Vector2, Vector3}, bots::center_drive::speed_from_turn_radius, gui::{Vertex, colors::ROAD_COLOR, render_object::Object3D}};

pub struct HeightMap {
    min_pos: Vector2,
    max_pos: Vector2,
    width: usize,
    height: usize,
    heights: Vec<Vec<f64>>
}

impl HeightMap {
    pub fn random(min_pos: Vector2, max_pos: Vector2, samples_per_unit: f64, rng: &mut impl rand::RngCore) -> Self {
        let range = max_pos - min_pos;
        let width = ((range.x() * samples_per_unit) as usize).max(3);
        let height = ((range.y() * samples_per_unit) as usize).max(3);

        dbg!(width);
        dbg!(height);

        let mut data = vec![vec![0.0; height]; width];

        for x in 0..width {
            for y in 0..height {
                data[x][y] = rng.random_range(0.0..1.0);
            }
        }

        return HeightMap { min_pos, max_pos, width, height, heights: data };
    }

    fn index_to_world(&self, x: usize, y: usize) -> Vector2 {
        let range = self.max_pos - self.min_pos;

        Vector2::new(x as f64 / (self.width - 1) as f64 * range.x() + self.min_pos.x(), y as f64 / (self.height - 1) as f64 * range.y() + self.min_pos.y())
    }

    pub fn render_points(&self) -> Object3D {
        let mut vertex_data = Vec::new();

        let scale = 10.0;

        let mut index_data = Vec::new();
        for x0 in 0..self.width - 1 {
            for y0 in 0..self.height - 1 {
                let x1 = x0 + 1;
                let y1 = y0 + 1;

                let p0 = self.index_to_world(x0, y0).vector3(self.heights[x0][y0] * scale - scale);
                let p1 = self.index_to_world(x1, y0).vector3(self.heights[x1][y0] * scale - scale);
                let p2 = self.index_to_world(x1, y1).vector3(self.heights[x1][y1] * scale - scale);
                let p3 = self.index_to_world(x0, y1).vector3(self.heights[x0][y1] * scale - scale);
                
                fn get_triangle_verts(pos: [Vector3; 3]) -> [Vertex; 3] {
                    let n = (pos[1] - pos[0]).cross(pos[2] - pos[0]);
                    [
                        Vertex::new_with_normal(pos[0].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                        Vertex::new_with_normal(pos[1].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                        Vertex::new_with_normal(pos[2].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                    ]
                }

                for v in get_triangle_verts([p0, p1, p2]) {
                    vertex_data.push(v);
                }

                for v in get_triangle_verts([p0, p2, p3]) {
                    vertex_data.push(v);
                }

                for _ in 0..6 {
                    index_data.push(index_data.len() as u32);
                }
            }
        }

        return Object3D::new(vertex_data, index_data, gfx::Primitive::TriangleList);
    }

    pub fn evaluate(&self, position: Vector2) -> f64 {
        let range = self.max_pos - self.min_pos;

        let normalized = position / range + Vector2::new(0.5, 0.5);
        let x_index = normalized.x() as usize;
        let y_index = normalized.y() as usize;

        assert!(x_index > 0);
        assert!(y_index > 0);
        assert!(x_index + 1 < self.width);
        assert!(y_index + 1 < self.height);

        fn cubic(start: Vector2, handle: Vector2, end: Vector2, t: f64) -> f64 {
            //https://en.wikipedia.org/wiki/Cubic_Hermite_spline#Interpolation_on_a_single_interval

            let p0 = (start + handle) * 0.5;
            let p1 = (handle + end) * 0.5;

            let m0 = (handle - start).slope();
            let m1 = (end - handle).slope();

            assert!(p0.x() < t && t < p1.x(), "Did not fullfill {} < {} < {}", p0.x(), t, p1.x());

            let x_k = p0.x();
            let x_kp1 = p1.x();
            let range = x_kp1 - x_k;

            let t2 = t * t;
            let t3 = t * t * t;

            return (2.0 * t3 - 3.0 * t2 + 1.0) * p0.y() + 
                (t3 - 2.0 * t2 + t) * range * m0  + 
                (-2.0 * t3 + 3.0 * t2) * p1.y() + 
                (t3 - t2) * range * m1;
        }

        let vertical = [y_index - 1, y_index, y_index + 1].map(
            |y_ind| {
                let x1 = self.index_to_world(x_index - 1, y_ind).x();
                let x2 = self.index_to_world(x_index, y_ind).x();
                let x3 = self.index_to_world(x_index + 1, y_ind).x();

                let y1 = self.heights[x_index - 1][y_ind];
                let y2 = self.heights[x_index][y_ind];
                let y3 = self.heights[x_index + 1][y_ind];

                cubic(Vector2::new(x1, y1), Vector2::new(x2, y2), Vector2::new(x3, y3), position.x())
            }
        );

        let x1 = self.index_to_world(x_index, y_index - 1).y();
        let x2 = self.index_to_world(x_index, y_index).y();
        let x3 = self.index_to_world(x_index, y_index + 1).y();

        let y1 = vertical[0];
        let y2 = vertical[1];
        let y3 = vertical[2];

        return cubic(Vector2::new(x1, y1), Vector2::new(x2, y2), Vector2::new(x3, y3), position.x());
    }

    pub fn render_plot(&self, sub_samples: usize) -> Object3D {
        let min_pos = self.index_to_world(1, 1);
        let max_pos = self.index_to_world(self.width - 2, self.height - 2);

        let mut vertex_data = Vec::new();

        let scale = 10.0;

        let mut index_data = Vec::new();
        for x_ind in 0..(self.width * sub_samples) {
            for y_ind in 0..(self.height * sub_samples) {
                let norm_pos = Vector2::new(x_ind as f64 / (self.width * sub_samples) as f64, 
                y_ind as f64 / (self.height * sub_samples) as f64);
                
                

                let p0 = self.index_to_world(x0, y0).vector3(self.heights[x0][y0] * scale - scale);
                let p1 = self.index_to_world(x1, y0).vector3(self.heights[x1][y0] * scale - scale);
                let p2 = self.index_to_world(x1, y1).vector3(self.heights[x1][y1] * scale - scale);
                let p3 = self.index_to_world(x0, y1).vector3(self.heights[x0][y1] * scale - scale);
                
                fn get_triangle_verts(pos: [Vector3; 3]) -> [Vertex; 3] {
                    let n = (pos[1] - pos[0]).cross(pos[2] - pos[0]);
                    [
                        Vertex::new_with_normal(pos[0].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                        Vertex::new_with_normal(pos[1].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                        Vertex::new_with_normal(pos[2].to_array_f32(), ROAD_COLOR, n.to_array_f32()),
                    ]
                }

                for v in get_triangle_verts([p0, p1, p2]) {
                    vertex_data.push(v);
                }

                for v in get_triangle_verts([p0, p2, p3]) {
                    vertex_data.push(v);
                }

                for _ in 0..6 {
                    index_data.push(index_data.len() as u32);
                }
            }
        }

        return Object3D::new(vertex_data, index_data, gfx::Primitive::TriangleList);
    }
}