use camera_controllers::{model_view_projection, CameraPerspective};
use gfx::{state, PipelineState, Primitive};
use graphics::color::gamma_srgb_to_linear;
use piston::Event;
use piston_window::{G2dTexture, Glyphs, PistonWindow, Window};
use std::time::Instant;

use crate::{
    algebra::{
        matrix::Matrix4,
        vector::{Vector2, Vector4},
    },
    gui::{
        colors::BACKGROUND,
        input::gamepad::GamepadListener,
        render_object::{Align, Object2D},
        renderer_3d::Renderer3D,
        vis_handle::{WindowEvent, WindowState},
    },
};

use super::engine_handle::EngineHandle;
use super::pipe;

pub struct Visualizer {
    glyphs: Glyphs,
    handle: EngineHandle,
    window: PistonWindow,

    textures: Vec<G2dTexture>,

    triangle_pipeline: PipelineState<gfx_device_gl::Resources, pipe::Meta>,
    line_pipeline: PipelineState<gfx_device_gl::Resources, pipe::Meta>,
    trans_pipeline: PipelineState<gfx_device_gl::Resources, pipe::Meta>,

    renderer: Renderer3D,
    projection: vecmath::Matrix4<f32>,

    last_time: Instant,
    frame_count: u64,
    last_fps: f64,
}

impl Visualizer {
    pub fn new(engine_handle: EngineHandle) -> Self {
        use gfx::traits::*;
        use piston_window::*;
        use shader_version::glsl::GLSL;
        use shader_version::Shaders;

        let start_time = std::time::Instant::now();

        let opengl = OpenGL::V3_2;
        let mut window: PistonWindow = WindowSettings::new("Quality Racing", [800, 600])
            .exit_on_esc(true)
            .graphics_api(opengl)
            .vsync(false)
            // .samples(4)
            .build()
            .unwrap();

        *engine_handle.window_state.lock().unwrap() = WindowState {
            width: window.window.draw_size().width,
            height: window.window.draw_size().height,
        };

        let texture: G2dTexture = Texture::from_path(
            &mut window.create_texture_context(),
            &"assets/textures/barc.png",
            Flip::None,
            &TextureSettings::new(),
        )
        .unwrap();

        // window.set_bench_mode(true);
        window.set_lazy(false);
        window.set_swap_buffers(true);
        window.set_max_fps(60);
        
        let mut factory = window.factory.clone();
        let glyphs: Glyphs = window
            .load_font("assets/textures/font.ttf")
            .expect(&"Oh no!");

        let glsl = opengl.to_glsl();

        let set = factory
            .create_shader_set(
                Shaders::new()
                    .set(GLSL::V1_50, include_str!("../gui/shader/cube_150.glslv"))
                    .get(glsl)
                    .unwrap()
                    .as_bytes(),
                Shaders::new()
                    .set(GLSL::V1_50, include_str!("../gui/shader/cube_150.glslf"))
                    .get(glsl)
                    .unwrap()
                    .as_bytes(),
            )
            .unwrap();

        let trans_set = factory
            .create_shader_set(
                Shaders::new()
                    .set(GLSL::V1_50, include_str!("../gui/shader/cube_150.glslv"))
                    .get(glsl)
                    .unwrap()
                    .as_bytes(),
                Shaders::new()
                    .set(
                        GLSL::V1_50,
                        include_str!("../gui/shader/cube_150_trans.glslf"),
                    )
                    .get(glsl)
                    .unwrap()
                    .as_bytes(),
            )
            .unwrap();

        let line_list = factory
            .create_pipeline_state(
                &set,
                Primitive::LineList,
                state::Rasterizer::new_fill(),
                pipe::new(),
            )
            .unwrap();

        let triangle_list = factory
            .create_pipeline_state(
                &set,
                Primitive::TriangleList,
                state::Rasterizer::new_fill(),
                pipe::new(),
            )
            .unwrap();

        let trans_triangle_list = factory
            .create_pipeline_state(
                &trans_set,
                Primitive::TriangleList,
                state::Rasterizer::new_fill(),
                pipe::new(),
            )
            .unwrap();

        return Visualizer {
            glyphs,
            handle: engine_handle,
            triangle_pipeline: triangle_list,
            line_pipeline: line_list,
            trans_pipeline: trans_triangle_list,
            projection: get_projection(&window),
            textures: vec![texture],
            window,
            last_time: start_time,
            frame_count: 0,
            last_fps: 0.0,
            renderer: Renderer3D::new(),
        };
    }

    pub fn run(&mut self) {
        use piston_window::*;
        let mut gamepad_listener = GamepadListener::new();
        // let mut wheel_listener = G29Listener::new();

        while let Some(e) = self.window.next() {
            if let Some(gs) = gamepad_listener.update() {
                self.handle.input_state.lock().unwrap().gamepad = gs;
            }

            // if let Some(ws) = wheel_listener.update() {
            //     self.handle.input_state.lock().unwrap().wheel = ws;
            // }

            while let Some(rs) = self.handle.recive_object() {
                self.renderer.add_object(rs);
            }

            //Event handling
            if let Some(_) = e.render_args() {
                self.render_last_state(e);
            } else if let Some(button) = e.press_args() {
                self.handle.send_event(WindowEvent::Press(button));
                self.handle.input_state.lock().unwrap().keys.insert(button);
            } else if let Some(button) = e.release_args() {
                self.handle.send_event(WindowEvent::Release(button));
                self.handle.input_state.lock().unwrap().keys.remove(&button);
            } else if let Some(pos) = e.mouse_cursor_args() {
                self.handle
                    .send_event(WindowEvent::MouseMovePos(pos[0], pos[1]));
                self.handle.input_state.lock().unwrap().mouse_position = pos;
            } else if let Some(delta) = e.mouse_relative_args() {
                self.handle
                    .send_event(WindowEvent::MouseMoveRelative(delta[0], delta[1]));
            } else if let Some(_) = e.idle_args() {
                // Idle event, can be used for background processing
            } else if let Some(ra) = e.resize_args() {
                self.renderer.on_resize(&self.window);
                self.handle
                    .render_state
                    .lock()
                    .unwrap()
                    .on_resize(&self.window);
                self.projection = get_projection(&self.window);

                *self.handle.window_state.lock().unwrap() = WindowState {
                    width: self.window.window.draw_size().width,
                    height: self.window.window.draw_size().height,
                };

                self.handle
                    .send_event(WindowEvent::Resize(ra.window_size[0], ra.window_size[1]));
            }
        }
    }

    pub fn render_last_state(&mut self, event: Event) -> bool {
        use graphics::*;

        let max_time = 10.0; //seconds
        self.frame_count += 1;

        if self.last_time.elapsed().as_secs_f64() > max_time {
            let fps = self.frame_count as f64 / self.last_time.elapsed().as_secs_f64();
            if fps != self.last_fps {
                println!("FPS: {:.1}", fps);
                self.last_fps = fps;
            }
            self.frame_count = 0;
            self.last_time = Instant::now();
        }

        let mut rs = self.handle.render_state.lock().unwrap();

        let eye = rs.camera_pos;
        let target = rs.camera_target;
        let up = rs.camera_up;

        let view_matrix = nalgebra_glm::look_at_rh(
            &eye.to_naglebra_glm_vec3(),
            &target.to_naglebra_glm_vec3(),
            &up.to_naglebra_glm_vec3(),
        );

        let mut view = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                view[i][j] = view_matrix[(j, i)];
            }
        }

        if rs.render_3d {
            self.renderer.remove_dead_objects();
            rs.remove_dead_objects();

            self.renderer.init_objects(&self.window);
            rs.init_objects(&self.window);

            self.window.draw_3d(&event, |window| {
                // let args = event.render_args().unwrap();

                window
                    .encoder
                    .clear(&window.output_color, gamma_srgb_to_linear(BACKGROUND));
                window.encoder.clear_depth(&window.output_stencil, 1.0);

                for obj_lock in &self.renderer.object_list {
                    let obj = obj_lock.lock().unwrap();
                    let mut data = obj.data.as_ref().unwrap().clone();

                    if !obj.is_visible || obj.is_dead {
                        continue;
                    }

                    if obj.draw_2d {
                        data.u_model_view_proj = obj.model_matrix;
                    } else {
                        data.u_model_view_proj =
                            model_view_projection(obj.model_matrix, view, self.projection);
                    }

                    data.u_model = obj.model_matrix;

                    let pl = match obj.primitive_type {
                        Primitive::LineList => &self.line_pipeline,
                        Primitive::TriangleList => &self.triangle_pipeline,
                        Primitive::TriangleStrip => &self.trans_pipeline,
                        _ => panic!(
                            "Unsupported primitive type for rendering: {:?}",
                            obj.primitive_type
                        ),
                    };
                    window.encoder.draw(&obj.slice.as_ref().unwrap(), pl, &data);
                }

                for obj in rs.objects_3d.iter() {
                    let mut data = obj.data.as_ref().unwrap().clone();

                    if !obj.is_visible || obj.is_dead {
                        continue;
                    }

                    if obj.draw_2d {
                        data.u_model_view_proj = obj.model_matrix;
                    } else {
                        data.u_model_view_proj =
                            model_view_projection(obj.model_matrix, view, self.projection);
                    }

                    data.u_model = obj.model_matrix;

                    data.u_model_view_proj =
                        model_view_projection(obj.model_matrix, view, self.projection);

                    let pl = match obj.primitive_type {
                        Primitive::LineList => &self.line_pipeline,
                        Primitive::TriangleList => &self.triangle_pipeline,
                        Primitive::TriangleStrip => &self.trans_pipeline,
                        _ => panic!(
                            "Unsupported primitive type for rendering: {:?}",
                            obj.primitive_type
                        ),
                    };
                    if obj.vertex_data.len() == 24 {

                        // let v = Vector4::new(1.0, 1.0, 1.0, 1.0);
                        // let transformed = v *  Matrix4::from_slice_f32(data.u_model_view_proj);

                        // println!("{} {}", transformed.x() / transformed.w(), transformed.y() / transformed.w())

                        // println!()
                    } else {
                        window.encoder.draw(&obj.slice.as_ref().unwrap(), pl, &data);
                    }
                }
            });
        }

        let window_size = self.window.window.draw_size();
        let window_height = window_size.height as f64;
        let window_width = window_size.width as f64;

        self.window.draw_2d(&event, |context, graphics, device| {
            // clear(BACKGROUND, graphics);

            for object in &rs.objects_2d {
                fn flip_y(pos: Vector2, window_height: f64) -> Vector2 {
                    pos * Vector2::new(1.0, -1.0) + Vector2::new(0.0, window_height)
                }

                match object {
                    Object2D::Texture { index, pos, scale } => image(
                        &self.textures[*index],
                        context
                            .transform
                            .trans(pos.x(), pos.y())
                            .scale(scale.x(), scale.y()),
                        graphics,
                    ),
                    Object2D::Polygon { pos, color } => {
                        polygon(
                            *color,
                            pos.iter()
                                .map(|x| flip_y(*x, window_height).data)
                                .collect::<Vec<_>>()
                                .as_slice(),
                            context.transform,
                            graphics,
                        );
                    }
                    Object2D::Circle { pos, radius, color } => {
                        let p = flip_y(*pos, window_height) - Vector2::new(*radius, *radius);
                        ellipse(
                            *color,
                            [p[0], p[1], radius * 2.0, radius * 2.0],
                            context.transform,
                            graphics,
                        );
                    }
                    Object2D::Line { start, end, color } => {
                        let start = flip_y(*start, window_height);
                        let end = flip_y(*end, window_height);
                        line(
                            *color,
                            1.0,
                            [start[0], start[1], end[0], end[1]],
                            context.transform,
                            graphics,
                        );
                    }
                    Object2D::Text {
                        pos,
                        text,
                        color,
                        font_size,
                        text_align,
                    } => {
                        let text_width = self.glyphs.width(*font_size, text).unwrap();

                        let dx = match text_align.horizontal {
                            Align::Min => 0.0,
                            Align::Center => -text_width / 2.0,
                            Align::Max => -text_width,
                        };

                        let dy = match text_align.vertical {
                            Align::Min => 0.0,
                            Align::Center => (*font_size as f64) / 2.0,
                            Align::Max => *font_size as f64,
                        };

                        let p = flip_y(*pos, window_height) + Vector2::new(dx, dy);

                        text::Text::new_color(*color, *font_size)
                            .draw(
                                &text,
                                &mut self.glyphs,
                                &context.draw_state,
                                context.transform.trans(p[0], p[1]),
                                graphics,
                            )
                            .unwrap();
                    }
                    Object2D::Text3D {
                        pos,
                        text,
                        color,
                        font_size,
                        text_align,
                    } => {
                        let kek = model_view_projection(vecmath::mat4_id(), view, self.projection);

                        let hom = Vector4 {
                            data: [pos.x(), pos.y(), pos.z(), 1.0],
                        } * Matrix4::from_slice_f32(kek);

                        if hom.w() < 0.0 {
                            continue;
                        }

                        let tra = Vector2::new(hom.x() / hom.w(), hom.y() / hom.w());

                        if tra.x() < -1.0 || tra.x() > 1.0 || tra.y() < -1.0 || tra.y() > 1.0 {
                            continue;
                        }

                        let screen_coord = Vector2::new(
                            (tra.x() + 1.0) / 2.0 * window_width,
                            (-tra.y() + 1.0) / 2.0 * window_height,
                        );

                        let text_width = self.glyphs.width(*font_size, text).unwrap();

                        let dx = match text_align.horizontal {
                            Align::Min => 0.0,
                            Align::Center => -text_width / 2.0,
                            Align::Max => -text_width,
                        };

                        let dy = match text_align.vertical {
                            Align::Min => 0.0,
                            Align::Center => (*font_size as f64) / 2.0,
                            Align::Max => *font_size as f64,
                        };

                        // let p = Vector2::new(transformed.x(), transformed.y()) + Vector2::new(dx, dy);
                        let p = screen_coord + Vector2::new(dx, dy);

                        text::Text::new_color(*color, *font_size)
                            .draw(
                                &text,
                                &mut self.glyphs,
                                &context.draw_state,
                                context.transform.trans(p[0], p[1]),
                                graphics,
                            )
                            .unwrap();
                    }
                }
            }

            self.glyphs.factory.encoder.flush(device);
        });

        drop(rs);
        // self.window.swap_buffers();

        return true;
    }
}

fn get_projection(w: &PistonWindow) -> vecmath::Matrix4<f32> {
    let draw_size = w.window.draw_size();

    // println!("Draw size: {:?}", draw_size);
    CameraPerspective {
        fov: 90.0,
        near_clip: 0.001,
        far_clip: 1000.0,
        aspect_ratio: (draw_size.width as f32) / (draw_size.height as f32),
    }
    .projection()
}
