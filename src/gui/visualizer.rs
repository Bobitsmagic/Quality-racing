use std::collections::HashSet;

use piston::{Button, Event, MouseButton, MouseCursorEvent, PressEvent, ReleaseEvent, RenderEvent, UpdateEvent, WindowSettings};
use piston_window::{graphics, Glyphs, OpenGL, PistonWindow};

use crate::{algebra::{matrix2::Matrix2, vector2::Vector2}, geometry::shape2d::Shape2D};

use super::{engine_handle::EngineHandle, render_state::RenderState};

pub struct Visualizer {
    glyphs: Glyphs,
    latest_render_state: RenderState,
    input_state: HashSet<Button>,
    handle: EngineHandle,
    window: PistonWindow,
    last_click_pos: [f64; 2],
    cursor_pos: [f64; 2],
}

const WINDOW_HEIGHT: u32 = 900;
const WINDOW_WIDTH: u32 = 900;

impl Visualizer {
    pub fn new(engine_handle: EngineHandle) -> Self {
        let opengl = OpenGL::V3_2;
        let mut window: PistonWindow =
            WindowSettings::new("Geometry", [WINDOW_WIDTH, WINDOW_HEIGHT])
            .exit_on_esc(true)
            .graphics_api(opengl)
            .build()
            .unwrap();

        let glyphs: Glyphs = window.load_font("textures/font.ttf").expect(&"Oh no!");

        return Visualizer { 
            glyphs,
            input_state: HashSet::new(),
            cursor_pos: [0.0, 0.0],
            last_click_pos: [0.0, 0.0],
            latest_render_state: RenderState::new(), 
            handle: engine_handle, 
            window };
    }

    pub fn run(&mut self) {
        while let Some(e) = self.window.next() {
            if let Some(rs) = self.handle.recive_render_state() {
                self.latest_render_state = rs;

                // println!("New circle count: {}", self.latest_render_state.objects.len());
            }
            
            //Event handling
            if let Some(_) = e.render_args() {
                self.render_board(e);
            }
            else if let Some(button) = e.press_args() {
                match button {
                    Button::Mouse(MouseButton::Left) => {
                        self.last_click_pos = self.cursor_pos.clone();

                        self.handle.send_click(Vector2::new(self.cursor_pos[0], self.cursor_pos[1]));
                    }

                    _ => {
                        self.input_state.insert(button);
                    }
                }
            }
            else if let Some(button) = e.release_args() {
                match button {
                    Button::Mouse(MouseButton::Left) => {
                        
                    }
                    _ => {
                        self.input_state.remove(&button);
                    }
                }
            } 
            else if let Some(pos) = e.mouse_cursor_args() {
                self.cursor_pos = pos;
            }
            else if let Some(args) = e.update_args() {
                self.handle.send_dt(args.dt);
            }
        }
    }

    pub fn render_board(&mut self, event: Event) -> bool {
        use graphics::*;
        
        const BACKGROUND: [f32; 4] = [36.0 / 255.0, 41.0 / 255.0, 46.0 / 255.0, 1.0];
        const TEXT_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

        const LINE_COLOR: [f32; 4] = [240.0 / 255.0, 217.0 / 255.0, 181.0 / 255.0, 1.0];
        
        const FONT_SIZE: u32 = 30;

        self.window.draw_2d(&event, |context, graphics, device| {
            clear(BACKGROUND, graphics);

            for object in &self.latest_render_state.objects {
                let matrix = Matrix2::rotation(object.angle);

                match object.shape.clone() {
                    Shape2D::Circle(circle) => {
                        let r = circle.radius;
                        let pos = object.position;

                        let c = if r > 10.0 {
                            LINE_COLOR
                        } else {
                            [1.0, 0.5, 0.5, 1.0]
                        };

                        ellipse(c, [pos.x - r, pos.y - r, r * 2.0, r * 2.0], context.transform, graphics);
                    }

                    Shape2D::Line(l_data) => {
                        let pos = object.position;
                        let min_pos = pos + l_data.min_point() * matrix;
                        let max_pos = pos + l_data.max_point() * matrix;
                        
                        line(LINE_COLOR, 1.0, [min_pos.x, min_pos.y, max_pos.x, max_pos.y], context.transform, graphics);
                    }

                    Shape2D::Polygon(p_data) => {
            
                        for i in 0..p_data.vertices.len() {
                            let v = p_data.vertices[i];
                            let next_v = p_data.vertices[(i + 1) % p_data.vertices.len()];

                            let v = v * matrix + object.position;
                            let next_v = next_v * matrix + object.position;

                            line(LINE_COLOR, 1.0, [v.x, v.y, next_v.x, next_v.y], context.transform, graphics);
                        }
                    }
                    
                    _ => {}
                }
            }

            self.glyphs.factory.encoder.flush(device);
        });

        return true;        

        fn time_to_string(time: u128) -> String {
            let minutes = time / 1000 / 60;
            let seconds = time / 1000 % 60;
            let milliseconds = time % 1000;
    
            format!("{:02}:{:02}:{:03}", minutes, seconds, milliseconds)
        }
    }


}