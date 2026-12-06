use std::{f64::consts::PI, fs};

use crate::{
    algebra::{self, vector::Vector2}, gui::render_object::Object3D, multiplayer::packages::record::Record, quality_racing::{
        car::CarState, car_physics::physic_variation::PhysicVariation, control_state::ControlState, observation::Obersvation, track::race_track::RaceTrack,
    },
};

pub enum FrameResult {
    Nothing,
    CheckpointCollected,
    LapCompletedValid(f64),
    LapCompletedInvalid(f64),
    Bonked,
}

pub struct Simmulator<T> {
    pub time: f64,
    pub car: CarState,
    pub track: RaceTrack,
    pub next_cp_index: usize,

    pub current_lap: Record,
    pub best_lap: Record,
    pub lap_counter: u32,

    pub last_delta: f64,
    pub last_speed_delta: f64,
    pub physics: T,

    pub is_valid: bool,
}

impl<T: PhysicVariation + Clone> Simmulator<T> {
    pub fn new(mut track: RaceTrack) -> Self {
        dbg!(track.check_points.len());
        track.gen_index_maps();

        let mut res = Simmulator {
            time: 0.0,
            current_lap: Record::new(track.get_hash(), track.check_points.len()),
            best_lap: Record::new(track.get_hash(), track.check_points.len()),
            track,
            next_cp_index: 1,
            car: CarState::default(),
            last_delta: 0.0,
            last_speed_delta: 0.0,
            physics: T::new(),
            lap_counter: 0,
            is_valid: true,
        };


        res.set_car_to_cp(0);
        res.next_cp_index = 1;

        let path = format!("records/{}.record", res.track.name);

        if fs::exists(&path).unwrap() {
            let old_best = Record::from_file(&path);

            if old_best.track_hash != res.current_lap.track_hash {
                println!(
                    "{:x?}\n{:x?}",
                    old_best.track_hash, res.current_lap.track_hash
                );
                panic!(
                    "A map with the name {} already exists but has a different hash",
                    path
                )
            } else {
                res.best_lap = old_best;
            }
        } else {
            println!("Could not find ghost to this track")
        }

        return res;
    }

    pub fn get_observation(&self) -> Obersvation {
        const RAY_COUNT: usize = super::observation::RAY_COUNT;
        const MAX_RANGE: f64 = super::observation::MAX_RANGE;

        let mut rays = [super::observation::MAX_RANGE; RAY_COUNT];
        let mut inner_rays = [super::observation::MAX_RANGE; RAY_COUNT];
        let mut outer_rays = [super::observation::MAX_RANGE; RAY_COUNT];
        let mut ray_endpoints = [Vector2::zero(); RAY_COUNT];


        let prev_index = (self.next_cp_index + self.track.check_points.len() - 10)
            % self.track.check_points.len();
        let [inner_wall, outer_wall] = self.track.get_wall_subsections_range(prev_index, 40);

        let car_center = self.car.position;
        let forward_angle = self.car.rotation;

        fn stauchen(x: f64) -> f64 {
            let a = 0.2;
            x.powi(3) * (1.0 - a) + x * a
        }

        for ray_index in 0..RAY_COUNT {
            let ratio = (ray_index as f64 / (RAY_COUNT as f64 - 1.0) - 0.5) * 2.0;
            let adjusted_ratio = stauchen(ratio) / 2.0 + 0.5;

            let angle = forward_angle - PI / 2.0 + PI * adjusted_ratio;

            let dif = Vector2::from_angle(angle) * MAX_RANGE;
            ray_endpoints[ray_index] = car_center + dif;

            for wall_slice in inner_wall.windows(2) {
                if let Some(inter) = algebra::algorithms::line_line_intersection(
                    wall_slice[0],
                    wall_slice[1],
                    car_center,
                    car_center + dif,
                ) {
                    let new_dis = inter.distance_to(car_center);

                    if new_dis < rays[ray_index] {
                        rays[ray_index] = new_dis;
                        ray_endpoints[ray_index] = inter;
                    }

                    if new_dis < inner_rays[ray_index] {
                        inner_rays[ray_index] = new_dis;
                    }
                }
            }

            for wall_slice in outer_wall.windows(2) {
                if let Some(inter) = algebra::algorithms::line_line_intersection(
                    wall_slice[0],
                    wall_slice[1],
                    car_center,
                    car_center + dif,
                ) {
                    let new_dis = inter.distance_to(car_center);

                    if new_dis < rays[ray_index] {
                        rays[ray_index] = new_dis;
                        ray_endpoints[ray_index] = inter;
                    }

                    if new_dis < outer_rays[ray_index] {
                        outer_rays[ray_index] = new_dis;
                    }
                }
            }            
        }

        return Obersvation {
            car_center: self.car.position,
            speed: self.car.velocity.length(),
            inner_rays,
            outer_rays,
            rays,
            ray_endpoints,
        };
    }

    pub fn save_pb(&self) {
        let path = format!("records/{}.record", self.track.name);
        self.best_lap.save_to_file(&path);
    }

    pub fn get_ghost_car(&self) -> Option<CarState> {
        if self.best_lap.lap_frames.is_empty() {
            return None;
        }

        let index = self.current_lap.lap_frames.len();

        if index >= self.best_lap.lap_frames.len() {
            return None;
        }
        Some(self.best_lap.lap_frames[index].clone())
    }

    pub fn reset_to_cp(&mut self, mut cp_index: usize) {
        cp_index = cp_index % self.track.check_points.len();

        self.time = 0.0;
        self.next_cp_index = (cp_index + 1) % self.track.check_points.len();
        self.current_lap.cp_time.fill(0.0);
        self.set_car_to_cp(cp_index);
        self.is_valid = false;
    }

    pub fn set_car_to_cp(&mut self, cp_index: usize) {
        if cp_index >= self.track.check_points.len() {
            panic!("Checkpoint index out of bounds");
        }
        let [cp1, cp2] = self.track.check_points[cp_index];

        let center = (cp1 + cp2) / 2.0;
        let dir = (cp2 - cp1).perp_left().angle();

        self.car = CarState {
            position: center,
            rotation: dir,
            ..Default::default()
        };

        self.physics.reset(&self.car);
    }

    pub fn restart_lap(&mut self) {
        self.time = 0.0;
        self.next_cp_index = 1;
        self.current_lap.cp_time.fill(0.0);
        self.set_car_to_cp(0);
        self.is_valid = true;
    }

    pub fn calculate_ahead(
        &self,
        dt: f64,
        input: &ControlState,
        car_state: CarState,
        physics: &mut T,
    ) -> CarState {
        return physics.update(car_state, dt, input);
    }

    pub fn get_target_cp_center(&self) -> [Vector2; 2] {
        let [p1, p2] = self.track.check_points[self.next_cp_index];
        let [p3, p4] =
            self.track.check_points[(self.next_cp_index + 1) % self.track.check_points.len()];
        [(p1 + p2) / 2.0, (p3 + p4) / 2.0]
    }

    pub fn update(&mut self, dt: f64, input: &ControlState) -> FrameResult {
        self.current_lap.lap_frames.push(self.car.clone());

        let pos = self.car.position;
        let hitbox = self.car.get_hitbox();

        self.car = self.physics.update(self.car.clone(), dt, input);

        let next_pos = self.car.position;
        let next_hitbox = self.car.get_hitbox();

        //Check if next chekpoint is crossed
        let prev_index = (self.next_cp_index + self.track.check_points.len() - 1)
            % self.track.check_points.len();
        let [inner_wall, outer_wall] = self.track.get_wall_subsections(prev_index);

        // println!("inner wall length: {}, outer wall length: {}", inner_wall.len(), outer_wall.len());

        let mut frame_res = FrameResult::Nothing;

        let mut car_col_lines = vec![];
        for j in 0..4 {
            car_col_lines.push(hitbox[j]);
            car_col_lines.push(next_hitbox[j]);

            car_col_lines.push(next_hitbox[j]);
            car_col_lines.push(next_hitbox[(j + 1) % next_hitbox.len()]);
        }

        for wall_slice in inner_wall.windows(2).chain(outer_wall.windows(2)) {
            for car_slice in car_col_lines.windows(2) {
                if algebra::algorithms::line_line_intersection(
                    wall_slice[0],
                    wall_slice[1],
                    car_slice[0],
                    car_slice[1],
                )
                .is_some()
                {
                    if self.is_valid {
                        self.is_valid = false;
                        frame_res = FrameResult::Bonked;
                    }
                }
            }
        }

        for wall_slice in inner_wall.windows(2).chain(outer_wall.windows(2)) {
            if algebra::algorithms::line_line_intersection(
                wall_slice[0],
                wall_slice[1],
                pos,
                next_pos,
            )
            .is_some()
            {
                //Reset to last checkpoint
                self.set_car_to_cp(prev_index);
                self.is_valid = false;
                frame_res = FrameResult::Bonked;
            }
        }

        let [n1, n2] = self.track.check_points[self.next_cp_index];

        if algebra::algorithms::line_line_intersection(pos, next_pos, n1, n2).is_some() {
            let (u, _) =
                algebra::algorithms::ray_intersection(pos, next_pos - pos, n1, n2 - n1).unwrap();

            let hit_time = self.time + u * dt;
            let speed = self.car.velocity.length();

            self.last_delta = hit_time - self.best_lap.cp_time[self.next_cp_index];
            self.last_speed_delta = speed - self.best_lap.cp_speed[self.next_cp_index];
            self.current_lap.cp_time[self.next_cp_index] = hit_time;
            self.current_lap.cp_speed[self.next_cp_index] = speed;

            self.next_cp_index = (self.next_cp_index + 1) % self.track.check_points.len();

            frame_res = FrameResult::CheckpointCollected;
            if self.next_cp_index == 1 {
                
                if self.is_valid {
                    println!("Valid lap completed: {:.3} seconds", hit_time);
                    frame_res = FrameResult::LapCompletedValid(hit_time);

                    if hit_time < self.best_lap.time {
                        self.best_lap = self.current_lap.clone();
                        self.best_lap.time = hit_time;
                    }
                } else {
                    frame_res = FrameResult::LapCompletedInvalid(hit_time);
                }

                self.current_lap.lap_frames.clear();
                self.time = 0.0;
                self.is_valid = true;
                self.lap_counter += 1;
            }

            let prev_index = (self.next_cp_index + self.track.check_points.len() - 1)
                % self.track.check_points.len();
            let [inner_wall, outer_wall] = self.track.get_wall_subsections(prev_index);

            // println!("inner wall length: {}, outer wall length: {}", inner_wall.len(), outer_wall.len());

            for wall_slice in inner_wall.windows(2).chain(outer_wall.windows(2)) {
                for car_slice in car_col_lines.windows(2) {
                    if algebra::algorithms::line_line_intersection(
                        wall_slice[0],
                        wall_slice[1],
                        car_slice[0],
                        car_slice[1],
                    )
                    .is_some()
                    {
                        //Reset to last checkpoint

                        if self.is_valid {
                            self.is_valid = false;
                            frame_res = FrameResult::Bonked;
                        }
                    }
                }
            }

            for wall_slice in inner_wall.windows(2).chain(outer_wall.windows(2)) {
                if algebra::algorithms::line_line_intersection(
                    wall_slice[0],
                    wall_slice[1],
                    pos,
                    next_pos,
                )
                .is_some()
                {
                    //Reset to last checkpoint
                    self.set_car_to_cp(prev_index);
                    self.is_valid = false;
                    frame_res = FrameResult::Bonked;
                }
            }
        }

        self.time += dt;

        return frame_res;
    }

    pub fn render(&self) -> Vec<crate::gui::render_object::Object2D> {
        let mut objects = Vec::new();
        objects.append(&mut self.track.outer_wall.render(
            0.0,
            crate::gui::colors::BLUE,
            crate::gui::colors::WHITE,
        ));
        objects.append(&mut self.track.inner_wall.render(
            0.0,
            crate::gui::colors::GREEN,
            crate::gui::colors::WHITE,
        ));
        objects.append(&mut self.track.racing_line.render(
            0.0,
            crate::gui::colors::YELLOW,
            crate::gui::colors::WHITE,
        ));
        objects.append(&mut self.car.render_2d());
        objects
    }
}
