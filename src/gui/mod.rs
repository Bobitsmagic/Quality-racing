pub mod visualizer;
pub mod vis_handle;
pub mod render_state;
pub mod engine_handle;
pub mod render_object;
pub mod colors;
pub mod renderer_3d;
pub mod input;
pub mod hud;
pub mod frame_timer;
pub mod camera_settings;

use gfx;

gfx_pipeline!( pipe {
    vbuf: gfx::VertexBuffer<Vertex> = (),
    u_model_view_proj: gfx::Global<[[f32; 4]; 4]> = "u_model_view_proj",
    u_model: gfx::Global<[[f32; 4]; 4]> = "u_model",
    t_color: gfx::TextureSampler<[f32; 4]> = "t_color",
    out_color: gfx::RenderTarget<::gfx::format::Srgba8> = "o_Color",
    out_depth: gfx::DepthTarget<::gfx::format::DepthStencil> =
        gfx::preset::depth::LESS_EQUAL_WRITE,
});

gfx_vertex_struct!( Vertex {
    a_pos: [f32; 4] = "a_pos",
    a_color: [f32; 4] = "a_color",
    a_normal: [f32; 4] = "a_normal",
});

impl Vertex {
    pub fn new(pos: [f32; 3], col: [f32; 4]) -> Vertex {
        Vertex {
            a_pos: [pos[0], pos[1], pos[2], 1.0],
            a_color: col,
            a_normal: [0.0, 1.0, 0.0, 0.0],
        }
    }

    pub fn new_with_normal(pos: [f32; 3], col: [f32; 4], normal: [f32; 3]) -> Vertex {
        Vertex {
            a_pos: [pos[0], pos[1], pos[2], 1.0],
            a_color: col,
            a_normal: [normal[0], normal[1], normal[2], 0.0],
        }
    }
}