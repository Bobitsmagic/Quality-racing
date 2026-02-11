use crate::algebra::matrix::Matrix2;

use super::vector::Vector2;

pub fn line_line_intersection(
    p1: Vector2,
    p2: Vector2,
    p3: Vector2,
    p4: Vector2,
) -> Option<Vector2> {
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
    // let det = d1.x * d2.y - d1.y * d2.x;
    let det = Matrix2::new([d1, d2]).determinant();

    if det == 0.0 {
        return None; // lines are parallel
    }

    let dif = p1 - p2;

    // let t = -(x_dif * d2.y - y_dif * d2.x) / det;
    let t = Matrix2::new([d2, dif]).determinant() / det;
    // let u = (y_dif * d1.x - x_dif * d1.y) / det;
    let u = Matrix2::new([d1, dif]).determinant() / det;

    return Some((t, u));
}

//https://en.wikipedia.org/wiki/Distance_from_a_point_to_a_line
pub fn extended_line_dot_distance(l1: Vector2, l2: Vector2, p: Vector2) -> f64 {
    let dif = l2 - l1;

    let nomi = Matrix2::new([p, dif]).determinant() + Matrix2::new([l2, l1]).determinant();

    let deno = dif.length();

    return nomi.abs() / deno;
}

pub fn line_segment_dot_distance(l1: Vector2, l2: Vector2, p: Vector2) -> f64 {
    let dif = l2 - l1;

    if dif.squared_length() < 0.0000001 {
        return l1.distance_to(&p);
    }

    let orth = dif.perp_left();

    let (t, _) = ray_intersection(l1, dif, p, orth).unwrap();

    if t >= 0.0 && t <= 1.0 {
        return (l1 + t * dif - p).length();
    } else {
        return l1.distance_to(&p).min(l2.distance_to(&p));
    }
}
