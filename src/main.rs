
use std::{collections::HashSet, sync::{Arc, Mutex}};

use piston::Button;
use quality_framework::{algebra::{matrix::Matrix4, vector::{Vector2, Vector3}}, gui::{colors::{GREEN, RED, WHITE}, render_object::{Align, Object2D, TextAlign}, render_state::RenderState, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{car::{self}, car_physics::axis_turning::AxisTurning, input_state::InputState, simulator::{self, Simmulator}, track_generation}};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let mut rng = ChaCha8Rng::seed_from_u64(2);
        
        let track = track_generation::generate_track(&mut rng, 100, Vector2::new(200.0, 200.0), 5.0, 200.0);        

        let mut line_obj = Arc::new(Mutex::new(track.render_lines_3d(false)));
        let mut floor_obj = Arc::new(Mutex::new(track.render_floor()));

        let m4 = Matrix4::permutation(&[0, 2, 1, 3]).to_vecmath();
        line_obj.lock().unwrap().model_matrix = m4;
        floor_obj.lock().unwrap().model_matrix = m4;

        vis_handle.send_object(line_obj.clone());
        vis_handle.send_object(floor_obj.clone());


        let mut sim: Simmulator<AxisTurning> = simulator::Simmulator::new(track);

        let car_obj = Arc::new(Mutex::new(sim.car.render_3d()));

        vis_handle.send_object(car_obj.clone());

        let mut keys = HashSet::new();
        let mut prev_keys = HashSet::new();

        fn key_first_press(keys: &HashSet<Button>, prev_keys: &HashSet<Button>, key: piston::Key) -> bool {
            keys.contains(&Button::Keyboard(key)) && !prev_keys.contains(&Button::Keyboard(key))
        }

        let mut map_id = 0;

        loop {
            let ws = vis_handle.get_window_state();
            let window_width = ws.width as f64;
            let window_height = ws.height as f64;

            while let Some(s) = vis_handle.try_recive_input_state() {
                keys = s;
            }

            if key_first_press(&keys, &prev_keys, piston::Key::Delete) {
                sim.restart_lap();
                println!("Lap restarted");
            }

            if key_first_press(&keys, &prev_keys, piston::Key::Backspace) {
                map_id += 1;

                line_obj.lock().unwrap().is_dead = true;
                floor_obj.lock().unwrap().is_dead = true;

                let track = track_generation::generate_track(&mut rng, 100, Vector2::new(200.0, 200.0), 5.0, 200.0);        

                line_obj = Arc::new(Mutex::new(track.render_lines_3d(false)));
                floor_obj = Arc::new(Mutex::new(track.render_floor()));

                let m4 = Matrix4::permutation(&[0, 2, 1, 3]).to_vecmath();
                line_obj.lock().unwrap().model_matrix = m4;
                floor_obj.lock().unwrap().model_matrix = m4;

                vis_handle.send_object(line_obj.clone());
                vis_handle.send_object(floor_obj.clone());

                sim = simulator::Simmulator::new(track);
            }

            let input_state = InputState {
                gas: if keys.contains(&Button::Keyboard(piston::Key::W)) { 1.0 } else { 0.0 },
                brake: if keys.contains(&Button::Keyboard(piston::Key::S)) || keys.contains(&Button::Keyboard(piston::Key::Space)) { 1.0 } else { 0.0 },
                steering: if keys.contains(&Button::Keyboard(piston::Key::D)) { 1.0 } else { 0.0 } + if keys.contains(&Button::Keyboard(piston::Key::A)) { -1.0 } else { 0.0 },
            };

            sim.update(1.0 / 60.0, &input_state);

            car_obj.lock().unwrap().model_matrix = sim.car.get_model_matrix();

            let mut render_state = RenderState::new();

            render_state.render_3d = true;
            let look_at = sim.car.position - Vector2::from_angle(sim.car.roation) * 10.0;
            let pos = sim.car.position - Vector2::from_angle(sim.car.roation) * car::LENGTH * 1.5;
            
            render_state.camera_pos = Vector3::new(pos.x(), 1.0, pos.y());
            
            render_state.camera_target = Vector3::new(look_at.x(), 0.1, look_at.y());
                
                
            render_state.objects_2d.push(Object2D::Text {
                text: format!("Best: {:.3}", sim.best_lap_time),
                pos: Vector2::new(10.0, window_height - 10.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
            });

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Time: {:.3}", sim.time),
                pos: Vector2::new(10.0, window_height - 70.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
            });

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Delta: {:.3}", sim.last_delta),
                pos: Vector2::new(10.0, window_height - 130.0),
                color: if sim.last_delta < 0.0 { GREEN } else { RED },
                font_size: 40,
                text_align: TextAlign { vertical: Align::Max, horizontal: Align::Min },
            });

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Map number: {}", map_id),
                pos: Vector2::new(window_width / 2.0 , window_height - 10.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign { vertical: Align::Max, horizontal: Align::Center },
            });

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Speed: {:.0} km/h", sim.car.velocity.length() * 3.6),
                pos: Vector2::new(window_width - 10.0, 10.0),
                color: WHITE,
                font_size: 30,
                text_align: TextAlign { vertical: Align::Min, horizontal: Align::Max },
            });

            render_state.render_2d = true;
                
            // render_state.objects_3d.push(Object3D::gen_cube());

            vis_handle.send_render_state(render_state);     

            std::thread::sleep(std::time::Duration::from_millis(16)); // Simulate 60 FPS
            // vis_handle.recive_click();

            prev_keys = keys.clone();
        }
    });
    
    visualizer.run();
}