use std::sync::{Arc, Mutex};

use piston::{Button, Key, MouseButton};
use quality_framework::{algebra::{algorithms, matrix::Matrix4, vector::Vector2}, gui::{colors::VIOLET, render_object::Object3D, vis_handle::{VisHandle, WindowEvent}, visualizer::Visualizer}, quality_racing::{polygon::Polygon, race_track::RaceTrack}};

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        edit_track(vis_handle); 
    });
    
    visualizer.run();
}

pub fn edit_track(vis_handle: VisHandle) {
    let mut skeleton = Polygon::regular(3, 200.0, Vector2::new(0.0, 0.0));

    skeleton.transform(Vector2::new(200.0, 200.0), Vector2::new(1.0, 1.0));

    let window_width = 800.0;
    let window_height = 600.0;

    fn create_map(vis_handle: &VisHandle, skeleton: Polygon, window_width: f64, window_height: f64) -> [Arc<Mutex<Object3D>>; 2] {
        let track = RaceTrack::from_skeleton(skeleton.clone(), 8.0, "skeleton".to_owned());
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

                WindowEvent::Press(Button::Keyboard(Key::D))=> {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], 600.0 - mp[1]);

                    selected_index = usize::MAX;
                    for (i, &v) in skeleton.vertices.iter().enumerate() {
                        if (v - mv).length() < 5.0 {
                            selected_index = i;
                        }
                    }

                    if selected_index != usize::MAX {

                        skeleton.vertices.remove(selected_index);
                        map_ptr.lock().unwrap().delete();
                        sk_ptr.lock().unwrap().delete();
    
                        [map_ptr, sk_ptr] = create_map(&vis_handle, skeleton.clone(), window_width, window_height);
                        selected_index = usize::MAX;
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

                        // let dist = (mv - v1).length() + (mv - v2).length();
                        let dist = algorithms::line_dot_distance(v1, v2, mv);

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

                    std::fs::write("tracks/skeleton.txt", s).expect("Unable to write file");
                }

                WindowEvent::Press(Button::Keyboard(Key::L)) => {
                    let s = std::fs::read_to_string("tracks/skeleton.txt").expect("Unable to read file");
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