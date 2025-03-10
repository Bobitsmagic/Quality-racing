use std::default;

use crate::{geometry::circle::Circle, physics::object2d::Object2D};

#[derive(Clone)]
pub struct RenderState {
    pub objects: Vec<Object2D>,
}

impl default::Default for RenderState {
    fn default() -> Self {
        RenderState {
            objects: Vec::new(),
        }
    }
}

impl RenderState {
    pub fn new() -> Self {
        RenderState::default()
    }

    pub fn add_object(&mut self, circle: Object2D) {
        self.objects.push(circle);
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
}