use std::fs;

use crate::audio::{song::Song, soundboard::Soundboard};

pub struct AudioPlayer {
    pub sound_board: Soundboard,
    songs: Vec<Song>,
    song_index: usize,
    playlist_index: usize,
    volume_val: f32,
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
            song_index: 1,
            playlist_index: 0,
            volume_val: 0.2,
        }
    }

    pub fn start_stop(&mut self) {
        if self.sound_board.current_sink.empty() {
            self.sound_board.play_sound_sync(&self.songs[self.song_index], self.volume_val);
        } else {
            if self.sound_board.current_sink.is_paused() {
                self.sound_board.current_sink.play();
            } else {
                self.sound_board.current_sink.pause();
            }
        }
    }

    pub fn skip(&mut self) {
        self.sound_board.stop_sound();
        self.song_index += 1;
        if self.songs.len() == self.song_index {
            self.song_index = 1
        }
        self.sound_board.play_sound_sync(&self.songs[self.song_index], 0.2);
    }

    pub fn next_playlist(&mut self) {}

    pub fn prev_playlist(&mut self) {}

    pub fn increase_volume(&mut self) {
        self.volume_val += 0.05;
        if self.volume_val >= 1.0 {
            self.volume_val = 1.0
        }
        self.sound_board.current_sink.set_volume(self.volume_val);
    }

    pub fn decrease_volume(&mut self) {
        self.volume_val -= 0.05;
        if self.volume_val <= 0.0 {
            self.volume_val = 0.0
        }
        self.sound_board.current_sink.set_volume(self.volume_val);
    }
}
