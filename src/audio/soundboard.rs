use rodio::OutputStream;
use crate::audio::song::Song;

pub struct Soundboard {
    stream: OutputStream,
}

impl Soundboard {
    pub fn new() -> Self {
        let stream =
            rodio::OutputStreamBuilder::open_default_stream().expect("open default audio stream");

        return Soundboard { stream };
    }

    pub fn play_sound(&self, song: &Song, volume: f32) {
        // Note that the playback stops when the sink is dropped
        let sink = rodio::play(&self.stream.mixer(), song.get_buf_reader()).unwrap();
        sink.set_volume(volume);
        sink.detach();
    }
}
