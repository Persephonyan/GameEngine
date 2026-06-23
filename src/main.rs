mod game_world;
mod game_object;
mod camera;
use macroquad::prelude::*;
use crate::game_object::*;
use crate::game_world::*;
use crate::camera::*;

#[macroquad::main("gameEngine")]
async fn main(){
    let mut world = GameWorld::new();
    let player = GameObject::new(300.0, 300.0, 50.0, 50.0, 0.0, 0.0, ObjectType::Player);
    let mut camera = GameCamera::new(200.0, 0.0);
    world.add_object(player);
    world.add_obstacles();


    loop{
        let dt = get_frame_time();
        clear_background(BLACK);

        world.update(dt, &mut camera);
        world.render(&mut camera);

        next_frame().await;
    }
}