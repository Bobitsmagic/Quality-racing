
use std::sync::{Arc, Mutex};

use piston::{Button, Key, MouseButton};
use quality_framework::{algebra::{matrix::Matrix4, vector::{Vector2, Vector3}}, gui::{colors::{GREEN, RED, VIOLET, WHITE}, render_object::{self, Align, Object2D, Object3D, TextAlign}, vis_handle::{VisHandle, WindowEvent}, visualizer::Visualizer}, quality_racing::{car_physics::axis_turning::AxisTurning, control_state::ControlState, polygon::Polygon, race_track::RaceTrack, simulator::{self, Simmulator}, track_generation}};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        random_maps(vis_handle);   
        // edit_track(vis_handle); 
    });
    
    visualizer.run();
}

pub fn edit_track(vis_handle: VisHandle) {
    let mut skeleton = Polygon::regular(3, 200.0, Vector2::new(0.0, 0.0));

    skeleton.transform(Vector2::new(200.0, 200.0), Vector2::new(1.0, 1.0));

    let window_width = 800.0;
    let window_height = 600.0;

    fn create_map(vis_handle: &VisHandle, skeleton: Polygon, window_width: f64, window_height: f64) -> [Arc<Mutex<Object3D>>; 2] {
        let track = RaceTrack::from_skeleton(skeleton.clone(), 8.0);
        let mut map_obj = track.render_lines_3d(false, true, true);
        map_obj.model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(0.0, 0.0, 0.0)).to_opengl_matrix();
        map_obj.draw_2d = true;

        let map_ptr = vis_handle.send_object(map_obj);
        
        let mut vertex_data = Vec::new();
        let mut index_data = Vec::new();

        skeleton.add_line_data(VIOLET, &mut vertex_data, &mut index_data);

        for v in skeleton.vertices.iter() {
            let circle_poly = Polygon::regular(20, 5.0, *v);

            circle_poly.add_line_data(VIOLET, &mut vertex_data, &mut index_data);
        }


        let mut sk_obj = Object3D::new(vertex_data, index_data, gfx::Primitive::LineList);
        sk_obj.model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(0.0, 0.0, 0.0)).to_opengl_matrix();
        sk_obj.draw_2d = true;


        let sk_ptr = vis_handle.send_object(sk_obj);

        return [map_ptr, sk_ptr];
    }

    let [mut map_ptr, mut sk_ptr] = create_map(&vis_handle, skeleton.clone(), window_width, window_height);

    vis_handle.render_state.lock().unwrap().render_3d = true;

    let mut selected_index = usize::MAX;

    loop {  
        if let Some(e) = vis_handle.recive_window_event() {
            match e {
                WindowEvent::Press(Button::Keyboard(Key::Escape)) => {
                    break;
                }

                WindowEvent::Press(Button::Mouse(MouseButton::Left)) => {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], 600.0 - mp[1]);

                    selected_index = usize::MAX;
                    for (i, &v) in skeleton.vertices.iter().enumerate() {
                        if (v - mv).length() < 5.0 {
                            selected_index = i;
                        }
                    }
                }

                WindowEvent::Release(Button::Mouse(MouseButton::Left)) => {
                    selected_index = usize::MAX;
                }

                WindowEvent::MouseMove(x, y) => {
                    let mv = Vector2::new(x, 600.0 - y);

                    if selected_index != usize::MAX {
                        skeleton.vertices[selected_index] = mv;        

                        map_ptr.lock().unwrap().delete();
                        sk_ptr.lock().unwrap().delete();

                        [map_ptr, sk_ptr] = create_map(&vis_handle, skeleton.clone(), window_width, window_height);
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::N)) => {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], 600.0 - mp[1]);

                    let mut best_index = usize::MAX;
                    let mut best_distance = f64::MAX;

                    for i in 0..skeleton.len() {
                        let v1 = skeleton[i];
                        let v2 = skeleton[i + 1];

                        let dist = (mv - v1).length() + (mv - v2).length();

                        if dist < best_distance {
                            best_index = i;
                            best_distance = dist;
                        }
                    }

                    if best_index != usize::MAX {
                        skeleton.vertices.insert(best_index + 1, mv);
                        map_ptr.lock().unwrap().delete();
                        sk_ptr.lock().unwrap().delete();

                        [map_ptr, sk_ptr] = create_map(&vis_handle, skeleton.clone(), window_width, window_height);
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::S)) => {
                    let mut s = "".to_string();

                    for v in skeleton.vertices.iter() {
                        s += &format!("{}, {}\n", v.x(), v.y());
                    }

                    std::fs::write("skeleton.txt", s).expect("Unable to write file");
                }

                WindowEvent::Press(Button::Keyboard(Key::L)) => {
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

                    if !vertices.is_empty() {
                        skeleton.vertices = vertices;
                        map_ptr.lock().unwrap().delete();
                        sk_ptr.lock().unwrap().delete();

                        [map_ptr, sk_ptr] = create_map(&vis_handle, skeleton.clone(), window_width, window_height);
                    }
                }                

                _ => {}
            }
        }
    }
}

pub fn random_maps(vis_handle: VisHandle) {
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
    
    // let car_ptr = vis_handle.send_object(sim.car.render_3d(VIOLET));
    // let ghost_ptr = vis_handle.send_object(sim.car.render_3d(WHITE));
    
    vis_handle.render_state.lock().unwrap().objects_3d.push(sim.car.render_3d(VIOLET));
    vis_handle.render_state.lock().unwrap().objects_3d.push(sim.car.render_3d(WHITE));

    let minimap_car_obj = vis_handle.send_object(sim.car.render_minimap_circle());

    // let racer = Object3D::load_obj_file("src/assets/meshes/car.obj");
    // vis_handle.send_object(racer);

    let mut map_id = 0;

    loop {
        let ws = vis_handle.get_window_state();
        let window_width = ws.width as f64;
        let window_height = ws.height as f64;

        while let Some(e) = vis_handle.recive_window_event() {
            match e {
                WindowEvent::Press(Button::Keyboard(Key::Delete)) => {
                    sim.restart_lap();
                    println!("Lap restarted");
                }

                WindowEvent::Press(Button::Keyboard(Key::Backspace)) => {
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

                _ => {}
            }
        }

        let input_state = vis_handle.input_state.lock().unwrap();
        

        let mut control_state = ControlState {
            gas: if input_state.key_pressed(Key::W) { 1.0 } else { 0.0 },
            brake: if input_state.key_pressed(Key::S) || input_state.key_pressed(Key::Space) { 1.0 } else { 0.0 },
            steering: if input_state.key_pressed(Key::D) { -1.0 } else { 0.0 } 
                + if input_state.key_pressed(Key::A) { 1.0 } else { 0.0 },
        };

        control_state.gas += input_state.gamepad.right_stick;
        control_state.brake += input_state.gamepad.left_trigger;
        control_state.steering -= input_state.gamepad.left_stick[0];
        
        drop(input_state);

        control_state.clamp();

        sim.update(1.0 / 1000.0, &control_state);
        
        let mut render_state = vis_handle.render_state.lock().unwrap();
        // let mut render_state = vis_handle.render_state.lock().unwrap();

        render_state.objects_3d[0].model_matrix = sim.car.get_model_matrix();
        // car_ptr.lock().unwrap().model_matrix = sim.car.get_model_matrix();

        if let Some(ghost) = sim.get_ghost_car() {
            render_state.objects_3d[1].model_matrix = ghost.get_model_matrix();
        }

        let (cx, cy) = (sim.car.position.x(), sim.car.position.y());
        // let (cx, cy) = (0.0, 0.0);
        minimap_car_obj.lock().unwrap().model_matrix = (
            Matrix4::pixel_to_screen_space(window_width, window_height) 
            * Matrix4::translation(window_width - 170.0, window_height - 130.0, 0.0) 
            * Matrix4::translation(cx, cy, 0.0)
        ).to_opengl_matrix();

        minimap_ptr.lock().unwrap().model_matrix = (Matrix4::pixel_to_screen_space(window_width, window_height) * Matrix4::translation(window_width - 170.0, window_height - 130.0, 0.0)).to_opengl_matrix();

        //Lock render state for frame relevant updates

        render_state.render_3d = true;
        let look_at = sim.car.position + Vector2::from_angle(sim.car.rotation) * 10.0;
        let pos = sim.car.position - Vector2::from_angle(sim.car.rotation) * 2.5;
        
        render_state.camera_pos = Vector3::new(-pos.x(), 1.5, pos.y());
        
        render_state.camera_target = Vector3::new(-look_at.x(), 0.1, look_at.y());
        
        render_state.clear();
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

        drop(render_state);

        std::thread::sleep(std::time::Duration::from_millis(1)); // Simulate 60 FPS
    }
}