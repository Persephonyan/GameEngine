use crate::{camera::GameCamera, game_object::*, renderer::{self, Renderer}};
use macroquad::prelude::*;
use ::rand::Rng;

pub struct GameWorld {
    pub spawn_timer: f32,
    pub enemy_total: i32,
    pub objects: Vec<GameObject>,
    pub world_width: f32,
    pub world_height: f32,
}

impl GameWorld {
    pub fn new() -> GameWorld {
        GameWorld { objects: Vec::new(), spawn_timer: 0.0, enemy_total: 0, world_width: 3000.0, world_height: 3000.0 }
    }

    pub fn add_object(&mut self, object: GameObject) {
        self.objects.push(object);
    }

    pub fn _remove_object(&mut self, index: usize) {
        self.objects.remove(index);
    }

    pub fn add_obstacles(&mut self) {
        let wall_border_bottom = GameObject::new(0.0, self.world_height, self.world_width, 100.0, 
            0.0, 0.0, ObjectType::Wall);
        let wall_border_top = GameObject::new(0.0, 0.0, self.world_width, 100.0, 
            0.0, 0.0, ObjectType::Wall);
        let wall_border_left = GameObject::new(0.0, 0.0, 100.0, self.world_height, 
            0.0, 0.0, ObjectType::Wall);
        let wall_border_right = GameObject::new(self.world_width, 0.0, 100.0, self.world_height, 
            0.0, 0.0, ObjectType::Wall);
        self.add_object(wall_border_bottom);
        self.add_object(wall_border_top);
        self.add_object(wall_border_left);
        self.add_object(wall_border_right);
    }

    pub fn spawn_enemy(&mut self) {
        let mut rng = ::rand::rng();
        let enemy1 = GameObject::new(rng.random_range(0.0..screen_width()),rng.random_range(0.0..screen_height()), 50.0,
        50.0, rng.random_range(80.0..100.0), rng.random_range(80.0..100.0), ObjectType::Enemy);
        self.add_object(enemy1);

        self.enemy_total += 1;
        }


    pub fn update(&mut self, dt: f32, game_camera: &mut GameCamera) {
        self.spawn_timer += dt;
        let mut world_end_x = false;
        let mut world_end_y = false;

        if self.spawn_timer >= 1.0 && self.enemy_total < 10 {
            self.spawn_timer = 0.0;

            self.spawn_enemy();
        }
        for obj in &mut self.objects{
            obj.update(dt);
            if obj.object_type == ObjectType::Player{
                if (obj.x + obj.width) >= (self.world_width - (screen_width()/2.0))
                {
                    game_camera.x = self.world_width - (screen_width());
                    world_end_x = true
                } else if (obj.x) <= (screen_width()/2.0) {
                    game_camera.x = 0.0;
                    world_end_x = true;
                }
                if (obj.y + obj.height) >= (self.world_height - (screen_height()/2.0)){
                    game_camera.y = self.world_height - (screen_height());
                    world_end_y = true
                } else if (obj.y) <= (screen_height()/2.0) {
                    game_camera.y = 0.0;
                    world_end_y = true;
                }
                if !world_end_x{
                game_camera.x = obj.x - (screen_width()/2.0) + (obj.width/2.0);
                }
                if !world_end_y {
                    game_camera.y = obj.y - (screen_height()/2.0) + (obj.height/2.0);

                }
            }
            obj.collision_check_screen_bounds(self.world_width, self.world_height);
        }
        for i in 0..self.objects.len(){
            for j in (i+1)..self.objects.len(){
                let (left, right) = self.objects.split_at_mut(j);

                let mut obj1 = &mut left[i];

                let mut obj2 = &mut right[0];

                collision_check(&mut obj1, &mut obj2);
            }
        }
    }
       
    pub fn render(&mut self, renderer: &mut Renderer){
        for obj in &mut self.objects{
            renderer.render(obj);
        }
    }

}
