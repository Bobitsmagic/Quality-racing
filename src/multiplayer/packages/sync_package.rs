use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct SyncPackage {
    pub send_time: f64,
    pub ping: f64,
    pub user_id: u8,
    pub iteration_id: u8,
}

impl Package for SyncPackage {
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::Sync(self)
    }
}

impl Default for SyncPackage {
    fn default() -> Self {
        Self {
            send_time: 0.0,
            ping: 0.0,
            user_id: u8::MAX,
            iteration_id: 0,
        }
    }
}
