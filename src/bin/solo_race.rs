use std::{
    fs,
    sync::{Arc, Mutex},
};

use piston::{Button, Key};
use quality_framework::{
    algebra::{matrix::Matrix4, vector::Vector2},
    audio::{audio_player::AudioPlayer, song::Song},
    gui::{
        camera_settings,
        colors::WHITE,
        frame_timer::FrameTimer,
        hud::{self},
        render_object::{Align, Object2D, Object3D, TextAlign},
        vis_handle::{VisHandle, WindowEvent},
        visualizer::Visualizer,
    },
    multiplayer::packages::player_package::PlayerPackage,
    quality_racing::{
        car_physics::axis_turning::AxisTurning,
        control_state::ControlState,
        simulator::{self, Simmulator},
        track::{race_track::RaceTrack, track_generation},
        user_settings::{GHOST_COLOR, UserSettings},
        web_api,
    },
};

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();

    let mut visualizer = Visualizer::new(engine_handle);

    //Start random move thread
    std::thread::spawn(move || {
        play_maps(vis_handle);
        // edit_track(vis_handle);
    });

    visualizer.run();
}

pub fn play_maps(vis_handle: VisHandle) {
    let mut audio_player = AudioPlayer::new();
    let bonk_song = Song::load("assets/audios/soundeffects/bonk_hans.mp3");

    let engine_sound = Song::load("assets/audios/soundeffects/engine-sound_Glaskopf.mp3");
    let engine_sink = audio_player.sound_board.play_sound_async_looped(&engine_sound, 0.2);

    let user_settings = UserSettings::load("settings.txt");

    web_api::send_user(
        user_settings.username.clone(),
        user_settings.password.clone(),
    );

    let mut rng: rand::rngs::StdRng = rand::SeedableRng::seed_from_u64(2);

    fn load_track(
        track: &RaceTrack,
        vis_handle: &VisHandle,
        window_width: f64,
        window_height: f64,
    ) -> (
        Arc<Mutex<Object3D>>,
        Arc<Mutex<Object3D>>,
        Arc<Mutex<Object3D>>,
    ) {
        let mut race_line_obj = track.render_lines_3d(false, true, false);
        let mut floor_obj = track.render_floor();
        let mut minimap_obj = track.render_lines_3d(false, true, true);

        let world_matrix = Matrix4::plane_to_world();

        race_line_obj.model_matrix = world_matrix.to_opengl_matrix();
        floor_obj.model_matrix = world_matrix.to_opengl_matrix();

        minimap_obj.model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height)
            * Matrix4::translation(window_width - 130.0, window_height - 170.0, 0.0))
        .to_opengl_matrix();
        minimap_obj.draw_2d = true;

        let race_line_ptr = vis_handle.send_object(race_line_obj);
        let floor_ptr = vis_handle.send_object(floor_obj);
        let minimap_ptr = vis_handle.send_object(minimap_obj);

        web_api::send_track(track.name.clone(), track.get_hash());

        return (race_line_ptr, floor_ptr, minimap_ptr);
    }

    let paths = fs::read_dir("tracks/").unwrap();
    let mut all_tracks = Vec::new();
    for path in paths {
        let p = path.unwrap().path();
        all_tracks.push(p.to_str().unwrap().to_owned());
    }
    let mut track_index = 0_usize;
    let track = track_generation::load_track(&all_tracks[track_index]);

    let (mut line_ptr, mut floor_ptr, mut minimap_ptr) =
        load_track(&track, &vis_handle, 1600.0, 1000.0);

    let mut sim: Simmulator<AxisTurning> = simulator::Simmulator::new(track);
    if sim.best_lap.time != f64::MAX {
        println!("Found pb ghost, sending it to server...");
        web_api::send_record(
            user_settings.username.clone(),
            user_settings.password.clone(),
            sim.track.name.clone(),
            sim.best_lap.time,
        );
    }

    vis_handle
        .render_state
        .lock()
        .unwrap()
        .objects_3d
        .push(sim.car.render_3d(&user_settings.car_color));

    let mut minimap_car_objs = vec![vis_handle.send_object(
        sim.car
            .render_minimap_circle(user_settings.car_color.main_color.clone()),
    )];

    const UPDATES_PER_SECOND: f64 = 100.0;
    let mut frame_timer = FrameTimer::new(UPDATES_PER_SECOND);
    let mut cam_index = 0;
    loop {
        let ws = vis_handle.get_window_state();
        let window_width = ws.width as f64;
        let window_height = ws.height as f64;

        audio_player.update();

        let speed: f32 = sim.car.velocity.length() as f32;
        engine_sink.set_speed(1.0 + (speed / 30.0 ) as f32);
        engine_sink.set_volume(0.2 + (speed/ 200.0 ) as f32);
      

        while let Some(e) = vis_handle.recive_window_event() {
            match e {
                WindowEvent::Press(Button::Keyboard(Key::D1)) => {
                    audio_player.start_stop();
                }
                WindowEvent::Press(Button::Keyboard(Key::D2)) => {
                    audio_player.skip();
                }
                WindowEvent::Press(Button::Keyboard(Key::D3)) => {
                    audio_player.rewind();
                }
                WindowEvent::Press(Button::Keyboard(Key::D4)) => {
                    audio_player.next_playlist();
                }
                WindowEvent::Press(Button::Keyboard(Key::D5)) => {
                    audio_player.prev_playlist();
                }
                WindowEvent::Press(Button::Keyboard(Key::PageUp)) => {
                    audio_player.increase_volume();
                }
                WindowEvent::Press(Button::Keyboard(Key::PageDown)) => {
                    audio_player.decrease_volume();
                }
                

                WindowEvent::Press(Button::Keyboard(Key::Delete)) => {
                    sim.restart_lap();
                    println!("Lap restarted");
                }

                WindowEvent::Press(Button::Keyboard(Key::Backspace)) => {
                    line_ptr.lock().unwrap().delete();
                    floor_ptr.lock().unwrap().delete();
                    minimap_ptr.lock().unwrap().delete();

                    track_index += 1;
                    println!("Track index: {track_index}");
                    let new_track = if track_index < all_tracks.len() {
                        track_generation::load_track(&all_tracks[track_index])
                    } else {
                        track_generation::random_track(&mut rng)
                    };

                    let (new_line_ptr, new_floor_ptr, new_minimap_ptr) =
                        load_track(&new_track, &vis_handle, window_width, window_height);

                    line_ptr = new_line_ptr;
                    floor_ptr = new_floor_ptr;
                    minimap_ptr = new_minimap_ptr;

                    sim = simulator::Simmulator::new(new_track);

                    if sim.best_lap.time != f64::MAX {
                        println!("Found pb ghost, sending it to server...");
                        web_api::send_record(
                            user_settings.username.clone(),
                            user_settings.password.clone(),
                            sim.track.name.clone(),
                            sim.best_lap.time,
                        );
                    }
                }
                WindowEvent::Press(Button::Keyboard(Key::C)) => {
                    cam_index = (cam_index + 1) % camera_settings::ALL_CAMS.len();
                }
                WindowEvent::Press(Button::Keyboard(k)) => {
                    println!("You pressed {:?}", k);
                }
                _ => {}
            }
        }

        let input_state = vis_handle.input_state.lock().unwrap();

        let mut control_state = ControlState {
            gas: if input_state.key_pressed(Key::W) {
                1.0
            } else {
                0.0
            },
            brake: if input_state.key_pressed(Key::S) || input_state.key_pressed(Key::Space) {
                1.0
            } else {
                0.0
            },
            steering: if input_state.key_pressed(Key::D) {
                -1.0
            } else {
                0.0
            } + if input_state.key_pressed(Key::A) {
                1.0
            } else {
                0.0
            },
        };

        control_state.gas += input_state.gamepad.right_trigger;
        control_state.brake += input_state.gamepad.left_trigger;
        control_state.steering -= input_state.gamepad.left_stick[0];
        let right_joy_stick = input_state.gamepad.right_stick;
        let invert_cam_button =
            input_state.gamepad.right_stick_pressed || input_state.key_pressed(Key::LShift);

        drop(input_state);

        control_state.clamp();

        if sim.update(1.0 / UPDATES_PER_SECOND, &control_state) {
            sim.save_pb();

            web_api::send_record(
                user_settings.username.clone(),
                user_settings.password.clone(),
                sim.track.name.clone(),
                sim.best_lap.time,
            );
        }

        if sim.bonk {
            audio_player.sound_board.play_sound_async(&bonk_song, 1.0);
        }

        let mut player_states = vec![PlayerPackage {
            player_input: control_state.clone(),
            phys_state: sim.physics.clone(),
            car_state: sim.car.clone(),
            player_id: 0,
            time_stamp: 0.0,
        }];

        if let Some(gc) = sim.get_ghost_car() {
            if minimap_car_objs.len() == 1 {
                minimap_car_objs.push(vis_handle.send_object(sim.car.render_minimap_circle(WHITE)));

                vis_handle
                    .render_state
                    .lock()
                    .unwrap()
                    .objects_3d
                    .push(sim.car.render_3d(&GHOST_COLOR));
            }

            player_states.push(PlayerPackage {
                player_input: control_state.clone(),
                phys_state: sim.physics.clone(),
                car_state: gc,
                player_id: 0,
                time_stamp: 0.0,
            });
        }

        let camera_settings =
            camera_settings::ALL_CAMS[cam_index](&sim.car, right_joy_stick, invert_cam_button);



        hud::update_render_state(
            0,
            &player_states,
            &sim,
            &control_state,
            camera_settings,
            &minimap_car_objs,
            &vis_handle.render_state,
            &minimap_ptr,
            window_width,
            window_height,
            vec![
                Object2D::Text {
                    text: audio_player.get_current_song_info(),
                    pos: Vector2::new(10.0, window_height / 2.0),
                    color: WHITE,
                    font_size: 40,
                    text_align: TextAlign {
                        vertical: Align::Max,
                        horizontal: Align::Min,
                    },
                }
            ],
        );

        frame_timer.wait();
    }
}
