use std::{
    hash::{DefaultHasher, Hash, Hasher},
    thread,
};

fn hash_password(password: &str) -> u64 {
    let mut s = DefaultHasher::new();

    password.hash(&mut s);

    return s.finish();
}

fn send_async(_: String) {

    // thread::spawn(move || {
    //     let res = reqwest::blocking::get(link).expect("Error during request");

    //     println!("Response: {:?} {}", res.version(), res.status());
    //     println!("Headers: {:#?}\n", res.headers());
    // });
}

pub fn send_record(user_name: String, password: String, track_name: String, time: f64) {
    let hash = hash_password(&password);
    let link = format!("http://puktuck.com/record_send/{user_name}/{hash}/{track_name}/{time}");

    send_async(link);
}

pub fn send_user(user_name: String, password: String) {
    let hash = hash_password(&password);
    let link = format!("http://puktuck.com/user_send/{user_name}/{hash}");

    send_async(link);
}

pub fn send_track(track_name: String, hash: u64) {
    let link = format!("http://puktuck.com/track_send/{track_name}/{hash}");

    send_async(link);
}
