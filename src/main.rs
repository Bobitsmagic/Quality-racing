
use std::{collections::HashSet, sync::{Arc, Mutex}};

use piston::Key;
use quality_framework::{algebra::{matrix::Matrix4, vector::{Vector2, Vector3}}, gui::{colors::{GREEN, RED, VIOLET, WHITE}, input_state::InputState, render_object::{Align, Object2D, Object3D, TextAlign}, render_state::RenderState, vis_handle::VisHandle, visualizer::Visualizer}, quality_racing::{car_physics::axis_turning::AxisTurning, control_state::ControlState, race_track::RaceTrack, simulator::{self, Simmulator}, track_generation}};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let mut rng = ChaCha8Rng::seed_from_u64(2);
        
        fn gen_new_track(rng: &mut ChaCha8Rng, vis_handle: &VisHandle, window_width: f64, window_height: f64) 
            -> (RaceTrack, Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>) {
            let track = track_generation::generate_track(rng, 30, Vector2::new(200.0, 200.0), 8.0, 200.0);
            let mut race_line_obj = track.render_lines_3d(false, true, false);
            let mut floor_obj = track.render_floor();
            let mut minimap_obj = track.render_lines_3d(false, true, true);

            let world_matrix = Matrix4::plane_to_world();

            race_line_obj.model_matrix = world_matrix.to_opengl_matrix();
            floor_obj.model_matrix = world_matrix.to_opengl_matrix(); 

            minimap_obj.model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(window_width - 130.0, window_height - 130.0, 0.0)).to_opengl_matrix();
            minimap_obj.draw_2d = true;

            let race_line_ptr = vis_handle.send_object(race_line_obj);
            let floor_ptr = vis_handle.send_object(floor_obj);
            let minimap_ptr = vis_handle.send_object(minimap_obj);

            return (track, race_line_ptr, floor_ptr, minimap_ptr);
        }

        let (track, mut line_ptr, mut floor_ptr, mut minimap_ptr) = gen_new_track(&mut rng, &vis_handle, 1600.0, 1000.0);
        
        let mut sim: Simmulator<AxisTurning> = simulator::Simmulator::new(track);
        
        let car_ptr = vis_handle.send_object(sim.car.render_3d(VIOLET));
        let ghost_ptr = vis_handle.send_object(sim.car.render_3d(WHITE));
        let minimap_car_obj = vis_handle.send_object(sim.car.render_minimap_circle());

        let mut input_state = InputState::default();
        let mut prev_state = InputState::default();

        fn key_first_press(keys: &HashSet<piston::Key>, prev_keys: &HashSet<piston::Key>, key: piston::Key) -> bool {
            keys.contains(&key) && !prev_keys.contains(&key)
        }

        fn key_pressed(keys: &HashSet<piston::Key>, key: piston::Key) -> bool {
            keys.contains(&key)
        }

        let mut map_id = 0;

        loop {
            let ws = vis_handle.get_window_state();
            let window_width = ws.width as f64;
            let window_height = ws.height as f64;

            while let Some(s) = vis_handle.try_recive_input_state() {
                input_state = s;
            }

            let keys = &input_state.keys;
            let prev_keys = prev_state.keys.clone();

            if key_first_press(&keys, &prev_keys, piston::Key::Delete) {
                sim.restart_lap();
                println!("Lap restarted");
            }

            if key_first_press(&keys, &prev_keys, piston::Key::Backspace) {
                map_id += 1;

                line_ptr.lock().unwrap().delete();
                floor_ptr.lock().unwrap().delete();
                minimap_ptr.lock().unwrap().delete();

                let (new_track, new_line_ptr, new_floor_ptr, new_minimap_ptr) 
                    = gen_new_track(&mut rng, &vis_handle, window_width, window_height);

                line_ptr = new_line_ptr;
                floor_ptr = new_floor_ptr;
                minimap_ptr = new_minimap_ptr;

                sim = simulator::Simmulator::new(new_track);
            }

            let mut control_state = ControlState {
                gas: if key_pressed(&keys, Key::W) { 1.0 } else { 0.0 },
                brake: if key_pressed(&keys, Key::S) || key_pressed(&keys, Key::Space) { 1.0 } else { 0.0 },
                steering: if key_pressed(&keys, Key::D) { -1.0 } else { 0.0 } 
                    + if key_pressed(&keys, Key::A) { 1.0 } else { 0.0 },
            };

            control_state.gas += input_state.gamepad.right_stick;
            control_state.brake += input_state.gamepad.left_trigger;
            control_state.steering -= input_state.gamepad.left_stick[0];

            control_state.clamp();

            sim.update(1.0 / 1000.0, &control_state);

            car_ptr.lock().unwrap().model_matrix = sim.car.get_model_matrix();

            if let Some(ghost) = sim.get_ghost_car() {
                ghost_ptr.lock().unwrap().model_matrix = ghost.get_model_matrix();
            }

            let (cx, cy) = (sim.car.position.x(), sim.car.position.y());
            // let (cx, cy) = (0.0, 0.0);
            minimap_car_obj.lock().unwrap().model_matrix = (
                Matrix4::pixel_to_screen_space(window_width, window_height) 
                * Matrix4::translation(window_width - 130.0, window_height - 130.0, 0.0) 
                * Matrix4::translation(cx, cy, 0.0)
            ).to_opengl_matrix();

            minimap_ptr.lock().unwrap().model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(window_width - 130.0, window_height - 130.0, 0.0)).to_opengl_matrix();

            let mut render_state = RenderState::new();

            render_state.render_3d = true;
            let look_at = sim.car.position + Vector2::from_angle(sim.car.roation) * 10.0;
            let pos = sim.car.position - Vector2::from_angle(sim.car.roation) * 2.5;
            
            render_state.camera_pos = Vector3::new(-pos.x(), 1.0, pos.y());
            
            render_state.camera_target = Vector3::new(-look_at.x(), 0.1, look_at.y());
                
                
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

            render_state.objects_2d.push(Object2D::Text {
                text: format!("Delta: {:.0} km/h", sim.last_speed_delta * 3.6),
                pos: Vector2::new(window_width - 10.0, 70.0),
                color: if sim.last_speed_delta > 0.0 { GREEN } else { RED },
                font_size: 30,
                text_align: TextAlign { vertical: Align::Min, horizontal: Align::Max },
            });

            render_state.render_2d = true;           

            vis_handle.send_render_state(render_state);     

            std::thread::sleep(std::time::Duration::from_millis(1)); // Simulate 60 FPS

            prev_state = input_state.clone();
        }
    });
    
    visualizer.run();
}