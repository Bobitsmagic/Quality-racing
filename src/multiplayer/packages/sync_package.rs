use std::time::Duration;

use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct SyncPackage {
    pub send_time: f64,
    pub ping: f64,
    pub player_id: u8,
    pub iteration_id: u8,
}

impl Package for SyncPackage {   
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::Sync(self)
    }
}