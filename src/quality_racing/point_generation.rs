use crate::algebra::vector2::Vector2;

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