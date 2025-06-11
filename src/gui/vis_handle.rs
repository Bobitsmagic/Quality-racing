use std::{collections::HashSet, sync::mpsc::{channel, Receiver, Sender}};

use piston::Button;

use crate::algebra::vector2::Vector2;

use super::{engine_handle::EngineHandle, render_state::RenderState};

pub struct VisHandle {
    render_sender: Sender<RenderState>,
    click_reciver: Receiver<Vector2>,
    dt_reciver: Receiver<f64>,
    input_state_reciver: Receiver<HashSet<Button>>,
}

impl VisHandle {
    fn new(render_sender: Sender<RenderState>, click_reciver: Receiver<Vector2>, dt_reciver: Receiver<f64>, input_state_reciver: Receiver<HashSet<Button>>) -> Self {
        VisHandle {
            render_sender,
            click_reciver,
            dt_reciver,
            input_state_reciver,
        }
    }

    pub fn create_handles() -> (VisHandle, EngineHandle) {
        let (render_sender, render_reciver) = channel();
        let (move_sender, move_reciver) = channel();
        let (dt_sender, dt_reciver) = channel();
        let (input_state_sender, input_state_reciver) = channel();

        let vis_handle = VisHandle::new(render_sender, move_reciver, dt_reciver, input_state_reciver);
        let engine_handle = EngineHandle::new(render_reciver, move_sender, dt_sender, input_state_sender);

        (vis_handle, engine_handle)
    }

    pub fn send_render_state(&self, render_state: RenderState) {
        self.render_sender.send(render_state).unwrap();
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

    pub fn try_recive_input_state(&self) -> Option<HashSet<Button>> {
        self.input_state_reciver.try_recv().ok()
    }
}