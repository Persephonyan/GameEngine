mod game_object;
use macroquad::prelude::*;
use crate::game_object::GameObject;
use ::rand::Rng;
use std::time::{Duration, Instant};

#[macroquad::main("gameEngine")]
async fn main(){

    let seconds = Duration::from_secs(5);
    let mut rng = ::rand::rng();
    let mut objects = Vec::new();
    let player = GameObject::new(100.0, 100.0, 50.0, 50.0, 0.0, 0.0, true);
    objects.push(player);
    let enemy1 = GameObject::new(rng.random_range(0.0..screen_width()),rng.random_range(0.0..screen_height()), 50.0, 50.0, rng.random_range(80.0..100.0), 
        rng.random_range(80.0..100.0), false);
    objects.push(enemy1);
    let mut start = Instant::now();

    let dt = get_frame_time();

    loop{
        clear_background(BLACK);

        if Instant::now() - start >= seconds{
            let enemy1 = GameObject::new(rng.random_range(0.0..screen_width()),rng.random_range(0.0..screen_height()), 50.0, 50.0, rng.random_range(80.0..100.0), 
                rng.random_range(80.0..100.0), false);
            objects.push(enemy1);

            start = Instant::now();
        }

        for obj in &mut objects {
            obj.update(dt);
        }

        for obj in &mut objects{
            obj.collision_check_screen_bounds();
        }

        for i in 0..objects.len(){
            for j in (i+1)..objects.len(){
                let (left, right) = objects.split_at_mut(j);

                let obj1 = &mut left[i];

                let obj2 = &mut right[0];

                obj1.collision_check(obj2);
            }
        }        

        objects.retain(|obj| !obj.touched);

        for obj in &objects {
            obj.render();
        }   

        next_frame().await;
    }
}