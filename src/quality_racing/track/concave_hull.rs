use crate::{
    algebra::{algorithms::{self, line_segment_dot_distance}, vector::Vector2}, gui::{
        colors::{BLUE, GREEN, RED, WHITE},
        render_object::Object2D,
        render_state::RenderState,
    },
};

pub fn calculate_concave_hull(
    point_list: &Vec<Vector2>,
    k: usize,
    render_states: &mut Vec<RenderState>,
) -> Option<Vec<Vector2>> {
    let mut dataset = point_list.clone();
    let first_point = *point_list
        .iter()
        .min_by(|a, b| a.y().partial_cmp(&b.y()).unwrap())
        .unwrap();
    let mut hull = vec![first_point];
    let mut current_point = first_point;
    dataset.retain(|&p| p != current_point);

    let mut prev_angle = 0.0;
    let mut step = 2;

    while ((current_point != first_point) || step == 2) && dataset.len() > 0 {
        if step == 5 {
            dataset.push(first_point);
        }

        let mut cpoints = k_nearest_neighbors(&dataset, k, current_point);

        cpoints.sort_by(|a, b| {
            let mut angle_a = (*a - current_point).angle() - prev_angle;
            while angle_a < 0.0 {
                angle_a += std::f64::consts::PI * 2.0;
            }

            let mut angle_b = (*b - current_point).angle() - prev_angle;
            while angle_b < 0.0 {
                angle_b += std::f64::consts::PI * 2.0;
            }

            angle_a.partial_cmp(&angle_b).unwrap()
        });

        let mut its = true;
        let mut i = 0;
        while its && i < cpoints.len() {
            i += 1;
            let last_point = if cpoints[i - 1] == current_point {
                1
            } else {
                0
            };

            let mut j = 2;
            its = false;
            while !its && j < hull.len() - last_point {
                if !(cpoints[i - 1] == first_point && hull[step - 2 - j] == first_point) {
                    its = algorithms::line_line_intersection(
                        hull[step - 2],
                        cpoints[i - 1],
                        hull[step - 2 - j],
                        hull[step - j - 1],
                    )
                    .is_some();
                }

                j += 1;
            }
        }

        if its {
            // return Some(hull); // If we found an intersection, return the hull
            return None;
        }

        render_states.push(get_render_state(
            &point_list,
            &hull,
            &cpoints,
            cpoints[i - 1],
        ));

        current_point = cpoints[i - 1];
        hull.push(current_point);
        prev_angle = (hull[step - 2] - hull[step - 1]).angle();
        dataset.retain(|&p| p != current_point);
        step += 1;
    }

    hull.pop();

    return Some(hull);
}

pub fn get_render_state(
    all_points: &Vec<Vector2>,
    current_hull: &Vec<Vector2>,
    neighbours: &Vec<Vector2>,
    next_point: Vector2,
) -> RenderState {
    let mut render_state = RenderState::new();

    for &point in all_points {
        render_state.add_object(Object2D::Circle {
            pos: point,
            radius: 3.0,
            color: WHITE,
        });
    }

    for i in 1..current_hull.len() {
        render_state.add_object(Object2D::Line {
            start: current_hull[i - 1],
            end: current_hull[i],
            color: BLUE,
        });
    }

    let mut index = 0;
    for &point in current_hull {
        render_state.add_object(Object2D::Circle {
            pos: point,
            radius: 5.0,
            color: BLUE,
        });

        render_state.add_object(Object2D::Text {
            pos: point,
            text: index.to_string(),
            color: WHITE,
            text_align: crate::gui::render_object::TextAlign {
                vertical: crate::gui::render_object::Align::Min,
                horizontal: crate::gui::render_object::Align::Min,
            },
            font_size: 30,
        });

        index += 1;
    }

    for &point in neighbours {
        render_state.add_object(Object2D::Circle {
            pos: point,
            radius: 5.0,
            color: RED,
        });
    }

    render_state.add_object(Object2D::Circle {
        pos: next_point,
        radius: 5.0,
        color: GREEN,
    });

    return render_state;
}

pub fn k_nearest_neighbors(point_list: &Vec<Vector2>, k: usize, target: Vector2) -> Vec<Vector2> {
    let mut distances: Vec<(Vector2, f64)> = point_list
        .iter()
        .map(|&p| (p, (p - target).length()))
        .collect(); //gay

    distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    distances.iter().take(k).map(|&(point, _)| point).collect()
}

pub fn fix_hairpin(polygon: &mut Vec<Vector2>, max_angle: f64, width: f64) {
    // let mut list = Vec::new();
    for i in 0..polygon.len() {
        let prev = polygon[i];
        let current = polygon[(i + 1) % polygon.len()];
        let next = polygon[(i + 2) % polygon.len()];

        let d1 = (current - prev).normalized();
        let d2 = (current - next).normalized();

        let angle = d1.dot(d2).acos();

        if angle < max_angle {
            let delta = d2.perp_left() * width;

            let new_point = current - delta;

            polygon.insert((i + 1) % polygon.len(), new_point);
            // list.push(new_point);
        }
    }

    // polygon.clear();
    // for point in list {
    //     polygon.push(point);
    // }
}

pub fn fix_self_intersection_points(polygon: &mut Vec<Vector2>) {
    for i in 0..polygon.len() {
        let p1 = polygon[i];
        let p2 = polygon[(i + 1) % polygon.len()];

        for offset in 2..polygon.len() - 2 {
            let j = (i + offset) % polygon.len();

            let p3 = polygon[j];
            let p4 = polygon[(j + 1) % polygon.len()];

            if algorithms::line_line_intersection(p1, p2, p3, p4).is_some() {
                // Handle intersection
                // For simplicity, we can just remove the point at j
                polygon.remove(j);

                fix_self_intersection_points(polygon); // Recursively fix any new intersections
                return;
            }
        }
    }
}

pub fn fix_self_intersection(polygon: &mut Vec<Vector2>) {
    for i in 0..polygon.len() {
        let p1 = polygon[i];
        let p2 = polygon[(i + 1) % polygon.len()];

        let max_step = (polygon.len() - 2).min(50); // Avoid self-intersecting with the next two points
        for offset in 2..max_step {
            let j = (i + offset) % polygon.len();

            let p3 = polygon[j];
            let p4 = polygon[(j + 1) % polygon.len()];

            let res = algorithms::line_line_intersection(p1, p2, p3, p4);
            if let Some(inter) = res {
                // Handle intersection
                // For simplicity, we can just remove the point at j
                let mut indices = Vec::new();
                for d in 1..=offset {
                    let idx = (i + d) % polygon.len();
                    indices.push(idx);
                }

                indices.sort();
                for idx in indices.iter().rev() {
                    polygon.remove(*idx);
                }

                polygon.insert((i + 1) % polygon.len(), inter);

                fix_self_intersection(polygon); // Recursively fix any new intersections

                return;
            }
        }
    }
}

pub fn has_self_intersection(polygon: &Vec<Vector2>) -> bool {
    for i in 0..polygon.len() {
        let p1 = polygon[i];
        let p2 = polygon[(i + 1) % polygon.len()];

        for offset in 2..polygon.len() - 2 {
            let j = (i + offset) % polygon.len();

            let p3 = polygon[j];
            let p4 = polygon[(j + 1) % polygon.len()];

            if algorithms::line_line_intersection(p1, p2, p3, p4).is_some() {
                return true;
            }
        }
    }

    false
}

pub fn find_shortcut(
    racing_line: &Vec<Vector2>,
    left_wall: &Vec<Vector2>,
    right_wall: &Vec<Vector2>,
    max_distance: f64,
) -> Option<(Vector2, Vector2)> {
    let mut full_length = 0.0;
    for i in 0..racing_line.len() - 1 {
        full_length += (racing_line[i + 1] - racing_line[i]).length();
    }

    for i in 0..racing_line.len() - 1 {
        let start = racing_line[i];

        for offset in 2..racing_line.len() {
            let mut distance = 0.0;

            for d in 1..=offset {
                distance += (racing_line[(i + d) % racing_line.len()]
                    - racing_line[(i + d - 1) % racing_line.len()])
                .length();
            }

            if distance > full_length / 2.0 {
                distance = full_length - distance; // If the distance is more than half the length, use the other direction
            }

            if distance < max_distance {
                continue; // Skip if the distance is less than the maximum allowed distance
            }

            let j = (i + offset) % racing_line.len();
            let end = racing_line[j];

            let cut_length = (start - end).length();

            if distance - cut_length < max_distance {
                continue;
            }

            let mut has_intersection = false;
            for i in 0..left_wall.len() - 1 {
                let left_start = left_wall[i];
                let left_end = left_wall[(i + 1) % left_wall.len()];

                if algorithms::line_line_intersection(start, end, left_start, left_end).is_some() {
                    has_intersection = true;
                    break;
                }
            }

            for i in 0..right_wall.len() - 1 {
                let right_start = right_wall[i];
                let right_end = right_wall[(i + 1) % right_wall.len()];

                if algorithms::line_line_intersection(start, end, right_start, right_end).is_some()
                {
                    has_intersection = true;
                    break;
                }
            }

            if !has_intersection {
                println!(
                    "Offset {} distance {:.3} cut dist {:.3} Reduced {:.3}",
                    offset,
                    distance,
                    cut_length,
                    distance - cut_length
                );
                return Some((start, end)); // Found a valid shortcut
            }
        }
    }

    return None; // No valid shortcut found
}

pub fn delete_close_points(polygon: &mut Vec<Vector2>, threshold: f64) {
    let mut i = 0;
    while i < polygon.len() {
        let current = polygon[i];
        let next = polygon[(i + 1) % polygon.len()];

        if (current - next).length() < threshold {
            polygon.remove((i + 1) % polygon.len());
            if i > 0 {
                i -= 1; // Move back to check the new point at the same index
            }
        } else {
            i += 1; // Move to the next point
        }
    }
}

pub fn delete_close_points_skip(polygon: &mut Vec<Vector2>, threshold: f64) {
    let mut i = 0;
    while i < polygon.len() {
        let current = polygon[i];
        let next = polygon[(i + 2) % polygon.len()];

        if (current - next).length() < threshold {
            polygon.remove((i + 2) % polygon.len());
            if i > 0 {
                i -= 1; // Move back to check the new point at the same index
            }
        } else {
            i += 1; // Move to the next point
        }
    }
}

pub fn delete_point_on_line(polygon: &mut Vec<Vector2>, threshold: f64) {
    loop {
        let count = polygon.len();

        for i in (0..count).rev() {
            let target = polygon[i];
            for j in 0..polygon.len() {
                let k = (j + 1) % polygon.len();
                if i == j || i == k {
                    continue;
                }

                let p1 = polygon[j];
                let p2 = polygon[k];

                let dis = line_segment_dot_distance(p1, p2, target);
                if dis < threshold {

                    polygon.remove(i);
                    break;
                }
            }
        }

        if polygon.len() == count {
            break;
        }
    }
}