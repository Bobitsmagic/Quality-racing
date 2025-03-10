use crate::{algebra::vector2::Vector2, constants::types::FType, geometry::shape2d::Shape2D};

#[derive(Clone)]
pub struct Object2D {
    pub position: Vector2,
    pub velocity: Vector2,
    pub angle: FType,
    pub angle_velo: FType,
    pub shape: Shape2D,
}