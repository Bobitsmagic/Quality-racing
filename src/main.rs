
use std::{collections::HashSet, sync::{Arc, Mutex}};

use graphics::line;
use piston::Button;
use quality_framework::{algebra::{vector2::Vector2, vector3::Vector3}, gui::{colors::{BLUE, GREEN, RED, WHITE, YELLOW}, render_object::{self, Align, Object2D, Object3D, TextAlign}, render_state::{self, RenderState}, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{car::{self, Car}, concave_hull::{self, delete_close_points, fix_self_intersection_points, k_nearest_neighbors}, input_state::InputState, point_generation, polygon::Polygon, polygon_bezier, race_track::RaceTrack, simulator}};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let window_width = visualizer::WINDOW_WIDTH as f64;
        let window_height = visualizer::WINDOW_HEIGHT as f64;
        let mut rng = ChaCha8Rng::seed_from_u64(2);
        
        let margin = 50.0;
        let ps = point_generation::gen_random_points_uniform(
            100, 
            margin, 
            window_width - margin, 
            margin, 
            window_height - margin, 
            &mut rng
        );
        
        let mut ch = Vec::new();
        
        let mut k = 3;
        loop {
            let res = concave_hull::concave_hull(&ps, k, &mut Vec::new());

            if let Some(c) = res {
                ch = c;
                break;
            }

            k += 1;
        }

        delete_close_points(&mut ch, 20.0);

        let mut track_render = Vec::new();

        let skeleton = Polygon::new(ch);
        let mut track = RaceTrack::from_skeleton(skeleton);
        let rem_walls = track.remove_intersecting_walls();
        let rem_con = track.remove_not_connected_checkpoints();
        let rem_intersecting = track.remove_intersecting_checkpoints(); //There are usually no intersecting checkpoints

        let res = track.find_biggest_shortcut();

        if let Some((p1, p2, reduction)) = res {
            track_render.push(Object2D::Line { start: p1, end: p2, color: YELLOW });
            println!("Found shortcut with reduction of {} pixels", reduction);
        }             
        println!("Removed {} not connected checkpoints", rem_con);
        println!("Removed {} intersecting checkpoints", rem_intersecting);

        let objs = track.render_2d();

        for obj in objs {
            track_render.push(obj);
        }

        for p in rem_walls {
            track_render.push(Object2D::Circle { pos: p, radius: 2.0, color: WHITE });
        }

        let line_obj = Arc::new(Mutex::new(track.render_lines_3d(false)));
        let floor_obj = Arc::new(Mutex::new(track.render_floor()));

        let scale = 0.01;
        let m4 = [
            [scale, 0.0, 0.0, 0.0],
            [0.0, 0.0, scale, 0.0],
            [0.0, scale, 0.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ];
        line_obj.lock().unwrap().model_matrix = m4;
        floor_obj.lock().unwrap().model_matrix = m4;

        vis_handle.send_object(line_obj);
        vis_handle.send_object(floor_obj);


        let mut sim = simulator::State::new(track);

        let car_obj = Arc::new(Mutex::new(sim.car.render_3d()));

        vis_handle.send_object(car_obj.clone());

        let mut keys = HashSet::new();
        loop {
            while let Some(s) = vis_handle.try_recive_input_state() {
                keys = s;
            }

            if keys.contains(&Button::Keyboard(piston::Key::Delete)) {
                sim.restart_lap();
                println!("Lap restarted");
            }

            let input_state = InputState {
                gas: if keys.contains(&Button::Keyboard(piston::Key::W)) { 1.0 } else { 0.0 },
                brake: if keys.contains(&Button::Keyboard(piston::Key::S)) { 1.0 } else { 0.0 },
                steering: if keys.contains(&Button::Keyboard(piston::Key::D)) { 1.0 } else { 0.0 } + if keys.contains(&Button::Keyboard(piston::Key::A)) { -1.0 } else { 0.0 },
            };


            sim.update(1.0 / 60.0, &input_state);

            car_obj.lock().unwrap().model_matrix = sim.car.get_model_matrix();

            let mut render_state = RenderState::new();

            render_state.render_3d = true;
            let look_at = sim.car.position - Vector2::from_angle(sim.car.roation) * 100.0;
            let pos = sim.car.position - Vector2::from_angle(sim.car.roation) * car::LENGTH;
            
            render_state.camera_pos = Vector3::new(pos.x * scale as f64, 0.1, pos.y * scale as f64);
            
            render_state.camera_target = Vector3::new(look_at.x * scale as f64, 0.07
                , look_at.y * scale as f64);
                
                
            render_state.objects_2d.push(Object2D::Text {
                text: format!("Time: {:.3} seconds", sim.time),
                pos: Vector2::new(10.0, window_height - 20.0),
                color: WHITE,
                font_size: 20,
                text_align: TextAlign { vertical: Align::Min, horizontal: Align::Min },
            });

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Delta: {:.3}", sim.last_delta),
                pos: Vector2::new(10.0, window_height - 50.0),
                color: if sim.last_delta < 0.0 { GREEN } else { RED },
                font_size: 20,
                text_align: TextAlign { vertical: Align::Min, horizontal: Align::Min },
            });


            render_state.render_2d = true;
                
            // render_state.objects_3d.push(Object3D::gen_cube());

            vis_handle.send_render_state(render_state);     

            std::thread::sleep(std::time::Duration::from_millis(16)); // Simulate 60 FPS
            // vis_handle.recive_click();
        }
    });
    
    visualizer.run();
}