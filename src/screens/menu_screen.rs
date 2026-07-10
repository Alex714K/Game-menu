use macroquad::window::screen_height;
use macroquad::{color, ui, math::Vec2};
use strum_macros::EnumIter;
use strum::IntoEnumIterator;

use crate::localization::localization::Translator;

#[derive(EnumIter)]
pub enum MenuAction {
    None,
    Play,
    Options,
    Quit,
}

pub struct MenuScreen;

impl MenuScreen {
    fn get_button_name(localization: &Translator, key: &MenuAction) -> String {
        match key {
            MenuAction::None => String::new(),
            MenuAction::Play => localization.get("menu.play"),
            MenuAction::Options => localization.get("menu.options"),
            MenuAction::Quit => localization.get("menu.quit"),
        }
    }

    pub fn update_and_draw(&mut self, localization: &Translator) -> MenuAction {
        let button_style = ui::root_ui()
            .style_builder()
            .color(color::WHITE)
            .color_hovered(color::Color::from_rgba(200, 200, 200, 255))
            .color_clicked(color::Color::from_rgba(240, 240, 240, 255))
            .text_color(color::BLACK)
            .with_font(&macroquad::text::get_default_font()).unwrap()
            .font_size(30)
            .build();
        
        let skin = ui::Skin {
                button_style,
                ..ui::root_ui().default_skin()
            };
        ui::root_ui().push_skin(&skin);
        
        const BUTTON_HEIGHT: f32 = 50.0;
        const BUTTON_WIDTH: f32 = 200.0;
        const BUTTON_SPACING: f32 = 20.0;
        let middle_x = macroquad::prelude::screen_width() / 2.0;
        let mut y: f32 = screen_height() / 2.0 - (BUTTON_HEIGHT * 1.5 + BUTTON_SPACING);

        let buttons = MenuAction::iter();
        for name in buttons {
            if matches!(name, MenuAction::None) {
                continue;
            }

            let clicked = ui::widgets::Button::new(Self::get_button_name(localization, &name))
                .position(Vec2::new(middle_x - BUTTON_WIDTH * 0.5, y))
                .size(Vec2::new(BUTTON_WIDTH, BUTTON_HEIGHT))
                .ui(&mut ui::root_ui());
            if clicked {
                return name;
            }
            y += BUTTON_SPACING + BUTTON_HEIGHT;
        }

        ui::root_ui().pop_skin();
        MenuAction::None
    }
}