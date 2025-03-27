use crate::{algebra::vector2::Vector2, constants::types::FType};

#[derive(Clone, Copy)]
pub struct Line {
    pub normal: Vector2,
}

impl Line {
    pub fn new(normal: Vector2) -> Line {
        Line { normal }
    }

    pub fn radius(&self) -> FType {
        self.normal.length()
    }

    pub fn min_point(&self) -> Vector2 {
        self.normal.perp_right()
    }

    pub fn max_point(&self) -> Vector2 {
        self.normal.perp_left()
    }

    pub fn project_point(&self, point: Vector2) -> FType {
        point - point.dot(self.normal)
    }
}