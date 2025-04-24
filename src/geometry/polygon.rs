use crate::{algebra::{matrix2::Matrix2, vector2::Vector2}, constants::types::FType};

#[derive(Clone)]
pub struct Polygon {
    pub vertices: Vec<Vector2>,
}

pub fn get_regular_polygon_vertices(sides: usize, radius: FType) -> Vec<Vector2> {
    let mut vertices = Vec::with_capacity(sides);
    
    for i in 0..sides {
        let angle = i as f64 * 2.0 * std::f64::consts::PI / sides as FType;
        let x = radius * angle.cos();
        let y = radius * angle.sin();
        vertices.push(Vector2::new(x, y));
    }
    vertices
}

pub fn area_of_regular_polygon(sides: usize, radius: FType) -> FType {
    0.5 * sides as FType * radius * radius * (2.0 * std::f64::consts::PI / sides as FType).sin()
}

impl Polygon {
    pub fn new_centered(vertices: Vec<Vector2>) -> Polygon {
        let mut poly = Polygon { vertices };

        let center = poly.center_of_gravity();

        for i in 0..poly.vertices.len() {
            poly.vertices[i] -= center;
        }

        let signed_area = poly.signed_area();
        if signed_area < 0.0 {
            poly.vertices.reverse();
        }

        // println!("Signed area: {}", poly.signed_area());
        // println!("Moment of inertia: {}", poly.massless_inertia());

        poly
    }

    pub fn new(vertices: Vec<Vector2>) -> Polygon {
        let mut poly = Polygon { vertices };

        let signed_area = poly.signed_area();
        if signed_area < 0.0 {
            poly.vertices.reverse();
        }

        poly
    }

    pub fn bounding_radius(&self) -> FType {
        let mut max_distance_squared = 0.0;
        for vertex in &self.vertices {
            let distance_squared = vertex.length_squared();
            if distance_squared > max_distance_squared {
                max_distance_squared = distance_squared;
            }
        }
        max_distance_squared.sqrt()
    }

    pub fn rectangle(width: FType, height: FType) -> Polygon {
        Polygon {
            vertices: vec![
                Vector2::new(-width / 2.0, -height / 2.0),
                Vector2::new(width / 2.0, -height / 2.0),
                Vector2::new(width / 2.0, height / 2.0),
                Vector2::new(-width / 2.0, height / 2.0),
            ],
        }
    }    

    pub fn signed_area(&self) -> FType {
        let mut area = 0.0;
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            area += self.vertices[i].x * self.vertices[j].y;
            area -= self.vertices[j].x * self.vertices[i].y;
        }
        area / 2.0
    }

    pub fn area(&self) -> FType {
        self.signed_area().abs()
    }

    pub fn center_of_gravity(&self) -> Vector2 {
        let mut cx = 0.0;
        let mut cy = 0.0;
        
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            
            let p = self.vertices[i];
            let np = self.vertices[j];
            cx += (p.x + np.x) * (p.x * np.y - np.x * p.y);
            cy += (p.y + np.y) * (p.x * np.y - np.x * p.y);
        }
        
        let signed_area = self.signed_area();
        return Vector2::new(cx / (6.0 * signed_area), cy / (6.0 * signed_area));
    }

    pub fn massless_inertia(&self) -> FType {
        let mut inertia = 0.0;
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            let p = self.vertices[i];
            let np = self.vertices[j];
            // inertia += (p.x * np.y - np.x * p.y) * (p.x * np.y + 2.0 * p.x * p.y + 2.0 * np.x * np.y + np.x * p.y);
            inertia += (p.x * np.y - np.x * p.y) * (np.x.powi(2) + np.x * p.x + p.x.powi(2) + np.y.powi(2) + np.y * p.y + p.y.powi(2));
        }
        inertia / 12.0
    }

    pub fn transformed(&self, translation: Vector2, rotation: FType) -> Polygon {
        let mut transformed_vertices = Vec::with_capacity(self.vertices.len());
        let rotation_matrix = Matrix2::rotation(rotation);
        
        for vertex in &self.vertices {
            let rotated_vertex = *vertex * rotation_matrix;
            transformed_vertices.push(rotated_vertex + translation);
        }
        
        Polygon::new(transformed_vertices)
    }
}