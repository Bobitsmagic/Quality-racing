
use std::{sync::{Arc, Mutex, mpsc::{Receiver, channel}}, time::Instant};

use graphics::color::BLUE;
use piston::{Button, Key};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

use core::{panic, time};
use std::{net::{SocketAddr, TcpStream, UdpSocket}, str::FromStr, sync::mpsc::Sender, thread, time::Duration};

use crate::{algebra::{matrix::Matrix4, vector::{Vector2, Vector3}}, gui::{colors::{GREEN, RED, VIOLET, WHITE}, frame_timer::FrameTimer, input_display::input_display, pipe::new, render_object::{Align, Object2D, Object3D, TextAlign}, vis_handle::{VisHandle, WindowEvent}, visualizer::{self, Visualizer}}, multiplayer::{game_server, networking::{self, CLIENT_PORT_START, SERVER_ADDR, SERVER_PORT, UDP_TIMEOUT, ZERO_ADDR, find_udp_package, receive_package_tcp, send_package_tcp, send_package_type_tcp, send_package_udp}, packages::{best_lap_package::BestLapPackage, client_handshake_package::ClientHandshakePackage, package::PackageType, player_package::PlayerPackage}}, quality_racing::{car::{self, CarState}, car_physics::axis_turning::AxisTurning, control_state::ControlState, race_track::RaceTrack, simulator::{self, Simmulator}, track_generation}};


pub fn play_game_client() {
    
    println!("Enter your playername:");
    let player_name = loop {
        let mut player_name = String::new();
        std::io::stdin().read_line(&mut player_name).unwrap();
        player_name = player_name.trim().to_string(); 

        if player_name.len() < 12 {
            break player_name;
        } else {
            println!("Playername too long, max 12 characters");
        }
    };
    
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    let mut visualizer = Visualizer::new(engine_handle);
    
    thread::spawn(move || {
        play_client(player_name.clone(), vis_handle);        
    });
    
    visualizer.run();
}

fn play_client(mut player_name: String, window_handle: VisHandle) {
    //Connecting udp
    let addrs = (0..4).map(|i| SocketAddr::from_str(&format!("{}:{}", ZERO_ADDR, CLIENT_PORT_START + i)).unwrap()).collect::<Vec<SocketAddr>>();
    let udp_socket = UdpSocket::bind(&addrs[..]).expect("Failed to bind udp socket");
    udp_socket.connect(format!("{}:{}", SERVER_ADDR, SERVER_PORT)).expect("Failed to connect udp socket to server");
    udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

    println!("Bound udp {:?} to {:?}", udp_socket.local_addr().unwrap(), udp_socket.peer_addr().unwrap());

    //Connecting tcp
    let mut tcp_stream = TcpStream::connect(format!("{}:{}", SERVER_ADDR, SERVER_PORT)).expect("Failed to connect tcp to server");
    let network_package = networking::receive_package_tcp(&mut tcp_stream).unwrap();

    let server_handshake = match network_package {
        PackageType::ServerHandshake(package) => package,
        _ => panic!("Invalid handshake")
    };
    
    let player_index = server_handshake.player_id as usize;

    println!("Connected to server as player {}", player_index + 1);
    println!("Server has {} players", server_handshake.player_count);
    
    if player_name.len() == 0 {
        player_name = format!("Player_{}", server_handshake.player_id + 1);
        println!("No player name provided, using default name {}", player_name);
    }
    
    let client_handshake = ClientHandshakePackage {
        player_name: player_name.clone(),
        player_id: server_handshake.player_id,
    };

    networking::send_package_tcp(client_handshake.clone(), &mut tcp_stream);

    println!("Sent tcp");

    networking::send_package_udp(client_handshake.clone(), &udp_socket);

    let mut player_names = Vec::new();
    let pt = networking::receive_package_tcp(&mut tcp_stream).unwrap();
    match pt {
        PackageType::GameSetting(package) => {
            player_names = package.player_names;
        },
        _ => {
            panic!("Invalid package type {:?}", pt);
        }
    }

    println!("The following players will race: {:?}", player_names);

    play_maps(window_handle, player_names, player_index, udp_socket, tcp_stream);           
}

pub fn play_maps(vis_handle: VisHandle, player_names: Vec<String>, player_index: usize, udp_socket: UdpSocket, tcp_stream: TcpStream) {
    let mut rng = ChaCha8Rng::seed_from_u64(2);

    fn load_track(track: &RaceTrack, vis_handle: &VisHandle, window_width: f64, window_height: f64) 
        -> (Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>) {
        
        let mut race_line_obj = track.render_lines_3d(false, true, false);
        let mut floor_obj = track.render_floor();
        let mut minimap_obj = track.render_lines_3d(false, true, true);

        let world_matrix = Matrix4::plane_to_world();

        race_line_obj.model_matrix = world_matrix.to_opengl_matrix();
        floor_obj.model_matrix = world_matrix.to_opengl_matrix(); 

        minimap_obj.model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(window_width - 130.0, window_height - 130.0, 0.0)).to_opengl_matrix();
        minimap_obj.draw_2d = true;

        let race_line_ptr = vis_handle.send_object(race_line_obj);
        let floor_ptr = vis_handle.send_object(floor_obj);
        let minimap_ptr = vis_handle.send_object(minimap_obj);

        return (race_line_ptr, floor_ptr, minimap_ptr);
    }

    let track = track_generation::load_track("tracks/kart_track.txt");
    let (mut line_ptr, mut floor_ptr, mut minimap_ptr) = load_track(&track, &vis_handle, 1600.0, 1000.0);
    
    let mut sim: Simmulator<AxisTurning> = simulator::Simmulator::new(track);
    
    let colors = [
        VIOLET,
        WHITE,
        GREEN, 
        RED,
        BLUE 
    ];

    for i in 0..player_names.len() {
        vis_handle.render_state.lock().unwrap().objects_3d.push(sim.car.render_3d(colors[i]));
    }

    let mut player_states = vec![PlayerPackage::default(); player_names.len()];

    sync_with_server(&udp_socket, player_index);

    let start_time = Instant::now();
    let mut package_time_stamp = vec![Instant::now(); player_names.len()];

    let (udp_sender, udp_reciever) = channel();
    let (tcp_sender_t, tcp_reciever) = channel();
    let (tcp_sender, tcp_reciever_t) = channel();
  
    let new_socket = udp_socket.try_clone().unwrap();
    thread::spawn(move || {
        udp_thread(new_socket, udp_sender);
    });

    thread::spawn(move || {
        tcp_thread(tcp_stream, tcp_sender_t, tcp_reciever_t);
    });

    let mut minimap_cars = Vec::new();
    for i in 0..player_names.len() {
        minimap_cars.push(vis_handle.send_object(sim.car.render_minimap_circle(colors[i])));
    }

    // let racer = Object3D::load_obj_file("src/assets/meshes/car.obj");
    // vis_handle.send_object(racer);

    const UPDATES_PER_SECOND: f64 = 1000.0;
    let mut frame_timer = FrameTimer::new(UPDATES_PER_SECOND);
    let mut best_server_time = f64::MAX;
    let mut best_server_player = 255;
    loop {
        let ws = vis_handle.get_window_state();
        let window_width = ws.width as f64;
        let window_height = ws.height as f64;

        while let Some(e) = vis_handle.recive_window_event() {
            match e {
                WindowEvent::Press(Button::Keyboard(Key::Delete)) => {
                    sim.restart_lap();
                    println!("Lap restarted");
                }

                WindowEvent::Press(Button::Keyboard(Key::Backspace)) => {
                    line_ptr.lock().unwrap().delete();
                    floor_ptr.lock().unwrap().delete();
                    minimap_ptr.lock().unwrap().delete();

                    let new_track = track_generation::random_track(&mut rng);

                    let (new_line_ptr, new_floor_ptr, new_minimap_ptr) 
                        = load_track(&new_track, &vis_handle, window_width, window_height);

                    line_ptr = new_line_ptr;
                    floor_ptr = new_floor_ptr;
                    minimap_ptr = new_minimap_ptr;

                    sim = simulator::Simmulator::new(new_track);
                }

                _ => {}
            }
        }

        while let Ok(package) = udp_reciever.try_recv() {
            match package {
                PackageType::Player(p) => {
                    if p.player_id as usize == player_index {
                        // println!("Ping: {}", p.time_stamp - sim.time)
                    }
                    else {
                        if package_time_stamp[p.player_id as usize].elapsed().as_secs_f64() > 0.0 {
                            let id = p.player_id as usize;
                            package_time_stamp[id] = Instant::now();
                            player_states[id] = p;
                        }
                        else {
                            // println!("Recieved package in wrong order")
                        }
                    }
                },
                _ => (),
            }
        }
        
        let input_state = vis_handle.input_state.lock().unwrap(); 
        let mut control_state = ControlState {
            gas: if input_state.key_pressed(Key::W) { 1.0 } else { 0.0 },
            brake: if input_state.key_pressed(Key::S) || input_state.key_pressed(Key::Space) { 1.0 } else { 0.0 },
            steering: if input_state.key_pressed(Key::D) { -1.0 } else { 0.0 } 
            + if input_state.key_pressed(Key::A) { 1.0 } else { 0.0 },
        };
        
        control_state.gas += input_state.gamepad.right_stick;
        control_state.brake += input_state.gamepad.left_trigger;
        control_state.steering -= input_state.gamepad.left_stick[0];
        
        drop(input_state);

        control_state.clamp();
        
        let package = PlayerPackage { player_input: control_state.clone(), car_state: sim.car.clone(), player_id: player_index as u8, time_stamp: start_time.elapsed().as_secs_f64(), phys_state: sim.physics.clone() };
        send_package_udp(package, &udp_socket);

        
        if sim.update(1.0 / UPDATES_PER_SECOND, &control_state) && sim.best_lap_time < best_server_time {
            tcp_sender.send(PackageType::BestLap(BestLapPackage{ player_id: player_index as u8, time: sim.best_lap_time })).unwrap();
        }

        for i in 0..player_names.len() {
            if i != player_index {
                let PlayerPackage{ player_input: inp, car_state: mut cs, phys_state: mut phys, player_id: _, time_stamp: ts} = player_states[i].clone();
                
                let dt = sim.time - ts;
                cs = sim.calculate_ahead(dt, &inp, cs.clone(), &mut phys);

                player_states[i].car_state = cs;
                player_states[i].time_stamp = sim.time;
                
            }
        }

        if let Ok(package) = tcp_reciever.try_recv() {
            match package {
                PackageType::BestLap(p) => {
                    best_server_time = p.time;
                    best_server_player = p.player_id;
                }

                _ => {}
            }
        }
        
        let mut render_state = vis_handle.render_state.lock().unwrap();
        
        render_state.objects_3d[player_index].model_matrix = sim.car.get_model_matrix();
        for i in 0..player_names.len() {
            if i == player_index {
                continue;
            }
            
            render_state.objects_3d[i].model_matrix = player_states[i].car_state.get_model_matrix();
        }
        
        for i in 0..player_names.len() {
            let [cx, cy] = if i == player_index { sim.car.position.data } else { player_states[i].car_state.position.data };

            minimap_cars[i].lock().unwrap().model_matrix = (
                Matrix4::pixel_to_screen_space(window_width, window_height) 
                * Matrix4::translation(window_width - 170.0, window_height - 130.0, 0.0) 
                * Matrix4::translation(cx, cy, 0.0)
            ).to_opengl_matrix();
        }

        minimap_ptr.lock().unwrap().model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(window_width - 170.0, window_height - 130.0, 0.0)).to_opengl_matrix();

        //Lock render state for frame relevant updates

        render_state.render_3d = true;
        let look_at = sim.car.position + Vector2::from_angle(sim.car.rotation) * 10.0;
        let pos = sim.car.position - Vector2::from_angle(sim.car.rotation) * 2.5;
        
        render_state.camera_pos = Vector3::new(-pos.x(), 1.5, pos.y());
        
        render_state.camera_target = Vector3::new(-look_at.x(), 0.1, look_at.y());
        
        render_state.clear();
        render_state.objects_2d.push(Object2D::Text {
            text: format!("PB: {:.3}", sim.best_lap_time),
            pos: Vector2::new(10.0, window_height - 10.0),
            color: WHITE,
            font_size: 40,
            text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
        });

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Time: {:.3}", sim.time),
            pos: Vector2::new(10.0, window_height - 70.0),
            color: WHITE,
            font_size: 40,
            text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
        });

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Delta: {:.3}", sim.last_delta),
            pos: Vector2::new(10.0, window_height - 130.0),
            color: if sim.last_delta < 0.0 { GREEN } else { RED },
            font_size: 40,
            text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
        });

        if best_server_player != 255 {
            render_state.objects_2d.push(Object2D::Text {
                text: format!("Best: {:.3} by {}", best_server_time, player_names[best_server_player as usize]),
                pos: Vector2::new(10.0, window_height - 190.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
            });
        }

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Map: {}", sim.track.name),
            pos: Vector2::new(window_width / 2.0 , window_height - 10.0),
            color: WHITE,
            font_size: 40,
            text_align: TextAlign { vertical: Align::Max, horizontal: Align::Center },
        });

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Speed: {:.0} km/h", sim.car.velocity.length() * 3.6),
            pos: Vector2::new(window_width - 10.0, 10.0),
            color: WHITE,
            font_size: 30,
            text_align: TextAlign { vertical: Align::Min, horizontal: Align::Max },
        });

        for i in 0..player_names.len() {
            let distance = player_states[i].car_state.position.distance_to(&sim.car.position);
            
            const MAX_DISTANCE: f64 = 50.0;

            if i != player_index && distance < MAX_DISTANCE {
                let [x, y] = player_states[i].car_state.position.data;

                let ratio = distance / MAX_DISTANCE;

                let font_size = (10.0 * ratio + 30.0 * (1.0 - ratio)) as u32;
                
                render_state.objects_2d.push(Object2D::Text3D { 
                        text: player_names[i].clone(),
                        pos: Vector3::new(-x, 2.0, y),
                        color: WHITE,
                        font_size: font_size,
                        text_align: TextAlign { vertical: Align::Center, horizontal: Align::Center },    
                });
            }
        }

        let mut kmh = sim.last_speed_delta * 3.6;
        if kmh.abs() < 0.5 {
            kmh = 0.0;
        };

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Delta: {:.0} km/h", kmh),
            pos: Vector2::new(window_width - 10.0, 70.0),
            color: if kmh == 0.0 { WHITE } else { 
                if kmh < 0.0 { RED } else { GREEN }
             },
            font_size: 30,
            text_align: TextAlign { vertical: Align::Min, horizontal: Align::Max },
        });

        //Input state
        let mut input_dis = input_display(
            Vector2::new(100.0, 50.0),
            50.0,
            WHITE, VIOLET, control_state);

        render_state.objects_2d.append(&mut input_dis);

        render_state.render_2d = true;           

        drop(render_state);

        frame_timer.wait();
    }
}

fn udp_thread(udp_socket: UdpSocket, sender: Sender<PackageType>) {
    loop {
        let packets = networking::collect_udp_packages(&udp_socket, Duration::from_millis(1));

        for p in packets {
            sender.send(p.0).unwrap();
        }
    }
}

fn tcp_thread(mut tcp_stream: TcpStream, sender: Sender<PackageType>, reciever: Receiver<PackageType>) {
    tcp_stream.set_read_timeout(Some(Duration::from_millis(1000))).unwrap();
    loop {
        let res = receive_package_tcp(&mut tcp_stream);
        match res {
            Ok(pt) => {
                sender.send(pt).unwrap();
            },
            Err(error) => {
                if error.kind() != std::io::ErrorKind::WouldBlock && error.kind() != std::io::ErrorKind::TimedOut {
                    panic!("Failed to receive tcp package: {:?}", error);
                }
            }
        }

        while let Ok(kek) = reciever.try_recv() {
            send_package_type_tcp(kek, &mut tcp_stream);
        }
    }
}

pub fn sync_with_server(udp_socket: &UdpSocket, player_index: usize) {
    // receive_package_tcp(tcp_stream).unwrap();

    const SYNC_WAIT_TIME: f64 = 5.0;
    // let mut server_time_left = SYNC_WAIT_TIME;

    let mut estimated_start = Instant::now();

    while estimated_start.elapsed().as_secs_f64() < SYNC_WAIT_TIME {
        let op = find_udp_package(&udp_socket, Duration::from_millis(100));

        if let Some(pt) = op {
            match pt {
                PackageType::Sync(p) => {
                    if p.player_id == player_index as u8 {
                        let send_time = p.send_time;
                        send_package_udp(p, udp_socket);


                        estimated_start = Instant::now() - Duration::from_secs_f64(send_time);
                    }
                }
                _ => { }
            }
        }
    }

    spin_sleep::sleep_until(estimated_start + Duration::from_secs_f64(SYNC_WAIT_TIME));
}