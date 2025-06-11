pub struct InputState {
    pub gas: f64,
    pub brake: f64,
    pub steering: f64,
}

impl Default for InputState {
    fn default() -> Self {
        InputState {
            gas: 0.0,
            brake: 0.0,
            steering: 0.0,
        }
    }
}

impl InputState {
    pub fn new(gas: f64, brake: f64, steering: f64) -> Self {
        InputState {
            gas: gas.clamp(0.0, 1.0),
            brake: brake.clamp(0.0, 1.0),
            steering: steering.clamp(-1.0, 1.0),
        }
    }
}