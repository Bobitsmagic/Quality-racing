
use std::sync::{Arc, Mutex};

use piston::{Button, Key};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

use core::panic;
use std::{net::{SocketAddr, TcpStream, UdpSocket}, str::FromStr, sync::mpsc::Sender, thread, time::Duration};

use crate::{gui::{vis_handle::VisHandle, visualizer::{self, Visualizer}}, multiplayer::{networking::{self, CLIENT_PORT_START, SERVER_ADDR, SERVER_PORT, UDP_TIMEOUT, ZERO_ADDR, receive_package_tcp}, packages::{client_handshake_package::ClientHandshakePackage, package::PackageType}}};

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
        play_client(player_name.clone(), &vis_handle);        
    });
    
    visualizer.run();
}

fn play_client(mut player_name: String, window_handle: &VisHandle) {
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

    println!("{:?}", player_names);

    
    // let mut green_goals = 0;
    // let mut violet_goals = 0;
    
    // let mut frame_difference = vec![0; server_handshake.green_count as usize + server_handshake.violet_count as usize];
    
    // tcp_stream.set_read_timeout(Some(Duration::from_millis(10))).expect("Failed to set read timeout");

    // let mut tcp_duration = Duration::from_millis(0);
    // let mut udp_duration = Duration::from_millis(0);
    // let mut render_duration = Duration::from_millis(0);

    // let mut render_count = 0;
    // let mut it_count = 0;

    // let mut last_print_time = std::time::Instant::now();
    // let mut last_render_time = std::time::Instant::now();
    // let mut max_render_gab = Duration::from_millis(0);

    // let (tcp_sender, tcp_receiver) = std::sync::mpsc::channel();
    // let tcp_stream_handle = thread::spawn(move || {
    //     tcp_thread(tcp_stream, tcp_sender);
    // });

    
    // loop {
    //     if tcp_stream_handle.is_finished() {
    //         println!("Tcp thread finished");
    //         return;
    //     }

    //     it_count += 1;

    //     if let Ok(package) = tcp_receiver.try_recv() {
    //         match package {
    //             PackageType::GoalInfo(package) => {
    //                 let green_goal = package.green_goal;

    //                 if green_goal {
    //                     green_goals += 1;
    //                 } else {
    //                     violet_goals += 1;
    //                 }

    //                 println!("Goal for {}! by {} ({:0.2} u/s)", if green_goal { "Green" } else { "Violet" }, package.player_name, package.speed);
    //             },
    //             _ => {
    //                 println!("Invalid package type {:?}", package);
    //             }                                
    //         }
    //     }

    //     let packages = networking::collect_udp_packages(&udp_socket, Duration::from_millis(5));

    //     let mut need_render = false;
    //     for (pt, _) in packages {
    //         match pt {
    //             PackageType::GameState(package) => {
    //                 if field.frame_count >= package.field.frame_count {
    //                     println!("Skipping old frame");
    //                     continue;
    //                 }

    //                 field = package.field;
    //                 frame_difference = package.frame_difference;
    //                 need_render = true;

    //                 if field.frame_count % (60 * 5) == 0 {
    //                     println!("Your ping: {:0.3}", frame_difference[player_index] as f64 / 60.0);
    //                     println!("FPS: {:0.3}", render_count as f64 / last_print_time.elapsed().as_secs_f64());
    //                     println!("Max render gab: {:0.3}", max_render_gab.as_secs_f64());
    //                     max_render_gab = Duration::from_millis(0);
    //                     render_count = 0;
    //                     last_print_time = std::time::Instant::now();
    //                 }
    //             },
    //             _ => {
    //                 println!("Invalid package type {:?}", pt);
    //             }
    //         }
    //     }

    //     let mut inp_state = window_handle.get_key_data().get_player_input();

    //     if need_render {
    //         render_count += 1;

    //         let mut input_vec = vec![Vec2::zero(); server_handshake.green_count as usize + server_handshake.violet_count as usize];

    //         let render_info = FrameInfo {
    //             field: field.clone(),
    //             green_goals,
    //             violet_goals,
    //             flip: !is_green_player,
    //             player_names: player_names.clone(),
    //         };

    //         window_handle.send_render_data(render_info);

    //         let gab = last_render_time.elapsed();
    //         if gab > max_render_gab {
    //             max_render_gab = gab;
    //         }

    //         last_render_time = std::time::Instant::now();
    //     }
        
    //     if !is_green_player {
    //         inp_state.flip();
    //     }

    //     let mut input_package = InputPackage {
    //         player_input: inp_state,
    //         player_id: player_index as u8,
    //         frame: field.frame_count,
    //     };

    //     networking::send_package_udp(input_package, &udp_socket);
    // }
}

fn tcp_thread(mut tcp_stream: TcpStream, sender: Sender<PackageType>) {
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
    }
}