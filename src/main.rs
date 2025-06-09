
use quality_framework::{algebra::vector2::Vector2, gui::{colors::{BLUE, GREEN, RED, WHITE}, render_object::{self, Align, RenderObject, TextAlign}, render_state::RenderState, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{concave_hull::{self, k_nearest_neighbors}, point_generation, polygon_bezier}};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let window_width = visualizer::WINDOW_WIDTH as f64;
        let window_height = visualizer::WINDOW_HEIGHT as f64;

        let mut rng = ChaCha8Rng::seed_from_u64(5);

        let ps = point_generation::gen_random_points_uniform(
            50, 
            10.0, 
            window_width - 10.0, 
            10.0, 
            window_height - 10.0, 
            &mut rng
        );

        let k = 5;
        let mut states = Vec::new();
        let ch = concave_hull::concave_hull(&ps, k, &mut states).unwrap();

        states.clear();

        let mut render_state = RenderState::new();

        for p in ps {
            render_state.add_object(
                RenderObject::Circle { pos: p, radius: 5.0, color: WHITE }
            );
        }

        for i in 0..ch.len() {

            render_state.add_object(
                RenderObject::Line { 
                    start: ch[i], 
                    end: ch[(i + 1) % ch.len()], 
                    color: RED
                }
            );
        }

        // states.push(render_state.clone());


        // render_state.clear();

        let bz = polygon_bezier::polygon_to_quadratic_bezier(&ch);
        let poly = polygon_bezier::bezier_to_polygon_dynamic(&bz, 8);

        for i in 0..poly.len() {
            render_state.add_object(
                RenderObject::Line { 
                    start: poly[i], 
                    end: poly[(i + 1) % poly.len()], 
                    color: WHITE
                }
            );
        }

        let walls = polygon_bezier::polygon_to_walls(&poly, 25.0);

        for i in 0..walls.len() {
            render_state.add_object(
                RenderObject::Line { 
                    start: walls[i].0, 
                    end: walls[i].1, 
                    color: BLUE
                }
            );

            render_state.add_object(
                RenderObject::Line { 
                    start: walls[i].0, 
                    end: walls[(i + 1) % walls.len()].0, 
                    color: GREEN
                }
            );

            render_state.add_object(
                RenderObject::Line { 
                    start: walls[i].1, 
                    end: walls[(i + 1) % walls.len()].1, 
                    color: GREEN
                }
            );
        }
        // for p in poly {
        //     render_state.add_object(
        //         RenderObject::Circle { pos: p, radius: 5.0, color: WHITE }
        //     );
        // }

        states.push(render_state.clone());

        for s in states {
            vis_handle.send_render_state(s);     

            
            vis_handle.recive_click();
        }       
    });
    
    visualizer.run();
}