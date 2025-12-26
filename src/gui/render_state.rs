use std::default;

use piston_window::PistonWindow;

use crate::{algebra::vector::Vector3, gui::render_object::{Object2D, Object3D}};

#[derive(Clone)]
pub struct RenderState {
    pub objects_2d: Vec<Object2D>,
    pub objects_3d: Vec<Object3D>, //Dynamically drawn 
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
            objects_3d: Vec::new(),
            render_2d: true,
            render_3d: false,
            camera_pos: Vector3::new(0.0, 0.0, 5.0),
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

    pub fn clear_2d(&mut self) {
        self.objects_2d.clear();
    }

    pub fn init_objects(&mut self, window: &PistonWindow) {
        for obj in self.objects_3d.iter_mut() {
            if obj.is_dirty {
                obj.gen_buffers(window);
            }
        }
    }

    pub fn on_resize(&mut self, window: &PistonWindow) {
        for obj in self.objects_3d.iter_mut() {
            obj.gen_buffers(window);
        }
    }

    pub fn remove_dead_objects(&mut self) {
        self.objects_3d.retain(|obj| {
            !obj.is_dead
        });
    }
}