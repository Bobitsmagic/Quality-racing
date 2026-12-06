use std::sync::{Arc, Mutex};

use piston::{Button, Key, MouseButton};
use quality_framework::{
    algebra::{algorithms, matrix::Matrix4, vector::Vector2}, gui::{
        colors::{RED, VIOLET, WHITE},
        render_object::{Align, Object2D, Object3D, TextAlign},
        vis_handle::{VisHandle, WindowEvent},
        visualizer::Visualizer,
    }, quality_racing::track::{polygon::Polygon, race_track::RaceTrack, track_generation::generate_skeleton_tsp},
};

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

    let ws = vis_handle.get_window_state();
    let mut window_width = ws.width as f64;
    let mut window_height = ws.height as f64;

    fn create_map(
        vis_handle: &VisHandle,
        skeleton: Polygon,
        window_width: f64,
        window_height: f64,
    ) -> (Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>, RaceTrack) {
        let track = RaceTrack::from_skeleton(skeleton.clone(), 8.0, "skeleton".to_owned());

        let mut map_obj = track.render_lines_3d(false, true, false);
        map_obj.model_matrix =
            Matrix4::pixel_to_screen_space(window_width, window_height).to_opengl_matrix();
        map_obj.draw_2d = true;

        let map_ptr = vis_handle.send_object(map_obj);

        let mut vertex_data = Vec::new();
        let mut index_data = Vec::new();

        skeleton.add_line_data(VIOLET, &mut vertex_data, &mut index_data);

        for v in skeleton.vertices.iter() {
            let circle_poly = Polygon::regular(20, 5.0, *v);
            circle_poly.add_line_data(VIOLET, &mut vertex_data, &mut index_data);
            let circle_poly = Polygon::regular(20, 4.0, *v);
            circle_poly.add_line_data(VIOLET, &mut vertex_data, &mut index_data);
        }

        let mut sk_obj = Object3D::new(vertex_data, index_data, gfx::Primitive::LineList);
        sk_obj.model_matrix =
            (Matrix4::pixel_to_screen_space(window_width, window_height)).to_opengl_matrix();
        sk_obj.draw_2d = true;

        let sk_ptr = vis_handle.send_object(sk_obj);

        return (map_ptr, sk_ptr, track);
    }

    let (mut map_ptr, mut sk_ptr, mut track) =
        create_map(&vis_handle, skeleton.clone(), window_width, window_height);

    vis_handle.render_state.lock().unwrap().render_3d = true;

    let mut selected_index = usize::MAX;

    let mut rng: rand::rngs::StdRng = rand::SeedableRng::seed_from_u64(0);

    loop {
        let ws = vis_handle.get_window_state();
        window_width = ws.width as f64;
        window_height = ws.height as f64;

        let mut is_dirty = false;
        if let Some(e) = vis_handle.receive_window_event() {
            match e {
                WindowEvent::Resize(nw, nh) => {
                    is_dirty = true;
                    window_width = nw;
                    window_height = nh;
                }

                WindowEvent::Press(Button::Keyboard(Key::Escape)) => {
                    break;
                }

                WindowEvent::Press(Button::Mouse(MouseButton::Left)) => {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], window_height - mp[1]);

                    selected_index = usize::MAX;
                    for (i, &v) in skeleton.vertices.iter().enumerate() {
                        if (v - mv).length() < 5.0 {
                            selected_index = i;
                        }
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::D)) => {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], window_height - mp[1]);

                    selected_index = usize::MAX;
                    for (i, &v) in skeleton.vertices.iter().enumerate() {
                        if (v - mv).length() < 5.0 {
                            selected_index = i;
                        }
                    }

                    if selected_index != usize::MAX {
                        skeleton.vertices.remove(selected_index);
                        selected_index = usize::MAX;

                        is_dirty = true;
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::Backspace)) => {
                    skeleton = generate_skeleton_tsp(&mut rng, 30);

                    while skeleton.len() <= 2 {
                        skeleton = generate_skeleton_tsp(&mut rng, 30);
                    }

                    let [min, max] = skeleton.bounding_box();

                    skeleton.transform(-min, Vector2::new(500.0, 500.0));

                    is_dirty = true;
                }

                WindowEvent::Press(Button::Keyboard(Key::R)) => {
                    skeleton.vertices.reverse();
                    is_dirty = true;
                }

                WindowEvent::Press(Button::Keyboard(Key::F)) => {
                    skeleton.vertices.rotate_left(1);
                    is_dirty = true;
                }

                WindowEvent::Release(Button::Mouse(MouseButton::Left)) => {
                    selected_index = usize::MAX;
                }

                WindowEvent::MouseMovePos(x, y) => {
                    let mv = Vector2::new(x, window_height - y);

                    if selected_index != usize::MAX {
                        skeleton.vertices[selected_index] = mv;
                        is_dirty = true;
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::N)) => {
                    let mp = vis_handle.input_state.lock().unwrap().mouse_position;
                    let mv = Vector2::new(mp[0], window_height - mp[1]);

                    let mut best_index = usize::MAX;
                    let mut best_distance = f64::MAX;

                    for i in 0..skeleton.len() {
                        let v1 = skeleton[i];
                        let v2 = skeleton[i + 1];

                        // let dist = (mv - v1).length() + (mv - v2).length();
                        let dist = algorithms::line_segment_dot_distance(v1, v2, mv);

                        if dist < best_distance {
                            best_index = i;
                            best_distance = dist;
                        }
                    }

                    if best_index != usize::MAX {
                        skeleton.vertices.insert(best_index + 1, mv);
                        is_dirty = true;
                    }
                }

                WindowEvent::Press(Button::Keyboard(Key::S)) => {
                    let mut s = "scale 1.0 1.0\n".to_string();

                    for v in skeleton.vertices.iter() {
                        s += &format!("{} {}\n", v.x(), v.y());
                    }

                    std::fs::write("tracks/skeleton.txt", s).expect("Unable to write file");
                }

                WindowEvent::Press(Button::Keyboard(Key::L)) => {
                    let s = std::fs::read_to_string("tracks/skeleton.txt")
                        .expect("Unable to read file");
                    let mut vertices = Vec::new();

                    for line in s.lines() {
                        let parts: Vec<&str> = line.split(' ').collect();
                        if parts.len() == 2 {
                            if let (Ok(x), Ok(y)) = (
                                parts[0].trim().parse::<f64>(),
                                parts[1].trim().parse::<f64>(),
                            ) {
                                vertices.push(Vector2::new(x, y));
                            }
                        }
                    }

                    if !vertices.is_empty() {
                        skeleton.vertices = vertices;

                        is_dirty = true;
                    }
                }

                _ => {}
            }
        }

        if is_dirty {
            sk_ptr.lock().unwrap().delete();
            map_ptr.lock().unwrap().delete();

            (map_ptr, sk_ptr, track) =
                create_map(&vis_handle, skeleton.clone(), window_width, window_height);

            let mut render_state = vis_handle.render_state.lock().unwrap();

            render_state.objects_2d.clear();
            render_state.objects_2d.push(Object2D::Text {
                text: format!("Tracklength: {:.3}", track.racing_line.path_length()),
                pos: Vector2::new(10.0, window_height - 10.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign {
                    vertical: Align::Max,
                    horizontal: Align::Min,
                },
            });
            // render_state.objects_2d.push(Object2D::Texture {
            //     index: 0,
            //     pos: Vector2::new(0.0, 200.0),
            //     scale: Vector2::new(2.0, 2.0)
            //  });

            render_state.objects_2d.push(Object2D::Text {
                text: (if track.skeleton.is_clockwise() {
                    "clockwise"
                } else {
                    "counter clockwise"
                })
                .to_owned(),
                pos: Vector2::new(10.0, window_height - 70.0),
                color: WHITE,
                font_size: 40,
                text_align: TextAlign {
                    vertical: Align::Max,
                    horizontal: Align::Min,
                },
            });

            if !track.is_valid() {
                render_state.objects_2d.push(Object2D::Text {
                    text: format!("Self intersection"),
                    pos: Vector2::new(10.0, window_height - 130.0),
                    color: RED,
                    font_size: 40,
                    text_align: TextAlign {
                        vertical: Align::Max,
                        horizontal: Align::Min,
                    },
                });
            }

            render_state.render_2d = true;
        }
    }
}
