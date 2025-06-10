use crate::algebra::vector2::Vector2;
use fast_poisson::Poisson2D;

pub fn gen_random_points_uniform(
    num_points: usize,
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    rng: &mut impl rand::RngCore,
) -> Vec<Vector2> {
    use rand::Rng;

    (0..num_points)
        .map(|_| {
            Vector2::new(
                rng.random_range(min_x..max_x),
                rng.random_range(min_y..max_y),
            )
        })
        .collect()
}

pub fn gen_random_points_gaussian(
    num_points: usize,
    mean_x: f64,
    mean_y: f64,
    std_dev_x: f64,
    std_dev_y: f64,
    rng: &mut impl rand::RngCore,
) -> Vec<Vector2> {
    use rand_distr::{Distribution, Normal};

    let normal_x = Normal::new(mean_x, std_dev_x).unwrap();
    let normal_y = Normal::new(mean_y, std_dev_y).unwrap();

    (0..num_points)
        .map(|_| {
            Vector2::new(
                normal_x.sample(rng),
                normal_y.sample(rng),
            )
        })
        .collect()
}

pub fn gen_poisson_points(
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    radius: f64,
    rng: &mut impl rand::RngCore,
) -> Vec<Vector2> {
    let x_range = max_x - min_x;
    let y_range = max_y - min_y;
    let points = Poisson2D::new().with_dimensions([x_range, y_range], radius).with_seed(rng.next_u64());

    let res = points.iter().map(|[x,y]| Vector2::new(min_x + x, min_y + y)).collect();

    return res;
}