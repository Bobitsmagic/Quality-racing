use super::vector2::Vector2;

pub fn line_line_intersection(p1: Vector2, p2: Vector2, p3: Vector2, p4: Vector2) -> Option<Vector2> {
    let d1 = p2 - p1;
    let d2 = p4 - p3;

    let (t, u) = match ray_intersection(p1, d1, p3, d2) {
        Some((t, u)) => (t, u),
        None => return None,
    };

    if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 {
        return Some(p1 + d1 * t);
    }

    return None;
}

pub fn ray_intersection(p1: Vector2, d1: Vector2, p2: Vector2, d2: Vector2) -> Option<(f64, f64)> { 
    let det = d1.x * d2.y - d1.y * d2.x;

    if det == 0.0 {
        // println!("Lines are parallel: {:?} {:?}", d1, d2);
        return None; // lines are parallel
    }

    let x_dif = p1.x - p2.x;
    let y_dif = p1.y - p2.y;

    let t = -(x_dif * d2.y - y_dif * d2.x) / det;
    let u = (y_dif * d1.x - x_dif * d1.y) / det;

    return Some((t, u));
}