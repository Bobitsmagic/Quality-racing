use std::sync::{mpsc::{channel, Receiver, Sender}, Arc, Mutex};

use crate::{algebra::vector::Vector2, gui::{input_state::{self, InputState}, render_object::Object3D}};

use super::{engine_handle::EngineHandle, render_state::RenderState};

#[derive(Clone)]
pub struct WindowState {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone)]
pub enum WindowEvent {
    Resize(f64, f64),
    Press(piston::Button),
    Release(piston::Button),
    MouseMove(f64, f64),
    Close,
}

pub struct VisHandle {
    pub window_state: Arc<Mutex<WindowState>>,
    pub render_state: Arc<Mutex<RenderState>>, //Dynamically drawn objects
    pub input_state: Arc<Mutex<InputState>>,
    object_sender: Sender<Arc<Mutex<Object3D>>>, //Statically drawn objects
    event_reciver: Receiver<WindowEvent>,
}

impl VisHandle {
    pub fn create_handles() -> (VisHandle, EngineHandle) {
        let render_state = Arc::new(Mutex::new(RenderState::default()));
        let window_state = Arc::new(Mutex::new(WindowState {
            width: 0.0, // Default width
            height: 0.0, // Default height
        }));
        let (object_sender, object_reciver) = channel();
        let (event_sender, event_reciver) = channel();
        let input_state = Arc::new(Mutex::new(InputState::default()));

        let vis_handle = VisHandle{ window_state: window_state.clone(),
                                    render_state: render_state.clone(),
                                    input_state: input_state.clone(),
                                    object_sender,
                                    event_reciver };

        let engine_handle = EngineHandle{ 
            window_state,
            render_state,
            input_state,
            object_reciver,
            event_sender,
        };

        (vis_handle, engine_handle)
    }

    pub fn send_object(&self, object: Object3D) -> Arc<Mutex<Object3D>> {
        let object_ptr = Arc::new(Mutex::new(object));

        self.object_sender.send(object_ptr.clone()).unwrap();

        return object_ptr;
    }

    pub fn recive_window_event(&self) -> Option<WindowEvent> {
        self.event_reciver.try_recv().ok()
    }

    pub fn get_window_state(&self) -> WindowState {
        self.window_state.lock().unwrap().clone()
    }
}