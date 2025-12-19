use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct GameStatePackage {
    ranking: Vec<u8>
}

impl Package for GameStatePackage {    
    fn make_package_type(self) -> PackageType {
        return PackageType::GameState(self);
    }
}