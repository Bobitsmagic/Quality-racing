use crate::{algebra::vector2::Vector2, constants::{self, types::{FType, F_PI}}};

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

    pub fn area(self) -> FType {
        F_PI * self.radius * self.radius
    }

    pub fn massless_inertia(self) -> FType {
        0.5 * self.radius * self.radius
    }
}