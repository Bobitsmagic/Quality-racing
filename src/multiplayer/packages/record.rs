
use core::f64;
use std::fs;

use rkyv::{Archive, Deserialize, Serialize, deserialize, rancor::Error};
use crate::{multiplayer::packages::package::{Package, PackageType}, quality_racing::{car::CarState, control_state::ControlState, polygon::Polygon, race_track::RaceTrack}};
#[derive(Archive, Deserialize, Serialize, Clone, Debug)]
pub struct Record {
    pub track_hash: u64,
    pub time: f64,
    pub cp_time: Vec<f64>,
    pub cp_speed: Vec<f64>,
    pub lap_frames: Vec<CarState>,
    pub input_states: Vec<ControlState>, 
}

impl Record {
    pub fn new(track_hash: u64, cp_count: usize) -> Record {
        Record { 
            time: f64::MAX, 
            cp_time: vec![0.0; cp_count], 
            cp_speed: vec![0.0; cp_count],
            lap_frames: Vec::new(), 
            input_states: Vec::new(),
            track_hash
        }
    }

    pub fn from_bytes(data: &[u8]) -> Self {
        // You can use the safe API for fast zero-copy deserialization
        let archived = rkyv::access::<ArchivedRecord, Error>(&data).unwrap();

        return deserialize::<Record, Error>(archived).unwrap();
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = Vec::new();
        
        data.extend_from_slice(&rkyv::to_bytes::<Error>(self).unwrap());

        return data;
    }

    pub fn save_to_file(&self, path: &str) {
        fs::write(path, self.to_bytes()).unwrap();
    }

    pub fn from_file(path: &str) -> Self {
        let bytes = fs::read(path).unwrap();

        return Record::from_bytes(&bytes);
    }
}