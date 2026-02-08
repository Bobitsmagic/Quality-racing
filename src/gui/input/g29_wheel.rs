use std::panic;

use lib_g29::{Options, G29};

#[derive(Clone, PartialEq)]
pub struct WheelState {
    pub throttle: f64,
    pub brake: f64,
    pub steer: f64,
}

impl Default for WheelState {
    fn default() -> Self {
        WheelState {
            throttle: 0.0,
            brake: 0.0,
            steer: 0.0,
        }
    }
}

pub struct G29Listener {
    last_state: WheelState,
    g29: Option<G29>,
}

fn transform_u8_to_f64(value: u8) -> f64 {
    (255 - value) as f64 / 255.0
}

impl G29Listener {
    pub fn new() -> Self {
        let result = panic::catch_unwind(|| {
            let mut g29 = G29::connect(Options::default());
            if g29.connected() {
                println!("Wheel connected");
                g29.set_auto_center_force(10, 10)
            }

            return G29Listener {
                g29: Some(g29),
                last_state: WheelState::default(),
            };
        });

        result.unwrap_or_else(|_| {
            // println!("Failed to connect to G29 wheel, using default listener");
            G29Listener {
                g29: None,
                last_state: WheelState::default(),
            }
        });

        return G29Listener {
            g29: None,
            last_state: WheelState::default(),
        };
    }

    pub fn update(&mut self) -> Option<WheelState> {
        if let Some(g29) = &self.g29 {
            let next_state = WheelState {
                throttle: transform_u8_to_f64(g29.throttle()),
                brake: transform_u8_to_f64(g29.brake()),
                steer: (g29.steering() as f64 / 255.0) * 2.0 - 1.0,
            };

            if next_state != self.last_state {
                self.last_state = next_state.clone();
                return Some(next_state);
            }
        }

        return None;
    }
}
