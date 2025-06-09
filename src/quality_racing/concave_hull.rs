use crate::{algebra::{algorithms, vector2::Vector2}, geometry::line::PointLine, gui::{colors::{BLUE, GREEN, RED, WHITE}, render_object::RenderObject, render_state::RenderState}};

pub fn concave_hull(point_list: &Vec<Vector2>, k: usize, render_states: &mut Vec<RenderState>) -> Option<Vec<Vector2>> {
    let mut dataset = point_list.clone();
    let first_point = *point_list.iter().min_by(|a, b| a.y.partial_cmp(&b.y).unwrap()).unwrap();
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
            let last_point = if cpoints[i - 1] == current_point { 1 } else { 0 };

            let mut j = 2;
            its = false;
            while !its && j < hull.len() - last_point {
                if !(cpoints[i - 1] == first_point && hull[step - 2 - j] == first_point) {
                    its = algorithms::line_line_intersection(
                        &PointLine::new(hull[step - 2], cpoints[i - 1]),
                        &PointLine::new(hull[step - 2 - j], hull[step - j - 1])).is_some(); 
                }

                j += 1;
            }
        }

        if its {
            // return Some(hull); // If we found an intersection, return the hull
            return None
        }

        render_states.push(get_render_state(&point_list, &hull, &cpoints, cpoints[i - 1], current_point, prev_angle));

        current_point = cpoints[i - 1];
        hull.push(current_point);
        prev_angle = (hull[step - 2] - hull[step - 1]).angle();
        dataset.retain(|&p| p != current_point);
        step += 1;
    }

    hull.pop();

    return Some(hull);
}

pub fn get_render_state(all_points: &Vec<Vector2>, current_hull: &Vec<Vector2>, neighbours: &Vec<Vector2>, next_point: Vector2, current_point: Vector2, prev_angle: f64) -> RenderState {
    let mut render_state = RenderState::new();

    for &point in all_points {
        render_state.add_object(RenderObject::Circle {
            pos: point,
            radius: 3.0,
            color: WHITE,
        });
    }

    for i in 1..current_hull.len() {
        render_state.add_object(RenderObject::Line {
            start: current_hull[i - 1],
            end: current_hull[i],
            color: BLUE,
        });
    }

    
    let mut index = 0;
    for &point in current_hull {
        render_state.add_object(RenderObject::Circle {
            pos: point,
            radius: 5.0,
            color: BLUE,
        });

        render_state.add_object(RenderObject::Text {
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

    index = 0;
    for &point in neighbours {
        render_state.add_object(RenderObject::Circle {
            pos: point,
            radius: 5.0,
            color: RED,
        });

        let abs_angle = (point - current_point).abs_angle();
        
        let mut angle = (point - current_point).angle() - prev_angle;
        while angle < 0.0 {
            angle += std::f64::consts::PI * 2.0;
        }
        // if angle < prev_angle {
        //     angle += std::f64::consts::PI * 2.0;
        // }

        // render_state.add_object(RenderObject::Text {
        //     pos: point,
        //     text: format!("{}: abs: {:.0}° rel: {:.0}°", index.to_string(), abs_angle / std::f64::consts::PI * 180.0, angle / std::f64::consts::PI * 180.0),
        //     color: RED,
        //     text_align: crate::gui::render_object::TextAlign {
        //         vertical: crate::gui::render_object::Align::Min,
        //         horizontal: crate::gui::render_object::Align::Min,
        //     },
        //     font_size: 20,
        // });

        index += 1;
    }

    render_state.add_object(RenderObject::Circle {
        pos: next_point,
        radius: 5.0,
        color: GREEN,
    });
    
    return render_state;
}

pub fn k_nearest_neighbors(point_list: &Vec<Vector2>, k: usize, target: Vector2) -> Vec<Vector2> {
    let mut distances: Vec<(Vector2, f64)> = point_list.iter()
        .map(|&p| (p, (p - target).length()))
        .collect(); //gay
    
    distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    
    distances.iter().take(k).map(|&(point, _)| point).collect()
}