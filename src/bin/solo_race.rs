
use std::sync::{Arc, Mutex};

use piston::{Button, Key};
use quality_framework::{algebra::{matrix::Matrix4, vector::{Vector2, Vector3}}, gui::{colors::{GREEN, RED, VIOLET, WHITE}, frame_timer::FrameTimer, input_display::input_display, render_object::{Align, Object2D, Object3D, TextAlign}, vis_handle::{VisHandle, WindowEvent}, visualizer::Visualizer}, quality_racing::{car_physics::axis_turning::AxisTurning, control_state::ControlState, race_track::RaceTrack, simulator::{self, Simmulator}, track_generation}};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        play_maps(vis_handle);   
        // edit_track(vis_handle); 
    });
    
    visualizer.run();
}

pub fn play_maps(vis_handle: VisHandle) {
    let mut rng = ChaCha8Rng::seed_from_u64(2);
    
    fn load_track(track: &RaceTrack, vis_handle: &VisHandle, window_width: f64, window_height: f64) 
        -> (Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>, Arc<Mutex<Object3D>>) {
        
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

        return (race_line_ptr, floor_ptr, minimap_ptr);
    }

    

    let track = track_generation::load_track("tracks/kart_track.txt");
    let (mut line_ptr, mut floor_ptr, mut minimap_ptr) = load_track(&track, &vis_handle, 1600.0, 1000.0);
    
    let mut sim: Simmulator<AxisTurning> = simulator::Simmulator::new(track);
    
    // let car_ptr = vis_handle.send_object(sim.car.render_3d(VIOLET));
    // let ghost_ptr = vis_handle.send_object(sim.car.render_3d(WHITE));
    
    vis_handle.render_state.lock().unwrap().objects_3d.push(sim.car.render_3d(VIOLET));
    vis_handle.render_state.lock().unwrap().objects_3d.push(sim.car.render_3d(VIOLET));
    
    vis_handle.render_state.lock().unwrap().objects_3d.push(Object3D::gen_cube());
    let minimap_car_obj = vis_handle.send_object(sim.car.render_minimap_circle(VIOLET));

    // let racer = Object3D::load_obj_file("src/assets/meshes/car.obj");
    // vis_handle.send_object(racer);

    const UPDATES_PER_SECOND: f64 = 100.0;
    let mut frame_timer = FrameTimer::new(UPDATES_PER_SECOND);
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
                    line_ptr.lock().unwrap().delete();
                    floor_ptr.lock().unwrap().delete();
                    minimap_ptr.lock().unwrap().delete();

                    let new_track = track_generation::random_track(&mut rng);

                    let (new_line_ptr, new_floor_ptr, new_minimap_ptr) 
                        = load_track(&new_track, &vis_handle, window_width, window_height);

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

        sim.update(1.0 / UPDATES_PER_SECOND, &control_state);
        
        let mut render_state = vis_handle.render_state.lock().unwrap();

        render_state.objects_3d[0].model_matrix = sim.car.get_model_matrix();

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
            text: format!("Map: {}", sim.track.name),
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

        render_state.objects_2d.push(Object2D::Text3D {
            text: format!("kek"),
            pos: Vector3::new(0.0, 2.0, 0.0),
            color: WHITE,
            font_size: 30,
            text_align: TextAlign { vertical: Align::Min, horizontal: Align::Min },
        });

        let mut kmh = sim.last_speed_delta * 3.6;
        if kmh.abs() < 0.5 {
            kmh = 0.0;
        };

        render_state.objects_2d.push(Object2D::Text {
            text: format!("Delta: {:.0} km/h", kmh),
            pos: Vector2::new(window_width - 10.0, 70.0),
            color: if kmh == 0.0 { WHITE } else { 
                if kmh < 0.0 { RED } else { GREEN }
             },
            font_size: 30,
            text_align: TextAlign { vertical: Align::Min, horizontal: Align::Max },
        });

        //Input state
        let mut input_dis = input_display(
            Vector2::new(100.0, 50.0),
            50.0,
            WHITE, VIOLET, control_state);

        render_state.objects_2d.append(&mut input_dis);

        render_state.render_2d = true;           

        drop(render_state);

        frame_timer.wait();
    }
}