use std::vec;

use quality_framework::{algebra::vector2::Vector2, constants::types::FType, geometry::{circle::Circle, line::Line, polygon::{self, Polygon}, shape2d::Shape2D}, gui::{render_state::RenderState, vis_handle::VisHandle, visualizer::Visualizer}, physics::object2d::Object2D};

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    

    //Start random move thread
    std::thread::spawn(move || {        
        let mut render_state = RenderState::new();

        let mut count = 2;
        loop {

            if let Some(click) = vis_handle.try_recive_click() {
                count += 1;
                render_state.add_object(Object2D {
                    position: Vector2::new(click.x, click.y),
                    velocity: Vector2::new(0.0, 0.0),
                    angle: 0.0,
                    angle_velo: 2.0,
                    shape: Shape2D::Circle(Circle::new(50.0)),
                });
                // pi r^2 = 0.5 * n * (r * c)^2 * sin(2pi/n)
                // pi r^2 = 0.5 * n * r^2 * c^2 * sin(2pi/n)
                // pi = 0.5 * n * c^2 * sin(2pi/n)
                // c^2 = pi / (0.5 * n * sin(2pi/n))
                let upscale = (std::f64::consts::PI / (0.5 * count as FType * (2.0 * std::f64::consts::PI / count as FType).sin())).sqrt();

                render_state.add_object(Object2D {
                    position: Vector2::new(click.x, click.y),
                    velocity: Vector2::new(0.0, 0.0),
                    angle: 0.0,
                    angle_velo: 2.0,
                    shape: Shape2D::Polygon(Polygon::new(polygon::get_regular_polygon_vertices(count, 50.0 * upscale))),
                });

                
                // println!("Expected area: {}", polygon::area_of_regular_polygon(count, 50.0 * upscale));
                println!("Expected         : {}", 0.5 * std::f64::consts::PI * (50.0_f64).powi(4));
            }


            
            let dt = vis_handle.recive_dt();
            
            for obj in render_state.objects.iter_mut() {
                obj.position += obj.velocity * dt;
                obj.angle += obj.angle_velo * dt;
            }

            vis_handle.send_render_state(render_state.clone());
        }
    });
    
    visualizer.run();
}