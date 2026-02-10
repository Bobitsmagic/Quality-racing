use rkyv::Archive;
use rkyv::Deserialize;
use rkyv::Serialize;

use crate::multiplayer::networking::{
    self, find_udp_package_socket, send_package_tcp, send_package_udp_to, SERVER_PORT, UDP_TIMEOUT,
    ZERO_ADDR,
};

use crate::{
    multiplayer::packages::{
        game_setting_package::GameSettingPackage, package::PackageType,
        server_handshake_package::ServerHandshakePackage,
    },
    quality_racing::user_settings::ColorSettings,
};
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
        networking::send_package_tcp(server_package, &mut tcp_stream);

        if let Ok(PackageType::ClientHandshake(chp)) =
            networking::receive_package_tcp(&mut tcp_stream)
        {
            if chp.player_info.id != next_player_id {
                println!("A player returned the wrong player id after handshake");
                continue;
            }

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
    let mut package_time_stamps = Vec::new();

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
                    addresses = player_list.lock().unwrap().clone();
                    package_time_stamps = vec![0.0; addresses.len()];
                    
                    if input_package.time_stamp
                    > package_time_stamps[input_package.player_id as usize]
                    {
                        package_time_stamps[input_package.player_id as usize] =
                            input_package.time_stamp;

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

        // if time_since_last_list_update.elapsed().as_millis() > 100 {
        //     time_since_last_list_update = Instant::now();

        // }
    }
}

pub fn start_server() {
    let start_time = Instant::now();

    let udp_socket = UdpSocket::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT))
        .expect("Failed to bind udp socket");
    udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

    let udp_list = Arc::new(Mutex::new(Vec::new()));
    let tcp_list = Arc::new(Mutex::new(Vec::new()));
    let settings_list = Arc::new(Mutex::new(Vec::new()));

    let ptr = udp_list.clone();
    thread::spawn(move || {
        udp_thread(udp_socket, start_time, ptr);
    });

    let (player_sender, player_receiver) = channel();
    thread::spawn(move || {
        new_tcp_player_connections(player_sender);
    });

    loop {
        if let Ok(Player {
            udp_address,
            info,
            tcp_stream,
        }) = player_receiver.try_recv()
        {
            udp_list
                .lock()
                .expect("Could not lock udp list")
                .push(udp_address);

            let mut player_list = settings_list.lock().expect("Could not lock settings list");
            player_list.push(info);
            let local_list = player_list.clone();
            drop(player_list);

            let package = GameSettingPackage {
                player_settings: local_list,
            };

            let mut tcp = tcp_list.lock().expect("Could not lock tcp list");
            tcp.push(tcp_stream);
            for stream in tcp.iter_mut() {
                send_package_tcp(package.clone(), stream);
            }
        }
    }
}
