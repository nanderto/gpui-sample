use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    Dark,
    Light,
    Abys,
    Gruvbox,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Gruvbox
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_maximized: bool,
}

impl Default for WindowBounds {
    fn default() -> Self {
        Self {
            x: 100.0,
            y: 100.0,
            width: 1200.0,
            height: 800.0,
            is_maximized: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PanelState {
    pub left_panel_width: f32,
    pub bottom_panel_height: f32,
    pub selected_left_tab: usize,
    pub selected_main_tab: usize,
    pub selected_bottom_tab: usize,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            left_panel_width: 300.0,
            bottom_panel_height: 200.0,
            selected_left_tab: 0,
            selected_main_tab: 0,
            selected_bottom_tab: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TabState {
    pub name: String,
    pub file_path: Option<String>,
    pub is_dirty: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppState {
    pub window_bounds: WindowBounds,
    pub panel_state: PanelState,
    pub open_tabs: Vec<TabState>,
    pub version: String,
    pub theme: Theme,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            window_bounds: WindowBounds::default(),
            panel_state: PanelState::default(),
            open_tabs: vec![
                TabState {
                    name: "main.rs".to_string(),
                    file_path: Some("src/main.rs".to_string()),
                    is_dirty: false,
                },
                TabState {
                    name: "Cargo.toml".to_string(),
                    file_path: Some("Cargo.toml".to_string()),
                    is_dirty: false,
                },
                TabState {
                    name: "README.md".to_string(),
                    file_path: Some("README.md".to_string()),
                    is_dirty: false,
                },
            ],
            version: "0.1.0".to_string(),
            theme: Theme::default(),
        }
    }
}

impl AppState {
    const APP_NAME: &'static str = "gpui-sample";
    const STATE_FILE: &'static str = "app_state.json";

    pub fn load() -> Self {
        match Self::get_state_file_path() {
            Some(path) => {
                if path.exists() {
                    match std::fs::read_to_string(&path) {
                        Ok(contents) => match serde_json::from_str::<AppState>(&contents) {
                            Ok(state) => {
                                println!("Loaded app state from: {:?}", path);
                                return state;
                            }
                            Err(e) => {
                                eprintln!("Failed to parse state file: {}", e);
                            }
                        },
                        Err(e) => {
                            eprintln!("Failed to read state file: {}", e);
                        }
                    }
                }
            }
            None => {
                eprintln!("Could not determine state file path");
            }
        }

        println!("Using default app state");
        Self::default()
    }

    pub fn save_blocking(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::get_state_file_path().ok_or("Could not determine state file path")?;

        // Create directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)?;

        println!("Saved app state to: {:?}", path);
        Ok(())
    }

    fn get_state_file_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", Self::APP_NAME)
            .map(|proj_dirs| proj_dirs.config_dir().join(Self::STATE_FILE))
    }

    pub fn update_window_bounds(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        is_maximized: bool,
    ) {
        self.window_bounds.x = x;
        self.window_bounds.y = y;
        self.window_bounds.width = width;
        self.window_bounds.height = height;
        self.window_bounds.is_maximized = is_maximized;
    }

    pub fn update_panel_state(
        &mut self,
        left_width: f32,
        bottom_height: f32,
        left_tab: usize,
        main_tab: usize,
        bottom_tab: usize,
    ) {
        self.panel_state.left_panel_width = left_width;
        self.panel_state.bottom_panel_height = bottom_height;
        self.panel_state.selected_left_tab = left_tab;
        self.panel_state.selected_main_tab = main_tab;
        self.panel_state.selected_bottom_tab = bottom_tab;
    }

    pub fn update_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_defaults() {
        let state = AppState::default();
        assert_eq!(state.theme, Theme::Gruvbox);
        assert_eq!(state.version, "0.1.0");
        assert_eq!(state.open_tabs.len(), 3);
        assert_eq!(state.open_tabs[0].name, "main.rs");
        assert_eq!(state.open_tabs[1].name, "Cargo.toml");
        assert_eq!(state.open_tabs[2].name, "README.md");
        assert!(!state.open_tabs[0].is_dirty);

        let wb = &state.window_bounds;
        assert_eq!(wb.x, 100.0);
        assert_eq!(wb.y, 100.0);
        assert_eq!(wb.width, 1200.0);
        assert_eq!(wb.height, 800.0);
        assert!(!wb.is_maximized);

        let ps = &state.panel_state;
        assert_eq!(ps.left_panel_width, 300.0);
        assert_eq!(ps.bottom_panel_height, 200.0);
        assert_eq!(ps.selected_left_tab, 0);
        assert_eq!(ps.selected_main_tab, 0);
        assert_eq!(ps.selected_bottom_tab, 0);
    }

    #[test]
    fn test_state_serialization_roundtrip() {
        let original = AppState::default();
        let json = serde_json::to_string_pretty(&original).unwrap();
        let deserialized: AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_state_serialization_with_modifications() {
        let mut state = AppState::default();
        state.update_theme(Theme::Abys);
        state.update_window_bounds(50.0, 75.0, 1920.0, 1080.0, true);
        state.update_panel_state(400.0, 250.0, 2, 1, 1);

        let json = serde_json::to_string(&state).unwrap();
        let deserialized: AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(state, deserialized);
        assert_eq!(deserialized.theme, Theme::Abys);
        assert!(deserialized.window_bounds.is_maximized);
        assert_eq!(deserialized.panel_state.left_panel_width, 400.0);
    }

    #[test]
    fn test_state_save_and_load_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test_state.json");

        let mut state = AppState::default();
        state.update_theme(Theme::Light);

        // Save
        let json = serde_json::to_string_pretty(&state).unwrap();
        std::fs::write(&path, &json).unwrap();

        // Load
        let loaded_json = std::fs::read_to_string(&path).unwrap();
        let loaded: AppState = serde_json::from_str(&loaded_json).unwrap();
        assert_eq!(state, loaded);
    }

    #[test]
    fn test_update_window_bounds() {
        let mut state = AppState::default();
        state.update_window_bounds(10.0, 20.0, 800.0, 600.0, true);
        assert_eq!(state.window_bounds.x, 10.0);
        assert_eq!(state.window_bounds.y, 20.0);
        assert_eq!(state.window_bounds.width, 800.0);
        assert_eq!(state.window_bounds.height, 600.0);
        assert!(state.window_bounds.is_maximized);
    }

    #[test]
    fn test_update_panel_state() {
        let mut state = AppState::default();
        state.update_panel_state(500.0, 300.0, 3, 2, 1);
        assert_eq!(state.panel_state.left_panel_width, 500.0);
        assert_eq!(state.panel_state.bottom_panel_height, 300.0);
        assert_eq!(state.panel_state.selected_left_tab, 3);
        assert_eq!(state.panel_state.selected_main_tab, 2);
        assert_eq!(state.panel_state.selected_bottom_tab, 1);
    }

    #[test]
    fn test_all_themes_cycle() {
        let mut state = AppState::default();
        for theme in [Theme::Dark, Theme::Light, Theme::Abys, Theme::Gruvbox] {
            state.update_theme(theme);
            assert_eq!(state.theme, theme);
        }
    }
}
