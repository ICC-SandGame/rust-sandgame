use macroquad::prelude::*;

#[macroquad::main("Sand game")]
async fn main() {
    loop {
        clear_background(WHITE);
        next_frame().await;
    }
}
