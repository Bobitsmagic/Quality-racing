use graphics::color::gamma_srgb_to_linear;
use piston::{Button, Key};
use rand::{self, Rng};
use rand::{rngs::StdRng, SeedableRng};
use std::{
    collections::HashMap,
    fs,
    sync::{Arc, Mutex},
    thread,
    time::Instant,
};

use crate::audio::car_sound::CarSoundHandler;
use crate::audio::soundboard;
use crate::quality_racing::track::heightmap::HeightMap;
use crate::{
    algebra::{matrix::Matrix4, vector::Vector2},
    audio::{song::Song, song_player},
    bots::center_drive,
    gui::{
        camera_settings,
        colors::{VIOLET, WHITE},
        frame_timer::FrameTimer,
        hud::{self},
        render_object::{Align, Object2D, Object3D, TextAlign},
        vis_handle::{VisHandle, WindowEvent},
        visualizer::Visualizer,
    },
    multiplayer::{
        game_server::PlayerInfo,
        networking::send_package_udp,
        packages::{
            best_lap_package::BestLapPackage, package::PackageType, player_package::PlayerPackage,
        },
        server_network_handler::ServerConnectionHandler,
    },
    quality_racing::{
        car,
        car_physics::{axis_turning::AxisTurning, gear_double_wheel},
        control_state::ControlState,
        simulator::{self, Simmulator},
        track::{race_track::RaceTrack, track_generation},
        user_settings::UserSettings,
    },
};

pub fn play_game_client() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    let mut visualizer = Visualizer::new(engine_handle);

    thread::spawn(move || {
        client_engine(vis_handle);
    });

    visualizer.run();
}

fn client_engine(vis_handle: VisHandle) {
    let user_settings = UserSettings::load("settings.txt");

    let mut audio_player = song_player::SongPlayer::new();

    let bonk_song = Song::load("assets/audios/soundeffects/bonk_hans.mp3");

    let mut car_sound_handler = CarSoundHandler::default();
    // let engine_sound = Song::load("assets/audios/soundeffects/engine-sound_Glaskopf.mp3");
    // let engine_sink = audio_player.sound_board.play_sound_async_looped(&engine_sound, 0.2);

    let connection = ServerConnectionHandler::new(&user_settings);

    let (player_id, server_start_time, udp_listener) = if let Ok(c) = connection.as_ref() {
        (
            c.user_id,
            c.sync_request().expect("Could not sync with server"),
            Some(c.start_udp_listener()),
        )
    } else {
        println!("Offline mode");
        (0, Instant::now(), None)
    };

    let paths = fs::read_dir("tracks/").unwrap();
    let mut all_tracks = Vec::new();
    for path in paths {
        let p = path.unwrap().path();
        all_tracks.push(p.to_str().unwrap().to_owned());
    }

    let mut rng: rand::rngs::StdRng = rand::SeedableRng::seed_from_u64(3);

    let mut track_index = 0_usize;
    let track = track_generation::load_track(&all_tracks[track_index]);
    let [min_pos, max_pos] = track.racing_line.bounding_box();
    let margin = 100.0;
    let mvector = Vector2::new(margin, margin);

    // let height_map = HeightMap::random(min_pos - mvector, max_pos + mvector, 0.1, &mut rng);
    let height_map = HeightMap::flat_map();
    let mut height_object = height_map.interpolate(30).render_points();
    height_object.model_matrix = Matrix4::plane_to_world().to_opengl_matrix();
    let _ = vis_handle.send_object(height_object);

    let (mut line_ptr, mut floor_ptr, mut minimap_ptr) =
        load_track(&track, &vis_handle, 1600.0, 1000.0, &height_map);

    let mut target_speeds =
        center_drive::estimate_speeds(&track.curve_radius, &track.get_cp_center());
    let mut sim: Simmulator<gear_double_wheel::GearDoubleWheel> = simulator::Simmulator::new(track);

    vis_handle
        .render_state
        .lock()
        .unwrap()
        .objects_3d
        .append(&mut sim.car.render_3d(&user_settings.car_color).to_vec());

    let mut player_states = vec![PlayerPackage::default()];
    let mut player_settings = vec![PlayerInfo {
        username: user_settings.username.clone(),
        car_color: user_settings.car_color.clone(),
        id: player_id,
    }];

    car_sound_handler.update_car_count(1, audio_player.sound_board.mixer_device_sink.mixer());

    let mut index_map = HashMap::new();

    index_map.insert(player_id, 0);

    let mut minimap_cars = vec![vis_handle.send_object(
        sim.car
            .render_minimap_circle(gamma_srgb_to_linear(user_settings.car_color.main_color)),
    )];

    const UPDATES_PER_SECOND: f64 = 100.0;
    let mut frame_timer = FrameTimer::new(UPDATES_PER_SECOND);
    let mut best_server_lap = BestLapPackage::default();

    let mut best_local_time = sim.best_lap.time;
    let mut best_session_time = f64::MAX;

    let mut cam_index = 0;

    loop {
        let ws = vis_handle.get_window_state();
        let window_width = ws.width as f64;
        let window_height = ws.height as f64;

        while let Some(e) = vis_handle.receive_window_event() {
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

                    target_speeds = center_drive::estimate_speeds(
                        &new_track.curve_radius,
                        &new_track.get_cp_center(),
                    );

                    let (new_line_ptr, new_floor_ptr, new_minimap_ptr) = load_track(
                        &new_track,
                        &vis_handle,
                        window_width,
                        window_height,
                        &height_map,
                    );

                    line_ptr = new_line_ptr;
                    floor_ptr = new_floor_ptr;
                    minimap_ptr = new_minimap_ptr;

                    sim = simulator::Simmulator::new(new_track);
                }

                WindowEvent::Press(Button::Keyboard(Key::C)) => {
                    cam_index = (cam_index + 1) % camera_settings::ALL_CAMS.len();
                }

                _ => {}
            }
        }

        if let Ok(con) = connection.as_ref() {
            while let Ok(package) = con.tcp_receiver.try_recv() {
                match package {
                    PackageType::GameSetting(p) => {
                        player_settings = p.player_settings;
                        index_map.clear();
                        for i in 0..player_settings.len() {
                            index_map.insert(player_settings[i].id, i);
                        }
                        let mut next_states = vec![PlayerPackage::default(); player_settings.len()];

                        car_sound_handler.update_car_count(
                            player_settings.len(),
                            audio_player.sound_board.mixer_device_sink.mixer(),
                        );

                        for m in &minimap_cars {
                            m.lock().unwrap().is_dead = true;
                        }
                        minimap_cars.clear();

                        let mut render_state = vis_handle.render_state.lock().unwrap();
                        render_state.objects_3d.clear();
                        for i in 0..player_settings.len() {
                            minimap_cars.push(vis_handle.send_object(
                                sim.car.render_minimap_circle(gamma_srgb_to_linear(
                                    player_settings[i].car_color.main_color,
                                )),
                            ));
                            next_states[i].player_id = player_settings[i].id;
                            render_state.objects_3d.append(
                                &mut sim.car.render_3d(&player_settings[i].car_color).to_vec(),
                            );
                        }

                        player_states = next_states;
                    }
                    PackageType::BestLap(p) => {
                        best_server_lap = p;
                    }

                    _ => {}
                }
            }
        }

        //Receive udp packages
        if let Some(udp_receiver) = udp_listener.as_ref() {
            while let Ok(package) = udp_receiver.try_recv() {
                match package {
                    PackageType::Player(p) => {
                        if p.player_id == player_id {
                            // println!("Ping: {}", p.time_stamp - sim.time)
                        } else {
                            if index_map.contains_key(&p.player_id) {
                                let index = index_map[&p.player_id];
                                player_states[index] = p;
                            } else {
                                // println!("Udp package from Unknown player id")
                            }
                        }
                    }
                    _ => (),
                }
            }
        }

        //Input handling
        fn bool_to_float(value: bool) -> f64 {
            value as u8 as f64
        }
        let input_state = vis_handle.input_state.lock().unwrap();
        let mut control_state = ControlState {
            gas: bool_to_float(input_state.key_pressed(Key::W)),
            brake: bool_to_float(
                input_state.key_pressed(Key::S) || input_state.key_pressed(Key::Space),
            ),
            steering: bool_to_float(input_state.key_pressed(Key::A))
                - bool_to_float(input_state.key_pressed(Key::D)),
        };

        control_state.gas += input_state.gamepad.right_trigger;
        control_state.brake += input_state.gamepad.left_trigger;
        control_state.steering -= input_state.gamepad.left_stick[0];

        let [left, right, up, down] = [
            input_state.key_pressed(Key::Left),
            input_state.key_pressed(Key::Right),
            input_state.key_pressed(Key::Up),
            input_state.key_pressed(Key::Down),
        ];

        let arrow_keys = Vector2::new(
            bool_to_float(right) - bool_to_float(left),
            bool_to_float(up) - bool_to_float(down),
        );

        let right_joy_stick = (input_state.gamepad.right_stick + arrow_keys).clamp(-1.0, 1.0);

        let invert_cam_button =
            input_state.gamepad.right_stick_pressed || input_state.key_pressed(Key::LShift);
        drop(input_state);

        let [cp1, cp2] = sim.get_target_cp_center();
        let speed = target_speeds[sim.next_cp_index];
        control_state = center_drive::drive(sim.car.clone(), cp1, cp2, speed, sim.track.skeleton.distance_to_polygon(sim.car.position));

        control_state.clamp();

        //Step physics
        match sim.update(1.0 / UPDATES_PER_SECOND, &control_state) {
            simulator::FrameResult::Nothing => {}
            simulator::FrameResult::Invalidated => {
                
            }
            simulator::FrameResult::Bonked => {
                audio_player.sound_board.play_sound_async(&bonk_song, 0.2);
            }
            simulator::FrameResult::LapCompletedValid(lap_time) => {
                if lap_time < best_local_time {
                    best_local_time = lap_time;
                    sim.save_pb();
                }

                if lap_time < best_session_time {
                    best_session_time = lap_time;
                }

                if lap_time < best_server_lap.time {
                    if let Ok(con) = connection.as_ref() {
                        con.tcp_sender
                            .send(PackageType::BestLap(BestLapPackage {
                                player_id: player_id,
                                time: lap_time,
                                name: user_settings.username.clone(),
                            }))
                            .expect("Could not send best lap");
                    }
                }
            }
            simulator::FrameResult::LapCompletedInvalid(_) => {}
            simulator::FrameResult::CheckpointCollected => {}
        }

        car_sound_handler.update_audio(&player_states, index_map[&player_id]);

        let package = PlayerPackage {
            player_input: control_state.clone(),
            car_state: sim.car.clone(),
            player_id: player_id,
            time_stamp: server_start_time.elapsed().as_secs_f64(),
            phys_state: sim.physics.clone(),
        };

        player_states[index_map[&player_id]] = package.clone();

        if let Ok(con) = connection.as_ref() {
            send_package_udp(package, &con.udp_socket);
        }

        for i in 0..player_states.len() {
            if player_states[i].player_id != player_id {
                let PlayerPackage {
                    player_input: inp,
                    car_state: mut cs,
                    phys_state: mut phys,
                    player_id: _,
                    time_stamp: ts,
                } = player_states[i].clone();

                let dt = server_start_time.elapsed().as_secs_f64() - ts;
                cs = sim.calculate_ahead(dt, &inp, cs.clone(), &mut phys);

                player_states[i].car_state = cs;
                player_states[i].time_stamp = server_start_time.elapsed().as_secs_f64();
            }
        }

        let mut extra_info = vec![];

        if best_server_lap.player_id != 255 {
            extra_info.push(Object2D::Text {
                text: format!(
                    "Best: {:.3} by {}",
                    best_server_lap.time, best_server_lap.name
                ),
                pos: Vector2::new(10.0, window_height - 270.0),
                color: if best_server_lap.player_id == player_id {
                    VIOLET
                } else {
                    WHITE
                },
                font_size: 40,
                text_align: TextAlign {
                    vertical: Align::Max,
                    horizontal: Align::Min,
                },
            });
        }

        let camera_settings = camera_settings::ALL_CAMS[cam_index](
            &sim.car,
            right_joy_stick,
            invert_cam_button,
            &height_map,
        );

        hud::update_render_state(
            player_id,
            &player_states,
            &sim,
            &control_state,
            camera_settings,
            &height_map,
            &minimap_cars,
            &vis_handle.render_state,
            &minimap_ptr,
            window_width,
            window_height,
            extra_info,
        );

        frame_timer.wait();
    }
}

fn load_track(
    track: &RaceTrack,
    vis_handle: &VisHandle,
    window_width: f64,
    window_height: f64,
    height_map: &HeightMap,
) -> (
    Arc<Mutex<Object3D>>,
    Arc<Mutex<Object3D>>,
    Arc<Mutex<Object3D>>,
) {
    let mut race_line_obj = track.render_lines_3d_heightmap(false, true, false, height_map);
    let mut floor_obj = track.render_floor_heightmap(height_map);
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

    return (race_line_ptr, floor_ptr, minimap_ptr);
}
