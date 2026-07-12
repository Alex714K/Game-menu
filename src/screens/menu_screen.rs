use egui_macroquad::egui;
use macroquad::window::screen_height;
use strum_macros::EnumIter;

use crate::localization::localization::Translator;
use crate::utils::egui_text::text;

#[derive(EnumIter)]
pub enum MenuAction {
    None,
    Play,
    Options,
    Quit,
}

pub struct MenuScreen;

impl MenuScreen {
    pub fn update_and_draw(&mut self, localization: &Translator) -> MenuAction {
        let mut action: MenuAction = MenuAction::None;
        egui_macroquad::ui(|egui_ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(egui_ctx, |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        const FONT_SIZE: f32 = 40.0;
                        const BUTTON_HEIGHT: f32 = 70.0;
                        const BUTTON_WIDTH: f32 = 300.0;
                        const BUTTON_SPACING: f32 = 25.0;
                        let y: f32 = screen_height() * 0.5 - (BUTTON_HEIGHT * 1.5 + BUTTON_SPACING);
                        ui.add_space(y);

                        ui.allocate_ui(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT * 3.0 + BUTTON_SPACING * 2.0), |ui| {
                            if ui.add(egui::Button::new(text(localization.get("menu.play"), FONT_SIZE)).min_size(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT))).clicked() {
                                action = MenuAction::Play;
                            }
                            ui.add_space(BUTTON_SPACING);
                            if ui.add(egui::Button::new(text(localization.get("menu.options"), FONT_SIZE)).min_size(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT))).clicked() {
                                action = MenuAction::Options;
                            }
                            ui.add_space(BUTTON_SPACING);
                            if ui.add(egui::Button::new(text(localization.get("menu.quit"), FONT_SIZE)).min_size(egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT))).clicked() {
                                action = MenuAction::Quit;
                            }
                        });
                    });
                });
        });
        egui_macroquad::draw();
        return action;
    }
}