use crate::audio::song::Song;
use rodio::{Decoder, OutputStream, Sink};

pub struct Soundboard {
    stream: OutputStream,
    pub current_sink: Sink,
}

impl Soundboard {
    pub fn new() -> Self {
        let stream =
            rodio::OutputStreamBuilder::open_default_stream().expect("open default audio stream");

        return Soundboard {
            stream,
            current_sink: Sink::new().0,
        };
    }

    pub fn play_sound_async(&self, song: &Song, volume: f32) {
        // Note that the playback stops when the sink is dropped
        let sink = rodio::play(&self.stream.mixer(), song.get_buf_reader()).unwrap();
        sink.set_volume(volume);
        sink.detach();
    }

    pub fn play_sound_async_looped(&self, song: &Song, volume: f32) -> Sink {
        let sink = rodio::Sink::connect_new(self.stream.mixer());
        sink.append(Decoder::new_looped(song.get_buf_reader()).unwrap());
        sink.set_volume(volume);
        return sink;
    }

    pub fn play_sound_sync(&mut self, song: &Song, volume: f32) {
        self.current_sink = rodio::play(&self.stream.mixer(), song.get_buf_reader()).unwrap();
        self.current_sink.set_volume(volume);
        println!("Playing {} by {}",song.title,song.artist)
    }

    pub fn stop_sound(&mut self) {
        self.current_sink.pause();
    }
}

impl Default for Soundboard {
    fn default() -> Self {
        Self::new()
    }
}
