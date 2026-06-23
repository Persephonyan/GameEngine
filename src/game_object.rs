use std::ops::ControlFlow::Break;

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectType{
    Player,
    Enemy,
    Wall,
}

pub struct GameObject {
    pub x: f32,
    pub y: f32,

    pub width: f32,
    pub height: f32,

    pub vx: f32,
    pub vy: f32,

    pub object_type: ObjectType,
    pub touched: bool,
}

impl GameObject{
    pub fn new(x: f32, y: f32, width: f32, height: f32, vx: f32, vy: f32, object_type: ObjectType, ) -> GameObject {
        
        GameObject {x, y, width, height, vx, vy, object_type, touched: false,}
    }

    pub fn update(&mut self, dt: f32) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.player_movement(dt);
    }

    pub fn player_movement(&mut self, dt: f32) {
        if ObjectType::Player == self.object_type {
            const FRICTION: f32 = 0.8;


            if self.vx.abs() < 5.0{
                self.vx = 0.0;
            }

            if self.vy.abs() < 5.0{
                self.vy = 0.0;
            }

            if is_key_down(KeyCode::W) {
            self.vy -= 500.0 * dt;
            }

            if is_key_down(KeyCode::S) {
            self.vy += 500.0 * dt;
            }

            if is_key_down(KeyCode::A) {
            self.vx -= 500.0 * dt;
            }

            if is_key_down(KeyCode::D) {
            self.vx += 500.0 * dt;
            }

            self.vx -= self.vx * FRICTION * dt;
            self.vy -= self.vy * FRICTION * dt;
        }
    }

    pub fn collision_check_screen_bounds(&mut self) {
        if ObjectType::Player == self.object_type  {
            if self.x + self.width > screen_width(){
                self.x = screen_width() - self.width;
                self.vx = 0.0;
            }

            if self.x < 0.0{
                self.x = 0.0;
                self.vx = 0.0;
            }

            if self.y + self.height > screen_height(){
                self.y = screen_height() - self.height;
                self.vy = 0.0;
            }

            if self.y < 0.0{
                self.y = 0.0;
                self.vy = 0.0;
            }
        } 
        else {
            if self.x + self.width > screen_width(){
                self.x = screen_width() - self.width;
                self.vx = -self.vx;
            }

            if self.x < 0.0{
                self.x = 0.0;
                self.vx = -self.vx;
            }

            if self.y + self.height > screen_height(){
                self.y = screen_height() - self.height;
                self.vy = -self.vy;
            }

            if self.y < 0.0{
                self.y = 0.0;
                self.vy = -self.vy;
            }

        }
    }

    pub fn render(&self) {
        let color = if ObjectType::Player == self.object_type {
            BLUE
        }
        else if ObjectType::Wall == self.object_type {
            BROWN
        }
        else if ObjectType::Enemy == self.object_type && self.touched {
            GREEN
        }
        else {
            RED
        };

        draw_rectangle(
            self.x,
            self.y,
            self.width,
            self.height,
            color,
        );
    }
}

pub fn collision_check(object1: &mut GameObject, object2: &mut GameObject) {
        if object1.x < object2.x + object2.width
        && object1.x + object1.width > object2.x
        && object1.y < object2.y + object2.height
        && object1.y + object1.height > object2.y {
            match (object1.object_type, object2.object_type) {
                (ObjectType::Enemy, ObjectType::Wall) | (ObjectType::Wall, ObjectType::Enemy) => {
                    let object1_is_wall = object1.object_type == ObjectType::Wall;

                    let (enemy, wall) = if object1_is_wall{
                        (object2, object1)
                    } else {
                        (object1, object2)
                    };

                    let overlap_x = f32::min(
                        enemy.x + enemy.width,
                        wall.x + wall.width) - f32::max(enemy.x, wall.x);
                    let overlap_y = f32::min(
                        enemy.y + enemy.height,
                        wall.y + wall.height) - f32::max(enemy.y, wall.y);

                    if overlap_x < overlap_y {
                        if enemy.x < wall.x {
                            enemy.x -= overlap_x
                        } else{
                            enemy.x += overlap_x
                        }
                        enemy.vx = -enemy.vx;
                        } else {
                            if enemy.y < wall.y {
                                enemy.y -= overlap_y
                            } else{ 
                                enemy.y += overlap_y
                            }
                            enemy.vy = -enemy.vy;
                        }
                    }
                (ObjectType::Player, ObjectType::Wall) | (ObjectType::Wall, ObjectType::Player) => {
                    let object1_is_wall = object1.object_type == ObjectType::Wall;

                    let (player, wall) = if object1_is_wall {
                        (object2,
                        object1)
                    } else {
                        (object1,
                        object2)
                    };

                    let overlap_x = f32::min(
                        player.x + player.width,
                        wall.x + wall.width) - f32::max(player.x, wall.x);
                    let overlap_y = f32::min(
                        player.y + player.height,
                        wall.y + wall.height) - f32::max(player.y, wall.y);

                    if overlap_x < overlap_y {
                        if player.x < wall.x {
                            player.x -= overlap_x
                        } else {
                            player.x += overlap_x
                        }
                        player.vx = 0.0;
                    } else {
                        if player.y < wall.y {
                                player.y -= overlap_y                        
                        } else {
                            player.y += overlap_y
                        }
                        player.vy = 0.0;
                    }
                }
                (ObjectType::Enemy, ObjectType::Player) | (ObjectType::Player, ObjectType::Enemy) => {
                    object1.touched = true;
                    object2.touched = true;
                }
                (ObjectType::Enemy, ObjectType::Enemy) => {
                    let overlap_x = f32::min(
                        object1.x + object1.width,
                        object2.x + object2.width,
                    ) - f32::max(object1.x, object2.x);

                    let overlap_y = f32::min(
                        object1.y + object1.height,
                        object2.y + object2.height,
                    ) - f32::max(object1.y, object2.y);

                    if overlap_x < overlap_y {
                        if object1.x < object2.x {
                            object1.x -= overlap_x / 2.0;
                            object2.x += overlap_x / 2.0;
                        } else {
                            object1.x += overlap_x / 2.0;
                            object2.x -= overlap_x / 2.0;
                        }

                        object1.vx = -object1.vx;
                        object2.vx = -object2.vx;
                    } else {
                        if object1.y < object2.y {
                            object1.y -= overlap_y / 2.0;
                            object2.y += overlap_y / 2.0;
                        } else {
                            object1.y += overlap_y / 2.0;
                            object2.y -= overlap_y / 2.0;
                        }

                        object1.vy = -object1.vy;
                        object2.vy = -object2.vy;
                    }
                }
                _ => {}
            }
    }
}