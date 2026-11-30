use std::{f64::consts::PI, thread, time::Duration};

use piston::Key;
use quality_framework::{
    algebra::{
        matrix::Matrix4,
        vector::{Vector2, Vector3},
    },
    gui::{
        vis_handle::{VisHandle, WindowEvent},
        visualizer::Visualizer,
    },
    quality_racing::track::heightmap::HeightMap,
};

pub fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    let mut visualizer = Visualizer::new(engine_handle);

    thread::spawn(move || {
        viewer_3d(vis_handle);
    });

    visualizer.run();
}

pub fn viewer_3d(vis_handle: VisHandle) {
    let mut rng: rand::rngs::StdRng = rand::SeedableRng::seed_from_u64(2);

    let min_pos = Vector2::new(0.0, 0.0);
    let max_pos = Vector2::new(256.0, 256.0);

    let height_map = HeightMap::random(min_pos, max_pos, 1.0 / 32.0, &mut rng);

    // let mut height_object = height_map.render_points();
    // height_object.model_matrix = Matrix4::plane_to_world().to_opengl_matrix();
    // let height_ptr = vis_handle.send_object(height_object);

    let mut height_object = height_map.interpolate(2).render_points();
    height_object.model_matrix = Matrix4::plane_to_world().to_opengl_matrix();
    let height_ptr = vis_handle.send_object(height_object);

    let mut cam_pos = Vector3::new(-2.0, 1.0, -2.0);
    let mut look_angle = 0.0;
    let mut vert_angle = 0.0;

    let move_speed = 1.1;
    let angle_speed = 0.002;
    loop {
        while let Some(e) = vis_handle.receive_window_event() {
            match e {
                WindowEvent::MouseMoveRelative(dx, dy) => {
                    look_angle += dx * angle_speed;
                    vert_angle -= dy * angle_speed * 0.5;

                    vert_angle = vert_angle.clamp(-0.45 * PI, 0.45 * PI);
                }
                _ => {}
            }
        }

        //Handle input state
        let input_state = vis_handle.input_state.lock().unwrap();
        let forward = Vector2::from_angle(look_angle) * move_speed;

        if input_state.key_pressed(Key::W) {
            cam_pos += Vector3::new(forward.x(), 0.0, forward.y());
        }
        if input_state.key_pressed(Key::S) {
            cam_pos += Vector3::new(-forward.x(), 0.0, -forward.y());
        }
        if input_state.key_pressed(Key::A) {
            cam_pos += Vector3::new(forward.y(), 0.0, -forward.x());
        }
        if input_state.key_pressed(Key::D) {
            cam_pos += Vector3::new(-forward.y(), 0.0, forward.x());
        }
        if input_state.key_pressed(Key::LShift) {
            cam_pos += Vector3::new(0.0, -move_speed, 0.0);
        }
        if input_state.key_pressed(Key::Space) {
            cam_pos += Vector3::new(0.0, move_speed, 0.0);
        }
        drop(input_state);

        let mut render_state = vis_handle.render_state.lock().unwrap();
        render_state.camera_pos = cam_pos;
        render_state.camera_target = cam_pos
            + Vector3::new(
                forward.x() * vert_angle.cos(),
                vert_angle.sin(),
                forward.y() * vert_angle.cos(),
            );
        render_state.camera_up = Vector3::new(0.0, 1.0, 0.0);
        render_state.render_3d = true;
        drop(render_state);

        thread::sleep(Duration::from_millis(10));
    }
}
