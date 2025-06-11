use std::default;

use crate::gui::render_object::{Object2D, Object3D};

#[derive(Clone)]
pub struct RenderState {
    pub objects_2d: Vec<Object2D>,
    pub objects_3d: Vec<Object3D>,
}

impl default::Default for RenderState {
    fn default() -> Self {
        RenderState {
            objects_2d: Vec::new(),
            objects_3d: Vec::new(),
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