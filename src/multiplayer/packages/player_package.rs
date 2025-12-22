use rkyv::{Archive, Deserialize, Serialize};

use crate::quality_racing::{car::CarState, control_state::ControlState};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct PlayerPackage {
    pub player_input: ControlState,
    pub car_state: CarState,
    pub player_id: u8,
    pub time_stamp: f64,
}

impl Package for PlayerPackage {
    fn make_package_type(self) -> PackageType {
        return PackageType::Player(self);
    }
}
