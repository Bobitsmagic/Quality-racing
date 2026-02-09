use rkyv::{Archive, Deserialize, Serialize};

use crate::{multiplayer::game_server::PlayerInfo};

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct GameSettingPackage {
    pub player_settings: Vec<PlayerInfo>,
}

impl Package for GameSettingPackage {
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::GameSetting(self)
    }
}
