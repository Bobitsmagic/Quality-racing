use std::{
    hash::{DefaultHasher, Hash, Hasher},
    ops::Index,
};

use crate::{
    algebra::{algorithms, vector::Vector2},
    gui::{
        colors::RenderColor,
        render_object::{Align, Object2D, TextAlign},
        Vertex,
    },
};

use rkyv::{Archive, Deserialize, Serialize};

#[derive(Archive, Deserialize, Serialize, Clone, Debug)]
pub struct Polygon {
    pub vertices: Vec<Vector2>,
}

impl Polygon {
    pub fn get_hash(&self) -> u64 {
        let mut s = DefaultHasher::new();

        for v in &self.vertices {
            v.get_hash().hash(&mut s);
        }

        return s.finish();
    }

    pub fn new(points: Vec<Vector2>) -> Self {
        Polygon { vertices: points }
    }

    pub fn transform(&mut self, offset: Vector2, scale: Vector2) {
        for v in &mut self.vertices {
            *v = (*v + offset) * scale;
        }
    }

    pub fn regular(n: usize, radius: f64, center: Vector2) -> Self {
        let mut vertices = Vec::with_capacity(n);
        for i in 0..n {
            let angle = 2.0 * std::f64::consts::PI * (i as f64 / n as f64);
            let v = Vector2::from_angle(angle) * radius + center;
            vertices.push(v);
        }
        Polygon { vertices }
    }

    pub fn get_lines(&self) -> impl Iterator<Item = [Vector2; 2]> + use<'_> {
        (0..self.vertices.len()).map(move |i| [self[i], self[i + 1]])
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
            area += v1.determinant(v2);
        }
        area / 2.0
    }

    pub fn center_of_mass(&self) -> Vector2 {
        let mut cx = 0.0;
        let mut cy = 0.0;

        for [v1, v2] in self.get_lines() {
            let cross = v1.determinant(v2);
            cx += (v1.x() + v2.x()) * cross;
            cy += (v1.y() + v2.y()) * cross;
        }

        let area = self.signed_area();

        return Vector2::new(cx, cy) / (6.0 * area);
    }

    pub fn bounding_box(&self) -> [Vector2; 2] {
        let mut min = self.vertices[0];
        let mut max = self.vertices[0];

        for v in &self.vertices {
            min = min.min(v);
            max = max.max(v);
        }

        return [min, max];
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
                if v1 != w1 && v1 != w2 && v2 != w1 && v2 != w2 {
                    //Don't check adjacent edges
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
            if let Some(intersection) =
                algorithms::line_line_intersection(line_start, line_end, v1, v2)
            {
                intersections.push(intersection);
            }
        }

        return intersections;
    }

    pub fn intersections_line_no_vertex(
        &self,
        line_start: Vector2,
        line_end: Vector2,
    ) -> Vec<Vector2> {
        let mut intersections = Vec::new();

        for [v1, v2] in self.get_lines() {
            if v1 == line_start || v1 == line_end || v2 == line_start || v2 == line_end {
                continue; // Skip if the line intersects at a vertex
            }

            if let Some(intersection) =
                algorithms::line_line_intersection(line_start, line_end, v1, v2)
            {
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

                    if v1 != w1 && v1 != w2 && v2 != w1 && v2 != w2 {
                        //Don't check adjacent edges
                        if let Some(intersection) =
                            algorithms::line_line_intersection(v1, v2, w1, w2)
                        {
                            let in_between_count = e2 - e1 - 2;

                            if in_between_count < self.len() / 2 {
                                //Remove all elements between e1 and e2
                                list.append(&mut self.vertices.drain((e1 + 1)..=e2).collect());

                                self.vertices.insert(e1 + 1, intersection);
                            } else {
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

    pub fn find_enclosed_points(&self, start: Vector2, end: Vector2) -> Vec<Vector2> {
        let mut start_index = usize::MAX;
        let mut end_index = usize::MAX;

        for (i, vertex) in self.vertices.iter().enumerate() {
            if *vertex == start {
                start_index = i;
            }
            if *vertex == end {
                end_index = i;
            }
        }

        if start_index == usize::MAX || end_index == usize::MAX {
            return Vec::new(); // Start or end point not found in the polygon
        }

        let mut enclosed_points = Vec::new();
        while start_index != end_index {
            enclosed_points.push(self[start_index]);
            start_index = (start_index + 1) % self.len();
        }
        enclosed_points.push(self[end_index]);

        return enclosed_points;
    }

    pub fn add_line_data(
        &self,
        color: RenderColor,
        vertex_data: &mut Vec<Vertex>,
        index_data: &mut Vec<u32>,
    ) {
        for offset in 0..self.len() {
            index_data.push((offset + vertex_data.len()) as u32);
            index_data.push((((offset + 1) % self.len()) + vertex_data.len()) as u32);
        }
        for &v in &self.vertices {
            vertex_data.push(Vertex::new([v.x() as f32, v.y() as f32, 0.0], color));
        }
    }

    pub fn distance_to_polygon(&self, p: Vector2) -> f64 {
        self.get_lines().fold(f64::MAX, |acc, [p1, p2]| {
            acc.min(algorithms::line_segment_dot_distance(p1, p2, p))
        })
    }
    pub fn add_line_data_heights(
        &self,
        color: RenderColor,
        vertex_data: &mut Vec<Vertex>,
        index_data: &mut Vec<u32>,
        height: &Vec<f64>,
    ) {
        for offset in 0..self.len() {
            index_data.push((offset + vertex_data.len()) as u32);
            index_data.push((((offset + 1) % self.len()) + vertex_data.len()) as u32);
        }
        for (&v, &h) in self.vertices.iter().zip(height) {
            vertex_data.push(Vertex::new(
                [v.x() as f32, v.y() as f32, h as f32 * 0.1],
                color,
            ));
        }
    }

    pub fn triangulate(&self) -> Vec<[Vector2; 3]> {
        let mut triangles = Vec::new();
        let mut poly = Polygon::new(self.vertices.clone());

        if poly.len() < 3 {
            return triangles; // Not enough points to form a triangle
        }

        let area = self.signed_area();
        while poly.len() > 3 {
            let mut found = false;

            for i in 0..poly.len() {
                let v1 = poly[i];
                let v2 = poly[i + 1];
                let v3 = poly[i + 2];

                let d21 = v1 - v2;
                let d23 = v3 - v2;

                let dotp = d21.perp_left().dot(d23);

                if dotp.signum() == area.signum() {
                    continue; // Skip if the triangle is not oriented correctly
                }

                if poly.intersections_line_no_vertex(v1, v3).len() > 0 {
                    continue; // Skip if the triangle intersects with any other edge
                }

                triangles.push([v1, v2, v3]);
                poly.vertices.remove((i + 1) % poly.len());
                found = true;
                break;
            }

            if !found {
                break; // No more ears found
            }
        }

        // Add the last triangle
        if poly.len() == 3 {
            triangles.push([poly[0], poly[1], poly[2]]);
        }

        triangles
    }

    pub fn render(
        &self,
        circle_radius: f64,
        circle_color: RenderColor,
        line_color: RenderColor,
    ) -> Vec<Object2D> {
        let mut objects = Vec::new();

        // Render vertices as circles
        for vertex in &self.vertices {
            objects.push(Object2D::Circle {
                pos: *vertex,
                radius: circle_radius,
                color: circle_color.clone(),
            });
        }

        // Render edges as lines
        for [v1, v2] in self.get_lines() {
            objects.push(Object2D::Line {
                start: v1,
                end: v2,
                color: line_color.clone(),
            });
        }

        objects
    }

    pub fn enumerate_vertices(&self, color: RenderColor, size: u32) -> Vec<Object2D> {
        let mut objects = Vec::new();
        for (i, vertex) in self.vertices.iter().enumerate() {
            objects.push(Object2D::Text {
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
