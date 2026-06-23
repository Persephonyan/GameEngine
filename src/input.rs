use macroquad::prelude::*;

pub struct Input {
    key_code: KeyCode,
}

impl Input{
    pub fn new(key_code: KeyCode) -> Input {
        Input { key_code }
    }

    pub fn check_input(key_code: KeyCode) {
        if key_code == KeyCode::W{
            
        }
    }
}