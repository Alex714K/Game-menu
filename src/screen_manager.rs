use macroquad;
use macroquad::input::is_key_down;

use crate::game_settings::GameSettings;
use crate::localization::localization::Translator;
use crate::screens::menu_screen::MenuScreen;
use crate::screens::screen_state::ScreenState;
use crate::screens::settings_screen::{SettingsScreen, SettingsState};

pub struct ScreenManager {
    context: GameContext,
    current_screen: ScreenState,
}

#[derive(Clone)]
pub struct GameContext {
    pub settings: GameSettings,
    pub localization: Translator,
}

impl ScreenManager {
    pub fn new() -> Self {
        let settings = GameSettings::load_or_create();
        Self {
            context: GameContext {
                localization: Translator::new(settings.gameplay.language.clone()),
                settings,
            },
            current_screen: ScreenState::MainMenu(MenuScreen {})
        }
    }

    pub async fn start(&mut self) {
        self.activate_settings();
        loop {
            macroquad::prelude::clear_background(macroquad::color::BLACK);
            if matches!(self.current_screen, ScreenState::Exit) {
                break;
            }
            self.update_and_draw().await;
            macroquad::prelude::next_frame().await;
        }
    }

    fn activate_settings(&self) {
        use macroquad::prelude::{ request_new_screen_size, set_fullscreen};
        request_new_screen_size(
            self.context.settings.video.resolution_width as f32, 
            self.context.settings.video.resolution_height as f32
        );
        set_fullscreen(self.context.settings.video.fullscreen);
    }

    async fn update_and_draw(&mut self) {
        match &mut self.current_screen {
            ScreenState::MainMenu(screen) => {
                use crate::screens::menu_screen::MenuAction;
                match screen.update_and_draw(&self.context.localization) {
                    MenuAction::Play => {
                        self.current_screen = ScreenState::Play;
                    }
                    MenuAction::Options => {
                        self.current_screen = ScreenState::Settings(SettingsScreen::new());
                    }
                    MenuAction::Quit => {
                        self.current_screen = ScreenState::Exit;
                    }
                    MenuAction::None => {}
                }
            }
            ScreenState::Settings(screen) => {
                let settings_state = screen.update_and_draw(&mut self.context);
                match settings_state {
                    SettingsState::Back => {
                        self.current_screen = ScreenState::MainMenu(MenuScreen {});
                    }
                    _ => {}
                }
            }
            ScreenState::Play => {
                const TEXT: &str = "Game not created yet. Press ESC, to return to menu";
                const FONT_SIZE: u16 = 32;
                const FONT_SCALE: f32 = 1.0;
                const ROTATION: f32 = 0.0;
                let text_center = macroquad::text::get_text_center(
                    TEXT, 
                    Some(&macroquad::text::get_default_font()), 
                    FONT_SIZE, 
                    FONT_SCALE, 
                    ROTATION
                );

                macroquad::text::draw_text(
                    TEXT, 
                    macroquad::prelude::screen_width() / 2.0 - text_center.x, 
                    macroquad::prelude::screen_height() / 2.0 - text_center.y, 
                    FONT_SIZE as f32,
                    macroquad::color::WHITE);
                if is_key_down(macroquad::input::KeyCode::Escape) {
                    self.current_screen = ScreenState::MainMenu(MenuScreen {})
                }
            }
            _ => {

            }
        }
    }
}