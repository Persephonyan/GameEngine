use crate::game_object::*;
use macroquad::prelude::*;
use ::rand::Rng;

pub struct GameWorld {
    pub spawn_timer: f32,
    pub enemy_total: i32,
    pub objects: Vec<GameObject>,
}

impl GameWorld {
    pub fn new() -> GameWorld {
        GameWorld { objects: Vec::new(), spawn_timer: 0.0, enemy_total: 0 }
    }

    pub fn add_object(&mut self, object: GameObject) {
        self.objects.push(object);
    }

    pub fn remove_object(&mut self, index: usize) {
        self.objects.remove(index);
    }

    pub fn add_obstacles(&mut self) {
        let wall = GameObject::new(300.0, 300.0, 50.0, 200.0, 0.0, 0.0, ObjectType::Wall);
        self.add_object(wall);
    }

    pub fn spawn_enemy(&mut self) {
        let mut rng = ::rand::rng();
        let enemy1 = GameObject::new(rng.random_range(0.0..screen_width()),rng.random_range(0.0..screen_height()), 50.0,
        50.0, rng.random_range(80.0..100.0), rng.random_range(80.0..100.0), ObjectType::Enemy);
        self.add_object(enemy1);

        self.enemy_total += 1;
        }


    pub fn update(&mut self, dt: f32) {
        self.spawn_timer += dt;

        if self.spawn_timer >= 1.0 && self.enemy_total < 10 {
            self.spawn_timer = 0.0;

            self.spawn_enemy();
        }
        for obj in &mut self.objects{
            obj.update(dt);
            obj.collision_check_screen_bounds();
        }
        for i in 0..self.objects.len(){
            for j in (i+1)..self.objects.len(){
                let (left, right) = self.objects.split_at_mut(j);

                let obj1 = &mut left[i];

                let obj2 = &mut right[0];

                obj1.collision_check(obj2);
                obj2.collision_check(obj1);
            }
        }
    }

    pub fn render(&mut self) {
        for obj in &mut self.objects{
            obj.render();
        }
    }
}
