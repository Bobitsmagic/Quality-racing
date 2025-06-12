use std::sync::{Arc, Mutex};

use piston_window::PistonWindow;

use crate::gui::render_object::Object3D;

pub struct Renderer3D {
    pub object_list: Vec<Arc<Mutex<Object3D>>>,
}

impl Renderer3D {
    pub fn new() -> Self {
        Renderer3D {
            object_list: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: Arc<Mutex<Object3D>>) {
        self.object_list.push(object);
    }

    pub fn init_objects(&self, window: &PistonWindow) {
        for obj_lock in &self.object_list {
            let mut obj = obj_lock.lock().unwrap();
            if obj.is_dirty {
                obj.gen_buffers(window);
            }
        }
    }

    pub fn on_resize(&mut self, window: &PistonWindow) {
        for obj_lock in &self.object_list {
            let mut obj = obj_lock.lock().unwrap();
            if obj.is_dirty {
                obj.gen_buffers(window);
            }
        }
    }

    pub fn remove_dead_objects(&mut self) {
        self.object_list.retain(|obj| {
            let obj = obj.lock().unwrap();
            !obj.is_dead
        });
    }
}