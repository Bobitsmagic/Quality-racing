use std::{collections::HashSet, default};
use crate::gui::{g29_wheel::WheelState, gamepad::GamepadState};


#[derive(Clone)]
pub struct InputState {
    pub keys: HashSet<piston::Key>,
    pub mouse_buttons: HashSet<piston::MouseButton>,
    pub mouse_position: (f64, f64),
    pub gamepad: GamepadState,
    pub wheel: WheelState,
}

impl default::Default for InputState {
    fn default() -> Self {
        InputState {
            keys: HashSet::new(),
            mouse_buttons: HashSet::new(),
            mouse_position: (0.0, 0.0),
            gamepad: GamepadState::default(),
            wheel: WheelState::default(),
        }
    }
    
}