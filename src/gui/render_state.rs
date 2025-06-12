use std::default;

use crate::{algebra::vector3::Vector3, gui::render_object::Object2D};

#[derive(Clone)]
pub struct RenderState {
    pub objects_2d: Vec<Object2D>,
    pub render_2d: bool,
    pub render_3d: bool,
    pub camera_pos: Vector3,
    pub camera_target: Vector3,
    pub camera_up: Vector3,
}

impl default::Default for RenderState {
    fn default() -> Self {
        RenderState {
            objects_2d: Vec::new(),
            render_2d: true,
            render_3d: false,
            camera_pos: Vector3::new(0.0, 0.0, 10.0),
            camera_target: Vector3::new(0.0, 0.0, 0.0),
            camera_up: Vector3::new(0.0, 1.0, 0.0),
        }
    }
}

impl RenderState {
    pub fn new() -> Self {
        RenderState::default()
    }

    pub fn add_object(&mut self, obj: Object2D) {
        self.objects_2d.push(obj);
    }

    pub fn clear(&mut self) {
        self.objects_2d.clear();
    }
}