use crate::game_settings::{AspectRatio, GameSettings};
use crate::screen_manager::GameContext;

use egui_macroquad::egui;
use macroquad::input::KeyCode::Escape;
use macroquad::input::is_key_pressed;
use macroquad::prelude::screen_height;
use macroquad::window::screen_width;

#[derive(Debug, Clone, Copy)]
pub enum SettingsState {
    Main,
    Back,
}

pub struct SettingsScreen {
    screen_state: SettingsState,
    base_language: Option<String>,
    base_settings: Option<GameSettings>,
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            screen_state: SettingsState::Main,
            base_language: None,
            base_settings: None,
        }
    }

    pub fn update_and_draw(&mut self, context: &mut GameContext) -> SettingsState {
        if is_key_pressed(Escape) { 
            self.base_language = None;
            self.base_settings = None;
            self.screen_state = SettingsState::Back;
        }
        self.screen_state = match self.screen_state {
            SettingsState::Main => self.main(context),
            SettingsState::Back => SettingsState::Back,
        };
        
        self.screen_state
    }

    fn main(&mut self, ctx: &mut GameContext) -> SettingsState {
        // let mut context = context.clone();
        if let None = self.base_language {
            self.base_language = Some(ctx.settings.gameplay.language.clone());
        }
        if let None = self.base_settings {
            self.base_settings = Some(ctx.settings.clone());
        }
        let mut state = SettingsState::Main;
        egui_macroquad::ui(|egui_ctx| {
            egui_ctx.set_pixels_per_point(2.25);
            egui::Window::new(ctx.localization.get("settings.title"))
                .fixed_size(egui::vec2(screen_width() * 0.25, screen_height()))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .show(egui_ctx, |ui| {
                    // Делаем разметку по вкладкам (Tabs)
                    ui.heading(ctx.localization.get("settings.language"));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut ctx.settings.gameplay.language, "ru".to_string(), "Русский").clicked().then(|| ctx.localization.set_locale(&ctx.settings.gameplay.language));
                        ui.selectable_value(&mut ctx.settings.gameplay.language, "en".to_string(), "English").clicked().then(|| ctx.localization.set_locale(&ctx.settings.gameplay.language));
                    });

                    ui.separator();
                    ui.heading(ctx.localization.get("settings.audio"));

                    ui.horizontal(|ui| {
                        ui.label(ctx.localization.get("settings.master_volume"));
                        ui.add(egui::Slider::new(&mut ctx.settings.audio.master_volume, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
                    });

                    ui.separator();
                    ui.heading(ctx.localization.get("settings.video"));

                    let binding = ctx.localization.get("settings.custom");
                    ui.label(ctx.localization.get("settings.aspect_ratio"));
                    egui::ComboBox::from_id_salt("aspect_ratio_drop") // Уникальный ID для этого списка
                        .selected_text(match ctx.settings.video.aspect_ratio {
                            AspectRatio::SixteenNine => "16:9",
                            AspectRatio::SixteenTen => "16:10",
                            AspectRatio::FourThree => "4:3",
                            AspectRatio::Custom(_, _) => binding.as_str(),
                        })
                        .show_ui(ui, |ui| {
                            // 2. Описываем варианты. Если игрок кликнет на вариант, 
                            // переменная settings.video.aspect_ratio автоматически изменится!
                            ui.selectable_value(&mut ctx.settings.video.aspect_ratio, AspectRatio::SixteenNine, "16:9");
                            ui.selectable_value(&mut ctx.settings.video.aspect_ratio, AspectRatio::SixteenTen, "16:10");
                            ui.selectable_value(&mut ctx.settings.video.aspect_ratio, AspectRatio::FourThree, "4:3");
                        });

                    if ui.checkbox(&mut ctx.settings.video.fullscreen, ctx.localization.get("settings.fullscreen")).changed() {
                        macroquad::prelude::set_fullscreen(ctx.settings.video.fullscreen);
                    }
                    if ui.checkbox(&mut ctx.settings.video.vsync, ctx.localization.get("settings.vsync") + ": Not implemented").changed() {
                        // VSync setting changed, but not implemented yet.
                    }

                    ui.add_space(20.0); // Отступ вниз

                    // Кнопка сохранения во всю ширину окна
                    if ui.add(egui::Button::new(ctx.localization.get("settings.apply_and_exit")).min_size(egui::vec2(screen_width() * 0.1, screen_height() * 0.03))).clicked() {
                        ctx.settings.save();
                        ctx.settings = ctx.settings.clone();
                        ctx.localization.set_locale(&ctx.settings.gameplay.language);
                        state = SettingsState::Back;
                    }
                    if ui.add(egui::Button::new(ctx.localization.get("settings.back")).min_size(egui::vec2(screen_width() * 0.05, screen_height() * 0.03))).clicked() {
                        // Revert language change if back is pressed
                        if let Some(language) = self.base_language.clone() {
                            ctx.localization.set_locale(&language);
                            ctx.settings.gameplay.language = language;
                            self.base_language = None;
                        }
                        if let Some(settings) = self.base_settings.clone() {
                            ctx.settings = settings;
                            self.base_settings = None;
                        }
                        state = SettingsState::Back;
                    }
            });
        });
        egui_macroquad::draw();

        return state;
    }
}
