use macroquad::prelude::*;

use crate::game_object::{GameObject, ObjectType};

pub struct GameCamera {
    pub x: f32,
    pub y: f32,
}

impl GameCamera{
    pub fn new(x: f32, y: f32) -> GameCamera {
        GameCamera{x, y}
    }

    pub fn render_from_camera(&mut self, object_to_render: &mut GameObject){
        let color = if object_to_render.object_type == ObjectType::Player{
                BLUE
            } else if object_to_render.object_type == ObjectType::Wall{
                BROWN
            } else if object_to_render.touched{
                GREEN
            } else {
                RED
            };
        draw_rectangle(
            object_to_render.x - self.x,
            object_to_render.y - self.y,
            object_to_render.width,
            object_to_render.height,
            color
        )
    }
}