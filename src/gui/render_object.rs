use core::f64;
use std::fs::{self};

use gfx::Primitive;
use gfx_device_gl::Resources;
use graphics::color::gamma_srgb_to_linear;
use piston_window::PistonWindow;

use crate::algebra::vector::Vector3;
use crate::gui::colors::{BLUE, GREEN, RED, VIOLET, WHITE, YELLOW};
use crate::gui::pipe;
use crate::gui::Vertex;
use crate::quality_racing::user_settings::ColorSettings;
use crate::{algebra::vector::Vector2, gui::colors::RenderColor};

#[derive(Clone, Debug)]
pub enum Align {
    Min,
    Center,
    Max,
}

#[derive(Clone, Debug)]
pub struct TextAlign {
    pub vertical: Align,
    pub horizontal: Align,
}

#[derive(Clone, Debug)]
pub enum Object2D {
    Circle {
        pos: Vector2,
        radius: f64,
        color: RenderColor,
    },
    Line {
        start: Vector2,
        end: Vector2,
        color: RenderColor,
    },
    Polygon {
        pos: Vec<Vector2>,
        color: RenderColor,
    },
    Text {
        pos: Vector2,
        text: String,
        color: RenderColor,
        text_align: TextAlign,
        font_size: u32,
    },
    Text3D {
        pos: Vector3,
        text: String,
        color: RenderColor,
        text_align: TextAlign,
        font_size: u32,
    },
    Texture {
        index: usize,
        pos: Vector2,
        scale: Vector2,
    },
}

#[derive(Clone)]
pub struct Object3D {
    pub is_dirty: bool,
    pub is_dead: bool,
    pub is_visible: bool,
    pub draw_2d: bool,
    pub vertex_data: Vec<Vertex>,
    pub index_data: Vec<u32>,
    pub primitive_type: gfx::Primitive,
    pub slice: Option<gfx::Slice<Resources>>,
    pub data: Option<pipe::Data<Resources>>,
    pub model_matrix: vecmath::Matrix4<f32>,
}

impl Object3D {
    pub fn new(vertex_data: Vec<Vertex>, index_data: Vec<u32>, primitive: Primitive) -> Self {
        Object3D {
            vertex_data,
            index_data,
            is_dirty: true,
            is_dead: false,
            is_visible: true,
            draw_2d: false,
            slice: None,
            data: None,
            primitive_type: primitive,
            model_matrix: vecmath::mat4_id(),
        }
    }

    //Drawn directly in screenspace
    pub fn new_2d(vertex_data: Vec<Vertex>, index_data: Vec<u32>, primitive: Primitive) -> Self {
        Object3D {
            vertex_data,
            index_data,
            is_dirty: true,
            is_dead: false,
            is_visible: true,
            draw_2d: true,
            slice: None,
            data: None,
            primitive_type: primitive,
            model_matrix: vecmath::mat4_id(),
        }
    }

    pub fn delete(&mut self) {
        self.is_dead = true;
        self.is_visible = false;
        self.is_dirty = false;
    }

    pub fn is_initialized(&self) -> bool {
        self.slice.is_some() && self.data.is_some()
    }

    pub fn gen_cube() -> Self {
        let vertex_data = vec![
            //top (0, 0, 1)
            Vertex::new([-1.0, -1.0, 1.0], RED),
            Vertex::new([1.0, -1.0, 1.0], RED),
            Vertex::new([1.0, 1.0, 1.0], RED),
            Vertex::new([-1.0, 1.0, 1.0], RED),
            //bottom (0, 0, -1)
            Vertex::new([1.0, 1.0, -1.0], WHITE),
            Vertex::new([-1.0, 1.0, -1.0], WHITE),
            Vertex::new([-1.0, -1.0, -1.0], WHITE),
            Vertex::new([1.0, -1.0, -1.0], WHITE),
            //right (1, 0, 0)
            Vertex::new([1.0, -1.0, -1.0], BLUE),
            Vertex::new([1.0, 1.0, -1.0], BLUE),
            Vertex::new([1.0, 1.0, 1.0], BLUE),
            Vertex::new([1.0, -1.0, 1.0], BLUE),
            //left (-1, 0, 0)
            Vertex::new([-1.0, 1.0, 1.0], GREEN),
            Vertex::new([-1.0, -1.0, 1.0], GREEN),
            Vertex::new([-1.0, -1.0, -1.0], GREEN),
            Vertex::new([-1.0, 1.0, -1.0], GREEN),
            //front (0, 1, 0)
            Vertex::new([-1.0, 1.0, -1.0], VIOLET),
            Vertex::new([1.0, 1.0, -1.0], VIOLET),
            Vertex::new([1.0, 1.0, 1.0], VIOLET),
            Vertex::new([-1.0, 1.0, 1.0], VIOLET),
            //back (0, -1, 0)
            Vertex::new([1.0, -1.0, 1.0], YELLOW),
            Vertex::new([-1.0, -1.0, 1.0], YELLOW),
            Vertex::new([-1.0, -1.0, -1.0], YELLOW),
            Vertex::new([1.0, -1.0, -1.0], YELLOW),
        ];

        let index_data = vec![
            0, 1, 2, 2, 3, 0, // top
            4, 6, 5, 6, 4, 7, // bottom
            8, 9, 10, 10, 11, 8, // right
            12, 14, 13, 14, 12, 15, // left
            16, 18, 17, 18, 16, 19, // front
            20, 21, 22, 22, 23, 20, // back
        ];

        Object3D::new(vertex_data, index_data, Primitive::TriangleList)
    }

    pub fn load_obj_file(path: &str, color_settings: &ColorSettings) -> Object3D {
        let mut vertices = Vec::new();
        let mut pos = Vec::new();
        let mut normals = Vec::new();
        let mut indices = Vec::new();

        let text: String = fs::read_to_string(path).unwrap();

        let mut color = color_settings.main_color.clone();

        for line in text.lines() {
            let split = line.split(" ").collect::<Vec<_>>();

            if split.is_empty() {
                continue;
            }

            match split[0] {
                "usemtl" => match split[1] {
                    "Glass" => {
                        color = [0.01, 0.01, 0.01, 0.0];
                    }
                    "Headlight" => {
                        color = [0.7, 0.4, 0.1, 1.0];
                    }
                    "Material" => {
                        color = [1.0, 0.1, 0.1, 1.0];
                    }
                    "Bumper" => {
                        color = color_settings.bumper_color.clone();
                    }
                    "Mirror" => {
                        color = [0.8, 0.8, 0.8, 1.0];
                    }
                    "Tire" => {
                        color = [0.1, 0.1, 0.1, 1.0];
                    }
                    "Rim" => {
                        color = color_settings.rim_color.clone();
                    }
                    "Spoiler" => {
                        color = color_settings.spoiler_color.clone();
                    }
                    _ => {}
                },

                "v" => {
                    pos.push([
                        split[1].parse::<f32>().unwrap(),
                        split[2].parse::<f32>().unwrap(),
                        split[3].parse::<f32>().unwrap(),
                    ]);
                }

                "vn" => {
                    normals.push([
                        split[1].parse::<f32>().unwrap(),
                        split[2].parse::<f32>().unwrap(),
                        split[3].parse::<f32>().unwrap(),
                    ]);
                }
                "f" => {
                    // if color == [0.01, 0.01, 0.01, 0.0] {
                    //     continue;
                    // }

                    let integer = split
                        .iter()
                        .skip(1)
                        .map(|x| {
                            x.split("/")
                                .map(|s| {
                                    if s.is_empty() {
                                        return u32::MAX;
                                    }
                                    s.parse::<u32>().unwrap() - 1
                                })
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>();

                    let mut vs = integer
                        .iter()
                        .map(|list| {
                            let [x, y, z] = pos[list[0] as usize];
                            let [nx, ny, nz] = normals[list[2] as usize];

                            //Low poly
                            let scale = 0.5;
                            let p = [-x * scale - 0.1, z * scale, (y + 1.0) * scale];
                            let n = [-nx, nz, ny];

                            //Civic
                            // let scale = 50.0;
                            // let p = [z * scale, x * scale - 0.1, (y + 1.0) * scale];

                            //F1
                            // let scale = 0.3;
                            // let p = [y * scale, -x * scale - 0.1, -z * scale];

                            let c = gamma_srgb_to_linear(color);
                            Vertex::new_with_normal(p, c, n)
                        })
                        .collect::<Vec<_>>();

                    let start_index = vertices.len();

                    for i in 2..vs.len() {
                        indices.push(start_index as u32);
                        indices.push((start_index + i) as u32);
                        indices.push((start_index + i - 1) as u32);
                    }

                    vertices.append(&mut vs);
                }
                _ => {}
            }
        }

        let mut max_x = f32::MIN;
        let mut min_x = f32::MAX;
        let mut max_y = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_z = f32::MIN;
        let mut min_z = f32::MAX;

        for v in &vertices {
            max_x = max_x.max(v.a_pos[0]);
            min_x = min_x.min(v.a_pos[0]);

            max_y = max_y.max(v.a_pos[1]);
            min_y = min_y.min(v.a_pos[1]);

            max_z = max_z.max(v.a_pos[2]);
            min_z = min_z.min(v.a_pos[2]);
        }

        //Normalize to ground height
        for i in 0..vertices.len() {
            vertices[i].a_pos[2] -= min_z;
        }

        //Add shadows
        indices.push((vertices.len() + 0) as u32);
        indices.push((vertices.len() + 1) as u32);
        indices.push((vertices.len() + 2) as u32);

        indices.push((vertices.len() + 0) as u32);
        indices.push((vertices.len() + 2) as u32);
        indices.push((vertices.len() + 3) as u32);

        let gray = [0.05, 0.05, 0.05, 1.0];
        let x_scale = 0.88;
        let y_scale = 0.65;
        vertices.push(Vertex::new_with_normal(
            [min_x * x_scale * 0.95, min_y * y_scale, 0.0],
            gray,
            [0.0, 0.0, 1.0],
        ));
        vertices.push(Vertex::new_with_normal(
            [max_x * x_scale, min_y * y_scale, 0.0],
            gray,
            [0.0, 0.0, 1.0],
        ));
        vertices.push(Vertex::new_with_normal(
            [max_x * x_scale, max_y * y_scale, 0.0],
            gray,
            [0.0, 0.0, 1.0],
        ));
        vertices.push(Vertex::new_with_normal(
            [min_x * x_scale * 0.95, max_y * y_scale, 0.0],
            gray,
            [0.0, 0.0, 1.0],
        ));

        // use crate::quality_racing::car;
        // let length = car::HB_LENGTH / 2.0;
        // let width = car::HB_WIDTH / 2.0;
        // let gray = [1.0, 0.0, 0.0, 1.0];
        // vertices.push(Vertex::new_with_normal([length as f32, width as f32, 0.3], gray, [0.0, 0.0, 1.0]));
        // vertices.push(Vertex::new_with_normal([-length as f32, width as f32, 0.3], gray, [0.0, 0.0, 1.0]));
        // vertices.push(Vertex::new_with_normal([-length as f32, -width as f32, 0.3], gray, [0.0, 0.0, 1.0]));
        // vertices.push(Vertex::new_with_normal([length as f32, -width as f32, 0.3], gray, [0.0, 0.0, 1.0]));

        Object3D::new(vertices, indices, Primitive::TriangleList)
    }

    pub fn gen_buffers(&mut self, window: &PistonWindow) {
        use gfx::traits::*;

        let mut factory = window.factory.clone();

        let (vbuf, slice) =
            factory.create_vertex_buffer_with_slice(&self.vertex_data, self.index_data.as_slice());

        let texels = [
            [0xff, 0xff, 0xff, 0x00],
            [0xff, 0x00, 0x00, 0x00],
            [0x00, 0xff, 0x00, 0x00],
            [0x00, 0x00, 0xff, 0x00],
        ];
        let (_, texture_view) = factory
            .create_texture_immutable::<gfx::format::Rgba8>(
                gfx::texture::Kind::D2(2, 2, gfx::texture::AaMode::Single),
                gfx::texture::Mipmap::Provided,
                &[&texels],
            )
            .unwrap();

        let sinfo = gfx::texture::SamplerInfo::new(
            gfx::texture::FilterMethod::Bilinear,
            gfx::texture::WrapMode::Clamp,
        );

        let data = pipe::Data {
            vbuf,
            u_model_view_proj: [[0.0; 4]; 4],
            u_model: [[0.0; 4]; 4],
            t_color: (texture_view, factory.create_sampler(sinfo)),
            out_color: window.output_color.clone(),
            out_depth: window.output_stencil.clone(),
        };

        self.data = Some(data);
        self.slice = Some(slice);
        self.is_dirty = false;
    }

    pub fn on_resize(&mut self, window: &PistonWindow) {
        self.data.as_mut().unwrap().out_color = window.output_color.clone();
        self.data.as_mut().unwrap().out_depth = window.output_stencil.clone();
    }
}
