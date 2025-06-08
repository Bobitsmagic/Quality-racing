use crate::{algebra::vector2::Vector2, gui::colors::RenderColor};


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
pub enum RenderObject {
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


pub fn create_polygon(
    positions: Vec<Vector2>,
    color: RenderColor,
) -> Vec<RenderObject> {
    let mut objects = Vec::new();
    for i in 0..positions.len() {
        let start = positions[i];
        let end = positions[(i + 1) % positions.len()];
        objects.push(RenderObject::Line {
            start,
            end,
            color: color.clone(),
        });
    }
    objects
}