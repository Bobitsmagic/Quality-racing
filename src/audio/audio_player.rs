use std::fs;
use std::path::Path;

use crate::audio::{song::Song, soundboard::Soundboard};

static DELTA_VOLUME: f32 = 0.02;

pub struct AudioPlayer {
    pub sound_board: Soundboard,
    songs: Vec<Song>,
    song_index: usize,
    playlist_index: usize,
    volume: f32,
    was_activated: bool,
}

impl AudioPlayer {
    pub fn new() -> AudioPlayer {
        let paths = fs::read_dir("assets/audios/music/").unwrap();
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
            song_index: 0,
            playlist_index: 0,
            volume: 0.2,
            was_activated: false,
        }
    }

    pub fn get_current_song_info(&self) -> String {
        let s = &self.songs[self.song_index];
        format!("Now playing {} by {}", s.title, s.artist)
    }

    pub fn update(&mut self) {
        if self.sound_board.current_sink.empty() && self.was_activated{
            self.skip();
        }
    }

    pub fn start_stop(&mut self) {
        self.was_activated = true;
        if self.sound_board.current_sink.empty() {
            self.sound_board.play_sound_sync(&self.songs[self.song_index], self.volume);
 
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
            self.song_index = 0
        }
        self.sound_board.play_sound_sync(&self.songs[self.song_index], 0.2);
    }

    pub fn rewind(&mut self) {
        self.sound_board.stop_sound();
        self.song_index -= 1;
        if self.song_index >= self.songs.len() {
            self.song_index = self.songs.len()-1
        }
        self.sound_board.play_sound_sync(&self.songs[self.song_index], 0.2);
    }

    pub fn check_if_empty(&mut self) {
        if self.sound_board.current_sink.empty() {
            println!("Queue is empty")
        }
    }

    pub fn next_playlist(&mut self) {}

    pub fn prev_playlist(&mut self) {}

    pub fn increase_volume(&mut self) {
        self.volume = (self.volume + DELTA_VOLUME).clamp(0.0, 1.0);
        self.sound_board.current_sink.set_volume(self.volume);
    }

    pub fn decrease_volume(&mut self) {
        self.volume = (self.volume - DELTA_VOLUME).clamp(0.0, 1.0);
        self.sound_board.current_sink.set_volume(self.volume);
    }
}
