
use gfx::Primitive;
use gfx_device_gl::Resources;
use piston_window::PistonWindow;

use crate::gui::colors::{BLUE, GREEN, RED, VIOLET, WHITE, YELLOW};
use crate::{algebra::vector::Vector2, gui::colors::RenderColor};
use crate::gui::Vertex;
use crate::gui::pipe;

#[derive(Clone, Debug)]
pub enum Align {
    Min, Center, Max,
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
    Text {
        pos: Vector2,
        text: String,
        color: RenderColor,
        text_align: TextAlign,
        font_size: u32,
    }
}

#[derive(Clone)]
pub struct Object3D {
    pub is_dirty: bool,
    pub is_dead: bool,
    pub is_visible: bool,
    pub draw_2d: bool,
    pub vertex_data: Vec<Vertex>,
    pub index_data: Vec<u16>,
    pub primitive_type: gfx::Primitive,
    pub slice: Option<gfx::Slice<Resources>>,
    pub data: Option<pipe::Data<Resources>>,
    pub model_matrix: vecmath::Matrix4<f32>,
}

impl Object3D {
    pub fn new(vertex_data: Vec<Vertex>, index_data: Vec<u16>, primitive: Primitive) -> Self {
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
    pub fn new_2d(vertex_data: Vec<Vertex>, index_data: Vec<u16>, primitive: Primitive) -> Self {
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
            Vertex::new([-1.0, -1.0,  1.0], RED),
            Vertex::new([ 1.0, -1.0,  1.0], RED),
            Vertex::new([ 1.0,  1.0,  1.0], RED),
            Vertex::new([-1.0,  1.0,  1.0], RED),
            //bottom (0, 0, -1)
            Vertex::new([ 1.0,  1.0, -1.0], WHITE),
            Vertex::new([-1.0,  1.0, -1.0], WHITE),
            Vertex::new([-1.0, -1.0, -1.0], WHITE),
            Vertex::new([ 1.0, -1.0, -1.0], WHITE),
            //right (1, 0, 0)
            Vertex::new([ 1.0, -1.0, -1.0], BLUE),
            Vertex::new([ 1.0,  1.0, -1.0], BLUE),
            Vertex::new([ 1.0,  1.0,  1.0], BLUE),
            Vertex::new([ 1.0, -1.0,  1.0], BLUE),
            //left (-1, 0, 0)
            Vertex::new([-1.0,  1.0,  1.0], GREEN),
            Vertex::new([-1.0, -1.0,  1.0], GREEN),
            Vertex::new([-1.0, -1.0, -1.0], GREEN),
            Vertex::new([-1.0,  1.0, -1.0], GREEN),
            //front (0, 1, 0)
            Vertex::new([-1.0,  1.0, -1.0], VIOLET),
            Vertex::new([ 1.0,  1.0, -1.0], VIOLET),
            Vertex::new([ 1.0,  1.0,  1.0], VIOLET),
            Vertex::new([-1.0,  1.0,  1.0], VIOLET),
            //back (0, -1, 0)
            Vertex::new([ 1.0, -1.0,  1.0], YELLOW),
            Vertex::new([-1.0, -1.0,  1.0], YELLOW),
            Vertex::new([-1.0, -1.0, -1.0], YELLOW),
            Vertex::new([ 1.0, -1.0, -1.0], YELLOW),
        ];

        let index_data = vec![
            0,  1,  2,  2,  3,  0, // top
            4,  6,  5,  6,  4,  7, // bottom
            8,  9, 10, 10, 11,  8, // right
            12, 14, 13, 14, 12, 15, // left
            16, 18, 17, 18, 16, 19, // front
            20, 21, 22, 22, 23, 20, // back
        ];

        Object3D::new(vertex_data, index_data, Primitive::TriangleList)
    }

    pub fn gen_buffers(&mut self, window: &PistonWindow) {
        use gfx::traits::*;

        let mut factory = window.factory.clone();

        let (vbuf, slice) = factory.create_vertex_buffer_with_slice
        (&self.vertex_data, self.index_data.as_slice());

        let texels = [
            [0xff, 0xff, 0xff, 0x00],
            [0xff, 0x00, 0x00, 0x00],
            [0x00, 0xff, 0x00, 0x00],
            [0x00, 0x00, 0xff, 0x00]
        ];
        let (_, texture_view) = factory.create_texture_immutable::<gfx::format::Rgba8>(
            gfx::texture::Kind::D2(2, 2, gfx::texture::AaMode::Single),
            gfx::texture::Mipmap::Provided,
            &[&texels]).unwrap();

        let sinfo = gfx::texture::SamplerInfo::new(
            gfx::texture::FilterMethod::Bilinear,
            gfx::texture::WrapMode::Clamp);

        let data = pipe::Data {
            vbuf,
            u_model_view_proj: [[0.0; 4]; 4],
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

