use std::collections::HashSet;

use piston::{Button, Event, MouseButton, MouseCursorEvent, PressEvent, ReleaseEvent, RenderEvent, UpdateEvent, WindowSettings};
use piston_window::{graphics, Glyphs, OpenGL, PistonWindow};

use crate::{algebra::vector2::Vector2, gui::{colors::BACKGROUND, render_object::RenderObject}};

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

pub const WINDOW_WIDTH: u32 = 1800;
pub const WINDOW_HEIGHT: u32 = 1200;

impl Visualizer {
    pub fn new(engine_handle: EngineHandle) -> Self {
        let opengl = OpenGL::V3_2;
        let mut window: PistonWindow =
            WindowSettings::new("Quality Racing", [WINDOW_WIDTH, WINDOW_HEIGHT])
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
            while let Some(rs) = self.handle.recive_render_state() {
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
                        self.handle.send_input_state(self.input_state.clone());
                    }
                }
            }
            else if let Some(button) = e.release_args() {
                match button {
                    Button::Mouse(MouseButton::Left) => {
                        
                    }
                    _ => {
                        self.input_state.remove(&button);
                        self.handle.send_input_state(self.input_state.clone());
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

        self.window.draw_2d(&event, |context, graphics, device| {
            clear(BACKGROUND, graphics);

            for object in &self.latest_render_state.objects {
                fn flip_y(y: f64) -> f64 {
                    WINDOW_HEIGHT as f64 - y
                }

                match object {
                    RenderObject::Circle { pos, radius, color } => {
                        ellipse(*color, [pos.x - radius, flip_y(pos.y + radius), radius * 2.0, radius * 2.0], context.transform, graphics);
                    }
                    RenderObject::Line { start, end, color } => {
                        line(*color, 1.0, [start.x, flip_y(start.y), end.x, flip_y(end.y)], context.transform, graphics);
                    }
                    RenderObject::Text { pos, text, color, font_size, text_align } => {
                        let text_width = self.glyphs.width(*font_size, text).unwrap();
                        
                        let dx = match text_align.horizontal {
                            super::render_object::Align::Min => 0.0,
                            super::render_object::Align::Center => -text_width / 2.0,
                            super::render_object::Align::Max => -text_width,
                        };

                        let dy = match text_align.vertical {
                            super::render_object::Align::Min => 0.0,
                            super::render_object::Align::Center => (*font_size as f64) / 2.0,
                            super::render_object::Align::Max => *font_size as f64,
                        };

                        text::Text::new_color(*color, *font_size)
                        .draw(
                            &text,
                            &mut self.glyphs,
                            &context.draw_state,
                            context.transform.trans(pos.x + dx, flip_y(pos.y + dy)),
                            graphics,
                        ).unwrap();
                    }
                }
            }

            self.glyphs.factory.encoder.flush(device);
        });

        return true;        
    }


}