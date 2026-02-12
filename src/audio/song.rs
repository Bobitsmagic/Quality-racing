use std::{
    fs::{self},
    io::Cursor,
};

use seek_bufread::BufReader;

pub struct Song {
    pub title: String,
    pub artist: String,
    data: Vec<u8>,
}

impl Song {
    pub fn load(path: &str) -> Song {
        println!("Loading song ({})", path);

        let file_name = path.split("/").last().unwrap();

        let split = file_name.split(".").collect::<Vec<_>>();

        assert_eq!(
            split[1], "mp3",
            "File must be an mp3 file but is ({})",
            split[1]
        );

        let title_artist = split[0].split("_").collect::<Vec<_>>();

        assert!(
            title_artist.len() == 2,
            "Filename has wrong format ({}) expected <title_artist>",
            file_name
        );

        let data = fs::read(path).expect(&format!("Could not load song ({})", path));

        return Song {
            title: title_artist[0].to_owned(),
            artist: title_artist[1].to_owned(),
            data,
        };
    }

    pub fn get_buf_reader(&self) -> BufReader<Cursor<Vec<u8>>> {
        let inner = Cursor::new(self.data.clone());
        return BufReader::new(inner);
    }
}
