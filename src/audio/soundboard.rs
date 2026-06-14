use crate::audio::song::Song;
use rodio::{Decoder, MixerDeviceSink, Player};

pub struct Soundboard {
    pub player: Player,
    pub mixer_device_sink: MixerDeviceSink,
}

impl Soundboard {
    pub fn new() -> Self {
        let mixer_device_sink = rodio::DeviceSinkBuilder::open_default_sink().unwrap();
            
        let player = Player::connect_new(mixer_device_sink.mixer());
        return Soundboard {
            player,
            mixer_device_sink
        };
    }

    pub fn play_sound_async(&self, song: &Song, volume: f32) {
        // Note that the playback stops when the sink is dropped
        let sink = rodio::play(&self.mixer_device_sink.mixer(), song.get_buf_reader()).unwrap();
        sink.set_volume(volume);
        sink.detach();
    }

    pub fn play_sound_sync(&mut self, song: &Song, volume: f32) {
        self.player.clear();
        let source = Decoder::try_from(song.get_buf_reader()).unwrap();
        self.player.append(source);
        self.player.set_volume(volume);
        println!("Playing {} by {}",song.title,song.artist)
    }

    pub fn stop_sound(&mut self) {
        self.player.stop();
    }
}

impl Default for Soundboard {
    fn default() -> Self {
        Self::new()
    }
}
