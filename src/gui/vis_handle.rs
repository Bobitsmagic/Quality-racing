use std::{collections::HashSet, sync::{mpsc::{channel, Receiver, Sender}, Arc, Mutex}};

use piston::Button;

use crate::{algebra::vector::Vector2, gui::{input_state::InputState, render_object::Object3D}};

use super::{engine_handle::EngineHandle, render_state::RenderState};

#[derive(Clone)]
pub struct WindowState {
    pub width: f64,
    pub height: f64,
}

pub struct VisHandle {
    window_state: Arc<Mutex<WindowState>>,
    render_sender: Sender<RenderState>,
    object_sender: Sender<Arc<Mutex<Object3D>>>,
    click_reciver: Receiver<Vector2>,
    dt_reciver: Receiver<f64>,
    input_state_reciver: Receiver<InputState>,
}

impl VisHandle {
    pub fn create_handles() -> (VisHandle, EngineHandle) {
        let (render_sender, render_reciver) = channel();
        let (object_sender, object_reciver) = channel();
        let (click_sender, click_reciver) = channel();
        let (dt_sender, dt_reciver) = channel();
        let (input_state_sender, input_state_reciver) = channel();
        let window_state = Arc::new(Mutex::new(WindowState {
            width: 0.0, // Default width
            height: 0.0, // Default height
        }));

        let vis_handle = VisHandle{ render_sender, object_sender, click_reciver, dt_reciver, input_state_reciver, window_state: window_state.clone() };
        let engine_handle = EngineHandle{ render_reciver, object_reciver, click_sender, dt_sender, input_state_sender, window_state };

        (vis_handle, engine_handle)
    }

    pub fn send_render_state(&self, render_state: RenderState) {
        self.render_sender.send(render_state).unwrap();
    }

    pub fn send_object(&self, object: Object3D) -> Arc<Mutex<Object3D>> {
        let object_ptr = Arc::new(Mutex::new(object));

        self.object_sender.send(object_ptr.clone()).unwrap();

        return object_ptr;
    }

    pub fn recive_dt(&self) -> f64 {
        self.dt_reciver.recv().unwrap()
    }

    pub fn recive_click(&self) -> Vector2 {
        self.click_reciver.recv().unwrap()
    }

    pub fn try_recive_click(&self) -> Option<Vector2> {
        self.click_reciver.try_recv().ok()
    }

    pub fn try_recive_input_state(&self) -> Option<InputState> {
        self.input_state_reciver.try_recv().ok()
    }

    pub fn get_window_state(&self) -> WindowState {
        self.window_state.lock().unwrap().clone()
    }
}