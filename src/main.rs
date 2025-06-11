
use quality_framework::{algebra::vector2::Vector2, gui::{colors::{BLUE, GREEN, RED, WHITE, YELLOW}, render_object::{self, Align, RenderObject, TextAlign}, render_state::{self, RenderState}, vis_handle::VisHandle, visualizer::{self, Visualizer}}, quality_racing::{concave_hull::{self, delete_close_points, fix_self_intersection_points, k_nearest_neighbors}, point_generation, polygon::Polygon, polygon_bezier, race_track::Track}};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    
    //Start random move thread
    std::thread::spawn(move || {        
        let window_width = visualizer::WINDOW_WIDTH as f64;
        let window_height = visualizer::WINDOW_HEIGHT as f64;
        let mut rng = ChaCha8Rng::seed_from_u64(2);

        let mut it = 0;
        let mut valid = 0;
        let mut uncut = 0; 
        loop {
            it += 1;
            let margin = 50.0;
            let ps = point_generation::gen_random_points_uniform(
                100, 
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
            //     250.0,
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

            delete_close_points(&mut ch, 20.0);

            let mut render_state = RenderState::new();

            let skeleton = Polygon::new(ch);
            let mut track = Track::from_skeleton(skeleton);
            let rem_walls = track.remove_intersecting_walls();
            let rem_con = track.remove_not_connected_checkpoints();
            let rem_intersecting = track.remove_intersecting_checkpoints(); //There are usually no intersecting checkpoints

            if !track.is_valid() {
                // println!("{} / {} = {}", valid, it, valid as f64 / it as f64);
                continue;
            }
            valid += 1;

            let res = track.find_biggest_shortcut();

            if let Some((p1, p2, reduction)) = res {
                if reduction > 300.0 {
                    println!("{} / {} = {}", uncut, it, uncut as f64 / it as f64);
                    continue;
                }
                render_state.add_object(RenderObject::Line { start: p1, end: p2, color: YELLOW });
                println!("Found shortcut with reduction of {} pixels", reduction);
            }             
            uncut += 1;
            println!("Removed {} not connected checkpoints", rem_con);
            println!("Removed {} intersecting checkpoints", rem_intersecting);

            let objs = track.render();

            for obj in objs {
                render_state.add_object(obj);
            }

            for p in rem_walls {
                render_state.add_object(RenderObject::Circle { pos: p, radius: 2.0, color: WHITE });
            }

            vis_handle.send_render_state(render_state);     
            vis_handle.recive_click();
        }
    });
    
    visualizer.run();
}