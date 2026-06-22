mod gameObject;
use macroquad::prelude::*;
use crate::gameObject::GameObject;

#[macroquad::main("gameEngine")]
async fn main(){

    let mut objects = Vec::new();
    let player = GameObject::new(100.0, 100.0, 50.0, 50.0, 1.0, 1.0);
    objects.push(player);

    let dt = get_frame_time();

    loop{
        clear_background(BLACK);

        for obj in &mut objects {
            obj.update(dt);
        }

        for obj in &objects {
            obj.render();
        }

        /*
        }*/

        

        next_frame().await;
    }
}