use std::fs;

use crate::audio::{song::Song, soundboard::Soundboard};

pub struct AudioPlayer {
    pub sound_board: Soundboard,
    songs: Vec<Song>,
}

impl AudioPlayer {
    pub fn new() -> AudioPlayer {
        let paths = fs::read_dir("assets/audios/").unwrap();
        let song_list = paths
            .into_iter()
            .map(|path| {
                let p = path.unwrap().path();
                let ps = p.to_str().unwrap();

                Song::load(ps)
            })
            .collect();

        AudioPlayer {
            sound_board: Soundboard::new(),
            songs: song_list,
        }
    }

    pub fn start_stop(&mut self) {
        self.sound_board.play_sound(&self.songs[1], 0.2);
    }

    pub fn skip(&mut self) {
        todo!()
    }

    pub fn next_playlist(&mut self) {}

    pub fn prev_playlist(&mut self) {}
}
