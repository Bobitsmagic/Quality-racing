
use quality_framework::{algebra::vector2::Vector2, gui::{colors::{BLUE, GREEN, RED, WHITE}, render_object::{self, Align, RenderObject, TextAlign}, render_state::{self, RenderState}, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{concave_hull::{self, fix_self_intersection_points, k_nearest_neighbors}, point_generation, polygon_bezier}};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let window_width = visualizer::WINDOW_WIDTH as f64;
        let window_height = visualizer::WINDOW_HEIGHT as f64;
        let mut rng = ChaCha8Rng::seed_from_u64(1);

        let mut max_length = 0.0;
        loop {
            let margin = 50.0;
            let ps = point_generation::gen_random_points_uniform(
                50, 
                margin, 
                window_width - margin, 
                margin, 
                window_height - margin, 
                &mut rng
            );

            // let ps = point_generation::gen_poisson_points( 
            //     margin, 
            //     window_width - margin, 
            //     margin, 
            //     window_height - margin, 
            //     100.0,
            //     &mut rng
            // );

            

            // let ps = point_generation::gen_random_points_gaussian(
            //     50, 
            //     window_width / 2.0, 
            //     window_height / 2.0, 
            //     window_width / 4.0, 
            //     window_height / 4.0, 
            //     &mut rng
            // );
            
            let mut ch = Vec::new();
            
            let mut k = 3;
            loop {
                let res = concave_hull::concave_hull(&ps, k, &mut Vec::new());

                if let Some(c) = res {
                    ch = c;
                    break;
                }

                k += 1;
            }

            let mut length = 0.0;
            for i in 0..ch.len() {
                length += (ch[i] - ch[(i + 1) % ch.len()]).length();
            }

            if length < 7000.0 {
                continue;
            }


            let mut render_state = RenderState::new();            
            let mut fixed = ch.clone();
            
            concave_hull::fix_hairpin(&mut fixed, 0.5, 50.0);
            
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
            for &p in &fixed {
                render_state.add_object(
                    RenderObject::Circle { pos: p, radius: 5.0, color: GREEN }
                );
            }
            for &p in &ch {
                render_state.add_object(
                    RenderObject::Circle { pos: p, radius: 5.0, color: WHITE }
                );
            }
            
            // states.push(render_state.clone());
            
            
            // render_state.clear();
            
            ch = fixed.clone();
            let bz = polygon_bezier::polygon_to_quadratic_bezier(&ch);
            let poly = polygon_bezier::bezier_to_polygon_dynamic(&bz, 8);



            if concave_hull::has_self_intersection(&poly) {
                println!("Self intersection found");
                continue;
            }

            for i in 0..poly.len() {
                render_state.add_object(
                    RenderObject::Line { 
                        start: poly[i], 
                        end: poly[(i + 1) % poly.len()], 
                        color: WHITE
                    }
                );
            }

            let [mut outside_walls, mut inside_walls] = polygon_bezier::polygon_to_walls(&poly, 50.0);

            
            for i in 0..outside_walls.len() {
                render_state.add_object(
                    RenderObject::Line { 
                        start: outside_walls[i], 
                        end: outside_walls[(i + 1) % outside_walls.len()], 
                        color: RED
                    }
                );                
            }
            
            for i in 0..inside_walls.len() {
                render_state.add_object(
                    RenderObject::Line { 
                        start: inside_walls[i], 
                        end: inside_walls[(i + 1) % inside_walls.len()], 
                        color: RED
                    }
                );                
            }
            
            // let pre_count = outside_walls.len() + inside_walls.len();
            concave_hull::fix_self_intersection(&mut outside_walls);
            concave_hull::fix_self_intersection(&mut inside_walls);

            if concave_hull::has_self_intersection(&outside_walls) {
                println!("Self intersection found in outside walls");
                continue;
            }
            if concave_hull::has_self_intersection(&inside_walls) {
                println!("Self intersection found in inside walls");
                continue;
            }

            // println!("Removed {}", pre_count - outside_walls.len() - inside_walls.len());

                        for i in 0..outside_walls.len() {
                render_state.add_object(
                    RenderObject::Line { 
                        start: outside_walls[i], 
                        end: outside_walls[(i + 1) % outside_walls.len()], 
                        color: GREEN
                    }
                );                
            }
            
            for i in 0..inside_walls.len() {
                render_state.add_object(
                    RenderObject::Line { 
                        start: inside_walls[i], 
                        end: inside_walls[(i + 1) % inside_walls.len()], 
                        color: GREEN
                    }
                );                
            }

            let res = concave_hull::find_shortcut(&poly, &inside_walls, &outside_walls, 100.0);

            if let Some((start, end)) = res {
                render_state.add_object(
                    RenderObject::Line { 
                        start, 
                        end, 
                        color: BLUE
                    }
                );

                continue;
            }

            if length > max_length {
                max_length = length;
                println!("New max length: {}", max_length);
            }

            vis_handle.send_render_state(render_state);     
            vis_handle.recive_click();
        }
    });
    
    visualizer.run();
}