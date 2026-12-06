use crate::{algebra::vector::Vector2, quality_racing::track::polygon::Polygon};
use bezier_rs::Bezier;

pub fn polygon_to_quadratic_bezier(polygon: &[Vector2]) -> Vec<Bezier> {
    let mut bezier_curves = Vec::new();
    let n = polygon.len();

    if n < 2 {
        return bezier_curves; // Not enough points to form a curve
    }

    for i in (0..n).step_by(1) {
        let p0 = polygon[i];
        let p1 = polygon[(i + 1) % n];
        let p2 = polygon[(i + 2) % n];

        let start = (p0 + p1) * 0.5;
        let end = (p1 + p2) * 0.5;

        // Create a quadratic Bezier curve from p0, p1, and p2
        let bezier = Bezier::from_quadratic_coordinates(
            start.x(),
            start.y(),
            p1.x(),
            p1.y(),
            end.x(),
            end.y(),
        );
        bezier_curves.push(bezier);
    }

    bezier_curves
}

pub fn bezier_to_polygon(bezier_curves: &[Bezier], steps: usize) -> Vec<Vector2> {
    let mut polygon = Vec::new();

    for bezier in bezier_curves {
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let point = bezier.evaluate(bezier_rs::TValue::Parametric(t));
            polygon.push(Vector2::new(point.x, point.y));
        }
    }

    polygon
}

pub fn bezier_to_polygon_dynamic(bezier_curves: &[Bezier], cp_distance: f64) -> (Polygon, Vec<f64>) {
    let mut polygon: Vec<crate::algebra::vector::Vector<2>> = Vec::new();
    let mut radii = Vec::new();

    let mut offset = 0.0;
    for bezier in bezier_curves {
        let arc_length = bezier.length(None);
        let mut distance = offset;

        while distance <= arc_length {
            let t = distance / arc_length;
            assert!(0.0 <= t && t <= 1.0);
            
            let point = bezier.evaluate(bezier_rs::TValue::Euclidean(t));
            let v = Vector2::new(point.x, point.y);
            
            if let Some(last) = polygon.last() {
                let dis = last.distance_to(v);

                if dis > cp_distance * 1.1 {
                    println!("Dis: {}", dis);
                    println!("Moved: {}", distance);
                    println!("Step: {}", cp_distance);
                    println!("Arc: {}", arc_length);
                    println!("t: {}", t);
                    println!();
                }
            }
            
            polygon.push(v);
            radii.push(1.0 / bezier.curvature(bezier_rs::TValue::Euclidean(t)).abs());

            distance += cp_distance;
        }

        offset = distance - arc_length;
    }

    return (Polygon::new(polygon), radii);
}

pub fn polygon_to_walls(polygon: &[Vector2], radius: f64) -> [Polygon; 2] {
    let mut left_wall = Vec::with_capacity(polygon.len());
    let mut right_wall = Vec::with_capacity(polygon.len());

    let n = polygon.len();

    for i in 0..n {
        let p0 = polygon[i];
        let p1 = polygon[(i + 1) % n];
        let p2 = polygon[(i + 2) % n];

        let pl1 = (p1 - p0).perp_left();
        let pl2 = (p2 - p1).perp_left();
        let avg_vector_left_dif = pl1 + pl2;

        let pl1 = (p1 - p0).perp_right();
        let pl2 = (p2 - p1).perp_right();
        let avg_vector_right_dif = pl1 + pl2;

        let left_point = p1 + avg_vector_left_dif.normalized() * radius;
        let right_point = p1 + avg_vector_right_dif.normalized() * radius;
        
        left_wall.push(left_point);
        right_wall.push(right_point);
    }

    [Polygon::new(left_wall), Polygon::new(right_wall)]
}
