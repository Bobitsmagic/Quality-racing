use crate::{algebra::{algorithms, vector2::Vector2}, constants::types::FType, geometry::shape2d::Shape2D};

#[derive(Clone)]
pub struct Object2D {
    pub position: Vector2,
    pub velocity: Vector2,
    pub angle: FType,
    pub angle_velo: FType,
    pub shape: Shape2D,
    pub collision_radius: FType,
}

impl Object2D {
    pub fn new(position: Vector2, velocity: Vector2, angle: FType, angle_velo: FType, shape: Shape2D) -> Object2D {
        Object2D { position, velocity, angle, angle_velo, collision_radius: shape.bounding_radius(), shape }
    }

    pub fn area(&self) -> FType {
        self.shape.area()
    }

    pub fn massless_inertia(&self) -> FType {
        self.shape.massless_inertia()
    }

    pub fn intersections(&self, other: &Object2D) -> Vec<Vector2> {
        if (self.collision_radius + other.collision_radius).powi(2) <= (self.position - other.position).length_squared() {
            return vec![]; // No intersection
        }

        match (self.shape.clone(), other.shape.clone()) {
            //Same shape
            (Shape2D::Circle(ref c1), Shape2D::Circle(ref c2)) => {
                return algorithms::circle_intersection(self.position, c1.radius, other.position, c2.radius);
            }
            (Shape2D::Line(ref l1), Shape2D::Line(ref l2)) => {
                let res = algorithms::line_line_intersection(&l1.to_point_line(self.position, self.angle), &l2.to_point_line(other.position, other.angle));

                if let Some(inter) = res {
                    return vec![inter];
                } else {
                    return vec![]; // No intersection
                }
            }
            (Shape2D::Polygon(ref p1), Shape2D::Polygon(ref p2)) => {           
                let translated_p1 = p1.transformed(self.position, self.angle);
                let translated_p2 = p2.transformed(other.position, other.angle);

                return algorithms::polygon_intersections(&translated_p1, &translated_p2);
            }

            //Circle x Line
            (Shape2D::Circle(ref c), Shape2D::Line(ref l)) => {
                return algorithms::circle_line_intersection(self.position, c.radius, l.to_point_line(other.position, other.angle));
            }
            (Shape2D::Line(ref l), Shape2D::Circle(ref c)) => {
                return algorithms::circle_line_intersection(other.position, c.radius, l.to_point_line(self.position, self.angle));
            }

            //Line x polygon
            (Shape2D::Line(ref l), Shape2D::Polygon(ref p)) => {
                let line = l.to_point_line(self.position, self.angle);
                let translated_p = p.transformed(other.position, other.angle);

                return algorithms::line_polygon_intersection(&line, &translated_p);
            }
            (Shape2D::Polygon(ref p), Shape2D::Line(ref l)) => {
                let line = l.to_point_line(other.position, other.angle);
                let translated_p = p.transformed(self.position, self.angle);

                return algorithms::line_polygon_intersection(&line, &translated_p);
            }

            //Circle x Polygon
            (Shape2D::Circle(ref c), Shape2D::Polygon(ref p)) => {
                let translated_p = p.transformed(other.position, other.angle);
                
                return algorithms::circle_polygon_intersection(self.position, c.radius, &translated_p);
            }
            (Shape2D::Polygon(ref p), Shape2D::Circle(ref c)) => {
                let translated_p = p.transformed(self.position, self.angle);
                
                return algorithms::circle_polygon_intersection(other.position, c.radius, &translated_p);
            }

            _ => vec![], // Handle other cases as needed
        }
    }
}