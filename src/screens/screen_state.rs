use crate::screens::{menu_screen::MenuScreen, settings_screen::SettingsScreen};

pub enum ScreenState {
    MainMenu(MenuScreen),
    Settings(SettingsScreen),
    Play,
    // Game,
    // GameEnd,
    Exit
}
