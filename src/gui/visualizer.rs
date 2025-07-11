use std::{collections::HashSet, time::Instant};
use camera_controllers::{CameraPerspective, FirstPerson};
use gfx::{state, PipelineState, Primitive};
use graphics::color::gamma_srgb_to_linear;
use piston::{Button, Event};
use piston_window::{graphics, Glyphs, PistonWindow, Window};

use crate::{algebra::vector::Vector2, gui::{colors::BACKGROUND, g29_wheel::G29Listener, gamepad::GamepadListener, input_state::InputState, render_object::Object2D, renderer_3d::Renderer3D}};

use super::{engine_handle::EngineHandle, render_state::RenderState};
use super::pipe;

pub struct Visualizer {
    glyphs: Glyphs,
    latest_render_state: RenderState,
    input_state: HashSet<Button>,
    handle: EngineHandle,
    window: PistonWindow,
    last_click_pos: [f64; 2],
    cursor_pos: [f64; 2],

    triangle_pipeline: PipelineState<gfx_device_gl::Resources, pipe::Meta>,
    line_pipeline: PipelineState<gfx_device_gl::Resources, pipe::Meta>,
    renderer: Renderer3D,
    first_person: FirstPerson,
    projection: vecmath::Matrix4<f32>,
    last_time: Instant,
    frame_count: u64,
    last_fps: f64,
}

// pub const WINDOW_WIDTH: u32 = 1600;
// pub const WINDOW_HEIGHT: u32 = 1000;

impl Visualizer {
    pub fn new(engine_handle: EngineHandle) -> Self {
            use piston_window::*;
            use gfx::traits::*;
            use shader_version::Shaders;
            use shader_version::glsl::GLSL;

            let start_time = std::time::Instant::now();
            
            let opengl = OpenGL::V3_2;
            let mut window: PistonWindow =
            WindowSettings::new("Quality Racing", [1600, 1000])
            .exit_on_esc(true)
            .graphics_api(opengl)
            .vsync(false)
            // .samples(4)
            .build()
            .unwrap();
        
        
        engine_handle.set_window_state(
            window.window.draw_size().width,
            window.window.draw_size().height
        );

        // window.set_bench_mode(true);
        window.set_lazy(false);
        window.set_swap_buffers(false);
        window.set_max_fps(3000);


        window.set_capture_cursor(false);
        let mut factory = window.factory.clone();
        let glyphs: Glyphs = window.load_font("textures/font.ttf").expect(&"Oh no!");

        let glsl = opengl.to_glsl();

        let set = factory.create_shader_set(Shaders::new()
                .set(GLSL::V1_50, include_str!("../assets/cube_150.glslv"))
                .get(glsl).unwrap().as_bytes(),
            Shaders::new()
                .set(GLSL::V1_50, include_str!("../assets/cube_150.glslf"))
                .get(glsl).unwrap().as_bytes()).unwrap();

        
        let line_list = factory.create_pipeline_state(&set, Primitive::LineList, state::Rasterizer::new_fill(),pipe::new()).unwrap();

        let triangle_list = factory.create_pipeline_state(&set, Primitive::TriangleList, state::Rasterizer::new_fill(),pipe::new()).unwrap();

        // Set up the projection matrix

        let first_person =  FirstPerson::new(
                [10.0, 1.0, 1.0],
                camera_controllers::FirstPersonSettings::keyboard_wasd()
            );
        
        
        return Visualizer { 
            glyphs,
            input_state: HashSet::new(),
            cursor_pos: [0.0, 0.0],
            last_click_pos: [0.0, 0.0],
            latest_render_state: RenderState::new(), 
            handle: engine_handle, 
            triangle_pipeline: triangle_list,
            line_pipeline: line_list,
            projection: get_projection(&window),
            first_person,    
            window,
            last_time: start_time,
            frame_count: 0,
            last_fps: 0.0,
            renderer: Renderer3D::new()};

    }

    pub fn run(&mut self) {
        use piston_window::*;
        let mut gamepad_listener = GamepadListener::new();
        let mut wheel_listener = G29Listener::new();

        let mut input_state = InputState::default();

        while let Some(e) = self.window.next() {
            if let Some(gs) = gamepad_listener.update() {
                input_state.gamepad = gs;
                self.handle.send_input_state(input_state.clone());
            }

            if let Some(ws) = wheel_listener.update() {
                if input_state.wheel != ws {
                    input_state.wheel = ws;
                    self.handle.send_input_state(input_state.clone());
                }
            }

            if self.input_state.contains(&Button::Mouse(MouseButton::Left)) {
                self.first_person.event(&e);
            }

            while let Some(rs) = self.handle.recive_render_state() {
                self.latest_render_state = rs;

                // println!("New circle count: {}", self.latest_render_state.objects.len());
            }

            while let Some(rs) = self.handle.recive_object() {
                self.renderer.add_object(rs);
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

                        self.window.set_capture_cursor(true);

                        input_state.mouse_buttons.insert(MouseButton::Left);
                    }
                    Button::Mouse(MouseButton::Right) => {
                        input_state.mouse_buttons.insert(MouseButton::Right);
                    }
                    Button::Keyboard(k) => {
                        input_state.keys.insert(k);
                    }

                    _ => { }
                }

                self.input_state.insert(button);
                self.handle.send_input_state(input_state.clone());
            }
            else if let Some(button) = e.release_args() {
                match button {
                    Button::Mouse(MouseButton::Left) => {
                        self.last_click_pos = self.cursor_pos.clone();

                        self.window.set_capture_cursor(false);

                        input_state.mouse_buttons.remove(&MouseButton::Left);
                    }
                    Button::Mouse(MouseButton::Right) => {
                        input_state.mouse_buttons.remove(&MouseButton::Right);
                    }
                    Button::Keyboard(k) => {
                        input_state.keys.remove(&k);
                    }
                    _ => {

                    }
                }
                
                self.handle.send_input_state(input_state.clone());
            } 
            else if let Some(pos) = e.mouse_cursor_args() {
                self.cursor_pos = pos;
            }
            else if let Some(args) = e.update_args() {
                self.handle.send_dt(args.dt);
            }
            else if let Some(_) = e.resize_args() {
                self.renderer.on_resize(&self.window);
                self.projection = get_projection(&self.window);

                self.handle.set_window_state(
                    self.window.window.draw_size().width,
                    self.window.window.draw_size().height
                );
            }
        }
    }

    pub fn render_last_state(&mut self, event: Event) -> bool {
        use graphics::*;
        
        let max_time = 1.0; //seconds
        self.frame_count += 1;

        if self.last_time.elapsed().as_secs_f64() > max_time {
            let fps = self.frame_count as f64 / self.last_time.elapsed().as_secs_f64();
            if fps != self.last_fps {
                println!("FPS: {}", fps);
                self.last_fps = fps;
            }
            self.frame_count = 0;
            self.last_time = Instant::now();
        }

        if self.latest_render_state.render_3d {
            self.renderer.remove_dead_objects();

            use camera_controllers::{
                model_view_projection
            };

            self.renderer.init_objects(&self.window);

            let eye = self.latest_render_state.camera_pos;
            let target = self.latest_render_state.camera_target;
            let up = self.latest_render_state.camera_up;

            let view_matrix = nalgebra_glm::look_at_rh(
                &eye.to_naglebra_glm_vec3(),
                &target.to_naglebra_glm_vec3(),
                &up.to_naglebra_glm_vec3()
            );

            let mut view = [[0.0; 4]; 4];
            for i in 0..4 {
                for j in 0..4 {
                    view[i][j] = view_matrix[(j, i)];
                }
            }

            self.window.draw_3d(&event, |window| {
                // let args = event.render_args().unwrap();

                window.encoder.clear(&window.output_color, gamma_srgb_to_linear(BACKGROUND));
                window.encoder.clear_depth(&window.output_stencil, 1.0);

                for obj_lock in &self.renderer.object_list {
                    
                    let obj = obj_lock.lock().unwrap();
                    let mut data = obj.data.as_ref().unwrap().clone();

                    if !obj.is_visible || obj.is_dead{
                        continue;
                    }

                    if obj.draw_2d {
                        data.u_model_view_proj = obj.model_matrix;
                    }
                    else {
                        data.u_model_view_proj = model_view_projection(
                            obj.model_matrix,
                            view,
                            self.projection
                        );
                    }

                    let pl = match obj.primitive_type {
                        Primitive::LineList => &self.line_pipeline,
                        Primitive::TriangleList => &self.triangle_pipeline,
                        _ => panic!("Unsupported primitive type for rendering: {:?}", obj.primitive_type),
                    };
                    window.encoder.draw(&obj.slice.as_ref().unwrap(), pl, &data);
                }

            });
        }
        
        
        if self.latest_render_state.render_2d {
            let window_size = self.window.window.draw_size();
            let window_height = window_size.height as f64;
            
            self.window.draw_2d(&event, |context, graphics, device| {
                // clear(BACKGROUND, graphics);
                
                for object in &self.latest_render_state.objects_2d {
                    fn flip_y(pos: Vector2, window_height: f64) -> Vector2 {
                        pos * Vector2::new(1.0, -1.0) + Vector2::new(0.0, window_height)
                    }
                    
                    match object {
                        Object2D::Circle { pos, radius, color } => {
                            let p = flip_y(*pos, window_height) - Vector2::new(*radius, *radius);
                            ellipse(*color, [p[0], p[1], radius * 2.0, radius * 2.0], context.transform, graphics);
                        }
                        Object2D::Line { start, end, color } => {
                            let start = flip_y(*start, window_height);
                            let end = flip_y(*end, window_height);
                            line(*color, 1.0, [start[0], start[1], end[0], end[1]], context.transform, graphics);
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
                            
                            let p = flip_y(*pos, window_height) + Vector2::new(dx, dy);
                            
                            text::Text::new_color(*color, *font_size)
                            .draw(
                                &text,
                                &mut self.glyphs,
                                &context.draw_state,
                                context.transform.trans(p[0], p[1]),
                                graphics,
                            ).unwrap();
                        }
                    }
                }
                
                self.glyphs.factory.encoder.flush(device);
            });
        }
        
        self.window.swap_buffers();

        return true;        
    }
}

fn get_projection(w: &PistonWindow) -> vecmath::Matrix4<f32> {
    let draw_size = w.window.draw_size();

    // println!("Draw size: {:?}", draw_size);
    CameraPerspective {
        fov: 90.0, near_clip: 0.001, far_clip: 1000.0,
        aspect_ratio: (draw_size.width as f32) / (draw_size.height as f32)
    }.projection()
}