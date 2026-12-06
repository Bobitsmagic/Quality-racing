use crate::{algebra::vector::Vector2, gui::{Vertex, colors::YELLOW, render_object::Object3D}};

pub const RAY_COUNT: usize = 15;
pub const MAX_RANGE: f64 = 100.0;   

#[derive(Clone)]
pub struct Obersvation {
    pub car_center: Vector2,
    pub speed: f64,
    pub rays: [f64; RAY_COUNT],
    pub inner_rays: [f64; RAY_COUNT],
    pub outer_rays: [f64; RAY_COUNT],
    pub ray_endpoints: [Vector2; RAY_COUNT],
}

impl Obersvation {
    pub fn get_floats(&self) -> Vec<f64> {
        let mut all_floats = Vec::with_capacity(RAY_COUNT + 1);
        all_floats.push(self.speed);

        for f in self.rays {
            all_floats.push(f);
        }

        if all_floats.iter().any(|f| f.is_nan() || f.is_infinite()) {
            panic!("Found NaN or inf values in obersvation:\n {:?}", all_floats);
        }

        return all_floats;
    }

    pub fn get_floats_separate(&self) -> Vec<f64> {
        let mut all_floats = Vec::with_capacity(RAY_COUNT * 2 + 1);
        all_floats.push(self.speed);

        for f in self.inner_rays {
            all_floats.push(f);
        }

        for f in self.outer_rays {
            all_floats.push(f);
        }

        if all_floats.iter().any(|f| f.is_nan() || f.is_infinite()) {
            panic!("Found NaN or inf values in obersvation:\n {:?}", all_floats);
        }

        return all_floats;
    }

    pub fn get_render_object(&self) -> Object3D {
        let mut vertex_data = Vec::new();
        let mut index_data = Vec::new();
        
        let height = 0.01;
        vertex_data.push(Vertex::new([self.car_center.x() as f32, self.car_center.y() as f32, height], YELLOW));

        for v in self.ray_endpoints {
            vertex_data.push(Vertex::new([v.x() as f32, v.y() as f32, height], YELLOW));
        }

        for i in 1..=RAY_COUNT {
            index_data.push(0);
            index_data.push(i as u32);
        }

        return Object3D::new(vertex_data, index_data, gfx::Primitive::LineList);
    }
}