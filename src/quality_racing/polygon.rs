use std::ops::Index;

use crate::{algebra::{algorithms, vector2::Vector2}, gui::{colors::RenderColor, render_object::{Align, RenderObject, TextAlign}}};

pub struct Polygon {
    pub vertices: Vec<Vector2>
}

impl Polygon {
    pub fn new(points: Vec<Vector2>) -> Self {
        Polygon { vertices: points }
    }

    pub fn regular(n: usize, radius: f64, center: Vector2) -> Self {
        let mut vertices = Vec::with_capacity(n);
        for i in 0..n {
            let angle = 2.0 * std::f64::consts::PI * (i as f64 / n as f64);
            let x = center.x + radius * angle.cos();
            let y = center.y + radius * angle.sin();
            vertices.push(Vector2::new(x, y));
        }
        Polygon { vertices }
    }

    pub fn get_lines(&self) -> impl Iterator<Item = [Vector2; 2]> + use<'_> {
        (0..self.vertices.len()).map(move |i| {
            [self[i], self[i + 1]]
        })
    }

    pub fn get_triples(&self) -> impl Iterator<Item = (Vector2, Vector2, Vector2)> + use<'_> {
        (0..self.vertices.len()).map(move |i| {
            let v1 = self[i];
            let v2 = self[i + 1];
            let v3 = self[i + 2];
            (v1, v2, v3)
        })
    }

    pub fn len(&self) -> usize {
        self.vertices.len()
    }

    pub fn signed_area(&self) -> f64 {
        let mut area = 0.0;
        for [v1, v2] in self.get_lines() {
            area += v1.x * v2.y - v2.x * v1.y;
        }
        area / 2.0
    }

    pub fn area(&self) -> f64 {
        self.signed_area().abs()
    }

    pub fn is_clockwise(&self) -> bool {
        self.signed_area() < 0.0
    }

    pub fn path_length(&self) -> f64 {
        let mut length = 0.0;
        for [v1, v2] in self.get_lines() {
            length += (v1 - v2).length();
        }
        length
    }

    pub fn self_intersections(&self) -> Vec<Vector2> {
        let mut intersections = Vec::new();
        
        for [v1, v2] in self.get_lines() {
            for [w1, w2] in self.get_lines() {
                if v1 != w1 && v1 != w2 && v2 != w1 && v2 != w2 { //Don't check adjacent edges
                    if let Some(intersection) = algorithms::line_line_intersection(v1, v2, w1, w2) {
                        intersections.push(intersection);
                    }
                }
            }
        }

        return intersections;
    }

    pub fn has_self_intersections(&self) -> bool {
        !self.self_intersections().is_empty()
    }

    pub fn intersections_line(&self, line_start: Vector2, line_end: Vector2) -> Vec<Vector2> {
        let mut intersections = Vec::new();
        
        for [v1, v2] in self.get_lines() {
            if let Some(intersection) = algorithms::line_line_intersection(line_start, line_end, v1, v2) {
                intersections.push(intersection);
            }
        }

        return intersections;
    }

    pub fn intersections_polygon(&self, other: &Polygon) -> Vec<Vector2> {
        let mut intersections = Vec::new();
        
        for [v1, v2] in self.get_lines() {
            for [w1, w2] in other.get_lines() {
                if let Some(intersection) = algorithms::line_line_intersection(v1, v2, w1, w2) {
                    intersections.push(intersection);
                }
            }
        }

        return intersections;
    }

    //SLOW
    pub fn contains_point(&self, p1: Vector2) -> bool {
        let mut count = 0;
        let p2 = p1 + Vector2::new(1e10, 0.0); // A point far to the right of p1
        
        for [v1, v2] in self.get_lines() {
            if algorithms::line_line_intersection(p1, p2, v1, v2).is_some() {
                count += 1;
            }
        }

        count % 2 == 1
    }

    //Returns all removed points
    pub fn remove_self_intersections(&mut self) -> Vec<Vector2> { 
        let mut list = Vec::new();
        loop {
            let mut removed = false;

            let edges = self.get_lines().collect::<Vec<_>>();

            for e1 in 0..edges.len() {
                let [v1, v2] = edges[e1]; 
                for e2 in (e1 + 2)..edges.len() {
                    let [w1, w2] = edges[e2];
                    
                    if v1 != w1 && v1 != w2 && v2 != w1 && v2 != w2 { //Don't check adjacent edges
                        if let Some(intersection) = algorithms::line_line_intersection(v1, v2, w1, w2) {
                            let in_between_count = e2 - e1 - 2;

                            
                            if in_between_count < self.len() / 2 {
                                //Remove all elements between e1 and e2
                                list.append(&mut self.vertices.drain((e1 + 1)..=e2).collect());

                                self.vertices.insert(e1 + 1, intersection);
                            }
                            else {
                                //Remove all elements from e2 to end and from start to e1
                                list.append(&mut self.vertices.drain((e2 + 1)..).collect());
                                list.append(&mut self.vertices.drain(0..=e1).collect());

                                self.vertices.push(intersection);
                            }

                            removed = true;
                            break; 
                        }
                    }
                }

                if removed {
                    break;
                }                
            }

            if !removed {
                break;
            }
        }

        return list;
    }

    pub fn render(&self, circle_radius: f64, circle_color: RenderColor, line_color: RenderColor) -> Vec<RenderObject> {
        let mut objects = Vec::new();

        // Render vertices as circles
        for vertex in &self.vertices {
            objects.push(RenderObject::Circle {
                pos: *vertex,
                radius: circle_radius,
                color: circle_color.clone(),
            });
        }

        // Render edges as lines
        for [v1, v2] in self.get_lines() {
            objects.push(RenderObject::Line {
                start: v1,
                end: v2,
                color: line_color.clone(),
            });
        }

        objects
    }

    pub fn enumerate_vertices(&self, color: RenderColor, size: u32) -> Vec<RenderObject> {
        let mut objects = Vec::new();
        for (i, vertex) in self.vertices.iter().enumerate() {
            objects.push(RenderObject::Text {
                pos: *vertex,
                text: i.to_string(),
                color: color,
                text_align: TextAlign {
                    vertical: Align::Min,
                    horizontal: Align::Center,
                },
                font_size: size,
            });
        }
        objects
    }
}

impl Index<usize> for Polygon {
    type Output = Vector2;

    fn index(&self, index: usize) -> &Self::Output {
        &self.vertices[index % self.vertices.len()]
    }
}