use rkyv::Archive;
use rkyv::Deserialize;
use rkyv::Serialize;

use crate::multiplayer::networking::receive_package_tcp;
use crate::multiplayer::networking::{
    self, find_udp_package_socket, send_package_tcp, send_package_udp_to, SERVER_PORT, UDP_TIMEOUT,
    ZERO_ADDR,
};

use crate::multiplayer::packages::best_lap_package::BestLapPackage;
use crate::{
    multiplayer::packages::{
        game_setting_package::GameSettingPackage, package::PackageType,
        server_handshake_package::ServerHandshakePackage,
    },
    quality_racing::user_settings::ColorSettings,
};
use std::collections::HashMap;
use std::io::Error;
use std::sync::{
    mpsc::{channel, Sender},
    Arc, Mutex,
};
use std::thread;
use std::time::Instant;
use std::{
    net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
    time::Duration,
};

struct Player {
    tcp_stream: TcpStream,
    udp_address: SocketAddr,
    info: PlayerInfo,
}

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct PlayerInfo {
    pub username: String,
    pub car_color: ColorSettings,
    pub id: u8,
}

type UdpList = Arc<Mutex<Vec<SocketAddr>>>;

//Handles incomming new connections
fn new_tcp_player_connections(player_sender: Sender<Player>) {
    let tcp_listener = TcpListener::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT))
        .expect("Failed to bind tcp listener");

    let mut next_player_id = 0;

    loop {
        let (mut tcp_stream, adress) = tcp_listener.accept().unwrap();
        println!("New tcp connection from {}", adress);

        let server_package = ServerHandshakePackage {
            player_id: next_player_id,
        };

        if networking::send_package_tcp(server_package, &mut tcp_stream).is_err() {
            println!("Could not send server handshake package");
            continue;
        }

        if let Ok(PackageType::ClientHandshake(chp)) =
            networking::receive_package_tcp(&mut tcp_stream)
        {
            if chp.player_info.id != next_player_id {
                println!("A player returned the wrong player id after handshake");
                continue;
            }

            tcp_stream
                .set_read_timeout(Some(Duration::from_millis(100)))
                .expect("Could not set tcp time out");

            let udp_add = SocketAddr::new(adress.ip(), chp.udp_address.port());
            let player = Player {
                tcp_stream,
                udp_address: udp_add,
                info: chp.player_info,
            };

            player_sender
                .send(player)
                .expect("Could not send player via channel");

            next_player_id += 1;
        } else {
            println!("Client did not send correct handshake package")
        }
    }
}

fn udp_thread(udp_socket: UdpSocket, start_time: Instant, player_list: UdpList) {
    let mut addresses = Vec::new();
    let mut package_time_stamps = HashMap::new();

    let mut time_since_last_list_update = Instant::now();
    loop {
        if let Some((p, addr)) = find_udp_package_socket(&udp_socket, Duration::from_secs_f64(1.0))
        {
            match p {
                PackageType::Sync(mut sp) => {
                    sp.send_time = start_time.elapsed().as_secs_f64();
                    send_package_udp_to(sp, &udp_socket, addr);
                }
                PackageType::Player(input_package) => {
                    if !addresses.contains(&addr) {
                        addresses.push(addr);
                    }

                    let id = input_package.player_id;
                    let prev_time = if let Some(value) = package_time_stamps.get(&id) {
                        *value
                    } else {
                        package_time_stamps.insert(id, 0.0);
                        0.0
                    };

                    if input_package.time_stamp > prev_time {
                        *package_time_stamps
                            .get_mut(&id)
                            .expect("This should not happen") = input_package.time_stamp;

                        // println!("Received from: {:?}" , addr);

                        // println!("Sending to:");
                        // for addr in &addresses {
                        //     println!("Addr: {}", addr);
                        // }

                        networking::broad_cast_udp(input_package, &udp_socket, &addresses);
                    }
                }

                _ => {
                    println!("Unhandled udp type: {:?}", p)
                }
            }
        }

        if time_since_last_list_update.elapsed().as_millis() > 100 {
            time_since_last_list_update = Instant::now();
            addresses = player_list.lock().unwrap().clone();
            package_time_stamps.clear();
        }
    }
}

pub fn start_server() {
    let start_time = Instant::now();

    let udp_socket = UdpSocket::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT))
        .expect("Failed to bind udp socket");
    udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

    let udp_list = Arc::new(Mutex::new(Vec::new()));
    let ptr = udp_list.clone();
    thread::spawn(move || {
        udp_thread(udp_socket, start_time, ptr);
    });

    let (player_sender, player_receiver) = channel();
    thread::spawn(move || {
        new_tcp_player_connections(player_sender);
    });

    let mut tcp_list = Vec::new();
    let mut player_list = Vec::new();

    let mut time_since_online_check = Instant::now();

    let mut best_lap = BestLapPackage::default();

    loop {
        if time_since_online_check.elapsed().as_millis() > 5000 {
            time_since_online_check = Instant::now();
            check_player_online(&udp_list, &mut tcp_list, &mut player_list);
        }

        if let Ok(Player {
            udp_address,
            info,
            mut tcp_stream,
        }) = player_receiver.try_recv()
        {
            udp_list
                .lock()
                .expect("Could not lock udp list")
                .push(udp_address);

            send_package_tcp(best_lap.clone(), &mut tcp_stream)
                .expect("Could not send initial best lap");

            player_list.push(info);
            tcp_list.push(tcp_stream);

            if update_player_lists(&mut tcp_list, &player_list).is_err() {
                check_player_online(&udp_list, &mut tcp_list, &mut player_list);
            }
        }

        for i in 0..tcp_list.len() {
            if let Ok(p) = receive_package_tcp(&mut tcp_list[i]) {
                match p {
                    PackageType::BestLap(p) => {
                        if p.time < best_lap.time {
                            best_lap = p;
                        }

                        for stream in tcp_list.iter_mut() {
                            send_package_tcp(best_lap.clone(), stream)
                                .expect("Could not send best lap");
                        }
                    }
                    p => {
                        println!("Invalid package for best lap loop: {:?}", p);
                    }
                }
            }
        }
    }
}

fn update_player_lists(
    tcp_list: &mut Vec<TcpStream>,
    player_list: &Vec<PlayerInfo>,
) -> Result<(), Error> {
    let package = GameSettingPackage {
        player_settings: player_list.clone(),
    };

    for stream in tcp_list.iter_mut() {
        send_package_tcp(package.clone(), stream)?;
    }

    return Ok(());
}

fn check_player_online(
    udp_list: &Arc<Mutex<Vec<SocketAddr>>>,
    tcp_list: &mut Vec<TcpStream>,
    player_list: &mut Vec<PlayerInfo>,
) {
    let handshake = ServerHandshakePackage { player_id: 255 };
    let mut player_removed = false;
    for i in (0..tcp_list.len()).rev() {
        if !send_package_tcp(handshake.clone(), &mut tcp_list[i]).is_ok() {
            udp_list.lock().expect("Could not lock udp list").remove(i);
            tcp_list.remove(i);
            player_list.remove(i);
            player_removed = true;
            println!("Removed player {i}");
        }
    }

    if player_removed {
        if update_player_lists(tcp_list, player_list).is_err() {
            check_player_online(udp_list, tcp_list, player_list);
        }
    }
}
