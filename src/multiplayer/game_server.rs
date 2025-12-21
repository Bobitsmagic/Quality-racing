use crate::multiplayer::networking;
use crate::multiplayer::networking::SERVER_PORT;
use crate::multiplayer::networking::UDP_TIMEOUT;
use crate::multiplayer::networking::ZERO_ADDR;
use crate::multiplayer::packages::game_setting_package::GameSettingPackage;
use crate::multiplayer::packages::package::PackageType;
use crate::multiplayer::packages::server_handshake_package::ServerHandshakePackage;

use std::{net::{SocketAddr, TcpListener, TcpStream, UdpSocket}, time::Duration};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const PLAYER_COUNT: u32 = 2;

struct Player {
    tcp_stream: TcpStream,
    udp_adress: SocketAddr,
    name: String,
}

pub fn start_server() {
    let mut rng = ChaCha8Rng::from_seed([4; 32]);
    
    let udp_socket = UdpSocket::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT)).expect("Failed to bind udp socket");
    udp_socket.set_read_timeout(Some(UDP_TIMEOUT)).unwrap();

    let mut tcp_listener = TcpListener::bind(format!("{}:{}", ZERO_ADDR, SERVER_PORT)).expect("Failed to bind tcp listener");

    println!("Started server on seed {:?}", rng.get_seed());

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

    // play_game(player_list, &udp_socket, &mut rng);
}

// fn play_game(mut player_list: Vec<Player>, server_udp_socket: &UdpSocket, rng: &mut ChaCha8Rng) {
//     let mut field = Field::new();   

//     let player_count = player_list.len();
    
//     let mut green_goals = 0;
//     let mut violet_goals = 0;
    
//     let mut latest_input_frame_dif = vec![0; player_count];
//     let mut player_actions = vec![PlayerInput::new(); player_count];
    
//     field.set_start_position(PLAYER_COUNT,VIOLET_PLAYER_COUNT);

//     let mut last_collider = usize::MAX;

//     let soundboard = Soundboard::new();
    
//     let player_udp_adresses = player_list.iter().map(|p| p.udp_adress).collect::<Vec<SocketAddr>>();

//     let start_time = std::time::Instant::now();

//     const REPLAY_FRAMES: usize = 60 * 3;
//     let mut last_frames = VecDeque::new();
//     let mut frame_timer: FrameTimer = FrameTimer::new(60.0);
//     loop { 
//         if field.frame_count == 0 {
//             thread::sleep(std::time::Duration::from_millis(100));  
//         } 

//         let start = std::time::Instant::now();

//         let game_state_package = GameStatePackage {
//             frame_difference: latest_input_frame_dif.clone(),
//             field: field.clone(),
//         };

//         networking::broad_cast_udp(game_state_package, server_udp_socket, &player_udp_adresses);
        
//         let packets = 
//             networking::collect_udp_packages(server_udp_socket, Duration::from_millis(10));
        
//         let mut inputs = Vec::new();

//         for (package, _) in packets {
//             match package {
//                 PackageType::Input(input_package) => {
//                     inputs.push((input_package.player_id, input_package.frame, input_package.player_input));
//                 },
//                 _ => (),
//             }
//         }

//         //sort ascending frames
//         inputs.sort_by(|a, b| a.1.cmp(&b.1));

//         for (player_index, _, action) in &inputs {
//             player_actions[*player_index as usize] = *action;
//             latest_input_frame_dif[*player_index as usize] = field.frame_count as i32 - inputs[0].1 as i32;
//         }

//         if field.frame_count % (60 * 5) == 0 {
//             if *latest_input_frame_dif.iter().max_by(|x, y| (**x).cmp(*y)).unwrap() as f32 / 60.0 > 0.1 {
//                 println!("Ping seconds: {:?}", latest_input_frame_dif.iter().map(|x| format!("{:0.3}", *x as f64 / 60.0)).collect::<Vec<String>>());
//             }
//         }

//         let (res, collisions) = field.step_physics(&player_actions);

//         if last_frames.len() == REPLAY_FRAMES {
//             last_frames.pop_front();
//         }
        
//         last_frames.push_back(field.clone());

//         for c in collisions {
//             match c {
//                 CollisionType::Circle(c1, c2, _) => {
//                     let circle1 = field.all_circles()[c1].clone();
//                     let circle2 = field.all_circles()[c2].clone();

//                     if matches!(circle1.circle_type, CircleType::Puk) {
//                         last_collider = c2;
//                     } 

//                     if matches!(circle2.circle_type, CircleType::Puk) {
//                         last_collider = c1;
//                     }

//                     soundboard.play_sound(0, 1.0);
//                 },

//                 _ => (),
//             }
//         }

//         if res != GameResult::None {
//             //usize max if last collider puk?
//             let player_id = last_collider - 1;
//             println!("Goal by player {} ({}) speed: {:0.2} u/s", player_id, player_list[player_id].name,  field.puk_velo().length());
            
//             let goal_info_package = GoalInfoPackage {
//                 green_goal: GameResult::GoalGreen == res,
//                 player_id: player_id as u8,
//                 player_name: player_list[player_id].name.clone(),
//                 speed: field.puk_velo().length(),
//             };
            
//             for i in 0..player_count {
//                 networking::send_package_tcp(goal_info_package.clone(), &mut player_list[i].tcp_stream);
//             }
            
//             match res {
//                 GameResult::GoalGreen => green_goals += 1,
//                 GameResult::GoalViolet => violet_goals += 1,
//                 _ => (),
//             }

//             //Goal explosion
//             let goal_pos = field.puk_center();
//             field.telport_puk(Vec2::new(1000.0, 0.0));

//             for i in 0..(60 * 2) {
//                 for i in 0..player_count {
//                     let player = field.get_player(i as u8);
//                     let direction = (player.center - goal_pos).normalized();

//                     field.push_circle(i + 1, direction);
//                 }

//                 field.update();

//                 let game_state_package = GameStatePackage {
//                     frame_difference: latest_input_frame_dif.clone(),
//                     field: field.clone(),
//                 };
        
//                 networking::broad_cast_udp(game_state_package, server_udp_socket, &player_udp_adresses);

//                 frame_timer.wait();
//             }

//             let mut frame_count = field.frame_count;
//             //Replay
//             for frame in last_frames.iter() {
//                 let mut field = frame.clone();
//                 field.frame_count = frame_count;
//                 frame_count += 1;
//                 let game_state_package = GameStatePackage {
//                     frame_difference: latest_input_frame_dif.clone(),
//                     field
//                 };
        
//                 networking::broad_cast_udp(game_state_package, server_udp_socket, &player_udp_adresses);

//                 frame_timer.wait();
//             }

//             last_frames.clear();

//             field.set_start_position(PLAYER_COUNT,VIOLET_PLAYER_COUNT);

//             field.frame_count = frame_count + 1;

//             //Kickoff

//             // field.roll_in_puk_random(rng);
//             field.roll_in_puk(10.882450331125849);

//             while !field.is_still() {
//                 field.update();
    
//                 let game_state_package = GameStatePackage {
//                     frame_difference: latest_input_frame_dif.clone(),
//                     field: field.clone(),
//                 };
        
//                 networking::broad_cast_udp(game_state_package, server_udp_socket, &player_udp_adresses);
    
//                 frame_timer.wait();
//             }
//         }

//         frame_timer.wait();
//     }
// }