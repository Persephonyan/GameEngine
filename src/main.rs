mod game_world;
mod game_object;
mod camera;
mod renderer;
mod input;
mod game_Object;
use macroquad::prelude::*;
use crate::game_object::*;
use crate::game_world::*;
use crate::camera::*;
use crate::renderer::Renderer;

#[macroquad::main("gameEngine")]
async fn main(){
    let mut world = GameWorld::new();
    let player = GameObject::new(300.0, 300.0, 50.0, 50.0, 0.0, 0.0, ObjectType::Player);
    let mut renderer = Renderer::new(GameCamera::new(player.x, player.y));
    world.add_object(player);
    world.add_obstacles();


    loop{
        let dt = get_frame_time();
        clear_background(BLACK);

        world.update(dt, &mut renderer.game_camera);
        world.render(&mut renderer);

        next_frame().await;
    }
}