use macroquad::prelude::*;

pub struct GameObject {
    pub x: f32,
    pub y: f32,

    pub width: f32,
    pub height: f32,

    pub vx: f32,
    pub vy: f32,

    pub player: bool,
}

impl GameObject{
    pub fn new(x: f32, y: f32, width: f32, height: f32, vx: f32, vy: f32, player: bool, ) -> GameObject {
        
        GameObject {x, y, width, height, vx, vy, player}
    }

    pub fn update(&mut self, dt: f32) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        if !self.player {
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
        else{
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

        self.vx -= self.vx * FRICTION * dt;
        self.vy -= self.vy * FRICTION * dt;
    }}

    pub fn render(&self) {

        let color = if self.player {
            BLUE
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