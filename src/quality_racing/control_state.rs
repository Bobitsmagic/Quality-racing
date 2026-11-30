use rkyv::{Archive, Deserialize, Serialize};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct ControlState {
    pub gas: f64,
    pub brake: f64,
    pub steering: f64,
}

impl Default for ControlState {
    fn default() -> Self {
        ControlState {
            gas: 0.0,
            brake: 0.0,
            steering: 0.0,
        }
    }
}

impl ControlState {
    pub fn new(gas: f64, brake: f64, steering: f64) -> Self {
        ControlState {
            gas: gas.clamp(0.0, 1.0),
            brake: brake.clamp(0.0, 1.0),
            steering: steering.clamp(-1.0, 1.0),
        }
    }

    pub fn from_raw_bytes(bytes: &[u8]) -> ControlState {
        let gas = f64::from_be_bytes(bytes[0..8].try_into().unwrap());
        let brake = f64::from_be_bytes(bytes[8..16].try_into().unwrap());
        let steering = f64::from_be_bytes(bytes[16..24].try_into().unwrap());

        return ControlState {
            gas,
            brake,
            steering,
        };
    }

    pub fn clamp(&mut self) {
        self.gas = self.gas.clamp(0.0, 1.0);
        self.brake = self.brake.clamp(0.0, 1.0);
        self.steering = self.steering.clamp(-1.0, 1.0);
    }
}
