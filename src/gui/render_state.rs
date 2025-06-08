use std::default;

use crate::gui::render_object::RenderObject;

#[derive(Clone)]
pub struct RenderState {
    pub objects: Vec<RenderObject>,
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

    pub fn add_object(&mut self, obj: RenderObject) {
        self.objects.push(obj);
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
}