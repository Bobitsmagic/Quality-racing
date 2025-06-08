
use quality_framework::{algebra::vector2::Vector2, gui::{colors::{RED, WHITE}, render_object::{self, Align, RenderObject, TextAlign}, render_state::RenderState, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{concave_hull::{self, k_nearest_neighbors}, point_generation}};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let window_width = visualizer::WINDOW_WIDTH as f64;
        let window_height = visualizer::WINDOW_HEIGHT as f64;

        let mut render_state = RenderState::new();

        let mut rng = ChaCha8Rng::seed_from_u64(1);

        let ps = point_generation::gen_random_points_uniform(
            20, 
            10.0, 
            window_width - 10.0, 
            10.0, 
            window_height - 10.0, 
            &mut rng
        );

        let mut k = 5;
        let mut states = Vec::new();
        let ch = concave_hull::concave_hull(&ps, k, &mut states).unwrap();

        for s in states {
            vis_handle.send_render_state(s);     

            std::thread::sleep(std::time::Duration::from_millis(20000));
        }       
    });
    
    visualizer.run();
}