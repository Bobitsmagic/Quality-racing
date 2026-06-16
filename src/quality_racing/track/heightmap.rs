use rand::Rng;

use crate::{algebra::vector::{Vector2, Vector3}, gui::{Vertex, colors::ROAD_COLOR, render_object::Object3D}};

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

        for y in 0..self.height {
            for x in 0..self.width {
                let pos = self.index_to_world(x, y);

                // println!("{:?}", pos);

                
            }
        }

        let mut index_data = Vec::new();
        for x0 in 0..self.width - 1 {
            for y0 in 0..self.height - 1 {
                let x1 = x0 + 1;
                let y1 = y0 + 1;

                let p0 = self.index_to_world(x0, y0).vector3(self.heights[x0][y0] * 10.0 - 10.0);
                let p1 = self.index_to_world(x1, y0).vector3(self.heights[x1][y0] * 10.0 - 10.0);
                let p2 = self.index_to_world(x1, y1).vector3(self.heights[x1][y1] * 10.0 - 10.0);
                let p3 = self.index_to_world(x0, y1).vector3(self.heights[x0][y1] * 10.0 - 10.0);
                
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