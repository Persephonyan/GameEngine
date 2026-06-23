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

    pub fn collision_check(&mut self, object: &mut GameObject) {
        if self.x < object.x + object.width
        && self.x + self.width > object.x
        && self.y < object.y + object.height
        && self.y + self.height > object.y {
            if ObjectType::Player == self.object_type && ObjectType::Enemy == object.object_type {
                object.touched = true;
            }

            if ObjectType::Enemy == self.object_type && ObjectType::Enemy == object.object_type {
                let overlap_x = f32::min(
                    self.x + self.width,
                    object.x + object.width,
                ) - f32::max(self.x, object.x);

                let overlap_y = f32::min(
                    self.y + self.height,
                    object.y + object.height,
                ) - f32::max(self.y, object.y);

                if overlap_x < overlap_y {
                    if self.x < object.x {
                        self.x -= overlap_x / 2.0;
                        object.x += overlap_x / 2.0;
                    } else {
                        self.x += overlap_x / 2.0;
                        object.x -= overlap_x / 2.0;
                    }

                    self.vx = -self.vx;
                    object.vx = -object.vx;
                } else {
                    if self.y < object.y {
                        self.y -= overlap_y / 2.0;
                        object.y += overlap_y / 2.0;
                    } else {
                        self.y += overlap_y / 2.0;
                        object.y -= overlap_y / 2.0;
                    }

                    self.vy = -self.vy;
                    object.vy = -object.vy;
                }
            }

            if ObjectType::Player == self.object_type && ObjectType::Wall == object.object_type{
                let overlap_x = f32::min(
                    self.x + self.width,
                    object.x + object.width) - f32::max(self.x, object.x);
                let overlap_y = f32::min(
                    self.y + self.height,
                    object.y + object.height) - f32::max(self.y, object.y);

                    if overlap_x < overlap_y {
                        if self.x < object.x {
                            self.x -= overlap_x
                        } else {
                            self.x += overlap_x
                        }
                        self.vx = 0.0;
                    } else {
                        if self.y < object.y {
                            self.y -= overlap_y
                        } else {
                            self.y += overlap_y
                        }
                        self.vy = 0.0;
                    }
            }

            if ObjectType::Enemy == self.object_type && ObjectType::Wall == object.object_type{
                let overlap_x = f32::min(
                    self.x + self.width,
                    object.x + object.width) - f32::max(self.x, object.x);
                let overlap_y = f32::min(
                    self.y + self.height,
                    object.y + object.height) - f32::max(self.y, object.y);

                if overlap_x < overlap_y {
                    if self.x < object.x {
                        self.x -= overlap_x
                    } else{
                        self.x += overlap_x
                    }
                    self.vx = -self.vx;
                    } else {
                        if self.y < object.y {
                            self.y -= overlap_y
                        } else{
                            self.y += overlap_y
                        }
                        self.vy = -self.vy;
                    }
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