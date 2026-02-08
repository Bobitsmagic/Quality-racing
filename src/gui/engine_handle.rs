use std::sync::{
    mpsc::{Receiver, Sender},
    Arc, Mutex,
};

use crate::gui::{
    input::input_state::InputState,
    render_object::Object3D,
    vis_handle::{WindowEvent, WindowState},
};

use super::render_state::RenderState;

pub struct EngineHandle {
    pub window_state: Arc<Mutex<WindowState>>,
    pub render_state: Arc<Mutex<RenderState>>,
    pub input_state: Arc<Mutex<InputState>>,
    pub object_reciver: Receiver<Arc<Mutex<Object3D>>>,
    pub event_sender: Sender<WindowEvent>,
}
impl EngineHandle {
    pub fn recive_object(&self) -> Option<Arc<Mutex<Object3D>>> {
        self.object_reciver.try_recv().ok()
    }

    pub fn send_event(&self, event: WindowEvent) {
        self.event_sender.send(event).unwrap();
    }
}
