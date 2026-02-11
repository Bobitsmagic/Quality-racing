use std::fs;

use rkyv::{deserialize, rancor::Error, Archive, Deserialize, Serialize};

use crate::multiplayer::packages::{
    best_lap_package::BestLapPackage, client_handshake_package::ClientHandshakePackage,
    game_setting_package::GameSettingPackage, game_state_package::GameStatePackage,
    player_package::PlayerPackage, record::Record,
    server_handshake_package::ServerHandshakePackage, sync_package::SyncPackage,
};

pub const MAX_PACKAGE_SIZE: usize = 1024;
pub const NETWORKING_VERSION: u8 = 100;

pub trait Package {
    fn make_package_type(self) -> PackageType;
}

#[derive(Archive, Deserialize, Serialize, Debug, Clone)]
pub enum PackageType {
    ClientHandshake(ClientHandshakePackage),
    Player(PlayerPackage),
    GameState(GameStatePackage),
    GameSetting(GameSettingPackage),
    ServerHandshake(ServerHandshakePackage),
    BestLap(BestLapPackage),
    Sync(SyncPackage),
    Record(Record),
}

impl PackageType {
    pub fn from_bytes(data: &[u8]) -> Self {
        if *data.last().unwrap() != NETWORKING_VERSION {
            panic!(
                "Invalid server version {} expected {}",
                data[0], NETWORKING_VERSION
            );
        }

        // You can use the safe API for fast zero-copy deserialization
        let archived = rkyv::access::<ArchivedPackageType, Error>(&data[..data.len() - 1]).unwrap();

        return deserialize::<PackageType, Error>(archived).unwrap();
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = Vec::new();

        data.extend_from_slice(&rkyv::to_bytes::<Error>(self).unwrap());
        data.push(NETWORKING_VERSION);

        assert!(
            data.len() <= MAX_PACKAGE_SIZE,
            "Package is too large ({} bytes) \n{:?}",
            data.len(),
            self
        );
        return data;
    }

    pub fn save_to_file(&self, path: &str) {
        fs::write(path, self.to_bytes()).expect("Could not write package to file");
    }

    pub fn from_file(path: &str) -> Self {
        let bytes = fs::read(path).unwrap();

        return PackageType::from_bytes(&bytes);
    }
}
