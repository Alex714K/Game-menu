use macroquad;

mod screen_manager;
mod screens;
mod game_settings;
mod localization;
mod utils;

fn window_conf() -> macroquad::prelude::Conf {
    macroquad::prelude::Conf {
        window_title: "Sandbox".to_owned(),
        high_dpi: false,
        window_resizable: true,
        platform: macroquad::miniquad::conf::Platform {
            // swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut screen_manager = screen_manager::ScreenManager::new();
    screen_manager.start().await;
}
