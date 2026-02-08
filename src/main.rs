use quality_framework::quality_racing::{track::track_generation, web_api};

pub fn main() {
    let track = track_generation::load_track("tracks/barcelona.txt");
    web_api::send_track(track.name.clone(), track.get_hash());

    let user_name = "Bobitsmagic";
    let password = "why-are-you-reading-my-code";
    web_api::send_user(user_name.to_owned(), password.to_owned());

    web_api::send_record(
        user_name.to_owned(),
        password.to_owned(),
        "barcelona".to_owned(),
        55.661,
    );
}
