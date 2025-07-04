use std::{collections::HashSet, sync::{mpsc::{Receiver, Sender}, Arc, Mutex}};

use piston::Button;

use crate::{algebra::vector::Vector2, gui::{input_state::InputState, render_object::Object3D, vis_handle::WindowState}};

use super::render_state::RenderState;

pub struct EngineHandle {
    pub window_state: Arc<Mutex<WindowState>>,
    pub render_reciver: Receiver<RenderState>,
    pub object_reciver: Receiver<Arc<Mutex<Object3D>>>,
    pub click_sender: Sender<Vector2>,
    pub dt_sender: Sender<f64>,
    pub input_state_sender: Sender<InputState>,

}
impl EngineHandle {

    pub fn recive_render_state(&self) -> Option<RenderState> {
        if let Ok(render_state) = self.render_reciver.try_recv() {
            Some(render_state)
        } else {
            None
        }
    }
    pub fn recive_object(&self) -> Option<Arc<Mutex<Object3D>>> {
        if let Ok(object) = self.object_reciver.try_recv() {
            Some(object)
        } else {
            None
        }
    }

    pub fn set_window_state(&self, width: f64, height: f64) {
        let mut state = self.window_state.lock().unwrap();
        state.width = width;
        state.height = height;
    }

    pub fn send_click(&self, click_pos: Vector2) {
        self.click_sender.send(click_pos).unwrap();
    }

    pub fn send_dt(&self, dt: f64) {
        self.dt_sender.send(dt).unwrap();
    }

    pub fn send_input_state(&self, input_state: InputState) {
        self.input_state_sender.send(input_state).unwrap();
    }

}