use rkyv::{Archive, Deserialize, Serialize};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct GameSettingPackage {
    pub player_names: Vec<String>,
}

impl Package for GameSettingPackage {   
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::GameSetting(self)
    }
}