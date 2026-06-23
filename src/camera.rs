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
}