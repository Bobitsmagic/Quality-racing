use std::{
    net::{SocketAddr, UdpSocket},
    str::FromStr,
};

use quality_framework::multiplayer::networking::local_udp_handler::{
    read_byte, read_float, read_floats, send_byte, send_floats,
};

pub fn main() {
    let mut port = 12345;
    let mut adress = format!("0.0.0.0:{}", port);
    let mut res = UdpSocket::bind(&adress);

    while res.is_err() {
        println!("Failed to bind udp socket to {}", adress);

        port += 1;
        adress = format!("0.0.0.0:{}", port);
        res = UdpSocket::bind(&adress);
    }

    let socket = res.unwrap();

    let server_adress_str = format!("127.0.0.1:{}", 34254);
    let server_adress = SocketAddr::from_str(&server_adress_str).unwrap();

    loop {
        send_byte(&socket, &server_adress, 69); //Show race

        let mut last_lap_bonk = false;
        loop {
            let (observation, _) = read_floats(&socket);

            if last_lap_bonk {
                send_byte(&socket, &server_adress, 1);
                last_lap_bonk = false;
                continue;
            } else {
                send_byte(&socket, &server_adress, 0);
            }

            send_floats(&socket, &server_adress, &[1.0, 0.0, 0.0]); //send press forward

            let (frame_res, _) = read_byte(&socket);

            match frame_res {
                0 => {}
                1 => {
                    //Penalty for crashing
                    last_lap_bonk = true;
                }
                2 => {
                    //Reward for crossing checkpoint
                }
                3 => {
                    //Finish lines crossed invalid
                    //Read lap time as float ...
                    let (lap_time, _) = read_float(&socket);
                    println!("Ivalid lap time: {}", lap_time);
                    break;
                }
                4 => {
                    //Finish lines crossed valid
                    //Read lap time as float ...
                    let (lap_time, _) = read_float(&socket);

                    println!("Lap time: {}", lap_time);
                    break;
                }
                _ => panic!("Invalid frame result byte"),
            }
        }
    }
}
