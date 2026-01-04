
use std::fs::File;
use std::io::BufReader;
use rodio::{Decoder, OutputStream, Sink, source::{Buffered, Source}};


const SOUND_FILES: [&str; 1] = ["bonk.mp3"];
pub struct Soundboard {
    stream: OutputStream,
    sources: Vec<Buffered<Decoder<BufReader<File>>>>,
}

impl Soundboard {
    pub fn new() -> Self {
        let stream = rodio::OutputStreamBuilder::open_default_stream()
            .expect("open default audio stream");

        // let sources: Vec<Buffered<Decoder<BufReader<File>>>> = SOUND_FILES.iter().map(|&file_name| {
        //     let path = format!("audios/{file_name}");
        //     let file = BufReader::new(File::open(&path).expect(&format!("Failed to open sound file {file_name}")));

        //     Decoder::new(file).expect("Failed to decode sound file").buffered()
        // }).collect::<Vec<_>>();

        return Soundboard { stream, sources: vec![] };
    }

    pub fn play_sound(&self, sound_index: usize, volume: f32) {
        // Load a sound from a file, using a path relative to Cargo.toml
        let file = BufReader::new(File::open(&format!("audios/{}", SOUND_FILES[sound_index])).unwrap());

        
        // Note that the playback stops when the sink is dropped
        let sink = rodio::play(&self.stream.mixer(), file).unwrap();
        sink.detach();
    }
}