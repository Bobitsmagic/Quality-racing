
use quality_framework::{algebra::vector2::Vector2, gui::{colors::WHITE, render_object::{Align, RenderObject, TextAlign}, render_state::RenderState, vis_handle::VisHandle, visualizer::{self, Visualizer}}};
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

        let mut rng = ChaCha8Rng::seed_from_u64(0);

        loop {
            render_state.clear();

            let p1 = Vector2::new(rng.random_range(0.0..window_width), rng.random_range(0.0..window_height));
            let p2 = Vector2::new(rng.random_range(0.0..window_width), rng.random_range(0.0..window_height));

            render_state.add_object(
                RenderObject::Circle { 
                    pos: p1, 
                    radius: 10.0, 
                    color: WHITE }
            );

            render_state.add_object(
                RenderObject::Line { 
                    start: p1, 
                    end: p2, 
                    color: WHITE }
            );

            render_state.add_object(
                RenderObject::Text { 
                    pos: p2, 
                    text: "Hello, World!".to_string(), 
                    color: WHITE, 
                    text_align: TextAlign { 
                        vertical: Align::Center, 
                        horizontal: Align::Center 
                    }, 
                    font_size: 24 }
            );

            // Send the render state to the visualizer
            vis_handle.send_render_state(render_state.clone());
            
            // Sleep for a while before generating new objects
            std::thread::sleep(std::time::Duration::from_millis(1000));
        }       
    });
    
    visualizer.run();
}