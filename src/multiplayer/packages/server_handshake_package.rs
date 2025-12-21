use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct ServerHandshakePackage {
    pub player_id: u8,
    pub player_count: u8,
}

impl Package for ServerHandshakePackage {    
    fn make_package_type(self) -> PackageType {
        PackageType::ServerHandshake(self)
    }
}