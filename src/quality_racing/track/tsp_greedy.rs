use crate::algebra::vector::Vector2;

pub fn tsp_greedy(points: &Vec<Vector2>) -> Vec<Vector2> {
    let mut next = rubber_band(points);

    loop {
        let red = swap_edges_for_cluster(0, points, &mut next);

        if red <= 0.0 {
            break;
        }
    }

    let mut ret = Vec::new();
    for i in iterate_cluster(&next, 0) {
        ret.push(points[i]);
    }
    return ret;
}

pub fn rubber_band(points: &Vec<Vector2>) -> Vec<usize> {
    let center: Vector2 = points.iter().fold(Vector2::zero(), |acc, x| acc + *x);

    //Find first point
    let mut start_index = usize::MAX;
    let mut cloest_distance = f64::MAX;
    for (i, p) in points.iter().enumerate() {
        let d = p.distance_to(center);
        
        if d < cloest_distance {
            cloest_distance = d;
            start_index = i;
        }
    }

    //Find second point
    let mut second_index = usize::MAX;
    cloest_distance = f64::MAX;
    for i in 0..points.len() {
        let d = points[i].distance_to(points[start_index]);
        
        if d < cloest_distance {
            cloest_distance = d;
            second_index = i;
        }
    }

    let mut next = vec![usize::MAX; points.len()];

    next[second_index] = start_index;
    next[start_index] = second_index;

    loop {
        let mut min_distance = f64::MAX;
        let mut best_insert = usize::MAX;
        let mut best_new = usize::MAX;

        for first in iterate_cluster(&next, start_index) {
            let p1 = points[first];
            let second = next[first];
            let p2 = points[second];
            let sub = p2.distance_to(p1);

            for c_index in 0..points.len() {
                if next[c_index] != usize::MAX {
                    continue;
                }

                let p3 = points[c_index];
                let extra = p1.distance_to(p3) + p3.distance_to(p2) - sub;

                if extra < min_distance {
                    min_distance = extra;
                    best_insert = first;
                    best_new = c_index;
                }
            }
        }

        if min_distance == f64::MAX {
            break;
        }

        let end = next[best_insert];
        next[best_insert] = best_new;
        next[best_new] = end;
    }

    return next;
}

pub fn swap_edges_for_cluster(start: usize, points: &Vec<Vector2>, next: &mut Vec<usize>) -> f64 {
    let mut edge1 = [usize::MAX; 2];
    let mut edge2 = [usize::MAX; 2];
    let mut best_reduction = f64::MIN;

    //Forall elements of the loop
    for a in iterate_cluster(&next, start) {
        let b = next[a];

        let pa = points[a];
        let pb = points[b];

        //For all elements of the loop
        for c in iterate_cluster(&next, start) {
            let d = next[c];
            if c != a && c != b && d != a && d != b {
                let pc = points[c];
                let pd = points[d];

                let current_distance = pa.distance_to(pb) + pc.distance_to(pd);
                let new_distance = pa.distance_to(pc) + pb.distance_to(pd);

                if new_distance < current_distance {
                    let reduction = current_distance - new_distance;

                    if reduction > best_reduction {
                        best_reduction = reduction;
                        edge1 = [a, b];
                        edge2 = [c, d];
                    }
                }
            }
        }
    }

    //No further improvement -> open new loop
    if best_reduction == f64::MIN {
        return best_reduction;
    }

    let [a, b] = edge1;
    let [c, d] = edge2;

    next[c] = b;
    //Reverse order
    let mut index = b;
    let mut pred = c;

    loop {
        let suc = next[index];
        next[index] = pred;
        pred = index;
        index = suc;

        if index == b {
            break;
        }
    }

    next[a] = c;
    next[b] = d;

    return best_reduction;
}

pub fn iterate_cluster(next: &Vec<usize>, start: usize) -> impl Iterator<Item = usize> + use<'_> {
    let mut index = start;
    let mut looped = false;
    return std::iter::from_fn(move || {
        let current = index;
        index = next[index];

        if current == start {
            if looped {
                return None;
            }

            looped = true;
        }

        return Some(current);
    });
}