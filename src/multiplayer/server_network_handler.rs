use std::{
    io,
    net::{SocketAddr, TcpStream, UdpSocket},
    str::FromStr,
    sync::mpsc::{channel, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

use crate::{
    multiplayer::{
        game_server::PlayerInfo, networking::{
            self, CLIENT_PORT_START, SERVER_ADDR, SERVER_PORT, TCP_TIMEOUT, UDP_TIMEOUT, ZERO_ADDR, collect_udp_packages_timed, receive_package_tcp, send_package_tcp, send_package_type_tcp, send_package_udp
        }, packages::{
            client_handshake_package::ClientHandshakePackage, package::PackageType,
            sync_package::SyncPackage,
        }
    },
    quality_racing::user_settings::UserSettings,
};

pub struct ServerConnectionHandler {
    udp_socket: UdpSocket,
    pub tcp_sender: Sender<PackageType>,
    pub tcp_receiver: Receiver<PackageType>,
    pub user_id: u8,
}

impl ServerConnectionHandler {
    pub fn new(player_settings: &UserSettings) -> Result<ServerConnectionHandler, io::Error> {
        //Connect udp
        let addrs = (0..4)
            .map(|i| {
                SocketAddr::from_str(&format!("{}:{}", ZERO_ADDR, CLIENT_PORT_START + i)).unwrap()
            })
            .collect::<Vec<SocketAddr>>();
        let udp_socket = UdpSocket::bind(addrs.as_slice()).expect("Failed to bind udp socket");
        udp_socket
            .connect(format!("{}:{}", SERVER_ADDR, SERVER_PORT))
            .expect("Failed to connect udp socket to server");
        udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

        //Connect tcp
        let mut tcp_stream = TcpStream::connect(format!("{}:{}", SERVER_ADDR, SERVER_PORT))?;
        tcp_stream
            .set_read_timeout(Some(TCP_TIMEOUT))
            .expect("Could not set tcp read timeout");

        let user_id = if let Ok(PackageType::ServerHandshake(package)) = networking::receive_package_tcp(&mut tcp_stream) {
            let client_handshake = ClientHandshakePackage {
                udp_address: udp_socket.local_addr().expect("Could not retreive local udp address"),
                player_info: PlayerInfo { username: player_settings.username.clone(), car_color: player_settings.car_color.clone(), id: package.player_id },
            };

            send_package_tcp(client_handshake, &mut tcp_stream);

            package.player_id
        }
        else {
            panic!("Did not receive server handshake")
        };

        let (tcp_sender, t_receiver) = channel();
        let (t_sender, tcp_receiver) = channel();

        thread::spawn(move || {
            tcp_handler(tcp_stream, t_sender, t_receiver);
        });

        Ok(ServerConnectionHandler {
            udp_socket,
            tcp_receiver,
            tcp_sender,
            user_id: user_id,
        })
    }

    pub fn sync_request(&self) -> Option<Instant> {
        let mut estimated_server_time = None;
        let mut ping = 0.0;
        let mut best_ping = f64::MAX;
        for iteration_id in 0..3 {
            send_package_udp(
                SyncPackage {
                    send_time: 0.0,
                    user_id: self.user_id,
                    iteration_id,
                    ping,
                },
                &self.udp_socket,
            );
            let send_time = Instant::now();

            for (p, receive_time) in
                collect_udp_packages_timed(&self.udp_socket, Duration::from_millis(300), &send_time)
            {
                match p {
                    PackageType::Sync(sp) => {
                        if sp.iteration_id == iteration_id {
                            ping = receive_time / 2.0;

                            if ping < best_ping {
                                best_ping = ping;

                                estimated_server_time = Some(
                                    Instant::now() - Duration::from_secs_f64(sp.send_time)
                                        + Duration::from_secs_f64(ping),
                                );
                            }

                            println!("Estimated one way ping: {}", ping);
                        } else {
                            println!("Oh no");
                        }
                    }
                    x => panic!("Received incorrect package type while syncing {:?}", x),
                }
            }
        }

        return estimated_server_time;
    }
}

fn tcp_handler(
    mut tcp_stream: TcpStream,
    tcp_sender: Sender<PackageType>,
    tcp_receiver: Receiver<PackageType>,
) {
    tcp_stream
        .set_read_timeout(Some(Duration::from_millis(10)))
        .expect("Could not set read timeout");
    
    loop {
        if let Ok(p) = receive_package_tcp(&mut tcp_stream) {
            tcp_sender.send(p).expect("Channel closed");
        }

        if let Ok(p) = tcp_receiver.try_recv() {
            send_package_type_tcp(p, &mut tcp_stream);
        }
    }
}