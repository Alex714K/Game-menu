use egui_macroquad::egui;

pub fn text(text: String, font_size: f32) -> egui::RichText {
    egui::RichText::new(text).size(font_size)
}