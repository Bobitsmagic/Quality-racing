use rkyv::{Archive, Deserialize, Serialize};

use crate::quality_racing::{
    car::CarState,
    car_physics::{
        axis_turning::AxisTurning, gear_double_wheel::GearDoubleWheel,
        physic_variation::PhysicVariation,
    },
    control_state::ControlState,
};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct PlayerPackage {
    pub player_input: ControlState,
    pub phys_state: GearDoubleWheel,
    pub car_state: CarState,
    pub player_id: u8,
    pub time_stamp: f64,
}

impl Default for PlayerPackage {
    fn default() -> Self {
        PlayerPackage {
            player_input: ControlState::default(),
            phys_state: GearDoubleWheel::new(),
            car_state: CarState::default(),
            player_id: 255,
            time_stamp: 0.0,
        }
    }
}

impl Package for PlayerPackage {
    fn make_package_type(self) -> PackageType {
        return PackageType::Player(self);
    }
}
