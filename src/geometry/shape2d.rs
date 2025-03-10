use super::{circle::Circle, line::Line, polygon::Polygon};

#[derive(Clone)]
pub enum Shape2D {
    Circle(Circle),
    Line(Line),
    Polygon(Polygon),
}