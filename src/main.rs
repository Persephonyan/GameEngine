mod game_object;
mod game_world;
use macroquad::prelude::*;
use crate::game_object::*;
use crate::game_world::*;

#[macroquad::main("gameEngine")]
async fn main(){
    let mut world = GameWorld::new();
    let player = GameObject::new(100.0, 100.0, 50.0, 50.0, 0.0, 0.0, ObjectType::Player);
    world.add_object(player);


    loop{
        let dt = get_frame_time();
        clear_background(BLACK);

        world.update(dt);
        world.render();

        next_frame().await;
    }
}