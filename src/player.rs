use macroquad::prelude::*;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub speed: f32,
}

impl Player {
    pub fn new() -> Self {
        let size = 100.0;

        Self {
            x: (screen_width() - size) / 2.0,
            y: (screen_height() - size) / 2.0,
            size,
            speed: 4.0,
        }
    }

pub fn update(&mut self) {
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        self.y -= self.speed;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        self.y += self.speed;
    }
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        self.x -= self.speed;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        self.x += self.speed;
    }

    self.clamp_to_screen();
}

fn clamp_to_screen(&mut self) {
    if self.x < 0.0 {
        self.x = 0.0;
    }

    if self.y < 0.0 {
        self.y = 0.0;
    }

    let max_x = screen_width() - self.size;
    let max_y = screen_height() - self.size;

    if self.x > max_x {
        self.x = max_x;
    }

    if self.y > max_y {
        self.y = max_y;
    }
}


// inserting collisions with enemies and declaring enemies in extra struct 




    pub fn draw(&self) {
        draw_rectangle(self.x, self.y, self.size, self.size, BLUE);
    }
}
