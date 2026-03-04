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

pub fn bezier_to_polygon_dynamic(bezier_curves: &[Bezier], steps: usize) -> (Polygon, Vec<f64>) {
    let mut polygon = Vec::new();
    let mut radii = Vec::new();

    for bezier in bezier_curves {
        let p1 = bezier.start();
        let p2 = bezier.end();

        let hand = bezier.handles.clone();

        let pc = match hand {
            bezier_rs::BezierHandles::Quadratic { handle } => handle,
            _ => {
                panic!();
            }
        };

        let start = Vector2::new(p1.x, p1.y);
        let end = Vector2::new(p2.x, p2.y);
        let handle = Vector2::new(pc.x, pc.y);

        let d1 = (start - handle).normalized();
        let d2 = (end - handle).normalized();

        let angle = d1.dot(d2).acos();
        // let angle = d1.angle() - d2.angle();

        // let dstep = steps as f64 - (angle / std::f64::consts::PI * (steps - 2) as f64);
        let dstep = bezier.length(Some(100)) * 0.5;
    
        let mut list = Vec::new();
        for i in 0..dstep as usize {
            let t = i as f64 / dstep;
            let point = bezier.evaluate(bezier_rs::TValue::Euclidean(t));
            polygon.push(Vector2::new(point.x, point.y));
            
            list.push(Vector2::new(point.x, point.y));
            radii.push(1.0 / bezier.curvature(bezier_rs::TValue::Euclidean(t)).abs());
        }
        
        let mut estimated_length = 0.0;
        for w in list.windows(2) {
            estimated_length += w[0].distance_to(w[1]);
        }
        
        println!("Length: {:.3} Estimated: {:.3}", pc.length(), estimated_length);

    }

    return (Polygon::new(polygon), radii);
}

pub fn polygon_to_walls(polygon: &[Vector2], radius: f64) -> [Polygon; 2] {
    let mut walls = [Vec::new(), Vec::new()];
    let n = polygon.len();

    for i in 0..n {
        let p0 = polygon[i];
        let p1 = polygon[(i + 1) % n];
        let p2 = polygon[(i + 2) % n];

        let angle1 = (p0 - p1).angle();
        let angle2 = (p2 - p1).angle();

        let avg_angle = (angle1 + angle2) / 2.0;

        // if angle1.signum() == angle2.signum() {
        //     avg_angle += std::f64::consts::PI; // Adjust the angle to avoid sharp turns
        // }

        let angle_wall = Vector2::from_angle(avg_angle) * radius;
        let perp_left = (p1 - p0).perp_left();

        let inside_point = p1 + angle_wall;
        let outside_point = p1 - angle_wall;

        if angle_wall.dot(perp_left) < 0.0 {
            // If the inside point is on the wrong side, swap them
            walls[0].push(outside_point);
            walls[1].push(inside_point);
        } else {
            // Otherwise, keep the order
            walls[0].push(inside_point);
            walls[1].push(outside_point);
        }
    }

    let [w1, w2] = walls;

    [Polygon::new(w1), Polygon::new(w2)]
}
