mod gameObject;
use macroquad::prelude::*;
use crate::gameObject::GameObject;
use ::rand::Rng;

#[macroquad::main("gameEngine")]
async fn main(){

    let mut rng = ::rand::rng();
    let mut objects = Vec::new();
    let player = GameObject::new(100.0, 100.0, 50.0, 50.0, 0.0, 0.0, true);
    let enemy1 = GameObject::new(rng.random_range(0.0..screen_width()),rng.random_range(0.0..screen_height()), 50.0, 50.0, rng.random_range(80.0..100.0), 
    rng.random_range(80.0..100.0), false);
    objects.push(player);
    objects.push(enemy1);

    let dt = get_frame_time();

    loop{
        clear_background(BLACK);

        for obj in &mut objects {
            obj.update(dt);
        }

        for obj in &objects {
            obj.render();
        }   

        next_frame().await;
    }
}