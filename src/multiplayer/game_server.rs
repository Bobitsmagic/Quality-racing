use crate::algebra::matrix::Matrix4;
use crate::gui::render_object::Object3D;
use crate::gui::vis_handle::VisHandle;
use crate::gui::visualizer::Visualizer;
use crate::multiplayer::networking;
use crate::multiplayer::networking::SERVER_PORT;
use crate::multiplayer::networking::UDP_TIMEOUT;
use crate::multiplayer::networking::ZERO_ADDR;
use crate::multiplayer::networking::broad_cast_udp;
use crate::multiplayer::networking::collect_udp_packages;
use crate::multiplayer::networking::collect_udp_packages_timed;
use crate::multiplayer::networking::find_udp_package;
use crate::multiplayer::networking::receive_package_tcp;
use crate::multiplayer::networking::send_package_tcp;
use crate::multiplayer::networking::send_package_udp_to;
use crate::multiplayer::packages::best_lap_package::BestLapPackage;
use crate::multiplayer::packages::game_setting_package::GameSettingPackage;
use crate::multiplayer::packages::package::PackageType;
use crate::multiplayer::packages::server_handshake_package::ServerHandshakePackage;
use crate::multiplayer::packages::sync_package::SyncPackage;
use core::f64;
use std::thread;
use std::thread::Thread;
use std::time::Instant;
use std::{net::{SocketAddr, TcpListener, TcpStream, UdpSocket}, time::Duration};

const PLAYER_COUNT: u32 = 2;

pub const SYNC_PACKAGE_COUNT: i32 = 1000;

struct Player {
    tcp_stream: TcpStream,
    udp_adress: SocketAddr,
    name: String,
}

pub fn start_server() {
    let udp_socket = UdpSocket::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT)).expect("Failed to bind udp socket");
    udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

    let tcp_listener = TcpListener::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT)).expect("Failed to bind tcp listener");

    let mut player_list = Vec::new();

    while player_list.len() < PLAYER_COUNT as usize {
        let (mut tcp_stream, adress) = tcp_listener.accept().unwrap();
        
        let server_package = ServerHandshakePackage {
            player_id: player_list.len() as u8,
            player_count: PLAYER_COUNT as u8,
        };

        println!("New tcp connection from {}", adress);

        networking::send_package_tcp(server_package, &mut tcp_stream);

        let mut udp_adress_option = None;

        let mut player_name = String::new();

        //UDP Handshake
        while udp_adress_option.is_none() {
            let packages = networking::collect_udp_packages(&udp_socket, Duration::from_millis(10));

            for (package, sender_udp_adress) in packages {
                match package {
                    PackageType::ClientHandshake(client_package) => {

                        if client_package.player_id == player_list.len() as u8 {
                            udp_adress_option = Some(sender_udp_adress);
                            player_name = client_package.player_name;
                            break;                        
                        }
                        else {
                            println!("Invalid player index on handshake");
                        }
                    },
                    _ => (),
                }
            }
        }

        println!("Player {} ({}) connected tcp: {} udp: {}", player_list.len() + 1, player_name, adress, udp_adress_option.unwrap());

        let player = Player {
            tcp_stream,
            udp_adress: udp_adress_option.unwrap(),
            name: player_name,
        };

        player_list.push(player);
    }

    let game_setting_package = GameSettingPackage {
        player_names: player_list.iter().map(|p| p.name.clone()).collect(),
    };
    for i in 0..player_list.len() {
        networking::send_package_tcp(game_setting_package.clone(), &mut player_list[i].tcp_stream);
    }
    
    play_game(player_list, &udp_socket);
}

fn play_game(mut player_list: Vec<Player>, server_udp_socket: &UdpSocket) {
    let player_udp_adresses = player_list.iter().map(|p| p.udp_adress).collect::<Vec<SocketAddr>>();

    sync_players(&mut player_list, server_udp_socket);

    let mut package_time_stamps = vec![0.0; player_list.len()];

    let mut best_lap_time = f64::MAX;
    let mut best_lap_driver = 0;
    let mut lap_is_dirty = false;
    loop {
        let packets = 
            networking::collect_udp_packages(server_udp_socket, Duration::from_millis(10));

        for (package, _) in packets {
            match package {
                PackageType::Player(input_package) => {
                    if input_package.time_stamp > package_time_stamps[input_package.player_id as usize] {
                        package_time_stamps[input_package.player_id as usize] = input_package.time_stamp;

                        broad_cast_udp(input_package, server_udp_socket, &player_udp_adresses);
                    }
                },
                _ => (),
            }
        }

        for p in player_list.iter_mut() {
            p.tcp_stream.set_read_timeout(Some(Duration::from_millis(2))).unwrap();

            if let Ok(package) = receive_package_tcp(&mut p.tcp_stream) {
                match package {
                    PackageType::BestLap(p) => {
                        if p.time <= best_lap_time {
                            best_lap_time = p.time;
                            best_lap_driver = p.player_id;
                            lap_is_dirty = true;
                        }
                    }
                    _ => { }
                }
            }
        }

        if lap_is_dirty {
            lap_is_dirty = false;
            let package = BestLapPackage {player_id: best_lap_driver, time: best_lap_time };

            for p in player_list.iter_mut() {
                send_package_tcp(package.clone(), &mut p.tcp_stream);   
            }
        }

        // println!("kek");
    }
}

pub const SYNC_WAIT_TIME: f64 = 5.0;
fn sync_players(player_list: &mut Vec<Player>, server_udp_socket: &UdpSocket) {
    let start_time = Instant::now();

    let mut estimated_pings = vec![0.0; player_list.len()];

    for it in 0..10 {
        for player_index in 0..player_list.len() { 
            let package = SyncPackage {
                send_time: start_time.elapsed().as_secs_f64(),
                ping: estimated_pings[player_index],
                player_id: player_index as u8,
                iteration_id: it
            };

            send_package_udp_to(package, server_udp_socket, player_list[player_index].udp_adress);
        }

        for (pt, t) in collect_udp_packages_timed(server_udp_socket, Duration::from_millis(250), &start_time) {
            match pt {
                PackageType::Sync(p) => {
                    if it == p.iteration_id {
                        let ping = t - p.send_time;
                        estimated_pings[p.player_id as usize] = ping;
                    }
                }
                _ => {}
            }
        }
    }

    println!("Estimated ping: {:?}", estimated_pings);
}