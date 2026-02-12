use std::{default, f64};

use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct BestLapPackage {
    pub player_id: u8,
    pub name: String,
    pub time: f64,
}

impl Default for BestLapPackage {
    fn default() -> Self {
        BestLapPackage {
            player_id: 255,
            name: "".to_owned(),
            time: f64::MAX
        }
    }
}

impl Package for BestLapPackage {
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::BestLap(self)
    }
}
