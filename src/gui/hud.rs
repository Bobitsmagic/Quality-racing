use std::{
    f64::consts::PI,
    sync::{Arc, Mutex},
};

use crate::{
    algebra::{
        matrix::Matrix4,
        vector::{Vector2, Vector3},
    },
    gui::{
        colors::{RenderColor, GREEN, RED, VIOLET, WHITE},
        render_object::{Align, Object2D, Object3D, TextAlign},
        render_state::RenderState,
    },
    multiplayer::packages::player_package::PlayerPackage,
    quality_racing::{
        car,
        car_physics::{axis_turning::AxisTurning, gear_double_wheel::GearDoubleWheel},
        control_state::ControlState,
        simulator::Simmulator,
        track::heightmap::HeightMap,
    },
};

fn square_fill(
    center: Vector2,
    side_length: f64,
    rotation: f64,
    border_color: RenderColor,
    fill_color: RenderColor,
    fill_ratio: f64,
) -> Vec<Object2D> {
    let half_length = side_length / 2.0;

    let mut corners = [
        Vector2::new(-half_length, -half_length),
        Vector2::new(half_length, -half_length),
        Vector2::new(half_length, half_length),
        Vector2::new(-half_length, half_length),
    ];

    for i in 0..4 {
        corners[i] = corners[i].rotated(rotation) + center;
    }

    let mut list = Vec::new();

    list.push(Object2D::Polygon {
        pos: vec![
            corners[0],
            corners[0] * (1.0 - fill_ratio) + corners[1] * fill_ratio,
            corners[3] * (1.0 - fill_ratio) + corners[2] * fill_ratio,
            corners[3],
        ],
        color: fill_color,
    });

    for i in 0..4 {
        list.push(Object2D::Line {
            start: corners[i],
            end: corners[(i + 1) % corners.len()],
            color: border_color,
        });
    }

    return list;
}

fn input_display(
    center: Vector2,
    side_length: f64,
    border_color: RenderColor,
    fill_color: RenderColor,
    control_state: &ControlState,
) -> Vec<Object2D> {
    let mut objs = Vec::new();
    let right_steering = (-control_state.steering).max(0.0);
    let left_steering = (control_state.steering).max(0.0);
    let gas = control_state.gas;
    let brake = control_state.brake;

    objs.append(&mut square_fill(
        center + Vector2::new(side_length, 0.0),
        side_length,
        0.0,
        border_color,
        fill_color,
        right_steering,
    ));
    objs.append(&mut square_fill(
        center + Vector2::new(-side_length, 0.0),
        side_length,
        PI,
        border_color,
        fill_color,
        left_steering,
    ));
    objs.append(&mut square_fill(
        center + Vector2::new(0.0, side_length),
        side_length,
        PI * 0.5,
        border_color,
        fill_color,
        gas,
    ));
    objs.append(&mut square_fill(
        center + Vector2::new(0.0, 0.0),
        side_length,
        -PI * 0.5,
        border_color,
        fill_color,
        brake,
    ));

    return objs;
}

fn race_hud(
    sim: &Simmulator<GearDoubleWheel>,
    control_state: &ControlState,
    window_width: f64,
    window_height: f64,
    list: &mut Vec<Object2D>,
) {
    race_info(sim, list, window_width, window_height);

    let mut input_dis = input_display(
        Vector2::new(100.0, 50.0),
        50.0,
        WHITE,
        VIOLET,
        control_state,
    );

    list.append(&mut input_dis);

    list.append(&mut square_fill(
        Vector2::new(200.0, 150.0),
        100.0,
        PI * 0.5,
        WHITE,
        GREEN,
        sim.car.rpm / car::MAX_RPM,
    ));
}

fn race_info(
    sim: &Simmulator<GearDoubleWheel>,
    list: &mut Vec<Object2D>,
    window_width: f64,
    window_height: f64,
) {
    list.push(Object2D::Text {
        text: format!("Time: {:.3}", sim.time),
        pos: Vector2::new(10.0, window_height - 10.0),
        color: if sim.is_valid { WHITE } else { RED },
        font_size: 40,
        text_align: TextAlign {
            vertical: Align::Max,
            horizontal: Align::Min,
        },
    });

    if !sim.best_lap.lap_frames.is_empty() {
        list.push(Object2D::Text {
            text: format!("Best: {:.3}", sim.best_lap.time),
            pos: Vector2::new(10.0, window_height - 70.0),
            color: WHITE,
            font_size: 40,
            text_align: TextAlign {
                vertical: Align::Max,
                horizontal: Align::Min,
            },
        });

        list.push(Object2D::Text {
            text: format!("Time delta: {:.3}", sim.last_delta),
            pos: Vector2::new(10.0, window_height - 130.0),
            color: if sim.last_delta < 0.0 { GREEN } else { RED },
            font_size: 40,
            text_align: TextAlign {
                vertical: Align::Max,
                horizontal: Align::Min,
            },
        });

        let mut kmh = sim.last_speed_delta * 3.6;
        if kmh.abs() < 0.5 {
            kmh = 0.0;
        };

        list.push(Object2D::Text {
            text: format!("Speed delta: {:.0} km/h", kmh),
            pos: Vector2::new(10.0, window_height - 190.0),
            color: if kmh == 0.0 {
                WHITE
            } else {
                if kmh < 0.0 {
                    RED
                } else {
                    GREEN
                }
            },
            font_size: 30,
            text_align: TextAlign {
                vertical: Align::Max,
                horizontal: Align::Min,
            },
        });
    }

    list.push(Object2D::Text {
        text: format!("Map: {}", sim.track.name),
        pos: Vector2::new(window_width / 2.0, window_height - 10.0),
        color: WHITE,
        font_size: 40,
        text_align: TextAlign {
            vertical: Align::Max,
            horizontal: Align::Center,
        },
    });

    list.push(Object2D::Text {
        text: format!("Laps: {}", sim.lap_counter),
        pos: Vector2::new(window_width - 10.0, 50.0),
        color: WHITE,
        font_size: 30,
        text_align: TextAlign {
            vertical: Align::Min,
            horizontal: Align::Max,
        },
    });
    list.push(Object2D::Text {
        text: format!("Speed: {:.1} km/h", sim.car.velocity.length() * 3.6),
        pos: Vector2::new(window_width - 10.0, 10.0),
        color: WHITE,
        font_size: 30,
        text_align: TextAlign {
            vertical: Align::Min,
            horizontal: Align::Max,
        },
    });
}

pub fn update_render_state(
    player_id: u8,
    player_states: &Vec<PlayerPackage>,
    sim: &Simmulator<GearDoubleWheel>,
    control_state: &ControlState,
    [cam_pos, look_at, cam_up]: [Vector3; 3],
    height_map: &HeightMap,
    minimap_cars: &Vec<Arc<Mutex<Object3D>>>,
    render_ptr: &Arc<Mutex<RenderState>>,
    minimap_ptr: &Arc<Mutex<Object3D>>,
    window_width: f64,
    window_height: f64,
    mut extra_info: Vec<Object2D>,
) {
    let mut render_state = render_ptr.lock().unwrap();

    let bounding_box = sim.track.racing_line.bounding_box();

    let side_lengths = bounding_box[1] - bounding_box[0];

    let pixel_length = window_width * 0.3;
    let scale = pixel_length / side_lengths.x().max(side_lengths.y());

    let minimap_trans = Matrix4::pixel_to_screen_space(window_width, window_height)
        * Matrix4::translation(
            window_width - pixel_length - 20.0,
            window_height - 20.0,
            0.0,
        )
        * Matrix4::scale_dims(scale, scale, 1.0)
        * Matrix4::translation(-bounding_box[0].x(), -bounding_box[1].y(), 0.0);

    render_state.render_3d = true;
    render_state.render_2d = true;

    //Set car model matrices
    //Set car minimap positions
    for i in 0..player_states.len() {
        render_state.objects_3d[i * 5].primitive_type =
            if cam_up.y() == 0.99 && player_states[i].player_id == player_id {
                gfx::Primitive::TriangleStrip
            } else {
                gfx::Primitive::TriangleList
            };

        render_state.objects_3d[i * 5].model_matrix =
            player_states[i].car_state.get_model_matrix(height_map);

        if i < minimap_cars.len() {
            let [cx, cy] = player_states[i].car_state.position.data;

            minimap_cars[i].lock().unwrap().model_matrix =
                (minimap_trans.clone() * Matrix4::translation(cx, cy, 0.0)).to_opengl_matrix();
        }

        //Wheels
        let mats = player_states[i].car_state.get_wheel_matrices(height_map);

        for wheel in 0..4 {
            render_state.objects_3d[i * 5 + 1 + wheel].model_matrix = mats[wheel];
        }
    }

    //Set minimap position
    minimap_ptr.lock().unwrap().model_matrix = (minimap_trans).to_opengl_matrix();

    //Set camera position
    render_state.camera_pos = cam_pos;
    render_state.camera_target = look_at;
    render_state.camera_up = cam_up;

    render_state.clear_2d();

    race_hud(
        &sim,
        control_state,
        window_width,
        window_height,
        &mut render_state.objects_2d,
    );

    render_state.objects_2d.append(&mut extra_info);

    drop(render_state);
}
