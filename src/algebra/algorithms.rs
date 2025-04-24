use std::vec;

use crate::{constants::types::FType, geometry::{line::{PointLine, RayLine}, polygon::Polygon}};

use super::vector2::Vector2;

pub fn line_line_intersection(l1: &PointLine, l2: &PointLine) -> Option<Vector2> {
    let r1 = l1.to_ray_line();
    let r2 = l2.to_ray_line();

    let (t, u) = match ray_intersection(&r1, r2) {
        Some((t, u)) => (t, u),
        None => return None,
    };

    if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 {
        return Some(l1.start + l1.direction() * t);
    }

    // println!("Outside of segment: t: {} u: {}", t, u);

    return None;

    // let det = d1.x * d2.y - d1.y * d2.x;

    // if det == 0.0 {
    //     return None; //Lines are parallel
    // }

    // let b1 = l1.start.x * l1.end.y - l1.start.y * l1.end.x;
    // let b2 = l2.start.x * l2.end.y - l2.start.y * l2.end.x;

    // let x = (b1 * d2.x - b2 * d1.x) / det;
    // let y = (b1 * d2.y - b2 * d1.y) / det;

    // let min = l1.start.min(l1.end);
    // let max = l1.start.max(l1.end); 

    // if  x >= min.x && 
    //     x <= max.x && 
    //     y >= min.y &&
    //     y <= max.y {

    //     Some(Vector2::new(x, y))
    // } else {
    //     //Outside of segment
    //     println!("Outside of segment: ({}, {}) x: {} to {} y: {} to {}", x, y, min.x, max.x, min.y, max.y);
    //     None
    // }
}

pub fn ray_intersection(r1: &RayLine, r2: RayLine) -> Option<(FType, FType)> { 
    let d1 = r1.direction;
    let d2 = r2.direction;

    let det = d1.x * d2.y - d1.y * d2.x;

    if det == 0.0 {
        // println!("Lines are parallel: {:?} {:?}", d1, d2);
        return None; // lines are parallel
    }

    let x_dif = r1.start.x - r2.start.x;
    let y_dif = r1.start.y - r2.start.y;

    let t = -(x_dif * d2.y - y_dif * d2.x) / det;
    let u = (y_dif * d1.x - x_dif * d1.y) / det;

    return Some((t, u));
}

pub fn circle_intersection(c1: Vector2, r1: FType, c2: Vector2, r2: FType) -> Vec<Vector2> {
    let d = (c2 - c1).length();

    if d > r1 + r2 || d < (r1 - r2).abs() {
        return Vec::new(); // No intersection
    }

    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).sqrt();

    let p = c1 + (c2 - c1) * (a / d);

    let delta = Vector2::new(h * (c2.y - c1.y) / d, -h * (c2.x - c1.x) / d);

    if delta.length_squared() == 0.0 {
        return vec![p]; // One intersection point (tangent)
    }

    return vec![p + delta, p - delta]; // Two intersection points
}

pub fn circle_ray_intersection(c: Vector2, r: FType, ray: RayLine) -> Vec<FType> {
    let new_org = ray.start - c;

    // println!("new_org: {:?}", new_org);
    // println!("ray start: {:?}", ray.start);
    // println!("ray dir: {:?}", ray.direction);

    let p_half = new_org.dot(ray.direction) / ray.direction.length_squared();
    let q = (new_org.length_squared() - r * r) / ray.direction.length_squared();

    let discriminant = p_half * p_half - q;

    // println!("p_half: {} q: {} discriminant: {}", p_half, q, discriminant);

    if discriminant < 0.0 {
        return Vec::new(); // No intersection
    }

    let t_list = if discriminant == 0.0 {
        vec![-p_half]
    } else {
        let sqrt_discriminant = discriminant.sqrt();
        vec![-p_half + sqrt_discriminant, -p_half - sqrt_discriminant]
    };

    return t_list;
}   

pub fn circle_line_intersection(c: Vector2, r: FType, line: PointLine) -> Vec<Vector2> {
    let ray = RayLine::new(line.start, line.direction());

    let t_list = circle_ray_intersection(c, r, ray);

    let mut ret = Vec::new();

    for t in t_list {
        // println!("t: {}", t);

        if t >= 0.0 && t <= 1.0 {
            let intersection = line.start + line.direction() * t;
            ret.push(intersection);
        }
    }

    return ret;
}

pub fn polygon_intersections(polygon1: &Polygon, polygon2: &Polygon) -> Vec<Vector2> {
    let mut ret = Vec::new();

    // println!("Polygon 1: {:?}", polygon1.vertices);
    // println!("Polygon 2: {:?}", polygon2.vertices);

    for i in 0..polygon1.vertices.len() {
        let line1 = PointLine::new(polygon1.vertices[i], polygon1.vertices[(i + 1) % polygon1.vertices.len()]);
        for j in 0..polygon2.vertices.len() {
            let line2 = PointLine::new(polygon2.vertices[j], polygon2.vertices[(j + 1) % polygon2.vertices.len()]);
            if let Some(intersection) = line_line_intersection(&line1, &line2) {
                ret.push(intersection);
            }
        }
    }
    
    return ret;
}

pub fn line_polygon_intersection(line: &PointLine, polygon: &Polygon) -> Vec<Vector2> {
    let mut ret = Vec::new();

    for i in 0..polygon.vertices.len() {
        let line1 = PointLine::new(polygon.vertices[i], polygon.vertices[(i + 1) % polygon.vertices.len()]);
        if let Some(intersection) = line_line_intersection(line, &line1) {
            ret.push(intersection);
        }
    }

    println!("Line: {:?} Polygon: {:?}", vec![line.start, line.end], polygon.vertices);
    // println!("Intersections: {:?}", ret);

    return ret;
}

pub fn circle_polygon_intersection(circle: Vector2, radius: FType, polygon: &Polygon) -> Vec<Vector2> {
    let mut ret = Vec::new();

    for i in 0..polygon.vertices.len() {
        let line1 = PointLine::new(polygon.vertices[i], polygon.vertices[(i + 1) % polygon.vertices.len()]);

        for int in circle_line_intersection(circle, radius, line1) {
            ret.push(int);
        }
    }

    return ret;
}