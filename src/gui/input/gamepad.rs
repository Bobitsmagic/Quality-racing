use std::default;

use gilrs::{Event, EventType, Gilrs};

use crate::algebra::vector::Vector2;

#[derive(Clone)]
pub struct GamepadState {
    pub left_stick: Vector2,
    pub right_stick: Vector2,
    pub left_trigger: f64,
    pub right_trigger: f64,
    pub right_stick_pressed: bool
}

impl default::Default for GamepadState {
    fn default() -> Self {
        GamepadState {
            left_stick: Vector2::zero(),
            right_stick: Vector2::zero(),
            left_trigger: 0.0,
            right_trigger: 0.0,
            right_stick_pressed: false    
        }
    }
}

pub struct GamepadListener {
    event_loop: Gilrs,
}

impl GamepadListener {
    pub fn new() -> Self {
        let event_loop = Gilrs::new().expect("Failed to initialize Gilrs");
        GamepadListener { event_loop }
    }

    pub fn update(&mut self) -> Option<GamepadState> {
        let mut input_changes = false;
        while let Some(Event { id, event, ..}) = self.event_loop.next_event() {
            // println!("{:?} New event from gamepad {}: {:?}", time, id, event);
            //Handle all events 
            match event {
                EventType::Disconnected | EventType::Dropped => {
                    println!("Gamepad {} disconnected", id);
                }
                EventType::Connected => {
                    println!("Gamepad {} connected, power: {:?}", id, self.event_loop.gamepad(id).power_info());
                }
                _ => {

                    // println!("Gamepad {} event: {:?}", id, event);
                    input_changes = true;
                }
            }   
        }

         if !input_changes {
            return None;
        }

        for (_, gamepad) in self.event_loop.gamepads() {
            let mut gs = GamepadState::default();
            
            const GAMEPAD_DEADZONE: f32 = 0.001;

            //Left stick
            if let Some(angle) = gamepad.axis_data(gilrs::Axis::LeftStickX) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.left_stick[0] = val as f64;
                }              
            }

            if let Some(angle) = gamepad.axis_data(gilrs::Axis::LeftStickY) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.left_stick[1] = val as f64;
                }              
            }

            //Right stick 
            if let Some(angle) = gamepad.axis_data(gilrs::Axis::RightStickX) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.right_stick[0] = val as f64;
                }              
            }
            if let Some(angle) = gamepad.axis_data(gilrs::Axis::RightStickY) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.right_stick[1] = val as f64;
                }              
            }

            if let Some(bd) = gamepad.button_data(gilrs::Button::RightThumb) {
                gs.right_stick_pressed = bd.is_pressed();
            }



            //Trigger
            if let Some(angle) = gamepad.button_data(gilrs::Button::LeftTrigger2) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.left_trigger = val as f64;
                }              
            }

            if let Some(angle) = gamepad.button_data(gilrs::Button::RightTrigger2) {
                let val = angle.value();
                if val.abs() > GAMEPAD_DEADZONE {
                    gs.right_trigger = val as f64;
                }              
            }

            return Some(gs);
        }
        
        return None;
    }
    
}