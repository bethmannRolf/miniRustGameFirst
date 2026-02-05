use macroquad::prelude::*;
mod player;

use player::Player;

#[macroquad::main("Mini Game")]
async fn main() {
    let mut player = Player::new();

    loop {
        clear_background(BLACK);

        player.update();
        player.draw();

        next_frame().await;
    }
}
