use std::net::SocketAddr;

use rkyv::{Archive, Deserialize, Serialize};

use crate::multiplayer::game_server::PlayerInfo;

use super::package::{Package, PackageType};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct ClientHandshakePackage {
    pub player_info: PlayerInfo,
    pub udp_address: SocketAddr,
}

impl Package for ClientHandshakePackage {
    fn make_package_type(self) -> super::package::PackageType {
        PackageType::ClientHandshake(self)
    }
}
