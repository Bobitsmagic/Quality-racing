use std::collections::HashSet;
use gfx::PipelineState;
use piston::{Button, Event, MouseButton, MouseCursorEvent, PressEvent, ReleaseEvent, RenderEvent, UpdateEvent, WindowSettings};
use piston_window::{graphics, Glyphs, OpenGL, PistonWindow};

use crate::{algebra::vector2::Vector2, gui::{colors::BACKGROUND, render_object::Object2D}};

use super::{engine_handle::EngineHandle, render_state::RenderState};
use super::pipe;

pub struct Visualizer {
    glyphs: Glyphs,
    latest_render_state: RenderState,
    input_state: HashSet<Button>,
    handle: EngineHandle,
    window: PistonWindow,
    pso: PipelineState<gfx_device_gl::Resources, pipe::Meta>,
    data: Option<pipe::Data<gfx_device_gl::Resources>>,
    last_click_pos: [f64; 2],
    cursor_pos: [f64; 2],
}

pub const WINDOW_WIDTH: u32 = 1800;
pub const WINDOW_HEIGHT: u32 = 1200;

impl Visualizer {
    pub fn new(engine_handle: EngineHandle) -> Self {
            use piston_window::*;
            use gfx::traits::*;
            use shader_version::Shaders;
            use shader_version::glsl::GLSL;
            use camera_controllers::{
                FirstPersonSettings,
                FirstPerson,
                CameraPerspective,
                model_view_projection
            };

        let opengl = OpenGL::V3_2;
        let mut window: PistonWindow =
            WindowSettings::new("Quality Racing", [WINDOW_WIDTH, WINDOW_HEIGHT])
            .exit_on_esc(true)
            .graphics_api(opengl)
            .build()
            .unwrap();


        let mut factory = window.factory.clone();
        let glyphs: Glyphs = window.load_font("textures/font.ttf").expect(&"Oh no!");

        let glsl = opengl.to_glsl();
        let pso: gfx::PipelineState<gfx_device_gl::Resources, pipe::Meta> = factory.create_pipeline_simple(
            Shaders::new()
                .set(GLSL::V1_20, include_str!("../assets/cube_120.glslv"))
                .set(GLSL::V1_50, include_str!("../assets/cube_150.glslv"))
                .get(glsl).unwrap().as_bytes(),
            Shaders::new()
                .set(GLSL::V1_20, include_str!("../assets/cube_120.glslf"))
                .set(GLSL::V1_50, include_str!("../assets/cube_150.glslf"))
                .get(glsl).unwrap().as_bytes(),
            pipe::new()
        ).unwrap();

        return Visualizer { 
            glyphs,
            input_state: HashSet::new(),
            cursor_pos: [0.0, 0.0],
            last_click_pos: [0.0, 0.0],
            latest_render_state: RenderState::new(), 
            handle: engine_handle, 
            window,
            pso,
            data: None,};
    }

    pub fn run(&mut self) {
        while let Some(e) = self.window.next() {
            while let Some(rs) = self.handle.recive_render_state() {
                self.latest_render_state = rs;

                // println!("New circle count: {}", self.latest_render_state.objects.len());
            }
            
            //Event handling
            if let Some(_) = e.render_args() {
                self.render_last_state(e);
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

    pub fn render_last_state(&mut self, event: Event) -> bool {
        use graphics::*;


        if self.latest_render_state.objects_3d.is_empty() {
            self.window.draw_2d(&event, |context, graphics, device| {
                clear(BACKGROUND, graphics);

                for object in &self.latest_render_state.objects_2d {
                    fn flip_y(y: f64) -> f64 {
                        WINDOW_HEIGHT as f64 - y
                    }

                    match object {
                        Object2D::Circle { pos, radius, color } => {
                            ellipse(*color, [pos.x - radius, flip_y(pos.y + radius), radius * 2.0, radius * 2.0], context.transform, graphics);
                        }
                        Object2D::Line { start, end, color } => {
                            line(*color, 1.0, [start.x, flip_y(start.y), end.x, flip_y(end.y)], context.transform, graphics);
                        }
                        Object2D::Text { pos, text, color, font_size, text_align } => {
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
        }
        else {
            use piston_window::*;
            use gfx::traits::*;
            use camera_controllers::{
                FirstPersonSettings,
                FirstPerson,
                CameraPerspective,
                model_view_projection
            };

            let get_projection = |w: &PistonWindow| {
                let draw_size = w.window.draw_size();
                CameraPerspective {
                    fov: 90.0, near_clip: 0.1, far_clip: 1000.0,
                    aspect_ratio: (draw_size.width as f32) / (draw_size.height as f32)
                }.projection()
            };

            let model = vecmath::mat4_id();            
            

            let projection = get_projection(&self.window);
            let first_person = FirstPerson::new(
                [0.5, 0.5, 4.0],
                FirstPersonSettings::keyboard_wasd()
            );

            for i in 0..self.latest_render_state.objects_3d.len() {
                if self.latest_render_state.objects_3d[i].data.is_none() {
                    self.latest_render_state.objects_3d[i].gen_buffers(&self.window);
                }
            }

            self.window.draw_3d(&event, |window| {
                let args = event.render_args().unwrap();

                window.encoder.clear(&window.output_color, [0.3, 0.3, 0.3, 1.0]);
                window.encoder.clear_depth(&window.output_stencil, 1.0);

                for i in 0..self.latest_render_state.objects_3d.len() {
                    
                    let slice = self.latest_render_state.objects_3d[i].slice.as_ref().unwrap();

                    let mut data = self.latest_render_state.objects_3d[i].data.as_ref().unwrap().clone();

                    data.u_model_view_proj = model_view_projection(
                        model,
                        first_person.camera(args.ext_dt).orthogonal(),
                        projection
                    );

                    window.encoder.draw(&slice, &self.pso, &data);
                }

            });
        }

        


        

        return true;        
    }


}