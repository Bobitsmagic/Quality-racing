use rodio::{Decoder, SpatialPlayer, mixer::Mixer};

use crate::{algebra::vector::Vector2, audio::song::Song, multiplayer::packages::player_package::PlayerPackage, quality_racing::car::{self, CarState}};

const SPEED_OF_SOUND: f64 = 343.0; //m/s

pub struct CarSoundHandler {
    engine_sound: Song,
    sources: Vec<SpatialPlayer>,
}

impl Default for CarSoundHandler {
    fn default() -> Self {
        Self { 
            sources: Vec::new(),
            engine_sound: Song::load("assets/audios/soundeffects/engine-sound_Glaskopf.mp3") 
        }
    }
}

impl CarSoundHandler {
    pub fn update_car_count(&mut self, count: usize, mixer: &Mixer) {
        self.sources.clear();

        for _ in 0..count {
            let sink = SpatialPlayer::connect_new(
                    mixer, 
                    [0.0; 3],
                    [0.0, -0.005, 0.0],
                    [0.0, 0.005, 0.0]);

            sink.append(Decoder::new_looped(self.engine_sound.get_buf_reader()).unwrap());
            sink.set_volume(0.2);

            self.sources.push(sink);            
        }

        println!("Oh no");

        // self.s_sink.clear();
        // self.s_sink.push(Sink::connect_new(mixer));
        // self.s_sink[0].append(Decoder::new_looped(self.engine_sound.get_buf_reader()).unwrap());
    }

    pub fn update_audio(&mut self, player_states: &Vec<PlayerPackage>, player_index: usize) {
        assert_eq!(player_states.len(), self.sources.len(), "Car count and engine count is not equal");

        // println!("Positions"); 
        // for p in &cars {
        //     println!("{:?}", p.position)
        // }
        
        let local_pos = player_states[player_index].car_state.position;
        let local_velo = player_states[player_index].car_state.velocity;

        let angle = player_states[player_index].car_state.rotation;

        for i in 0..player_states.len() {
            let c = player_states[i].car_state.clone();
            let mut relative_p = (c.position - local_pos).rotated(-angle) * 0.1;
            let mut relative_velo = (c.velocity - local_velo).rotated(-angle) * 0.1;

            if i == player_index {
                relative_p = Vector2::new(0.0, 0.0);
                relative_velo = Vector2::zero();
            }
            
            
            self.sources[i].set_emitter_position([relative_p.x() as f32, relative_p.y() as f32, 0.0]);

            let separation_speed = if relative_p.length() < 0.01 {
                relative_velo.length()
            }
            else {
                relative_velo.dot(relative_p.normalized())
            };
            
            //Playback speed
            let doppler_factor = 1.0 - separation_speed / SPEED_OF_SOUND;
            let engine_speed = (c.rpm - car::MIN_RPM) / (car::MAX_RPM - car::MIN_RPM);
            let speed = ((0.8 + engine_speed) * doppler_factor) as f32;
            self.sources[i].set_speed(speed);
            
            let last_volume = self.sources[i].volume();
            let new_volume = (0.1 + engine_speed * 0.05 + engine_speed * 0.2 * player_states[i].player_input.gas) as f32;
            self.sources[i].set_volume(last_volume * 0.90 + new_volume * 0.1);

            // self.sources[i].sink.set_volume(0.0);
            // println!("RP: {:.5} RV: {:.5}", relative_p.length(), relative_velo.length());

            if player_index != 0 || player_index == i {
                self.sources[i].set_volume(0.0);
            }
        }

        // self.s_sink[0].set_speed(1.5);
        // self.s_sink[0].set_volume(0.2);
    }
}