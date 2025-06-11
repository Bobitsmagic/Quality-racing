use crate::{algebra::vector2::Vector2, quality_racing::{car::{self, Car}, input_state::InputState, race_track::RaceTrack}};

pub struct State {
    pub time: f64,
    pub car: Car,
    pub track: RaceTrack,
}

impl State {
    pub fn new(car: Car, track: RaceTrack) -> Self {
        State {
            time: 0.0,
            car,
            track,
        }
    }

    pub fn update(&mut self, dt: f64, input: &InputState) {
        self.time += dt;
        
        let car_speed = self.car.rotation_speed;
        self.car.velocity = Vector2::from_angle(self.car.roation) * car_speed;
        self.car.rotation_speed += (input.gas - input.brake) * car::ACCELERATION * dt;

        self.car.position += self.car.velocity * dt;
        self.car.roation += input.steering * car::TURNING_RATE * dt;
        // println!("Car Position: {:?}", self.car.position);
    }

    pub fn render(&self) -> Vec<crate::gui::render_object::RenderObject> {
        let mut objects = Vec::new();
        objects.append(&mut self.track.outer_wall.render(0.0, crate::gui::colors::BLUE, crate::gui::colors::WHITE));
        objects.append(&mut self.track.inner_wall.render(0.0, crate::gui::colors::GREEN, crate::gui::colors::WHITE));
        objects.append(&mut self.track.racing_line.render(0.0, crate::gui::colors::YELLOW, crate::gui::colors::WHITE));
        objects.append(&mut self.car.render());
        objects
    }
}

