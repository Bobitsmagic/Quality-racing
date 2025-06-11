use std::{collections::HashSet, hash::Hash, sync::mpsc::{Receiver, Sender}};

use piston::Button;

use crate::algebra::vector2::Vector2;

use super::render_state::RenderState;

pub struct EngineHandle {
    render_reciver: Receiver<RenderState>,
    click_sender: Sender<Vector2>,
    dt_sender: Sender<f64>,
    input_state_sender: Sender<HashSet<Button>>,
}
impl EngineHandle {
    pub fn new(render_reciver: Receiver<RenderState>, move_sender: Sender<Vector2>, dt_sender: Sender<f64>, input_state_sender: Sender<HashSet<Button>>) -> Self {
        EngineHandle {
            render_reciver,
            click_sender: move_sender,
            dt_sender,
            input_state_sender,
        }
    }

    pub fn recive_render_state(&self) -> Option<RenderState> {
        if let Ok(render_state) = self.render_reciver.try_recv() {
            Some(render_state)
        } else {
            None
        }
    }

    pub fn send_click(&self, click_pos: Vector2) {
        self.click_sender.send(click_pos).unwrap();
    }

    pub fn send_dt(&self, dt: f64) {
        self.dt_sender.send(dt).unwrap();
    }

    pub fn send_input_state(&self, input_state: HashSet<Button>) {
        self.input_state_sender.send(input_state).unwrap();
    }
}