use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use directories::ProjectDirs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSettings {
    pub audio: AudioSettings,
    pub video: VideoSettings,
    pub gameplay: GameplaySettings,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            audio: AudioSettings::default(),
            video: VideoSettings::default(),
            gameplay: GameplaySettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            music_volume: 0.8,
            sfx_volume: 0.8,
            muted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoSettings {
    pub fullscreen: bool,
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub aspect_ratio: AspectRatio,
    pub vsync: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AspectRatio {
    
    SixteenNine,
    SixteenTen,
    FourThree,
    Custom(u32, u32),
}

impl Default for VideoSettings {
    fn default() -> Self {
        const DEFAULT_HEIGHT: u32 = 720;
        Self {
            fullscreen: true,
            resolution_width: DEFAULT_HEIGHT * 16 / 9,
            resolution_height: DEFAULT_HEIGHT,
            aspect_ratio: AspectRatio::SixteenNine,
            vsync: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameplaySettings {
    pub language: String,
    pub show_fps: bool,
}

impl Default for GameplaySettings {
    fn default() -> Self {
        Self {
            language: "ru".to_string(),
            show_fps: true,
        }
    }
}

const SETTINGS_FILE: &str = "settings.toml";

impl GameSettings {
    fn get_config_path() -> std::path::PathBuf {
        // Используем ProjectDirs для правильных путей на каждой ОС
        if let Some(project_dirs) = ProjectDirs::from(
            "com",          // org
            "Sof",       // app
            "TicketToRust"// name
        ) {
            return project_dirs.config_dir().join(SETTINGS_FILE);
        }

        eprintln!("Failed to get OS config path");
        PathBuf::from(SETTINGS_FILE)
    }

    pub fn load_or_create() -> Self {
        let path = Self::get_config_path();
        println!("Config path: {:?}", path);
        if let Ok(content) = fs::read_to_string(&path) {
            let s = toml::from_str(&content);
            if s.is_ok() {
                return s.unwrap();
            }

            eprintln!("Failed to parse settings: {:?}", s.err());
            println!("Creating default settings");
        }
        
        let default_settings = GameSettings::default();
        default_settings.save();
        default_settings
    }

    pub fn save(&self) {
        let path = Self::get_config_path();

        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("Failed to create config directory: {:?}", e);
                return;
            }
        }

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            if let Err(e) = fs::write(&path, toml_string) {
                eprintln!("Failed to write settings to file: {:?}", e);
            }
        }
    }
}
