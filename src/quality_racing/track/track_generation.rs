use crate::{
    algebra::vector::Vector2, quality_racing::track::{
        concave_hull, point_generation, polygon::Polygon, race_track::RaceTrack, tsp_greedy,
    },
};

pub const SETTING_VERSION: u64 = 0;
const NUM_POINTS: usize = 30;
const DIAMETER: Vector2 = Vector2 {
    data: [300.0, 150.0],
};
const TRACK_WDITH: f64 = 8.0;
const MAX_CUT: f64 = 200.0;

pub fn random_track(rng: &mut impl rand::RngCore) -> RaceTrack {
    let seed = rng.next_u64() & (!255) + SETTING_VERSION;

    return random_track_from_seed(seed);
}

pub fn random_track_from_seed(seed: u64) -> RaceTrack {
    let mut rng: rand::rngs::StdRng = rand::SeedableRng::seed_from_u64(seed);
    assert!(
        seed & 255 == SETTING_VERSION,
        "Old seeds cannot be used anymore"
    );

    loop {
        let mut skeleton = generate_skeleton_conc_hull(&mut rng, NUM_POINTS);

        let center = skeleton.center_of_mass();
        let [min_d, max_d] = skeleton.bounding_box();

        let scale = DIAMETER / (max_d - min_d);
        skeleton.transform(-center, scale);

        let tack_length = skeleton.path_length();

        if tack_length < 1000.0 {
            continue; // Skip this iteration if the track is too short
        }

        let mut track =
            RaceTrack::from_skeleton(skeleton, TRACK_WDITH, format!("random_{:x?}", seed));
        track.remove_intersecting_walls();
        track.remove_not_connected_checkpoints();
        track.remove_intersecting_checkpoints();

        let res = track.find_biggest_shortcut();

        if let Some((_, _, reduction)) = res {
            if reduction > MAX_CUT {
                // continue;
            }
        }

        println!("Generated seeded map: {}", seed);
        println!("Track length: {}", tack_length);
        return track;
    }
}

pub fn load_track(path: &str) -> RaceTrack {
    let skeleton = load_skeleton(path);
    let name = path.split("/").last().unwrap().split(".").next().unwrap();

    let mut track = RaceTrack::from_skeleton(skeleton, TRACK_WDITH, name.to_owned());

    track.remove_intersecting_walls();
    track.remove_not_connected_checkpoints();
    track.remove_intersecting_checkpoints();

    return track;
}

fn load_skeleton(path: &str) -> Polygon {
    let s = std::fs::read_to_string(path).expect("Unable to read file");
    let mut vertices = Vec::new();

    let mut scale = Vector2::new(1.0, 1.0);

    for line in s.lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        match parts.len() {
            3 => {
                if parts[0] != "scale" {
                    panic!("Invalid line: {}", line)
                }

                if let (Ok(x), Ok(y)) = (
                    parts[1].trim().parse::<f64>(),
                    parts[2].trim().parse::<f64>(),
                ) {
                    scale = Vector2::new(x, y);
                }

                println!("New scale: {:?}", scale);
            }
            2 => {
                if let (Ok(x), Ok(y)) = (
                    parts[0].trim().parse::<f64>(),
                    parts[1].trim().parse::<f64>(),
                ) {
                    vertices.push(Vector2::new(x, y));
                }
            }

            _ => {}
        }
    }

    let mut poly = Polygon::new(vertices);

    let center = poly.center_of_mass();

    poly.transform(-center, scale);

    println!("Hash: {:x?}", poly.get_hash());

    return poly;
}

fn generate_skeleton_conc_hull(rng: &mut impl rand::RngCore, num_points: usize) -> Polygon {
    let ps = point_generation::gen_random_points_uniform(num_points, 0.0, 1.0, 0.0, 1.0, rng);

    let mut k = 3;

    let mut ch = loop {
        // let res = concave_hull::calculate_concave_hull(&ps, k, &mut Vec::new());
        let res = Some(tsp_greedy::tsp_greedy(&ps));

        if let Some(c) = res {
            break c;
        }

        k += 1;
    };

    concave_hull::delete_close_points(&mut ch, 0.1);
    concave_hull::delete_close_points_skip(&mut ch, 0.3);

    return Polygon::new(ch);
}
