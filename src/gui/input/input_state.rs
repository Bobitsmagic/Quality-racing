use std::{collections::HashSet, default};

use crate::gui::input::{g29_wheel::WheelState, gamepad::GamepadState};


#[derive(Clone)]
pub struct InputState {
    pub keys: HashSet<piston::Button>,
    pub mouse_buttons: HashSet<piston::MouseButton>,
    pub mouse_position: [f64; 2],
    pub gamepad: GamepadState,
    pub wheel: WheelState,
}

impl default::Default for InputState {
    fn default() -> Self {
        InputState {
            keys: HashSet::new(),
            mouse_buttons: HashSet::new(),
            mouse_position: [0.0, 0.0],
            gamepad: GamepadState::default(),
            wheel: WheelState::default(),
        }
    }   
}

impl InputState {
    pub fn new() -> Self {
        InputState::default()
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.mouse_buttons.clear();
        self.mouse_position = [0.0, 0.0];
        self.gamepad = GamepadState::default();
        self.wheel = WheelState::default();
    }

    pub fn key_pressed(&self, key: piston::Key) -> bool {
        self.keys.contains(&piston::Button::Keyboard(key))
    }

}