use crate::{algebra::{self, vector::Vector2}, quality_racing::{car::{self, CarState}, car_physics::brrrrrr::Brrrrrr, input_state::InputState, race_track::RaceTrack}};

pub struct Simmulator<T> {
    pub time: f64,
    pub car: CarState,
    pub track: RaceTrack,
    pub next_cp_index: usize,
    pub cp_time: Vec<f64>,
    pub best_cp_time: Vec<f64>,

    pub last_delta: f64,
    pub best_lap_time: f64,
    pub physics: T,
}

impl<T: Brrrrrr + Default> Simmulator<T> {
    pub fn new(mut track: RaceTrack) -> Self {
        track.gen_index_maps();

        let mut res = Simmulator {
            time: 0.0,
            cp_time: vec![0.0; track.check_points.len()],
            best_cp_time: vec![0.0; track.check_points.len()],
            best_lap_time: f64::INFINITY,
            track,
            next_cp_index: 1,
            car: CarState::default(),
            last_delta: 0.0,
            physics: T::default(),
        };

        res.set_car_to_cp(0);
        res.next_cp_index = 1;

        return res;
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
            roation: dir,
            ..Default::default()
        };

        self.physics.reset(&self.car);
    }

    pub fn restart_lap(&mut self) {
        self.time = 0.0;
        self.next_cp_index = 1;
        self.cp_time.fill(0.0);
        self.set_car_to_cp(0);
    }

    pub fn update(&mut self, dt: f64, input: &InputState) {    
        let pos = self.car.position;

        self.car = self.physics.update(self.car.clone(), dt, input);

        let next_pos = self.car.position;
        
        
        //Check if next chekpoint is crossed
        let prev_index = (self.next_cp_index + self.track.check_points.len() - 1) % self.track.check_points.len();
        let [inner_wall, outer_wall] = self.track.get_wall_subsections(prev_index);
        
        // println!("inner wall length: {}, outer wall length: {}", inner_wall.len(), outer_wall.len());
        
        for i in 1..inner_wall.len() {
            if algebra::algorithms::line_line_intersection(pos, next_pos, inner_wall[i - 1], inner_wall[i]).is_some() {
                //Reset to last checkpoint
                self.set_car_to_cp(prev_index);
            }
        }
        for i in 1..outer_wall.len() {
            if algebra::algorithms::line_line_intersection(pos, next_pos, outer_wall[i - 1], outer_wall[i]).is_some() {
                //Reset to last checkpoint
                self.set_car_to_cp(prev_index);
            }
        }
        
        let [n1, n2] = self.track.check_points[self.next_cp_index];
        if algebra::algorithms::line_line_intersection(pos, next_pos, n1, n2).is_some() {
            let (u, _) = algebra::algorithms::ray_intersection(pos, next_pos - pos, n1, n2 - n1).unwrap();
            
            let hit_time = self.time + u * dt;
            
            self.last_delta = hit_time - self.best_cp_time[self.next_cp_index];
            self.cp_time[self.next_cp_index] = hit_time;
            
            self.next_cp_index = (self.next_cp_index + 1) % self.track.check_points.len();
            
            if self.next_cp_index == 1 {
                println!("Lap completed: {:.3} seconds", hit_time);

                if hit_time < self.best_lap_time {
                    self.best_lap_time = hit_time;
                    println!("New best!");
                    self.best_cp_time = self.cp_time.clone();
                }

                self.time = 0.0;
            }
            
            let prev_index = (self.next_cp_index + self.track.check_points.len() - 1) % self.track.check_points.len();
            let [inner_wall, outer_wall] = self.track.get_wall_subsections(prev_index);
            
            // println!("inner wall length: {}, outer wall length: {}", inner_wall.len(), outer_wall.len());
            
            for i in 1..inner_wall.len() {
                if algebra::algorithms::line_line_intersection(pos, next_pos, inner_wall[i - 1], inner_wall[i]).is_some() {
                    //Reset to last checkpoint
                    self.set_car_to_cp(prev_index);
                }
            }
            for i in 1..outer_wall.len() {
                if algebra::algorithms::line_line_intersection(pos, next_pos, outer_wall[i - 1], outer_wall[i]).is_some() {
                    //Reset to last checkpoint
                    self.set_car_to_cp(prev_index);
                }
            }
        }

        self.time += dt;
    }
    
    pub fn render(&self) -> Vec<crate::gui::render_object::Object2D> {
        let mut objects = Vec::new();
        objects.append(&mut self.track.outer_wall.render(0.0, crate::gui::colors::BLUE, crate::gui::colors::WHITE));
        objects.append(&mut self.track.inner_wall.render(0.0, crate::gui::colors::GREEN, crate::gui::colors::WHITE));
        objects.append(&mut self.track.racing_line.render(0.0, crate::gui::colors::YELLOW, crate::gui::colors::WHITE));
        objects.append(&mut self.car.render_2d());
        objects
    }
}

