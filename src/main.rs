
use quality_framework::{algebra::vector2::{self, Vector2}, constants::types::FType, geometry::{circle::Circle, line::NormalLine, polygon::{self, Polygon}, shape2d::Shape2D}, gui::{render_state::RenderState, vis_handle::VisHandle, visualizer::Visualizer}, physics::object2d::Object2D};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

fn main() {
    let (vis_handle, engine_handle) = VisHandle::create_handles();
    
    let mut visualizer = Visualizer::new(engine_handle);
    

    

    //Start random move thread
    std::thread::spawn(move || {        
        let mut render_state = RenderState::new();

        let mut rng = ChaCha8Rng::seed_from_u64(0);

        for i in 0..300 {
            let p = Vector2::new(rng.random_range(100.0_f64..700.0_f64), rng.random_range(100.0_f64..700.0_f64));
            let dir = Vector2::new(rng.random_range(-100.0_f64..100.0_f64), rng.random_range(-100.0_f64..100.0_f64));

            render_state.add_object(Object2D {
                position: p,
                velocity: vector2::ZERO,
                angle: 0.0,
                angle_velo: rng.random_range(-1.0_f64..1.0_f64),
                shape: Shape2D::Line(NormalLine::new(dir)),
            });
        }


        // render_state.add_object(Object2D {
        //     position: Vector2::new(150.0, 200.0),
        //     velocity: Vector2::new(0.0, 0.0),
        //     angle: 0.0,
        //     angle_velo: 2.0,
        //     shape: Shape2D::Line(NormalLine::new(Vector2::new(0.0, -100.0))),
        // });

        // render_state.add_object(Object2D {
        //     position: Vector2::new(200.0, 200.0),
        //     velocity: Vector2::new(0.0, 0.0),
        //     angle: 0.0,
        //     angle_velo: 1.0,
        //     shape: Shape2D::Circle(Circle::new(20.0)),
        // });


        let time = std::time::Instant::now();
        let mut count = 2;
        loop {

            // if let Some(click) = vis_handle.try_recive_click() {
            //     count += 1;
            //     render_state.add_object(Object2D {
            //         position: Vector2::new(click.x, click.y),
            //         velocity: Vector2::new(0.0, 0.0),
            //         angle: 0.0,
            //         angle_velo: 2.0,
            //         shape: Shape2D::Circle(Circle::new(50.0)),
            //     });
            //     // // pi r^2 = 0.5 * n * (r * c)^2 * sin(2pi/n)
            //     // // pi r^2 = 0.5 * n * r^2 * c^2 * sin(2pi/n)
            //     // // pi = 0.5 * n * c^2 * sin(2pi/n)
            //     // // c^2 = pi / (0.5 * n * sin(2pi/n))
            //     let upscale = (std::f64::consts::PI / (0.5 * count as FType * (2.0 * std::f64::consts::PI / count as FType).sin())).sqrt();

            //     // render_state.add_object(Object2D {
            //     //     position: Vector2::new(click.x, click.y),
            //     //     velocity: Vector2::new(0.0, 0.0),
            //     //     angle: 0.0,
            //     //     angle_velo: 2.0,
            //     //     shape: Shape2D::Polygon(Polygon::new_centered(polygon::get_regular_polygon_vertices(count, 50.0 * upscale))),
            //     // });

                
            //     // println!("Expected area: {}", polygon::area_of_regular_polygon(count, 50.0 * upscale));
            //     println!("Expected         : {}", 0.5 * std::f64::consts::PI * (50.0_f64).powi(4));
            // }
            
            // let dt = vis_handle.recive_dt();
            let dt = 0.01666666666666667; // 60 FPS
            
            for obj in render_state.objects.iter_mut() {
                obj.position += obj.velocity * dt;
                obj.angle += obj.angle_velo * dt;
            }

            let mut ints = Vec::new();
            for i in 0..render_state.objects.len() {
                for j in (i + 1)..render_state.objects.len() {
                    let obj1 = &render_state.objects[i];
                    let obj2 = &render_state.objects[j];

                    // if matches!(obj1.shape, Shape2D::Circle(_)) || matches!(obj2.shape, Shape2D::Circle(_)) {
                    //     continue;
                    // }

                    let mut intersections = obj1.intersections(obj2);

                    ints.append(&mut intersections);
                }
            }

            let mut send_state = render_state.clone();
            for i in 0..ints.len() {
                let inter = ints[i];
                send_state.add_object(Object2D {
                    position: inter,
                    velocity: Vector2::new(0.0, 0.0),
                    angle: 0.0,
                    angle_velo: 2.0,
                    shape: Shape2D::Circle(Circle::new(5.0)),
                });
            }

            if ints.len() > 0 {
                // println!("Intersections: {}", ints.len());
            }

            // vis_handle.send_render_state(send_state);

            // break;

            count += 1;

            if count % 100 == 0 {
                let elapsed = time.elapsed();
                println!("FPS: {}", count as f64 / elapsed.as_secs_f64());
            }
        }

        loop {

        }
    });
    
    visualizer.run();
}