use crate::{algebra::{matrix2::Matrix2, vector2::Vector2}, constants::types::FType};

#[derive(Clone, Copy)]
pub struct NormalLine {
    pub normal: Vector2,
}

impl NormalLine {
    pub fn new(normal: Vector2) -> NormalLine {
        NormalLine { normal }
    }

    pub fn radius(&self) -> FType {
        self.normal.length()
    }

    pub fn min_point(&self) -> Vector2 {
        self.normal.perp_left()
    }

    pub fn max_point(&self) -> Vector2 {
        self.normal.perp_right()
    }

    pub fn to_point_line(&self, translation: Vector2, rotation: FType) -> PointLine {
        let rotation_matrix = Matrix2::rotation(rotation);
        PointLine::new(self.min_point() * rotation_matrix + translation, self.max_point() * rotation_matrix + translation)
    }

    pub fn project_point(&self, point: Vector2) -> Vector2 {
        point - self.normal * (point.dot(self.normal) / self.normal.length_squared())
    }
}

pub struct PointLine {
    pub start: Vector2,
    pub end: Vector2,
}

impl PointLine {
    pub fn new(start: Vector2, end: Vector2) -> PointLine {
        PointLine { start, end }
    }

    pub fn normal_line(&self) -> NormalLine {
        NormalLine::new((self.end - self.start).perp_left())
    }

    pub fn length(&self) -> FType {
        (self.end - self.start).length()
    }

    pub fn direction(&self) -> Vector2 {
        self.end - self.start
    }

    pub fn to_ray_line(&self) -> RayLine {
        RayLine::new(self.start, self.direction())
    }
}

pub struct RayLine {
    pub start: Vector2,
    pub direction: Vector2,
}

impl RayLine {
    pub fn new(start: Vector2, direction: Vector2) -> RayLine {
        RayLine { start, direction }
    }

    pub fn normal_line(&self) -> NormalLine {
        NormalLine::new(self.direction.perp_left())
    }

    pub fn speed(&self) -> FType {
        self.direction.length()
    }
}