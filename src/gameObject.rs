use macroquad::prelude::*;

pub struct GameObject {
    pub x: f32,
    pub y: f32,

    pub width: f32,
    pub height: f32,

    pub vx: f32,
    pub vy: f32,
}

impl GameObject{
    pub fn new(x: f32, y: f32, width: f32, height: f32, vx: f32, vy: f32) -> GameObject {
        GameObject {x, y, width, height, vx, vy}
    }

    pub fn update(&mut self, dt: f32) {
        const FRICTION: f32 = 0.8;
        self.x += self.vx * dt;
        self.y += self.vy * dt;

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

    pub fn render(&self) {
        draw_rectangle(
            self.x,
            self.y,
            self.width,
            self.height,
            BLUE,
        );
    }
}