
use piston::{Button, Key};

use core::panic;
use std::{
    fs, net::{SocketAddr, TcpStream, UdpSocket}, str::FromStr, sync::{Arc, Mutex, mpsc::Sender}, thread, time::{Duration, Instant}
};

use crate::{
    algebra::{matrix::Matrix4, vector::Vector2},
    gui::{
        camera_settings,
        colors::{GREEN, RED, VIOLET, WHITE},
        frame_timer::FrameTimer,
        hud::{self},
        render_object::{Align, Object2D, Object3D, TextAlign},
        vis_handle::{VisHandle, WindowEvent},
        visualizer::Visualizer,
    },
    multiplayer::{
        networking::{
            self, find_udp_package, receive_package_tcp, send_package_type_tcp, send_package_udp,
            CLIENT_PORT_START, SERVER_ADDR, SERVER_PORT, UDP_TIMEOUT, ZERO_ADDR,
        },
        packages::{
            best_lap_package::BestLapPackage, client_handshake_package::ClientHandshakePackage,
            package::PackageType, player_package::PlayerPackage,
        },
        server_network_handler::ServerConnectionHandler,
    },
    quality_racing::{
        car_physics::axis_turning::AxisTurning,
        control_state::ControlState,
        simulator::{self, Simmulator},
        track::{race_track::RaceTrack, track_generation},
        user_settings::{ColorSettings, UserSettings},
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

fn client_engine(window_handle: VisHandle) {
    let user_settings = UserSettings::load("settings.txt");
    let connection = ServerConnectionHandler::new(&user_settings);
   
    let server_start_time = if let Ok(c) = connection.as_ref() {
        c.sync_request().expect("Could not sync with server")
    }
    else {
        Instant::now()
    };

    let paths = fs::read_dir("tracks/").unwrap();
    let mut all_tracks = Vec::new();
    for path in paths {
        let p = path.unwrap().path();
        all_tracks.push(p.to_str().unwrap().to_owned());
    }

    
}


fn load_track(
    track: &RaceTrack,
    vis_handle: &VisHandle,
    window_width: f64,
    window_height: f64,
) -> (
    Arc<Mutex<Object3D>>,
    Arc<Mutex<Object3D>>,
    Arc<Mutex<Object3D>>,
) {
    let mut race_line_obj = track.render_lines_3d(false, true, false);
    let mut floor_obj = track.render_floor();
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