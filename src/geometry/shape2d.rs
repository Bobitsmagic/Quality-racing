use crate::constants::types::FType;

use super::{circle::Circle, line::NormalLine, polygon::Polygon};

#[derive(Clone)]
pub enum Shape2D {
    Circle(Circle),
    Line(NormalLine),
    Polygon(Polygon),
}

impl Shape2D {
    pub fn area(&self) -> FType {
        match self {
            Shape2D::Circle(circle) => circle.area(),
            Shape2D::Line(_) => 0.0,
            Shape2D::Polygon(poly) => poly.area(),
        }
    }

    pub fn massless_inertia(&self) -> FType {
        match self {
            Shape2D::Circle(circle) => circle.massless_inertia(),
            Shape2D::Line(_) => 0.0, //No area, no inertia
            Shape2D::Polygon(poly) => poly.massless_inertia(),
        }
    }

    pub fn bounding_radius(&self) -> FType {
        match self {
            Shape2D::Circle(circle) => circle.radius,
            Shape2D::Line(line) => line.radius(),
            Shape2D::Polygon(poly) => poly.bounding_radius(),
        }
    }
}