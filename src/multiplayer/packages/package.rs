use rkyv::{Archive, Deserialize, Serialize, deserialize, rancor::Error};

use crate::multiplayer::packages::{client_handshake_package::ClientHandshakePackage, game_setting_package::GameSettingPackage, game_state_package::GameStatePackage, input_package::PlayerPackage, server_handshake_package::ServerHandshakePackage};

pub const MAX_PACKAGE_SIZE: usize = 512;
pub const NETWORKING_VERSION: u8 = 50;

pub trait Package {
    fn make_package_type(self) -> PackageType;
}

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
pub enum PackageType {
    ClientHandshake(ClientHandshakePackage),
    Player(PlayerPackage),
    GameState(GameStatePackage),
    GameSetting(GameSettingPackage),
    ServerHandshake(ServerHandshakePackage)
}

impl PackageType {
    pub fn from_bytes(data: &[u8]) -> Self {
        if *data.last().unwrap() != NETWORKING_VERSION {
            panic!("Invalid server version {} expected {}", data[0], NETWORKING_VERSION);
        }
        
        // You can use the safe API for fast zero-copy deserialization
        let archived = rkyv::access::<ArchivedPackageType, Error>(&data[..data.len() - 1]).unwrap();

        return deserialize::<PackageType, Error>(archived).unwrap();
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = Vec::new();
        
        data.extend_from_slice(&rkyv::to_bytes::<Error>(self).unwrap());
        data.push(NETWORKING_VERSION);

        assert!(data.len() <= MAX_PACKAGE_SIZE);
        return data;
    }
}

//[50, 0, 0, 0, 0, 0, 0, 0, 0, 66, 111, 98, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

//[0, 0, 0, 0, 0, 0, 0, 0, 66, 111, 98, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]