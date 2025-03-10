use std::sync::mpsc::{Receiver, Sender};

use crate::algebra::vector2::Vector2;

use super::render_state::RenderState;

pub struct EngineHandle {
    render_reciver: Receiver<RenderState>,
    click_sender: Sender<Vector2>,
    dt_sender: Sender<f64>,
}
impl EngineHandle {
    pub fn new(render_reciver: Receiver<RenderState>, move_sender: Sender<Vector2>, dt_sender: Sender<f64>) -> Self {
        EngineHandle {
            render_reciver,
            click_sender: move_sender,
            dt_sender,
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
}