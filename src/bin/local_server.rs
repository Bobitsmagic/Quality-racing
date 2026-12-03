use std::{
    net::{SocketAddr, UdpSocket},
    thread,
};

use quality_framework::{
    gui::{vis_handle::VisHandle, visualizer::Visualizer},
    multiplayer::{
        networking::{
            self,
            local_udp_handler::{
                read_byte, read_float, read_floats, send_byte, send_bytes, send_floats,
            },
        },
        udp_client::{client_engine, client_sim, UDPInput},
    },
    quality_racing::{control_state::ControlState, simulator::Obersvation},
};

pub fn main() {
    start_server_batch();
}

pub const SERVER_COUNT: u16 = 1;
pub const BASE_PORT: u16 = 34254;

pub fn start_server_batch() {
    let mut all_threads = Vec::new();

    for i in 1..SERVER_COUNT {
        let t = thread::spawn(move || {
            start_server(BASE_PORT + i);
        });

        all_threads.push(t);
    }

    start_server(BASE_PORT + 0);
}

pub fn start_server(mut port: u16) {
    let mut adress = format!("127.0.0.1:{}", port);
    let mut res = UdpSocket::bind(&adress);

    while res.is_err() {
        println!("Failed to bind udp socket to {}", adress);

        port += 1;
        adress = format!("127.0.0.1:{}", port);
        res = UdpSocket::bind(&adress);
    }
    let socket = res.unwrap();
    println!("Started server on socket {}", adress);

    if port == BASE_PORT {
        let (vis_handle, engine_handle) = VisHandle::create_handles();

        thread::spawn(move || loop {
            let (request_type, src) = read_byte(&socket);

            match request_type {
                42 => {
                    play_game(&socket, &src);
                }
                69 => {
                    show_game(&socket, &src, &vis_handle);
                }
                _ => {
                    println!("Unknown request type: {}", request_type);
                }
            }
        });

        let mut visualizer = Visualizer::new(engine_handle);
        visualizer.run();
    } else {
        loop {
            let (request_type, src) = read_byte(&socket);

            match request_type {
                42 => {
                    play_game(&socket, &src);
                }
                69 => {
                    println!(
                        "Port {} Showing a game is only allowed on port {}",
                        port, BASE_PORT
                    );
                }
                _ => {
                    println!("Unknown request type: {}", request_type);
                }
            }
        }
    }
}

fn play_game(socket: &UdpSocket, src: &SocketAddr) {
    let receive_fn = |obs: Obersvation| {
        let mut all_floats = Vec::new();
        all_floats.push(obs.speed);

        for f in obs.rays {
            all_floats.push(f);
        }

        send_floats(socket, src, &all_floats);

        let (inp_type, _) = read_byte(socket);

        return match inp_type {
            0 => {
                let (gas, _) = read_float(socket);
                let (brake, _) = read_float(socket);
                let (steering, _) = read_float(socket);

                UDPInput::Control(ControlState::new(gas, brake, steering))
            }
            1 => UDPInput::ResetLap,
            2 => UDPInput::NextTrack,
            _ => {
                panic!("Unknown input type: {}", inp_type)
            }
        };
    };
    let send_result = |frame_result| match frame_result {
        quality_framework::quality_racing::simulator::FrameResult::Nothing => {
            send_byte(socket, src, 0)
        }
        quality_framework::quality_racing::simulator::FrameResult::Bonked => {
            send_byte(socket, src, 1)
        }
        quality_framework::quality_racing::simulator::FrameResult::CheckpointCollected => {
            send_byte(socket, src, 2)
        }
        quality_framework::quality_racing::simulator::FrameResult::LapCompletedInvalid(time) => {
            send_byte(socket, src, 3);
            send_floats(socket, src, &[time]);
        }
        quality_framework::quality_racing::simulator::FrameResult::LapCompletedValid(time) => {
            send_byte(socket, src, 4);
            send_floats(socket, src, &[time]);
        }
    };

    client_sim(receive_fn, send_result);
}

fn show_game(socket: &UdpSocket, src: &SocketAddr, vis_handle: &VisHandle) {
    let receive_fn = |obs: Obersvation| {
        let mut all_floats = Vec::new();
        all_floats.push(obs.speed);

        for f in obs.rays {
            all_floats.push(f);
        }

        send_floats(socket, src, &all_floats);

        let (inp_type, _) = read_byte(socket);

        return match inp_type {
            0 => {
                let (floats, _) = read_floats(socket);

                assert!(floats.len() == 3);
                let gas = floats[0];
                let brake = floats[1];
                let steering = floats[2];

                UDPInput::Control(ControlState::new(gas, brake, steering))
            }
            1 => UDPInput::ResetLap,
            2 => UDPInput::NextTrack,
            _ => {
                panic!("Unknown input type: {}", inp_type)
            }
        };
    };
    let send_result = |frame_result| match frame_result {
        quality_framework::quality_racing::simulator::FrameResult::Nothing => {
            send_byte(socket, src, 0)
        }
        quality_framework::quality_racing::simulator::FrameResult::Bonked => {
            send_byte(socket, src, 1)
        }
        quality_framework::quality_racing::simulator::FrameResult::CheckpointCollected => {
            send_byte(socket, src, 2)
        }
        quality_framework::quality_racing::simulator::FrameResult::LapCompletedInvalid(time) => {
            send_byte(socket, src, 3);
            send_floats(socket, src, &[time]);
        }
        quality_framework::quality_racing::simulator::FrameResult::LapCompletedValid(time) => {
            send_byte(socket, src, 4);
            send_floats(socket, src, &[time]);
        }
    };

    client_engine(vis_handle, receive_fn, send_result);
}

/*

while alive {
    receive show race [1 byte] (42 false), (69 true)
    while(true) {
        send state floats [6 * 8 bytes] one speed float and 5 rays distances

        receive input type 1 byte + optional 3 floats for control input

        update race

        send result [1 byte] + optional time float

        if result != None {
            break;
        }
    }
}

InputType {
    0: CarControl and then 3 floats: [gas, brake, steer]
    1: Reset lap
    2: NextTrack
}

Result {
    0: None
    1: Crash / reset
    2: Checkpoint crossed
    3: Finish line crossed (invalid lap) -> Aditional float (8 bytes) are send with the time in seconds
    4: Finish line crossed (valid lap) -> Aditional float (8 bytes) are send with the time in seconds
}
*/
