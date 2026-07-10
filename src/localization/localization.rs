use include_dir::{Dir, include_dir};
use toml::Table;
use std::collections::HashMap;

static LOCALES_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/src/locales");
static FONT_BYTES: &[u8] = include_bytes!("../localization/NotoSans.ttf");

#[derive(Clone)]
pub struct Translator {
    current_locale: String,
    dictionaries: HashMap<String, Table>,
}

impl Translator {
    pub fn new(current_locale: String) -> Self {
        macroquad::text::set_default_font(macroquad::prelude::load_ttf_font_from_bytes(FONT_BYTES).unwrap());
        let mut translator = Self {
            current_locale,
            dictionaries: HashMap::new(),
        };
        translator.load_all_locales();
        translator
    }

    fn load_all_locales(&mut self) {
        for file in LOCALES_DIR.files() {
            if let Some(locale) = file.path().file_stem().and_then(|s| s.to_str()) {
                let content = file.contents_utf8().unwrap();
                let dict: Table = toml::from_str(content).unwrap();
                self.dictionaries.insert(locale.to_string(), dict);
                println!("✅ Loaded locale: {}", locale);
            }
        }
    }

    pub fn set_locale(&mut self, locale: &str) {
        if self.dictionaries.contains_key(locale) {
            self.current_locale = locale.to_string();
        } else {
            println!("⚠️ Locale '{}' not found, using English", locale);
            self.current_locale = "en".to_string();
        }
    }

    pub fn get(&self, key: &str) -> String {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() != 2 {
            return format!("[{}]", key);
        }
        if let Some(dict) = self.dictionaries.get(&self.current_locale) {
            if let Some(section) = dict.get(parts[0]) && let Some(value) = section.get(parts[1]) {
                return value.as_str().unwrap_or(key).to_string();
            }
        }
        
        // Fallback на английский
        if self.current_locale != "en" {
            if let Some(dict) = self.dictionaries.get("en") {
                if let Some(section) = dict.get(parts[0]) && let Some(value) = section.get(parts[1]) {
                    return value.as_str().unwrap_or(key).to_string();
                }
            }
        }
        
        format!("[{}]", key) // Если ничего не найдено
    }

    // pub fn get_font(&self) -> Option<&Font> {
    //     return self.font.as_ref();
    // }

    // pub fn get_font_bytes(&self) -> &[u8] {
    //     FONT_BYTES
    // }
}