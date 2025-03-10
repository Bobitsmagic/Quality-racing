use crate::{algebra::vector2::Vector2, constants::types::FType};

#[derive(Clone, Copy)]
pub struct Circle {
    pub radius: FType,
}

impl Circle {
    pub fn new(radius: FType) -> Circle {
        Circle { radius }
    }

    pub fn contains(self, point: Vector2) -> bool {
        (point).length_squared() <= self.radius * self.radius
    }
}