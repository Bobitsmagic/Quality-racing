use crate::{algebra::vector::Vector2, quality_racing::{concave_hull, point_generation, polygon::Polygon, race_track::RaceTrack}};

pub fn generate_track(rng: &mut impl rand::RngCore, num_points: usize, diameter: Vector2, track_wdith: f64, max_cut: f64) -> RaceTrack {  

    loop {
        let ps = point_generation::gen_random_points_uniform(
            num_points, 
            0.0, 
            1.0, 
            0.0, 
            1.0, 
            rng
        );
    
        let mut k = 3;
            
        let mut ch = loop {
            let res = concave_hull::concave_hull(&ps, k, &mut Vec::new());
    
            if let Some(c) = res {
                break c;
            }
    
            k += 1;
        };
    
        concave_hull::delete_close_points(&mut ch, 0.01);
    
        let s = std::fs::read_to_string("skeleton.txt").expect("Unable to read file");
        let mut vertices = Vec::new();

        for line in s.lines() {
            let parts: Vec<&str> = line.split(',').collect();
            if parts.len() == 2 {
                if let (Ok(x), Ok(y)) = (parts[0].trim().parse::<f64>(), parts[1].trim().parse::<f64>()) {
                    vertices.push(Vector2::new(x, y));
                }
            }
        }

        let mut skeleton = Polygon::new(vertices);
    
        let center = skeleton.center_of_mass();
        let [min_d, max_d] = skeleton.bounding_box();
        
        let diameter = Vector2::new(300.0, 150.0);
        let scale = diameter / (max_d - min_d);
        skeleton.transform(-center, scale);

        let tack_length = skeleton.path_length();

        
        if tack_length < 1000.0 {
            // continue; // Skip this iteration if the track is too short
        }
        
        let mut track = RaceTrack::from_skeleton(skeleton, track_wdith);
        track.remove_intersecting_walls();
        track.remove_not_connected_checkpoints();
        track.remove_intersecting_checkpoints();
        
        let res = track.find_biggest_shortcut();
        
        if let Some((_, _, reduction)) = res {
            if reduction > max_cut {
                // continue; 
            }
        }
        
        println!("Track length: {}", tack_length);
        return track;
    }
}