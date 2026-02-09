use std::{default, fs};

use rkyv::{Archive, Deserialize, Serialize};

use crate::gui::colors::RenderColor;

pub type RgbColor = [u8; 3];

fn color_from_string(s: &str) -> RgbColor {
    let new = s.trim().replace("[", "").replace("]", "");

    let split = new.split(" ").collect::<Vec<_>>();

    assert!(split.len() == 3);

    return [
        split[0].parse().unwrap(),
        split[1].parse().unwrap(),
        split[2].parse().unwrap(),
    ];
}

pub fn convert(color: &RgbColor) -> RenderColor {
    [
        color[0] as f32 / 255.0,
        color[1] as f32 / 255.0,
        color[2] as f32 / 255.0,
        1.0,
    ]
}

#[derive(Debug, Archive, Deserialize, Serialize, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct UserSettings {
    pub username: String,
    pub password: String,
    pub car_color: ColorSettings,
}

#[derive(Debug, Archive, Deserialize, Serialize, PartialEq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct ColorSettings {
    pub main_color: RenderColor,
    pub bumper_color: RenderColor,
    pub spoiler_color: RenderColor,
    pub rim_color: RenderColor,
}

impl ColorSettings {
    pub fn from_color(main_color: RenderColor) -> ColorSettings {
        ColorSettings {
            main_color,
            ..Default::default()
        }
    }
}

impl default::Default for ColorSettings {
    fn default() -> Self {
        ColorSettings {
            main_color: [0.2, 0.0, 0.7, 1.0],
            bumper_color: [0.1, 0.0, 0.3, 1.0],
            spoiler_color: [0.1, 0.5, 0.0, 1.0],
            rim_color: [0.7, 0.7, 0.7, 1.0],
        }
    }
}

pub const GHOST_COLOR: ColorSettings = ColorSettings {
    main_color: [0.9, 0.9, 0.9, 1.0],
    bumper_color: [0.1, 0.0, 0.3, 1.0],
    spoiler_color: [0.1, 0.5, 0.7, 1.0],
    rim_color: [0.7, 0.7, 0.7, 1.0],
};

impl default::Default for UserSettings {
    fn default() -> Self {
        UserSettings {
            username: "bob".to_owned(),
            password: "1234".to_owned(),

            car_color: ColorSettings::default(),
        }
    }
}

impl UserSettings {
    pub fn load(path: &str) -> UserSettings {
        let mut data = UserSettings::default();

        let file =
            fs::read_to_string(path).expect(&format!("Could not find user settings at {:#}", path));

        for line in file.lines() {
            let split = line.split(":").collect::<Vec<_>>();

            if split.len() != 2 {
                println!("Could not parse line: ({})", line);
                break;
            }

            let key = split[0];
            let value = split[1].trim();

            match key {
                "username" => {
                    const VALID_CHARS: [char; 63] = [
                        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
                        'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D',
                        'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
                        'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4', '5', '6', '7',
                        '8', '9', '_',
                    ];

                    if value.len() >= 16 || value.chars().any(|c| !VALID_CHARS.contains(&c)) {
                        println!(
                            "Invalid username (max 16 chars and only letters, numbers and space"
                        );
                    } else {
                        data.username = value.to_owned();
                    }
                }

                "password" => {
                    if value.len() <= 8 {
                        println!("Password needs at least 8 characters")
                    } else {
                        data.password = value.to_owned();
                    }
                }

                "main_color" => data.car_color.main_color = convert(&color_from_string(value)),
                "bumper_color" => data.car_color.bumper_color = convert(&color_from_string(value)),
                "rim_color" => data.car_color.rim_color = convert(&color_from_string(value)),
                "spoiler_color" => {
                    data.car_color.spoiler_color = convert(&color_from_string(value))
                }

                _ => {
                    println!("Unknown argument key {}", key)
                }
            }
        }

        return data;
    }
}
