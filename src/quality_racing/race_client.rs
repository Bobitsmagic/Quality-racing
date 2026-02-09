use std::net::{TcpStream, UdpSocket};

use crate::{gui::vis_handle::VisHandle, quality_racing::user_settings::UserSettings};

pub fn start_game_play_loop() {
    let user_setting = UserSettings::load("settings.txt");
}
