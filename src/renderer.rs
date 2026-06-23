use crate::{camera::GameCamera, renderer};
use crate::game_object::*;
use macroquad::prelude::*;


pub struct Renderer{
    pub game_camera: GameCamera,
}

impl Renderer{
    pub fn new(game_camera: GameCamera) -> Renderer {
        Renderer { game_camera }
    }

    pub fn render(&mut self, object: &GameObject) {
        let colour = if object.object_type == ObjectType::Player{
                BLUE
            } else if object.object_type == ObjectType::Wall{
                BROWN
            } else if object.touched{
                GREEN
            } else {
                RED
            };
            draw_rectangle(
            object.x - self.game_camera.x,
            object.y - self.game_camera.y,
            object.width,
            object.height,
            colour
        )}
}