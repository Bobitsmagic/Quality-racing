use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct ClientHandshakePackage {
    pub player_id: u8,
    pub player_name: String,
}

impl Package for ClientHandshakePackage {   
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::ClientHandshake(self)
    }
}